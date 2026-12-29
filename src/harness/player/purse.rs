//! What the player does with what was found: wears it, learns, engraves, sells and buys.
//! One wish at a time, because every wish moves the things in the bag.

use super::{Person, Player};
use crate::hero::{Arsenal, Growth, Sheet, Slot};
use crate::loot::{Gear, Item, Place, Rarity, Stock};
use crate::wish::Wish;
use bevy::prelude::*;

/// How much better something must make the hero to be worth the trouble.
const BETTER: f32 = 0.015;

impl Player {
    /// How much better the hero would be with a thing.
    fn gain(&self, world: &World, item: &Item) -> f32 {
        let own = world.entity(self.hero);
        let (Some(gear), Some(growth), Some(arsenal), Some(sheet)) = (
            own.get::<Gear>(),
            own.get::<Growth>(),
            own.get::<Arsenal>(),
            own.get::<Sheet>(),
        ) else {
            return 0.0;
        };
        if !item.fits(arsenal.class.id) || item.level > growth.level {
            return 0.0;
        }
        let (harder, tougher) = gear.compare(item, arsenal.class, growth.level, sheet);
        let legend = |item: Option<&Item>| item.is_some_and(|item| item.legend().is_some());
        // A virtue is worth something of its own, whatever it is.
        let virtue =
            0.10 * (legend(Some(item)) as i32 - legend(gear.worn(item.place())) as i32) as f32;
        0.55 * harder + 0.45 * tougher + virtue
    }

    /// The next thing to be put in order while nobody fights.
    pub(super) fn tend(&mut self, world: &World) -> Option<Wish> {
        if self.quiet < 0.8 || self.now < self.tidy {
            return None;
        }
        let wish = self.next_care(world);
        if wish.is_none() {
            self.tidy = self.now + self.habits.tidy;
        }
        wish
    }

    fn next_care(&self, world: &World) -> Option<Wish> {
        let own = world.entity(self.hero);
        let growth = own.get::<Growth>()?;
        let arsenal = own.get::<Arsenal>()?;
        let known: usize = (0..3).map(|branch| growth.taken(branch)).sum();
        if known < self.taste.talents {
            let row = (0..3).map(|i| (self.taste.branch + i) % 3);
            if let Some(branch) = row.into_iter().find(|branch| growth.may_take(*branch)) {
                return Some(Wish::Learn(branch));
            }
        }
        for (index, skill) in arsenal.class.skills.iter().enumerate() {
            if skill.level > growth.level {
                continue;
            }
            if skill.slot != Slot::Great && arsenal.chosen[skill.slot as usize] != Some(index) {
                let skills = arsenal.class.skills.iter();
                let is_later = skills
                    .filter(|other| other.slot == skill.slot)
                    .all(|other| other.level <= skill.level);
                if is_later == self.taste.later[skill.slot as usize] {
                    return Some(Wish::Skill(index));
                }
            }
            let rune = self.taste.runes[index];
            if skill.rune_level() <= growth.level && arsenal.runes[index] != rune {
                return Some(Wish::Rune(index, rune));
            }
        }
        self.better_thing(world).map(Wish::Wear)
    }

    fn better_thing(&self, world: &World) -> Option<usize> {
        let gear = world.get::<Gear>(self.hero)?;
        let things = gear.bag.iter().enumerate();
        things
            .map(|(index, item)| (self.gain(world, item), index))
            .filter(|(gain, _)| *gain > BETTER)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, index)| index)
    }

    /// Whether it is worth the way to the merchant.
    pub(super) fn has_business(&self, world: &World) -> bool {
        let (Some(gear), Some(growth)) =
            (world.get::<Gear>(self.hero), world.get::<Growth>(self.hero))
        else {
            return false;
        };
        let worth: u32 = gear.bag.iter().map(Item::price).sum();
        let full = gear.bag.len() >= if self.person == Person::New { 38 } else { 26 };
        let rich = (gear.gold + worth) as f32 > 90.0 * 1.12f32.powf(growth.level as f32 - 1.0);
        full || (rich && self.best_deal(world, gear.gold + worth).is_some())
    }

    /// What brings most for its price: something new, or something worn made better.
    fn best_deal(&self, world: &World, gold: u32) -> Option<(f32, Wish)> {
        let own = world.entity(self.hero);
        let (gear, growth) = (own.get::<Gear>()?, own.get::<Growth>()?);
        let stock = world.resource::<Stock>();
        let offers = stock.offers.iter().enumerate();
        let buys = offers.filter_map(|(index, offer)| {
            let item = offer.as_ref()?;
            Some((self.gain(world, item), Stock::price(item), Wish::Buy(index)))
        });
        let tempers = Place::ALL.into_iter().filter_map(|place| {
            let worn = gear.worn(place)?;
            let price = worn.temper_price(growth.level)?;
            let mut lifted = worn.clone();
            lifted.temper(growth.level);
            Some((self.gain(world, &lifted), price, Wish::Temper(place)))
        });
        buys.chain(tempers)
            .filter(|(gain, price, _)| *gain > 0.02 && *price <= gold)
            // Twice the price has to bring more than twice as much.
            .map(|(gain, price, wish)| (gain / (price as f32 + 20.0).powf(0.8), wish))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// At the merchant's: wears, sells what is left, then buys and tempers.
    pub(super) fn trade(&mut self, world: &World) -> Option<Wish> {
        let gear = world.get::<Gear>(self.hero)?;
        if let Some(index) = self.better_thing(world) {
            return Some(Wish::Wear(index));
        }
        if !gear.bag.is_empty() {
            return Some(Wish::SellUpTo(Rarity::Legendary));
        }
        self.best_deal(world, gear.gold).map(|(_, wish)| wish)
    }
}
