//! Everything with legs: how it stands on the ground, walks and makes room, what it is
//! doing, and the figure that shows it.

mod act;
mod body;
mod cloak;
mod figure;
mod pose;
mod rig;
mod skin;

pub use act::{Act, ActSet, Deed, Fall, Posture, Struck};
pub use body::{Body, BodySet};
#[cfg(test)]
pub use figure::Moves;
pub use rig::{Looks, Portrait, Rig};
pub use skin::{CARRIED, Marks, Wardrobe};

use crate::world::MoodSet;
use bevy::prelude::*;

pub struct ActorPlugin;

impl Plugin for ActorPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((act::plugin, body::plugin));
    }
}

/// The bones have moved; whatever hangs on them runs after this.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FigureSet;

/// The figures; only when something is drawn.
pub struct ActorRenderPlugin;

impl Plugin for ActorRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<skin::FigureMaterial>::default())
            .init_asset::<figure::Figure>()
            .init_asset::<figure::Moves>()
            .init_asset::<cloak::Cloth>()
            .init_asset_loader::<figure::FigureLoader>()
            .init_asset_loader::<figure::MovesLoader>()
            .init_asset_loader::<cloak::ClothLoader>()
            .init_resource::<skin::Wardrobe>()
            .add_systems(Startup, rig::open_library)
            .add_systems(
                PostUpdate,
                (
                    (
                        rig::dress,
                        rig::hand_over,
                        cloak::sew,
                        (rig::animate, rig::sit),
                        cloak::blow,
                        rig::mark,
                    )
                        .chain()
                        .in_set(FigureSet)
                        .before(TransformSystems::Propagate),
                    skin::share_mood.after(MoodSet),
                ),
            );
    }
}
