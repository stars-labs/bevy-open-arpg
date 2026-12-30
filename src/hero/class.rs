//! The four heroes and their skills: `assets/data/classes.ron`.

use crate::combat::{Attack, Word, name};
use crate::data::load_ron;
use crate::lang::Both;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClassId {
    #[default]
    Warden,
    Stalker,
    Embercaller,
    Soulbinder,
}

impl ClassId {
    pub const ALL: [Self; 4] = [
        Self::Warden,
        Self::Stalker,
        Self::Embercaller,
        Self::Soulbinder,
    ];

    pub fn class(self) -> &'static Class {
        &classes()[self as usize]
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    pub id: ClassId,
    pub name: Both,
    pub role: Both,
    pub story: Both,
    pub passive: Passive,
    #[serde(deserialize_with = "name")]
    pub figure: Word,
    #[serde(default)]
    right: Option<String>,
    #[serde(default)]
    left: Option<String>,
    pub life: f32,
    pub strength: f32,
    pub armour: f32,
    pub poise: f32,
    /// Metres per second.
    pub pace: f32,
    pub resource: Resource,
    pub basic: Vec<Attack>,
    pub skills: Vec<Skill>,
}

impl Class {
    /// What the hero holds before anything is found: right and left hand.
    pub fn hands(&'static self) -> [Option<&'static str>; 2] {
        [self.right.as_deref(), self.left.as_deref()]
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passive {
    pub name: Both,
    pub text: Both,
    /// More damage to those far away, and with little life left.
    #[serde(default)]
    pub far: f32,
    #[serde(default)]
    pub desperate: f32,
    /// A barrier that grows after some seconds without a wound: seconds, share of
    /// life for each second, highest share.
    #[serde(default)]
    pub ward: Option<(f32, f32, f32)>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resource {
    pub name: Both,
    pub most: f32,
    pub start: f32,
    pub regen: f32,
    /// For every basic attack that meets somebody.
    pub gain: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Slot {
    Step,
    Field,
    Finish,
    Great,
}

/// What a skill leaves behind, by the player's choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rune {
    Expose,
    Hemorrhage,
    Cleanse,
    Reap,
    Ember,
    Frost,
}

impl Rune {
    /// Seconds in which everything hurts more, and in which the limbs are slow.
    pub const EXPOSE: f32 = 6.0;
    pub const CHILL: f32 = 4.0;
    /// Share of the blow that is lost once more in every second, in blood or in fire.
    pub const DRAIN: f32 = 0.18;
    /// Shares of the own life: what everybody who is hit gives back, and what a cast does.
    pub const REAP: f32 = 0.04;
    pub const CLEANSE: f32 = 0.10;
}

/// What the Soulbinder asks of the spirit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Order {
    Rage,
    Return,
    Leap,
    Burst,
    Exchange,
    Guard,
    Choir,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    #[serde(deserialize_with = "name")]
    pub id: Word,
    pub slot: Slot,
    /// The level that opens it.
    pub level: u32,
    pub cost: f32,
    pub cooldown: f32,
    pub name: Both,
    pub text: Both,
    pub attack: Attack,
    /// Barrier it raises, as a share of life.
    #[serde(default)]
    pub barrier: f32,
    /// Seconds in which nothing touches the hero.
    #[serde(default)]
    pub elusive: f32,
    #[serde(default)]
    pub order: Option<Order>,
    /// The blow of the spirit that belongs to the order.
    #[serde(default)]
    pub spirit: Option<Attack>,
    pub runes: (Rune, Rune),
}

impl Skill {
    /// The level from which a rune can be worked into it.
    pub fn rune_level(&self) -> u32 {
        self.level + 3
    }
}

fn classes() -> &'static [Class] {
    static CLASSES: OnceLock<Vec<Class>> = OnceLock::new();
    CLASSES.get_or_init(|| load_ron("classes.ron"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_stand_in_the_order_of_their_ids() {
        for id in ClassId::ALL {
            assert_eq!(id.class().id, id);
        }
    }

    #[test]
    fn each_level_opens_at_most_one_skill_and_the_first_opens_one() {
        for id in ClassId::ALL {
            let mut levels: Vec<u32> = id.class().skills.iter().map(|s| s.level).collect();
            levels.sort_unstable();
            assert_eq!(levels, [1, 2, 3, 4, 5, 6, 8], "{id:?}");
        }
    }

    #[test]
    fn two_skills_wait_for_every_slot_and_one_for_the_great_one() {
        for id in ClassId::ALL {
            for slot in [Slot::Step, Slot::Field, Slot::Finish, Slot::Great] {
                let count = id.class().skills.iter().filter(|s| s.slot == slot).count();
                assert_eq!(
                    count,
                    if slot == Slot::Great { 1 } else { 2 },
                    "{id:?} {slot:?}"
                );
            }
        }
    }

    #[test]
    fn the_first_skill_is_paid_for_again_by_the_time_it_is_ready() {
        for id in ClassId::ALL {
            let class = id.class();
            let blows = class.basic.len() as f32;
            let secs = class.basic.iter().map(Attack::secs).sum::<f32>() / blows;
            let each = class.resource.gain / secs + class.resource.regen;
            let first = class.skills.iter().find(|s| s.level == 1).unwrap();
            let back = each * first.cooldown;
            assert!(back >= first.cost, "{id:?}: {back} of {}", first.cost);
        }
    }
}
