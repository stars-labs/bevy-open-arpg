//! Enemies: who they are, where they wait, what they want, and how they end.

mod kind;
mod mind;
#[cfg(test)]
mod trials;

pub use kind::{FoeKind, Role, foe_kind};
pub use mind::Mind;

use crate::GameState;
use crate::actor::{Act, ActSet, Body, Looks, Marks, Posture};
use crate::chapter::ActiveChapter;
use crate::combat::{BlowSet, Hurt, Power, Side, Swing, Vitals};
use crate::dice::Dice;
use crate::hero::Hero;
use crate::running;
use crate::world::{Ground, WorldBuilt, place};
use bevy::prelude::*;
use kind::Turn;

#[derive(Component, Clone, Copy, Debug)]
pub struct Foe {
    pub id: &'static str,
    pub kind: &'static FoeKind,
    pub level: u32,
    pub rank: Rank,
    /// Those with the same number fight together.
    pub pack: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rank {
    #[default]
    Common,
    Champion,
    Elite,
    Boss,
}

/// An enemy has fallen.
#[derive(Message, Clone, Copy, Debug)]
pub struct Slain {
    pub foe: Foe,
    pub at: Vec3,
}

/// A big one calls for help.
#[derive(Message, Clone, Copy, Debug)]
pub struct Called {
    pub by: Entity,
    pub turn: &'static Turn,
    pub pack: u32,
    pub level: u32,
}

/// Seconds a body lies before it falls to ashes, and how long that takes.
const LIE: f32 = 2.4;
const CRUMBLE: f32 = 1.5;

#[derive(Component)]
struct Corpse(f32);

pub struct FoePlugin;

impl Plugin for FoePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Slain>()
            .add_message::<Called>()
            .init_resource::<Packs>()
            .add_systems(OnEnter(GameState::Playing), draw_up.after(WorldBuilt))
            .add_systems(
                Update,
                (
                    (
                        muster,
                        mind::notice,
                        mind::take_turns,
                        mind::decide,
                        mind::turn_about,
                    )
                        .chain()
                        .before(ActSet),
                    (fall, answer, crumble).chain().after(BlowSet),
                )
                    .run_if(running),
            );
    }
}

/// How much stronger an enemy of a level is than one of the first.
pub fn growth(level: u32) -> (f32, f32) {
    let steps = level.saturating_sub(1) as f32;
    (1.17f32.powf(steps), 1.10f32.powf(steps))
}

/// Where and as what an enemy comes into the world.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: Vec2,
    pub level: u32,
    pub pack: u32,
    pub facing: f32,
}

/// Puts an enemy into the world.
pub fn spawn(
    commands: &mut Commands,
    dice: &mut Dice,
    ground: &Ground,
    id: &str,
    place: Place,
) -> Entity {
    let (id, kind) = foe_kind(id);
    let rank = if kind.role == Role::Boss {
        Rank::Boss
    } else {
        Rank::Common
    };
    let Place {
        at,
        level,
        pack,
        facing,
    } = place;
    let (tougher, stronger) = growth(level);
    let mut body = Body::new(kind.radius, kind.weight);
    body.facing = facing;
    body.look = facing;
    body.turning = if kind.role == Role::Boss { 5.0 } else { 8.0 };
    let mut vitals = Vitals::new(Side::Foe, kind.life * tougher, kind.poise);
    vitals.armour = kind.armour;
    let mut looks = Looks::new(kind.figure);
    looks.right = kind.right;
    looks.left = kind.left;
    let mut act = Act::default();
    act.posture = kind.rest.map(|clip| Posture { clip, still: None });
    commands
        .spawn((
            Foe {
                id,
                kind,
                level,
                rank,
                pack,
            },
            Mind::new(kind, at, dice),
            Name::new(id),
            body,
            vitals,
            Power::plain(kind.strength * stronger),
            Swing::default(),
            act,
            looks,
            Marks::default(),
            Transform::from_translation(ground.place(at)),
            Visibility::default(),
            DespawnOnExit(GameState::Playing),
        ))
        .id()
}

/// The groups of the chapter that have not been met yet.
#[derive(Resource, Default)]
pub struct Packs {
    waiting: Vec<(u32, crate::world::Pack)>,
}

impl Packs {
    #[cfg(any(test, feature = "harness"))]
    pub fn dismiss(&mut self) {
        self.waiting.clear();
    }
}

fn draw_up(chapter: Res<ActiveChapter>, mut packs: ResMut<Packs>) {
    packs.waiting = (1..).zip(place(chapter.0).packs.iter().cloned()).collect();
}

/// A group stands in its place once the hero comes near.
fn muster(
    mut commands: Commands,
    mut packs: ResMut<Packs>,
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    hero: Query<&Transform, With<Hero>>,
) {
    let Ok(hero) = hero.single() else { return };
    let there = hero.translation.xz();
    packs.waiting.retain(|(number, pack)| {
        let middle = pack.at();
        if middle.distance(there) > 34.0 || !ground.there(middle) {
            return true;
        }
        for (i, id) in pack.members().iter().enumerate() {
            let angle = i as f32 * 2.4 + dice.between(-0.4, 0.4);
            let reach = pack.spread() * ((i as f32 + 0.35) / pack.members().len() as f32).sqrt();
            let (_, kind) = foe_kind(id);
            let spot = ground.free_near(middle + Vec2::from_angle(angle) * reach, kind.radius);
            let place = Place {
                at: spot,
                level: 1,
                pack: *number,
                facing: dice.between(0.0, std::f32::consts::TAU),
            };
            spawn(&mut commands, &mut dice, &ground, id, place);
        }
        false
    });
}

fn fall(
    mut commands: Commands,
    mut hurts: MessageReader<Hurt>,
    mut slain: MessageWriter<Slain>,
    foes: Query<(&Foe, &Transform)>,
) {
    for hurt in hurts.read().filter(|hurt| hurt.killed) {
        if let Ok((foe, place)) = foes.get(hurt.to) {
            commands.entity(hurt.to).insert(Corpse(0.0));
            slain.write(Slain {
                foe: *foe,
                at: place.translation,
            });
        }
    }
}

/// Those a big one calls come from the edge of the fight.
fn answer(
    mut commands: Commands,
    mut called: MessageReader<Called>,
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    callers: Query<&Transform>,
) {
    for call in called.read() {
        let Ok(place) = callers.get(call.by) else {
            continue;
        };
        let middle = place.translation.xz();
        let begin = dice.between(0.0, std::f32::consts::TAU);
        for (i, id) in call.turn.call.iter().enumerate() {
            let angle = begin + i as f32 / call.turn.call.len() as f32 * std::f32::consts::TAU;
            let spot = ground.free_near(middle + Vec2::from_angle(angle) * 6.5, 0.5);
            let place = Place {
                at: spot,
                level: call.level,
                pack: call.pack,
                facing: angle,
            };
            spawn(&mut commands, &mut dice, &ground, id, place);
        }
    }
}

fn crumble(
    mut commands: Commands,
    time: Res<Time>,
    mut corpses: Query<(Entity, &mut Corpse, &mut Marks)>,
) {
    for (entity, mut corpse, mut marks) in &mut corpses {
        corpse.0 += time.delta_secs();
        marks.ash = ((corpse.0 - LIE) / CRUMBLE).clamp(0.0, 1.0);
        if corpse.0 > LIE + CRUMBLE {
            commands.entity(entity).despawn();
        }
    }
}
