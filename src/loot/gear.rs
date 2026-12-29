//! What the hero wears and carries.

use super::item::{Item, Place, Rarity};
use crate::hero::{Class, ClassId, Sheet};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Things that fit into the bag.
pub const ROOM: usize = 40;

#[derive(Component, Clone, Debug, Default, Serialize, Deserialize)]
pub struct Gear {
    worn: [Option<Item>; Place::ALL.len()],
    pub bag: Vec<Item>,
    pub gold: u32,
}

impl Gear {
    pub fn new(class: ClassId) -> Self {
        let mut gear = Self::default();
        gear.worn[Place::Weapon as usize] = Some(Item::first_weapon(class));
        gear
    }

    /// Something of everything, to look at: dressed from head to foot, so many things in
    /// the bag, and gold.
    #[cfg(any(test, feature = "harness"))]
    pub fn fill(&mut self, class: ClassId, level: u32, count: usize) {
        let mut dice = crate::dice::Dice::new(0xBA6);
        for place in Place::ALL {
            let rarity = if place == Place::Weapon {
                Rarity::Legendary
            } else {
                Rarity::Rare
            };
            let item = Item::make_for(&mut dice, class, level, rarity, place);
            let place = item.place();
            self.worn[place as usize] = Some(item);
        }
        let mixed = [
            Rarity::Rare,
            Rarity::Magic,
            Rarity::Common,
            Rarity::Legendary,
        ];
        self.bag = (0..count)
            .map(|i| {
                let level = level + u32::from(i % 9 == 7);
                Item::make(&mut dice, class, level, mixed[i % mixed.len()])
            })
            .collect();
        self.gold = 4_820;
    }

    pub fn worn(&self, place: Place) -> Option<&Item> {
        self.worn[place as usize].as_ref()
    }

    pub fn all_worn(&self) -> impl Iterator<Item = &Item> {
        self.worn.iter().flatten()
    }

    /// Takes a thing in; gives it back when the bag is full.
    pub fn receive(&mut self, item: Item) -> Result<(), Item> {
        if self.bag.len() >= ROOM {
            return Err(item);
        }
        self.bag.push(item);
        Ok(())
    }

    /// Puts on what lies in the bag; what was worn takes its place there.
    pub fn put_on(&mut self, index: usize) {
        let Some(item) = self.bag.get_mut(index) else {
            return;
        };
        item.new = false;
        let slot = &mut self.worn[item.place() as usize];
        match slot {
            Some(worn) => std::mem::swap(worn, item),
            None => *slot = Some(self.bag.remove(index)),
        }
    }

    /// Puts what is worn into the bag. A hero never gives up the weapon.
    pub fn take_off(&mut self, place: Place) -> bool {
        if place == Place::Weapon || self.bag.len() >= ROOM {
            return false;
        }
        let Some(item) = self.worn[place as usize].take() else {
            return false;
        };
        self.bag.push(item);
        true
    }

    /// Sells one thing; says for how much.
    pub fn sell(&mut self, index: usize) -> Option<u32> {
        if index >= self.bag.len() {
            return None;
        }
        let price = self.bag.remove(index).price();
        self.gold += price;
        Some(price)
    }

    /// Sells everything that is not rarer than this; says how many things those were.
    pub fn sell_up_to(&mut self, rarity: Rarity) -> usize {
        let before = self.bag.len();
        let gold = &mut self.gold;
        self.bag.retain(|item| {
            let keep = item.rarity > rarity;
            if !keep {
                *gold += item.price();
            }
            keep
        });
        before - self.bag.len()
    }

    /// Lifts what is worn at a place to a level, for gold.
    pub fn temper(&mut self, place: Place, level: u32) -> bool {
        let Some(item) = &mut self.worn[place as usize] else {
            return false;
        };
        let Some(price) = item.temper_price(level) else {
            return false;
        };
        if self.gold < price {
            return false;
        }
        self.gold -= price;
        item.temper(level);
        true
    }

    /// How much harder and how much tougher the hero would be with a thing, as shares.
    pub fn compare(&self, item: &Item, class: &Class, level: u32, sheet: &Sheet) -> (f32, f32) {
        let mut with = sheet.clone();
        if let Some(worn) = self.worn(item.place()) {
            for (stat, value) in worn.gives() {
                with.add(stat, -value);
            }
        }
        item.wear(&mut with);
        let (now, then) = (sheet.worth(class, level), with.worth(class, level));
        (then.0 / now.0 - 1.0, then.1 / now.1 - 1.0)
    }

    /// Forgets what the game no longer knows, and what the class cannot use.
    pub fn sift(&mut self, class: ClassId) {
        let good = |item: &Item| item.is_known() && item.fits(class);
        for slot in &mut self.worn {
            if slot.as_ref().is_some_and(|item| !good(item)) {
                *slot = None;
            }
        }
        let weapon = &mut self.worn[Place::Weapon as usize];
        weapon.get_or_insert_with(|| Item::first_weapon(class));
        self.bag.retain(good);
        self.bag.truncate(ROOM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::Dice;

    fn made(place: Place) -> Item {
        Item::make_for(&mut Dice::new(5), ClassId::Warden, 4, Rarity::Rare, place)
    }

    #[test]
    fn putting_on_exchanges_and_loses_nothing() {
        let mut gear = Gear::new(ClassId::Warden);
        let (sword, helm) = (made(Place::Weapon), made(Place::Helm));
        gear.receive(sword.clone()).unwrap();
        gear.receive(helm).unwrap();
        gear.put_on(0);
        assert_eq!(gear.worn(Place::Weapon).unwrap().level, sword.level);
        assert_eq!(gear.bag.len(), 2, "the old sword lies in the bag");
        gear.put_on(1);
        assert_eq!((gear.bag.len(), gear.all_worn().count()), (1, 2));
        assert!(!gear.take_off(Place::Weapon));
        assert!(gear.take_off(Place::Helm));
        assert_eq!((gear.bag.len(), gear.all_worn().count()), (2, 1));
    }

    #[test]
    fn a_full_bag_gives_things_back() {
        let mut gear = Gear::new(ClassId::Warden);
        for _ in 0..ROOM {
            gear.receive(made(Place::Ring)).unwrap();
        }
        assert!(gear.receive(made(Place::Ring)).is_err());
        assert_eq!(gear.sell(0), Some(made(Place::Ring).price()));
        assert!(gear.receive(made(Place::Ring)).is_ok());
    }

    #[test]
    fn comparing_says_what_wearing_does() {
        let class = ClassId::Warden;
        let mut gear = Gear::new(class);
        let sheet_of = |gear: &Gear| {
            let mut sheet = Sheet::default();
            gear.all_worn().for_each(|item| item.wear(&mut sheet));
            sheet
        };
        let sword = made(Place::Weapon);
        let before = sheet_of(&gear);
        let (harder, _) = gear.compare(&sword, class.class(), 4, &before);
        gear.receive(sword).unwrap();
        gear.put_on(0);
        let after = sheet_of(&gear);
        let real = after.worth(class.class(), 4).0 / before.worth(class.class(), 4).0 - 1.0;
        assert!(harder > 0.0 && (harder - real).abs() < 1e-4);
    }

    #[test]
    fn tempering_costs_gold_and_lifts_the_level() {
        let mut gear = Gear::new(ClassId::Warden);
        assert!(!gear.temper(Place::Weapon, 6), "without gold");
        gear.gold = 10_000;
        assert!(gear.temper(Place::Weapon, 6));
        assert_eq!(gear.worn(Place::Weapon).unwrap().level, 6);
        assert!(gear.gold < 10_000);
        assert!(!gear.temper(Place::Weapon, 6), "nothing left to do");
    }
}
