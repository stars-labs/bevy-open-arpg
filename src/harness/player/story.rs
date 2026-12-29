//! What the story asks for next: whom to talk to, what to use, whom to fight, and what has
//! to be done before.

use super::Errand;
use crate::chapter::ChapterId;
use crate::foe::{Role, foe_kind, number_of};
use crate::quest::{Bar, Journey, Thing, Want, tale};
use crate::world::{Pack, place};
use bevy::prelude::*;

/// A thing of the chapter as it stands now.
pub struct Stand {
    pub thing: Entity,
    pub what: &'static Thing,
    pub name: &'static str,
    pub at: Vec2,
    pub bar: Option<Bar>,
}

/// An enemy that lives.
pub struct Enemy {
    pub body: Entity,
    pub id: &'static str,
    pub pack: u32,
    pub at: Vec2,
}

pub struct Story<'a> {
    pub chapter: ChapterId,
    pub journey: &'a Journey,
    /// Where the hero stands.
    pub at: Vec2,
    pub things: Vec<Stand>,
    pub foes: Vec<Enemy>,
}

/// An errand, and whether a great fight waits there.
pub type Next = (Errand, bool);

fn is_boss(id: &str) -> bool {
    foe_kind(id).1.role == Role::Boss
}

impl Story<'_> {
    pub fn next(&self) -> Option<Next> {
        match &tale(self.chapter).steps.get(self.journey.step)?.want {
            Want::Talk(all) => self.use_of(&|own| match own.what {
                Thing::Folk(id) => all.contains(id) && !self.journey.has_used(id),
                _ => false,
            }),
            Want::Clear(packs) => {
                let open = packs.iter().filter(|pack| !self.journey.has_cleared(pack));
                self.clear(self.nearest(open.map(|pack| self.pack(pack)), |pack| pack.at())?)
            }
            Want::Seals(_) => self.use_of(&|own| matches!(own.what, Thing::Seal { .. })),
            Want::Use(name) => self.use_of(&|own| own.name == name),
            Want::Slay(boss) => self.overcome(boss),
            Want::Leave => self.use_of(&|own| matches!(own.what, Thing::Way { .. })),
            Want::End => None,
        }
    }

    /// Uses the nearest thing of a kind, or does what has to be done before.
    fn use_of(&self, fits: &dyn Fn(&Stand) -> bool) -> Option<Next> {
        let open = self.things.iter().filter(|own| own.bar != Some(Bar::Spent));
        let own = self.nearest(open.filter(|own| fits(own)), |own| own.at)?;
        match (&own.bar, own.what) {
            (Some(Bar::Guarded), Thing::Seal { guard, .. } | Thing::Altar { guard, .. }) => {
                self.overcome(guard)
            }
            (Some(Bar::Sealed(_)), _) => self.use_of(&|own| matches!(own.what, Thing::Seal { .. })),
            _ => {
                let great = matches!(own.what, Thing::Altar { .. } | Thing::Font { .. });
                Some((Errand::Use(own.thing, own.at), great))
            }
        }
    }

    /// Brings down whoever stands in the way: a boss that is called at an altar, those who
    /// come out of a font, or a pack.
    fn overcome(&self, guard: &str) -> Option<Next> {
        let calls = |own: &Stand| match own.what {
            Thing::Altar { boss, .. } => boss == guard,
            Thing::Font { .. } => own.name == guard,
            _ => false,
        };
        let Some(source) = self.things.iter().find(|own| calls(own)) else {
            return self.clear(self.pack(guard));
        };
        // Whoever has been called has to fall.
        let font = matches!(source.what, Thing::Font { .. }) && source.bar == Some(Bar::Spent);
        let called = self
            .foes
            .iter()
            .filter(|foe| foe.id == guard || (font && foe.at.distance(source.at) < 30.0));
        match self.nearest(called, |foe| foe.at) {
            Some(foe) => Some((Errand::Stalk(foe.body), false)),
            None => self.use_of(&calls),
        }
    }

    fn clear(&self, pack: &Pack) -> Option<Next> {
        if self.at.distance(pack.at()) > 5.0 {
            let great = pack.members().iter().any(|id| is_boss(id));
            return Some((Errand::Go(pack.at()), great));
        }
        // They stood here once: whoever is left has to be searched.
        let number = number_of(self.chapter, pack.name());
        let left = self.foes.iter().filter(|foe| foe.pack == number);
        let left = self.nearest(left, |foe| foe.at)?;
        Some((Errand::Stalk(left.body), false))
    }

    fn pack(&self, name: &str) -> &'static Pack {
        let packs = &place(self.chapter).packs;
        let own = packs.iter().find(|pack| pack.name() == name);
        own.unwrap_or_else(|| panic!("no pack is called {name}"))
    }

    fn nearest<T>(&self, all: impl Iterator<Item = T>, at: impl Fn(&T) -> Vec2) -> Option<T> {
        let far = |own: &T| at(own).distance(self.at);
        all.min_by(|a, b| far(a).total_cmp(&far(b)))
    }
}
