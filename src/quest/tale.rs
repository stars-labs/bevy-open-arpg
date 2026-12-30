//! The chapters as the data tells them: `assets/data/chapters.ron`.

use crate::chapter::ChapterId;
use crate::combat::{Word, name};
use crate::data::load_ron;
use crate::lang::Both;
use crate::loot::Rarity;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tale {
    pub title: Both,
    pub tale: Both,
    packs: HashMap<String, Orders>,
    /// Levels of those who haunt the wilderness.
    pub wilds: (u32, u32),
    pub things: Vec<Placing>,
    #[serde(default)]
    pub sights: Vec<Sight>,
    pub steps: Vec<Step>,
    pub pages: Vec<Page>,
}

/// How strong a pack is and who leads it.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Orders {
    pub level: (u32, u32),
    pub champions: usize,
    pub elite: bool,
    /// It leaves the hero alone while another pack fights them.
    pub patient: bool,
}

/// Levels that the dead may lie behind a hero, at most.
const BEHIND: u32 = 2;

/// The level at which something with a range of its own meets a hero. Whoever walks the way
/// again finds the dead grown with them.
pub fn meets(range: (u32, u32), hero: u32) -> u32 {
    let (least, most) = range;
    hero.clamp(least, most.max(hero.saturating_sub(BEHIND)))
}

/// Something to use, near an anchor of the map.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placing {
    #[serde(deserialize_with = "name")]
    pub at: Word,
    /// Metres beside the anchor: to its right, and ahead of it.
    #[serde(default)]
    pub side: (f32, f32),
    /// Its name in this chapter, and what one does with it, if not the usual ones.
    #[serde(default)]
    pub called: Option<(Both, Both)>,
    /// Metres a hand reaches for it, if it stands in the middle of something wide.
    #[serde(default)]
    pub reach: Option<f32>,
    pub what: Thing,
}

#[derive(Clone, Debug, Deserialize)]
pub enum Thing {
    /// Somebody to talk to: `folk.ron`.
    Folk(String),
    Well,
    Shrine(Gift),
    Page(usize),
    /// A seal; the pack, the boss or the font that guards it must be overcome first.
    Seal {
        guard: String,
        /// Metres around it in which every flame goes out when it is taken.
        #[serde(default)]
        darkens: f32,
        /// Who then comes out of the ground around it.
        #[serde(default)]
        rouses: Vec<String>,
    },
    Chest {
        #[serde(default)]
        guard: Option<String>,
        best: Rarity,
    },
    /// Opens when the hero has found enough seals.
    Gate {
        seals: usize,
    },
    /// Putting out its fire wakes a boss.
    Altar {
        guard: String,
        boss: String,
        stands: String,
        level: (u32, u32),
        /// Gives way only to a hero with this many seals.
        #[serde(default)]
        seals: usize,
        /// The things that must have been used first, and what one reads until then.
        #[serde(default)]
        lacks: Option<(Vec<String>, Both)>,
        /// What is heard when it is used.
        #[serde(default = "pyre", deserialize_with = "name")]
        sound: Word,
    },
    /// A torn place that calls hunters in waves.
    Rift {
        call: Vec<String>,
    },
    /// A basin of last breaths: it goes out once all those it calls have fallen. It lets
    /// a hero try again, and frees the seal it guards.
    Font {
        call: Vec<String>,
    },
    /// Leads into the other chapter, once somebody has fallen.
    Way {
        to: ChapterId,
        after: String,
    },
}

/// Something worth seeing: the view goes there when the hero first comes into a zone.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sight {
    pub zone: String,
    #[serde(deserialize_with = "name")]
    pub at: Word,
    /// Metres above the ground that the eye looks at.
    pub high: f32,
    /// Metres it stands away, degrees it looks down, seconds it stays.
    pub far: f32,
    pub pitch: f32,
    pub hold: f32,
}

fn pyre() -> Word {
    "pyre"
}

/// What a shrine gives for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Gift {
    Might,
    Haste,
    Ward,
    Plenty,
}

/// Who says it, and what.
pub type Line = (String, Both);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub goal: Both,
    pub want: Want,
    /// Said when it is done.
    #[serde(default)]
    pub after: Vec<Line>,
    /// Said one by one as it goes on.
    #[serde(default)]
    pub every: Vec<Line>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Want {
    /// All of these people, in any order.
    Talk(Vec<String>),
    /// These packs; the one at the end of a road into the wilderness is called like the
    /// anchor at which that road begins.
    Clear(Vec<String>),
    Seals(usize),
    /// The things at these anchors, in any order.
    Use(Vec<String>),
    Slay(String),
    Leave,
    /// The last words have been said.
    End,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub name: Both,
    pub text: Both,
}

pub fn tale(chapter: ChapterId) -> &'static Tale {
    static TALES: OnceLock<HashMap<ChapterId, Tale>> = OnceLock::new();
    let tales = TALES.get_or_init(|| load_ron("chapters.ron"));
    &tales[&chapter]
}

impl Tale {
    pub fn orders(&self, pack: &str) -> Option<Orders> {
        self.packs.get(pack).copied()
    }
}

impl Thing {
    /// How high and how wide it is, in metres, for an eye that looks for it.
    pub fn size(&self) -> (f32, f32) {
        match self {
            Self::Folk(_) => (1.85, 0.5),
            Self::Well => (1.9, 1.0),
            Self::Shrine(_) => (2.7, 0.8),
            Self::Page(_) => (1.3, 0.6),
            Self::Seal { .. } => (1.9, 0.7),
            Self::Chest { .. } => (1.0, 0.85),
            Self::Gate { .. } => (5.0, 2.4),
            Self::Altar { .. } => (1.6, 1.4),
            Self::Rift { .. } => (1.2, 1.2),
            Self::Font { .. } => (1.4, 2.6),
            Self::Way { .. } => (4.0, 1.9),
        }
    }
}

impl Placing {
    /// Where it stands and which way it looks.
    pub fn spot(&self, map: &crate::world::Map) -> (Vec2, Quat) {
        let anchor = map.anchor(self.at);
        let turn = anchor.turn();
        let right = (turn * Vec3::X).xz();
        let ahead = (turn * Vec3::Z).xz();
        (
            anchor.at() + right * self.side.0 + ahead * self.side.1,
            turn,
        )
    }

    /// Metres from which one can use it.
    pub fn reach(&self) -> f32 {
        self.reach.unwrap_or(match self.what {
            Thing::Gate { .. } => 5.0,
            Thing::Altar { .. } => 3.6,
            _ => 2.7,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{outposts, place};

    fn guards(thing: &Thing) -> Option<&str> {
        match thing {
            Thing::Seal { guard, .. } | Thing::Altar { guard, .. } => Some(guard),
            Thing::Chest { guard, .. } => guard.as_deref(),
            _ => None,
        }
    }

    #[test]
    fn whoever_comes_back_finds_the_dead_grown_with_them() {
        assert_eq!(meets((3, 7), 1), 3);
        assert_eq!(meets((3, 7), 5), 5);
        assert_eq!(meets((3, 7), 8), 7);
        assert_eq!(meets((3, 7), 24), 22);
    }

    #[test]
    fn everything_the_story_names_is_on_the_map() {
        for chapter in ChapterId::ALL {
            let (tale, map) = (tale(chapter), place(chapter));
            let packs: Vec<&str> = map.packs.iter().map(|pack| pack.name()).collect();
            let outside: Vec<&str> = outposts(chapter).map(|own| own.name).collect();
            for (name, orders) in &tale.packs {
                let known = packs.contains(&name.as_str()) || outside.contains(&name.as_str());
                assert!(known, "no pack {name}");
                assert!(orders.level.0 <= orders.level.1 && orders.level.0 > 0);
            }
            for pack in &packs {
                assert!(tale.packs.contains_key(*pack), "{pack} has no level");
            }
            for placing in &tale.things {
                map.anchor(placing.at);
                if let Thing::Altar {
                    lacks: Some((first, _)),
                    ..
                } = &placing.what
                {
                    let known = |at: &String| tale.things.iter().any(|own| own.at == at);
                    assert!(
                        first.iter().all(known),
                        "{} lacks what is not there",
                        placing.at
                    );
                }
                if let Some(guard) = guards(&placing.what) {
                    let known = packs.contains(&guard)
                        || tale.things.iter().any(|placing| match &placing.what {
                            Thing::Altar { boss, .. } => boss == guard,
                            Thing::Font { .. } => placing.at == guard,
                            _ => false,
                        });
                    assert!(known, "{guard} guards nothing");
                }
                if let Thing::Page(number) = placing.what {
                    assert!(number < tale.pages.len());
                }
            }
            for sight in &tale.sights {
                map.anchor(sight.at);
                assert!(map.has_zone(&sight.zone), "no zone {}", sight.zone);
            }
        }
    }

    #[test]
    fn every_step_can_be_done() {
        for chapter in ChapterId::ALL {
            let tale = tale(chapter);
            let packs: Vec<&String> = tale.packs.keys().collect();
            let has = |test: &dyn Fn(&Placing) -> bool| tale.things.iter().any(test);
            for step in &tale.steps {
                let can = match &step.want {
                    Want::Talk(all) => all
                        .iter()
                        .all(|who| has(&|p| matches!(&p.what, Thing::Folk(name) if name == who))),
                    Want::Clear(all) => all.iter().all(|pack| packs.contains(&pack)),
                    Want::Seals(count) => {
                        let seals = |p: &&Placing| matches!(p.what, Thing::Seal { .. });
                        tale.things.iter().filter(seals).count() == *count
                            && step.every.len() == *count
                    }
                    Want::Use(all) => all.iter().all(|at| has(&|p| p.at == at)),
                    Want::Slay(who) => {
                        has(&|p| matches!(&p.what, Thing::Altar { boss, .. } if boss == who))
                    }
                    Want::Leave => has(&|p| matches!(p.what, Thing::Way { .. })),
                    Want::End => true,
                };
                assert!(can, "{chapter:?}: {}", step.goal.1);
            }
        }
    }
}
