//! Things to wear: what there is, how a new one is made, what it is called.

use crate::combat::{Word, name};
use crate::data::load_ron;
use crate::dice::Dice;
use crate::hero::{ClassId, Sheet, Stat, Virtue};
use crate::lang::{Both, L, Lang};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Place {
    Weapon,
    Helm,
    Chest,
    Gloves,
    Boots,
    Amulet,
    Ring,
}

impl Place {
    pub const ALL: [Self; 7] = [
        Self::Weapon,
        Self::Helm,
        Self::Chest,
        Self::Gloves,
        Self::Boots,
        Self::Amulet,
        Self::Ring,
    ];

    pub fn name(self) -> L {
        match self {
            Self::Weapon => L("武器", "Weapon"),
            Self::Helm => L("头部", "Head"),
            Self::Chest => L("胸甲", "Chest"),
            Self::Gloves => L("手部", "Hands"),
            Self::Boots => L("足部", "Feet"),
            Self::Amulet => L("项链", "Amulet"),
            Self::Ring => L("戒指", "Ring"),
        }
    }
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum Rarity {
    #[default]
    Common,
    Magic,
    Rare,
    Legendary,
}

impl Rarity {
    pub fn name(self) -> L {
        match self {
            Self::Common => L("普通", "Common"),
            Self::Magic => L("魔法", "Magic"),
            Self::Rare => L("稀有", "Rare"),
            Self::Legendary => L("传奇", "Legendary"),
        }
    }

    /// The colour of its name.
    pub fn colour(self) -> Srgba {
        match self {
            Self::Common => Srgba::rgb(0.80, 0.78, 0.74),
            Self::Magic => Srgba::rgb(0.45, 0.64, 1.00),
            Self::Rare => Srgba::rgb(0.98, 0.80, 0.34),
            Self::Legendary => Srgba::rgb(1.00, 0.50, 0.16),
        }
    }
}

/// A kind of thing.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Base {
    #[serde(deserialize_with = "name")]
    pub id: Word,
    pub place: Place,
    /// Only this class can use it.
    #[serde(default)]
    pub class: Option<ClassId>,
    /// The level from which it is found.
    pub from: u32,
    pub name: Both,
    /// The piece of the kit that shows on the hero; none for what is too small to be seen.
    #[serde(default, deserialize_with = "name")]
    shows: Word,
    /// What it always gives, at level 1.
    pub gives: Vec<(Stat, f32)>,
}

/// Something a thing may give beside that.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Affix {
    stat: Stat,
    places: Vec<Place>,
    low: f32,
    high: f32,
    weight: f32,
    word: Both,
}

/// A thing with a name of its own.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Legend {
    #[serde(deserialize_with = "name")]
    pub id: Word,
    pub place: Place,
    pub from: u32,
    pub name: Both,
    /// The piece that shows on the hero, if it is not that of its kind.
    #[serde(default, deserialize_with = "name")]
    shows: Word,
    pub tale: Both,
    pub virtue: Virtue,
    pub gives: Vec<Stat>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hoard {
    bases: Vec<Base>,
    affixes: Vec<Affix>,
    legends: Vec<Legend>,
    /// Halves of the names of rare things.
    first: Vec<Both>,
    second: Vec<Both>,
}

fn hoard() -> &'static Hoard {
    static HOARD: OnceLock<Hoard> = OnceLock::new();
    HOARD.get_or_init(|| load_ron("loot.ron"))
}

/// How much a flat value grows with each level of the thing.
fn growth(stat: Stat) -> f32 {
    match stat {
        Stat::Might => 1.13,
        Stat::Life | Stat::LifeOnHit | Stat::LifeOnKill => 1.11,
        Stat::Armour => 1.10,
        _ => 1.0,
    }
}

fn grown(stat: Stat, value: f32, level: u32) -> f32 {
    let value = value * growth(stat).powi(level as i32 - 1);
    if stat.is_share() {
        (value * 100.0).round() / 100.0
    } else {
        value.round().max(1.0)
    }
}

/// One thing that somebody owns.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    base: String,
    pub level: u32,
    pub rarity: Rarity,
    /// What it gives beside what its kind always gives.
    pub extras: Vec<(Stat, f32)>,
    legend: Option<String>,
    called: (u8, u8),
    /// Not looked at yet.
    #[serde(default)]
    pub new: bool,
}

impl Item {
    /// The piece of the kit that shows on the hero; empty for what is too small to be seen.
    pub fn shows(&self) -> Word {
        let own = self.legend().map(|legend| legend.shows);
        own.filter(|piece| !piece.is_empty())
            .unwrap_or(self.base().shows)
    }

    pub fn base(&self) -> &'static Base {
        let hoard = hoard();
        hoard
            .bases
            .iter()
            .find(|base| base.id == self.base)
            .unwrap_or(&hoard.bases[0])
    }

    /// Whether the game still knows it: a save may be older than the data.
    pub fn is_known(&self) -> bool {
        hoard().bases.iter().any(|base| base.id == self.base)
            && self.legend.as_ref().is_none_or(|_| self.legend().is_some())
    }

    pub fn legend(&self) -> Option<&'static Legend> {
        let id = self.legend.as_deref()?;
        hoard().legends.iter().find(|legend| legend.id == id)
    }

    pub fn place(&self) -> Place {
        self.base().place
    }

    pub fn name(&self) -> String {
        let base = self.base().name.get();
        if let Some(legend) = self.legend() {
            return legend.name.get().to_string();
        }
        match (self.rarity, self.extras.first()) {
            (Rarity::Rare, _) => {
                let hoard = hoard();
                let first = &hoard.first[self.called.0 as usize % hoard.first.len()];
                let second = &hoard.second[self.called.1 as usize % hoard.second.len()];
                match Lang::current() {
                    Lang::Chinese => format!("{}{}", first.get(), second.get()),
                    Lang::English => format!("{} {}", first.get(), second.get()),
                }
            }
            (Rarity::Magic, Some((stat, _))) => {
                let word = hoard().affixes.iter().find(|affix| affix.stat == *stat);
                let word = word.map_or("", |affix| affix.word.get());
                match Lang::current() {
                    Lang::Chinese => format!("{word}{base}"),
                    Lang::English => format!("{word} {base}"),
                }
            }
            _ => base.to_string(),
        }
    }

    /// Everything it gives, the constant part first.
    pub fn gives(&self) -> impl Iterator<Item = (Stat, f32)> + '_ {
        self.steady().chain(self.extras.iter().copied())
    }

    /// What its kind always gives, at its level.
    pub fn steady(&self) -> impl Iterator<Item = (Stat, f32)> + '_ {
        // Rarer things are made better, too.
        let made = [1.0, 1.05, 1.12, 1.2][self.rarity as usize];
        self.base()
            .gives
            .iter()
            .map(move |(stat, value)| (*stat, grown(*stat, value * made, self.level)))
    }

    pub fn wear(&self, sheet: &mut Sheet) {
        for (stat, value) in self.gives() {
            sheet.add(stat, value);
        }
        if let Some(legend) = self.legend() {
            sheet.grant(legend.virtue);
        }
    }

    pub fn fits(&self, class: ClassId) -> bool {
        self.base().class.is_none_or(|only| only == class)
    }

    /// What a merchant pays for it.
    pub fn price(&self) -> u32 {
        let rare = [4.0, 12.0, 35.0, 120.0][self.rarity as usize];
        (rare * 1.12f32.powi(self.level as i32 - 1)).round() as u32
    }

    /// What lifting it to a level costs; nothing if it is there already.
    pub fn temper_price(&self, level: u32) -> Option<u32> {
        let steps = level.checked_sub(self.level).filter(|steps| *steps > 0)?;
        let rare = [6.0, 10.0, 18.0, 30.0][self.rarity as usize];
        let each = |level: u32| rare * 1.12f32.powi(level as i32 - 1);
        let sum: f32 = (0..steps).map(|step| each(self.level + step)).sum();
        Some(sum.round() as u32)
    }

    /// Lifts it to a level: flat values grow, shares stay.
    pub fn temper(&mut self, level: u32) {
        for (stat, value) in &mut self.extras {
            let steps = level as i32 - self.level as i32;
            let more = *value * growth(*stat).powi(steps);
            *value = if stat.is_share() {
                *value
            } else {
                more.round()
            };
        }
        self.level = level;
    }

    /// The plainest weapon of a class, that everyone sets out with.
    pub fn first_weapon(class: ClassId) -> Self {
        let base = hoard()
            .bases
            .iter()
            .filter(|base| base.class == Some(class))
            .min_by_key(|base| base.from)
            .expect("a weapon for every class");
        Self {
            base: base.id.to_string(),
            level: 1,
            rarity: Rarity::Common,
            extras: Vec::new(),
            legend: None,
            called: (0, 0),
            new: false,
        }
    }

    /// One of every kind and of every legend.
    #[cfg(any(test, feature = "harness"))]
    pub fn every_kind() -> Vec<Self> {
        let hoard = hoard();
        let plain = hoard.bases.iter().map(|base| (base, None));
        let legends = hoard.legends.iter().map(|legend| {
            let base = hoard.bases.iter().find(|base| base.place == legend.place);
            (
                base.expect("a kind for every place"),
                Some(legend.id.to_string()),
            )
        });
        let all = plain.chain(legends).map(|(base, legend)| Self {
            base: base.id.to_string(),
            level: base.from,
            rarity: if legend.is_some() {
                Rarity::Legendary
            } else {
                Rarity::Common
            },
            extras: Vec::new(),
            legend,
            called: (0, 0),
            new: false,
        });
        all.collect()
    }

    /// Makes something new that the class can use.
    pub fn make(dice: &mut Dice, class: ClassId, level: u32, rarity: Rarity) -> Self {
        let place = Place::ALL[dice
            .weighted([1.6, 1.0, 1.0, 1.0, 1.0, 0.7, 0.8].into_iter())
            .expect("a place")];
        Self::make_for(dice, class, level, rarity, place)
    }

    pub fn make_for(
        dice: &mut Dice,
        class: ClassId,
        level: u32,
        mut rarity: Rarity,
        mut place: Place,
    ) -> Self {
        let hoard = hoard();
        let mut legend = None;
        if rarity == Rarity::Legendary {
            // The place gives way to the legend: there are few of them.
            let open: Vec<&Legend> = hoard.legends.iter().filter(|l| l.from <= level).collect();
            if open.is_empty() {
                rarity = Rarity::Rare;
            } else {
                let own: Vec<&&Legend> = open.iter().filter(|l| l.place == place).collect();
                let one: &Legend = if own.is_empty() {
                    open[dice.below(open.len())]
                } else {
                    own[dice.below(own.len())]
                };
                place = one.place;
                legend = Some(one);
            }
        }
        // The better kinds push the plain ones aside, but never quite.
        let bases: Vec<&Base> = hoard
            .bases
            .iter()
            .filter(|base| base.place == place && base.from <= level)
            .filter(|base| base.class.is_none_or(|only| only == class))
            .collect();
        let best = bases.iter().map(|base| base.from).max().unwrap_or(1);
        let picked = dice.weighted(
            bases
                .iter()
                .map(|base| if base.from == best { 3.0 } else { 1.0 }),
        );
        let base = bases[picked.expect("a kind for every place")];
        let count = match rarity {
            Rarity::Common => 0,
            Rarity::Magic => 1 + dice.chance(0.45) as usize,
            Rarity::Rare => 3 + dice.chance(0.25) as usize,
            Rarity::Legendary => 4,
        };
        let mut extras: Vec<(Stat, f32)> = Vec::new();
        let roll = |affix: &Affix, dice: &mut Dice| {
            let top = if rarity == Rarity::Legendary {
                0.5
            } else {
                0.0
            };
            let value = affix.low + (affix.high - affix.low) * dice.between(top, 1.0);
            (affix.stat, grown(affix.stat, value, level))
        };
        for stat in legend.iter().flat_map(|legend| &legend.gives) {
            let affix = hoard.affixes.iter().find(|affix| affix.stat == *stat);
            extras.push(roll(affix.expect("an affix for every gift"), dice));
        }
        while extras.len() < count {
            let open = |affix: &Affix| {
                if affix.places.contains(&place) && extras.iter().all(|(s, _)| *s != affix.stat) {
                    affix.weight
                } else {
                    0.0
                }
            };
            let Some(index) = dice.weighted(hoard.affixes.iter().map(open)) else {
                break;
            };
            extras.push(roll(&hoard.affixes[index], dice));
        }
        Self {
            base: base.id.to_string(),
            level,
            rarity,
            extras,
            legend: legend.map(|legend| legend.id.to_string()),
            called: (dice.below(251) as u8, dice.below(241) as u8),
            new: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_that_is_made_can_be_used_and_has_what_its_rarity_promises() {
        let mut dice = Dice::new(3);
        for round in 0..4_000 {
            let class = ClassId::ALL[round % 4];
            let level = 1 + (round as u32 / 7) % 24;
            let rarity = [
                Rarity::Common,
                Rarity::Magic,
                Rarity::Rare,
                Rarity::Legendary,
            ][round / 4 % 4];
            let item = Item::make(&mut dice, class, level, rarity);
            assert!(item.fits(class) && item.is_known());
            assert!(!item.name().is_empty());
            assert_eq!(item.legend().is_some(), item.rarity == Rarity::Legendary);
            let least = [0, 1, 3, 4][item.rarity as usize];
            assert!(item.extras.len() >= least, "{item:?}");
            assert!(item.gives().all(|(_, value)| value > 0.0), "{item:?}");
        }
    }

    #[test]
    fn a_better_level_and_a_rarer_kind_make_the_hero_stronger() {
        let mut dice = Dice::new(4);
        let class = ClassId::Stalker;
        let mut mean = |level: u32, rarity: Rarity| -> f32 {
            (0..300)
                .map(|_| {
                    let mut sheet = Sheet::default();
                    Item::make_for(&mut dice, class, level, rarity, Place::Weapon).wear(&mut sheet);
                    sheet.worth(class.class(), 8).0
                })
                .sum()
        };
        assert!(mean(9, Rarity::Magic) > mean(7, Rarity::Magic));
        assert!(mean(8, Rarity::Magic) > mean(8, Rarity::Common));
        assert!(mean(8, Rarity::Rare) > mean(8, Rarity::Magic));
        assert!(mean(8, Rarity::Legendary) > mean(8, Rarity::Rare));
    }

    #[test]
    fn every_virtue_can_be_found_and_every_place_has_plain_things() {
        let hoard = hoard();
        for place in Place::ALL {
            assert!(hoard.bases.iter().any(|b| b.place == place && b.from == 1));
        }
        for virtue in Virtue::ALL {
            let known = hoard.legends.iter().any(|l| l.virtue == virtue);
            assert!(known, "{virtue:?} is on nothing");
        }
    }

    #[test]
    fn what_shows_on_the_hero_is_in_the_kit() {
        let kit: std::collections::HashMap<String, ron::Value> =
            ron::de::from_bytes(&crate::data::asset_bytes("models/kit.ron")).unwrap();
        let small = |place: Place| matches!(place, Place::Amulet | Place::Ring);
        for own in &hoard().bases {
            assert_eq!(own.shows.is_empty(), small(own.place), "{}", own.id);
        }
        // A legendary weapon is one of those its class carries.
        let bare = |place: Place| small(place) || place == Place::Weapon;
        for own in &hoard().legends {
            assert_eq!(own.shows.is_empty(), bare(own.place), "{}", own.id);
        }
        let bases = hoard().bases.iter().map(|own| own.shows);
        let legends = hoard().legends.iter().map(|own| own.shows);
        for shows in bases.chain(legends).filter(|shows| !shows.is_empty()) {
            assert!(kit.contains_key(shows), "no piece {shows}");
        }
    }
}
