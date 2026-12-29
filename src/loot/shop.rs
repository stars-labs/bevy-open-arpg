//! What the quartermaster has to sell.

use super::gear::{Gear, ROOM};
use super::item::{Item, Place, Rarity};
use crate::dice::Dice;
use crate::hero::{Arsenal, ClassId, Growth, Hero};
use bevy::prelude::*;

/// How many times the price of selling a thing costs to buy.
const MARGIN: u32 = 4;

#[derive(Resource, Clone, Debug, Default)]
pub struct Stock {
    /// Bought things leave a gap.
    pub offers: Vec<Option<Item>>,
    /// For whom it was brought here.
    fits: Option<(ClassId, u32)>,
}

impl Stock {
    pub fn price(item: &Item) -> u32 {
        item.price() * MARGIN
    }

    pub fn buy(&mut self, index: usize, gear: &mut Gear) -> bool {
        let Some(offer) = self.offers.get_mut(index) else {
            return false;
        };
        let price = offer.as_ref().map_or(u32::MAX, Self::price);
        if gear.gold < price || gear.bag.len() >= ROOM {
            return false;
        }
        let Some(item) = offer.take() else {
            return false;
        };
        gear.gold -= price;
        gear.receive(item).is_ok()
    }

    /// The same goods for the same hero at the same level.
    fn bring(&mut self, class: ClassId, level: u32) {
        if self.fits == Some((class, level)) {
            return;
        }
        self.fits = Some((class, level));
        let mut dice = Dice::new(0x5703 + u64::from(level) * 97 + class as u64);
        let mut places = Place::ALL.to_vec();
        // A weapon is always there.
        let others = places.split_off(1);
        places.extend(others.into_iter().filter(|_| dice.chance(0.85)));
        self.offers = places
            .into_iter()
            .map(|place| {
                let rarity = if dice.chance(0.3) {
                    Rarity::Rare
                } else {
                    Rarity::Magic
                };
                let mut item = Item::make_for(&mut dice, class, level, rarity, place);
                item.new = false;
                Some(item)
            })
            .collect();
    }
}

pub fn restock(
    mut stock: ResMut<Stock>,
    hero: Query<(&Arsenal, &Growth), (With<Hero>, Changed<Growth>)>,
) {
    if let Ok((arsenal, growth)) = hero.single() {
        stock.bring(arsenal.class.id, growth.level);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goods_change_with_the_level_and_fit_the_class() {
        let mut stock = Stock::default();
        stock.bring(ClassId::Embercaller, 4);
        let first = stock.offers.clone();
        assert!(first.len() >= 3);
        for item in first.iter().flatten() {
            assert!(item.fits(ClassId::Embercaller) && item.level == 4);
        }
        stock.bring(ClassId::Embercaller, 4);
        assert_eq!(stock.offers, first);
        stock.bring(ClassId::Embercaller, 5);
        assert_ne!(stock.offers, first);
    }
}
