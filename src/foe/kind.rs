//! The kinds of enemies: `assets/data/foes.ron`.

use crate::combat::{Attack, Word, held, name};
use crate::data::load_ron;
use crate::lang::Both;
use bevy::platform::collections::HashMap;
use serde::Deserialize;
use std::sync::OnceLock;

/// How someone fights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Role {
    /// Closes in and waits for its turn to strike.
    Fighter,
    /// Circles, leaps in, and is away again.
    Prowler,
    /// Keeps its distance and a free line of sight.
    Shooter,
    /// Walks up without haste and needs nobody's leave.
    Heavy,
    /// Wants nothing but to get away with what it carries.
    Thief,
    /// Has the fight for itself.
    Boss,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoeKind {
    pub name: Both,
    #[serde(deserialize_with = "name")]
    pub figure: Word,
    /// What it holds: pieces of the kit.
    #[serde(default, deserialize_with = "held")]
    pub right: Option<Word>,
    #[serde(default, deserialize_with = "held")]
    pub left: Option<Word>,
    pub role: Role,
    /// What a blow meets, for its sound; and the voice it has.
    #[serde(default)]
    pub made: Made,
    #[serde(deserialize_with = "name")]
    pub voice: Word,
    pub life: f32,
    /// Damage of an attack of size 1.
    pub strength: f32,
    /// Metres per second, around the enemy and towards them.
    pub walk: f32,
    pub run: f32,
    pub radius: f32,
    pub weight: f32,
    pub poise: f32,
    #[serde(default)]
    pub armour: f32,
    /// Metres from which it notices the hero.
    pub sight: f32,
    /// Seconds after an attack until it thinks of the next one: at least, and at most.
    #[serde(default = "breath")]
    pub breath: (f32, f32),
    pub xp: f32,
    pub gold: (u32, u32),
    /// How it waits until somebody comes.
    #[serde(default, deserialize_with = "held")]
    pub rest: Option<Word>,
    /// Who rises when one of its champions calls the dead.
    #[serde(default, deserialize_with = "held")]
    pub helper: Option<Word>,
    pub attacks: Vec<FoeAttack>,
    /// What happens when its life falls below a share.
    #[serde(default)]
    pub turns: Vec<Turn>,
}

/// What a body is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum Made {
    Bone,
    #[default]
    Cloth,
    Armour,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoeAttack {
    pub attack: Attack,
    /// Used against someone at this distance, metres.
    pub near: (f32, f32),
    /// Seconds until it is used again.
    pub wait: f32,
    /// How gladly it is used.
    #[serde(default = "one")]
    pub weight: f32,
    /// Only while its life is within these shares.
    #[serde(default = "always")]
    pub life: (f32, f32),
}

/// A change in a long fight.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    pub below: f32,
    pub attack: Attack,
    /// Who comes to help, and what is said.
    #[serde(default)]
    pub call: Vec<String>,
    pub shout: Both,
}

fn one() -> f32 {
    1.0
}

fn breath() -> (f32, f32) {
    (0.25, 0.8)
}

fn always() -> (f32, f32) {
    (0.0, 1.0)
}

pub fn kinds() -> &'static HashMap<String, FoeKind> {
    static KINDS: OnceLock<HashMap<String, FoeKind>> = OnceLock::new();
    KINDS.get_or_init(|| load_ron("foes.ron"))
}

/// The kind of that name. A missing one is a mistake in the data files.
pub fn foe_kind(id: &str) -> (&'static str, &'static FoeKind) {
    let (id, kind) = kinds()
        .get_key_value(id)
        .unwrap_or_else(|| panic!("no foe is called {id}"));
    (id, kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_foe_can_reach_with_every_attack() {
        for (id, kind) in kinds() {
            assert!(
                kind.role == Role::Thief || !kind.attacks.is_empty(),
                "{id} has no attack"
            );
            for foe_attack in &kind.attacks {
                let attack = &foe_attack.attack;
                let reach = attack.what.range(attack.lunge.0);
                assert!(
                    foe_attack.near.1 <= reach + 0.45,
                    "{id}: {} is used from {} m but reaches {reach} m",
                    attack.clip,
                    foe_attack.near.1
                );
                assert!(
                    attack.windup >= 0.35,
                    "{id}: {} cannot be seen coming",
                    attack.clip
                );
            }
        }
    }
}
