//! Talents: `assets/data/talents.ron`. Every level opens a choice, every choice shows.

use super::class::{ClassId, Skill};
use super::sheet::{Sheet, Stat, Virtue};
use crate::combat::{Attack, Shape, What, Word, name};
use crate::data::load_ron;
use crate::lang::{Both, L};
use bevy::platform::collections::HashMap;
use serde::Deserialize;
use std::sync::OnceLock;

/// Talents in a branch; the last is its crown.
pub const ROW: usize = 5;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Branch {
    pub name: Both,
    pub talents: Vec<Talent>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Talent {
    #[serde(deserialize_with = "name")]
    pub id: Word,
    pub name: Both,
    #[serde(default)]
    gives: Vec<(Stat, f32)>,
    #[serde(default)]
    twist: Option<(String, Twist)>,
    #[serde(default)]
    virtue: Option<Virtue>,
}

/// How a talent changes a skill. Shares are fractions of one.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum Twist {
    /// Reaches wider and farther.
    Wider(f32),
    /// Further blows, shots or strikes from the sky.
    More(u32),
    /// The ground stays harmful for some seconds.
    Lasting(f32),
    /// Ready sooner.
    Quicker(f32),
    Harder(f32),
}

pub fn branches(class: ClassId) -> &'static [Branch] {
    static ALL: OnceLock<HashMap<ClassId, Vec<Branch>>> = OnceLock::new();
    &ALL.get_or_init(|| load_ron("talents.ron"))[&class]
}

impl Talent {
    /// The skill it changes, if it changes one.
    #[cfg(feature = "harness")]
    pub fn changes(&self) -> Option<&str> {
        self.twist.as_ref().map(|(skill, _)| skill.as_str())
    }

    /// What it does, in words.
    pub fn text(&self, class: ClassId) -> String {
        let mut lines: Vec<String> = self.gives.iter().map(|(s, v)| s.line(*v)).collect();
        if let Some((id, twist)) = &self.twist {
            let skill = skill_of(class, id);
            lines.push(twist.text(skill));
        }
        if let Some(virtue) = self.virtue {
            lines.push(virtue.text().get().to_string());
        }
        lines.join("\n")
    }

    pub fn wear(&self, sheet: &mut Sheet) {
        for (stat, value) in &self.gives {
            sheet.add(*stat, *value);
        }
        if let Some(virtue) = self.virtue {
            sheet.grant(virtue);
        }
    }

    /// The skill it changes, if it does.
    pub fn twist(&self) -> Option<(&str, Twist)> {
        self.twist.as_ref().map(|(id, twist)| (id.as_str(), *twist))
    }
}

fn skill_of(class: ClassId, id: &str) -> &'static Skill {
    let skills = &class.class().skills;
    let found = skills.iter().find(|skill| skill.id == id);
    found.unwrap_or_else(|| panic!("{class:?} has no skill {id}"))
}

impl Twist {
    fn text(self, skill: &Skill) -> String {
        let name = skill.name.get();
        let text = match self {
            Self::Wider(share) => L("{}的范围扩大 {}%。", "{} reaches {}% wider.")
                .get()
                .replacen("{}", name, 1)
                .replacen("{}", &percent(share), 1),
            Self::More(count) => {
                let line = match skill.attack.what {
                    What::Shots(_) => L("{}额外射出 {} 道。", "{} sends out {} more."),
                    What::Blast(_) => L("{}额外落下 {} 次。", "{} falls {} more times."),
                    _ => L("{}额外唤起 {} 名亡者。", "{} raises {} more of the dead."),
                };
                line.get()
                    .replacen("{}", name, 1)
                    .replacen("{}", &count.to_string(), 1)
            }
            Self::Lasting(seconds) => L(
                "{}在地面留下 {} 秒的余威，持续伤害其中的敌人。",
                "{} leaves the ground harmful for {} seconds.",
            )
            .get()
            .replacen("{}", name, 1)
            .replacen("{}", &format!("{seconds}"), 1),
            Self::Quicker(share) => L("{}的冷却缩短 {}%。", "{} is ready {}% sooner.")
                .get()
                .replacen("{}", name, 1)
                .replacen("{}", &percent(share), 1),
            Self::Harder(share) => L("{}的伤害提高 {}%。", "{} deals {}% more damage.")
                .get()
                .replacen("{}", name, 1)
                .replacen("{}", &percent(share), 1),
        };
        text
    }

    /// Works the change into the attack of the skill.
    pub fn apply(self, attack: &mut Attack) {
        match self {
            Self::Wider(share) => widen(&mut attack.what, 1.0 + share),
            Self::More(more) => match &mut attack.what {
                What::Shots(volley) => {
                    volley.count += more;
                    volley.spread = volley.spread.max(11.0 * (volley.count - 1) as f32);
                    // A full circle has no two arrows in one place.
                    volley.spread = volley.spread.min(320.0);
                }
                What::Blast(blast) => {
                    blast.count += more;
                    blast.scatter = blast.scatter.max(blast.radius * 1.1);
                    blast.every = blast.every.max(0.16);
                }
                _ => {}
            },
            Self::Lasting(seconds) => attack.stay = attack.stay.max(seconds),
            Self::Harder(share) => attack.damage *= 1.0 + share,
            Self::Quicker(_) => {}
        }
    }
}

fn percent(share: f32) -> String {
    format!("{:.0}", share * 100.0)
}

fn widen(what: &mut What, k: f32) {
    match what {
        What::Strike(Shape::Sweep { reach, .. }) => *reach *= k,
        What::Strike(Shape::Ring { radius }) => *radius *= k,
        What::Strike(Shape::Lane { length, width }) => {
            *length *= k;
            *width *= k;
        }
        What::Rush { width } => *width *= k,
        What::Leap { radius, .. } | What::Blink { radius, .. } => *radius *= k,
        What::Shots(volley) => {
            volley.burst *= k;
            volley.radius *= k.sqrt();
        }
        What::Blast(blast) => blast.radius *= k,
        What::Wave { range, .. } => *range *= k,
        What::Ward { .. } | What::Nothing => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_has_three_full_branches_and_every_talent_does_something() {
        let mut ids = std::collections::HashSet::new();
        for class in ClassId::ALL {
            assert_eq!(branches(class).len(), 3, "{class:?}");
            for branch in branches(class) {
                assert_eq!(branch.talents.len(), ROW, "{class:?} {}", branch.name.1);
                for talent in &branch.talents {
                    assert!(!talent.text(class).is_empty(), "{}", talent.id);
                    assert!(!talent.text(class).contains("{}"), "{}", talent.id);
                    assert!(ids.insert(talent.id), "{} is there twice", talent.id);
                }
                assert!(branch.talents[ROW - 1].virtue.is_some());
            }
        }
    }

    #[test]
    fn a_twist_changes_the_attack_it_is_meant_for() {
        for class in ClassId::ALL {
            for talent in branches(class).iter().flat_map(|branch| &branch.talents) {
                let Some((id, twist)) = talent.twist() else {
                    continue;
                };
                let skill = skill_of(class, id);
                // Those are asked for when the skill is used.
                let raises = matches!(twist, Twist::More(_)) && skill.order.is_some();
                if raises || matches!(twist, Twist::Quicker(_)) {
                    continue;
                }
                let changed = [Some(&skill.attack), skill.spirit.as_ref()]
                    .into_iter()
                    .flatten()
                    .any(|own| {
                        let mut attack = own.clone();
                        twist.apply(&mut attack);
                        format!("{attack:?}") != format!("{own:?}")
                    });
                assert!(changed, "{} changes nothing", talent.id);
            }
        }
    }
}
