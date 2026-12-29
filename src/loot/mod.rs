//! Loot: things to find and to wear.

mod drop;
mod gear;
mod item;
mod shop;

pub use drop::{Drop, Find, Looted, Luck, drop_beside, toss};
pub use gear::{Gear, ROOM};
pub use item::{Base, Item, Legend, Place, Rarity};
pub use shop::Stock;

use crate::combat::BlowSet;
use crate::{GameState, running};
use bevy::prelude::*;

pub struct LootPlugin;

impl Plugin for LootPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Luck>()
            .init_resource::<Stock>()
            .add_message::<Looted>()
            .add_systems(Update, shop::restock.run_if(in_state(GameState::Playing)))
            .add_systems(
                Update,
                (drop::spill, drop::gather)
                    .chain()
                    .after(BlowSet)
                    .run_if(running),
            );
    }
}
