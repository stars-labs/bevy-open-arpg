//! The hero: how it comes into the world and follows the player's wishes.

mod class;
mod fight;
mod growth;
mod sheet;
mod spirit;
mod steer;
mod talent;
#[cfg(test)]
mod trials;
mod virtue;

#[cfg(feature = "harness")]
pub use class::Order;
pub use class::{Class, ClassId, Rune, Skill, Slot};
pub use fight::{Arsenal, FLASKS, Ordered, Refused};
#[cfg(feature = "harness")]
pub use fight::{FLASK, nearly_done};
pub use growth::{Boons, Growth, LAST_LEVEL, Risen, Taught, needed, tally};
pub use sheet::{Sheet, Stat, Virtue};
pub use spirit::{Bond, LURE, Spirit, companions, lures};
pub use steer::{Focus, Route};
pub use talent::{ROW, branches};
pub use virtue::{Arced, Memory, Tolled};

use crate::actor::{Act, ActSet, Body, Deed, Looks, Marks};
use crate::chapter::ActiveChapter;
use crate::combat::BlowSet;
use crate::quest::Journey;
use crate::record::Record;
use crate::world::{Ground, WorldBuilt, place};
use crate::{GameState, running};
use bevy::prelude::*;

pub struct HeroPlugin;

impl Plugin for HeroPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Focus>()
            .add_message::<Ordered>()
            .add_message::<Refused>()
            .add_message::<Risen>()
            .add_message::<Taught>()
            .add_message::<Arced>()
            .add_message::<Tolled>()
            .add_systems(OnEnter(GameState::Playing), arrive.after(WorldBuilt))
            // What is put on and learnt counts at once: on the pages too, under which the
            // world stands still.
            .add_systems(
                Update,
                tally
                    .after(crate::wish::own)
                    .before(steer::look_out)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                (
                    (
                        steer::look_out,
                        steer::steer,
                        fight::fight,
                        spirit::gather,
                        spirit::lead,
                    )
                        .chain()
                        .before(ActSet),
                    (
                        fight::reward,
                        virtue::answer,
                        growth::grow,
                        growth::pass,
                        fight::give_order,
                        spirit::part,
                        spirit::obey,
                    )
                        .chain()
                        .after(BlowSet),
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

/// The hero of the record comes into the world: where they last found rest.
fn arrive(
    mut commands: Commands,
    chapter: Res<ActiveChapter>,
    record: Res<Record>,
    journey: Res<Journey>,
    ground: Res<Ground>,
) {
    let (at, ahead) = journey.rest(place(chapter.0));
    let class = record.class.class();
    let mut looks = Looks::new(class.figure);
    [looks.right, looks.left] = class.hands();
    let mut body = Body::new(0.42, 90.0);
    body.slip = 1.5;
    body.look_along(ahead);
    body.facing = body.look;
    // They come from their knees: at the beginning of a story slowly, by the fire.
    let mut act = Act::default();
    act.begin(Deed::new(
        "rise",
        0.0,
        if journey.has_begun() { 1.1 } else { 3.2 },
    ));
    commands.spawn((
        Hero,
        Name::new("Hero"),
        body,
        fight::fighter(record.arsenal()),
        (record.growth.clone(), record.gear.clone(), Boons::default()),
        act,
        looks,
        Marks::default(),
        (steer::Route::default(), Bond::default()),
        Transform::from_translation(ground.place(at)),
        Visibility::default(),
        DespawnOnExit(GameState::Playing),
    ));
}
