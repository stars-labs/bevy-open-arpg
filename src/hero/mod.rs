//! The hero: how it comes into the world and follows the player's wishes.

mod class;
mod fight;
mod steer;

pub use class::{Class, ClassId, Order, Rune, Skill, Slot};
pub use fight::{Arsenal, FLASKS, Ordered, Refused};
pub use steer::Focus;

use crate::actor::{Act, ActSet, Body, Looks, Marks};
use crate::chapter::ActiveChapter;
use crate::combat::BlowSet;
use crate::world::{Ground, WorldBuilt, place};
use crate::{GameState, running};
use bevy::prelude::*;

pub struct HeroPlugin;

impl Plugin for HeroPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Focus>()
            .init_resource::<Choice>()
            .add_message::<Ordered>()
            .add_message::<Refused>()
            .add_systems(OnEnter(GameState::Playing), arrive.after(WorldBuilt))
            .add_systems(
                Update,
                (
                    (steer::look_out, steer::steer, fight::fight)
                        .chain()
                        .before(ActSet),
                    fight::reward.after(BlowSet),
                )
                    .run_if(running),
            )
            .add_systems(
                PostUpdate,
                crate::world::follow_hero
                    .before(TransformSystems::Propagate)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

#[derive(Component)]
pub struct Hero;

/// Who sets out: chosen in the menu.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Choice {
    pub class: ClassId,
    pub level: u32,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            class: ClassId::Warden,
            level: 1,
        }
    }
}

fn arrive(
    mut commands: Commands,
    chapter: Res<ActiveChapter>,
    choice: Res<Choice>,
    ground: Res<Ground>,
    drawn: Option<Res<crate::world::KitMeshes>>,
) {
    let at = place(chapter.0).anchor("spawn").at();
    let class = choice.class.class();
    let mut looks = Looks::new(class.figure);
    [looks.right, looks.left] = class.hands();
    let mut hero = commands.spawn((
        Hero,
        Name::new("Hero"),
        Body::new(0.42, 90.0),
        fight::fighter(choice.class, choice.level),
        Act::default(),
        looks,
        Marks::default(),
        steer::Route::default(),
        Transform::from_translation(ground.place(at)),
        Visibility::default(),
        DespawnOnExit(GameState::Playing),
    ));
    if drawn.is_some() {
        hero.with_child((
            PointLight {
                color: Color::srgb(1.0, 0.80, 0.60),
                intensity: 330_000.0,
                range: 14.0,
                // Wide: a glow around the hero, not a lamp mirrored in every puddle.
                radius: 3.0,
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(-0.9, 4.2, 1.4),
        ));
    }
}
