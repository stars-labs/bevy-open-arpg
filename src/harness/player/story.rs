//! What the story asks for next: whom to talk to, what to use, whom to fight, and what has
//! to be done before.

use super::Errand;
use crate::chapter::ChapterId;
use crate::foe::{Role, foe_kind, number_in, number_of};
use crate::quest::{Bar, Journey, RIFT_PACK, Thing, Want, sought, tale};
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
                let inside = open.filter_map(|pack| self.pack(pack));
                match self.nearest(inside, |pack| pack.at()) {
                    Some(pack) => self.clear(pack),
                    None => self.go_out(),
                }
            }
            Want::Seals(_) => self.use_of(&|own| matches!(own.what, Thing::Seal { .. })),
            Want::Use(all) => self.use_of(&|own| all.iter().any(|name| name == own.name)),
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
            (
                Some(Bar::Guarded),
                Thing::Seal { guard, .. }
                | Thing::Altar { guard, .. }
                | Thing::Chest {
                    guard: Some(guard), ..
                },
            ) => self.overcome(guard),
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
            return self.clear(self.pack(guard)?);
        };
        // Whoever has been called has to fall.
        let font = matches!(source.what, Thing::Font { .. }) && source.bar == Some(Bar::Spent);
        let called = self
            .foes
            .iter()
            .filter(|foe| foe.id == guard || (font && foe.pack == RIFT_PACK));
        match self.nearest(called, |foe| foe.at) {
            Some(foe) => Some((Errand::Stalk(foe.body), false)),
            None => self.use_of(&calls),
        }
    }

    fn clear(&self, pack: &Pack) -> Option<Next> {
        let number = number_of(self.chapter, pack.name());
        // Whoever has left the place has met the hero, and has to be searched.
        let astray = |foe: &Enemy| foe.pack == number && foe.at.distance(pack.at()) > 8.0;
        if self.at.distance(pack.at()) > 5.0 && !self.foes.iter().any(astray) {
            let great = pack.members().iter().any(|id| is_boss(id));
            return Some((Errand::Go(pack.at()), great));
        }
        self.search(number)
    }

    fn search(&self, number: u32) -> Option<Next> {
        let left = self.foes.iter().filter(|foe| foe.pack == number);
        let left = self.nearest(left, |foe| foe.at)?;
        Some((Errand::Stalk(left.body), false))
    }

    /// To where a road leads into the wilderness; the player follows it by themselves.
    fn go_out(&self) -> Option<Next> {
        let own = self.nearest(sought(self.journey, self.chapter), |own| own.exit)?;
        let near = own.site.at.distance(self.at) < own.site.radius() + 6.0;
        let left = near.then(|| self.search(number_in(own.site.square)));
        left.unwrap_or(Some((Errand::Go(own.exit), false)))
    }

    fn pack(&self, name: &str) -> Option<&'static Pack> {
        let packs = &place(self.chapter).packs;
        packs.iter().find(|pack| pack.name() == name)
    }

    fn nearest<T>(&self, all: impl Iterator<Item = T>, at: impl Fn(&T) -> Vec2) -> Option<T> {
        let far = |own: &T| at(own).distance(self.at);
        all.min_by(|a, b| far(a).total_cmp(&far(b)))
    }
}
