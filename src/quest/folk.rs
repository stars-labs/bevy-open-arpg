//! The people one can talk to: `assets/data/folk.ron`.

use crate::combat::{Word, held, name};
use crate::data::load_ron;
use crate::foe::foe_kind;
use crate::lang::Both;
use bevy::platform::collections::HashMap;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    pub name: Both,
    #[serde(deserialize_with = "name")]
    pub figure: Word,
    /// How they stand about.
    #[serde(deserialize_with = "name")]
    pub idle: Word,
    /// How they are found, until somebody has spoken to them.
    #[serde(default, deserialize_with = "held")]
    pub bound: Option<Word>,
    /// Buys and sells.
    #[serde(default)]
    pub trades: bool,
    pub greets: Vec<Both>,
}

fn all() -> &'static HashMap<String, Person> {
    static ALL: OnceLock<HashMap<String, Person>> = OnceLock::new();
    ALL.get_or_init(|| load_ron("folk.ron"))
}

pub fn person(id: &str) -> Option<&'static Person> {
    all().get(id)
}

/// The name of whoever speaks: somebody of the camp, or an enemy.
pub fn speaker(id: &str) -> &'static str {
    match person(id) {
        Some(person) => person.name.get(),
        None => foe_kind(id).1.name.get(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actor::Moves;

    #[test]
    fn everybody_stands_in_a_way_that_exists() {
        let moves = Moves::library();
        let stances = all().values().flat_map(|p| [Some(p.idle), p.bound]);
        let unknown: Vec<_> = stances.flatten().filter(|name| !moves.has(name)).collect();
        assert!(unknown.is_empty(), "{unknown:?}");
    }
}
