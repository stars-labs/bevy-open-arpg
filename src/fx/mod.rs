//! What blows, spells and deaths look like. The rules send messages; everything here
//! only shows them and changes nothing.

mod air;
mod blows;
mod canvas;
mod casts;
mod finds;
mod flash;
mod ice;
mod marks;
mod motes;
mod oaths;
mod props;
mod ravens;
mod ribbon;
mod waves;

pub use flash::Flashes;
pub use marks::{Mark, MarkList, Sign};
pub use motes::{Form, Mote, Motes};
pub use props::{Landing, Prop, Workshop};

use crate::GameState;
use crate::actor::FigureSet;
use crate::combat::{BlowSet, Kind};
use crate::running;
use crate::world::{Ground, ViewRig};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use canvas::Canvas;
use ribbon::Traces;

/// Effects are made here: after what was shown for one frame is forgotten, before the
/// rest moves on.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FxSet;

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<canvas::FxMaterial>::default())
            .add_plugins(MaterialPlugin::<ice::IceMaterial>::default())
            .init_resource::<Motes>()
            .init_resource::<MarkList>()
            .init_resource::<Traces>()
            .init_resource::<Flashes>()
            .add_systems(Startup, (canvas::set_up, flash::hang_lamps, ice::mix_ice))
            .add_systems(
                Update,
                ice::lay_in_store.run_if(resource_added::<crate::world::KitMeshes>),
            )
            .add_systems(OnEnter(GameState::Playing), ravens::expect)
            .add_systems(OnExit(GameState::Playing), sweep_out)
            .add_systems(
                Update,
                (ravens::gather, ravens::settle, ravens::live)
                    .chain()
                    .in_set(FxSet)
                    .run_if(running),
            )
            .add_systems(
                Update,
                (
                    forget.before(FxSet),
                    (
                        finds::lay_out,
                        finds::shimmer,
                        finds::taken,
                        oaths::arcs,
                        oaths::bell,
                        oaths::curses,
                        oaths::stands,
                    ),
                    (
                        blows::show_blows,
                        casts::performed,
                        casts::wards,
                        casts::coming,
                        casts::fallen,
                        casts::landed,
                        casts::in_the_air,
                        casts::still_burning,
                        casts::rushing,
                        casts::evading,
                        waves::waves,
                        blows::ashes,
                        blows::afflicted,
                        props::move_props,
                        air::drift,
                    ),
                    pass.after(FxSet),
                )
                    .chain()
                    .after(BlowSet)
                    .run_if(running),
            )
            .add_systems(
                PostUpdate,
                (
                    ribbon::trace.after(FigureSet).run_if(running),
                    draw,
                    // Danger lies over everything else on the ground, a held breath long too.
                    casts::warn.run_if(in_state(GameState::Playing)),
                    canvas::paint,
                    flash::shine,
                    ice::light_ice,
                )
                    .chain()
                    .after(TransformSystems::Propagate),
            );
    }
}

/// Everything an effect is made of.
#[derive(SystemParam)]
pub struct Fx<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub motes: ResMut<'w, Motes>,
    pub marks: ResMut<'w, MarkList>,
    pub flashes: ResMut<'w, Flashes>,
    pub view: ResMut<'w, ViewRig>,
    pub workshop: Workshop<'w>,
    pub ground: Res<'w, Ground>,
}

/// The colours of a kind of harm: its heart, its body, and the light it throws.
#[derive(Clone, Copy)]
pub struct Hue {
    pub hot: Vec3,
    pub body: Vec3,
    pub lamp: Vec3,
}

pub fn hue_of(kind: Kind) -> Hue {
    let hue = |hot: [f32; 3], body: [f32; 3], lamp: [f32; 3]| Hue {
        hot: hot.into(),
        body: body.into(),
        lamp: lamp.into(),
    };
    match kind {
        Kind::Steel => hue([4.2, 2.9, 1.5], [2.4, 1.2, 0.4], [1.0, 0.8, 0.55]),
        Kind::Bone => hue([2.6, 2.4, 1.9], [0.9, 0.8, 0.6], [1.0, 0.92, 0.75]),
        Kind::Ember => hue([5.5, 2.3, 0.5], [3.0, 0.72, 0.09], [1.0, 0.42, 0.12]),
        Kind::Frost => hue([2.2, 3.6, 5.0], [0.45, 1.15, 2.3], [0.42, 0.72, 1.0]),
        Kind::Soul => hue([1.2, 4.4, 3.8], [0.12, 1.5, 1.35], [0.25, 1.0, 0.9]),
        Kind::Storm => hue([3.4, 2.8, 5.2], [1.1, 0.8, 2.6], [0.7, 0.55, 1.0]),
    }
}

pub const DUST: Vec3 = Vec3::new(0.115, 0.110, 0.120);
pub const SOOT: Vec3 = Vec3::new(0.040, 0.036, 0.040);

/// Any direction, evenly.
pub fn anywhere(dice: &mut crate::dice::Dice) -> Vec3 {
    let y = dice.between(-1.0, 1.0);
    let ring = (1.0 - y * y).max(0.0).sqrt();
    let turn = dice.between(0.0, std::f32::consts::TAU);
    Vec3::new(ring * turn.cos(), y, ring * turn.sin())
}

pub fn flat(way: Vec2) -> Vec3 {
    Vec3::new(way.x, 0.0, way.y)
}

impl Fx<'_, '_> {
    /// Dust that rolls outwards over the ground.
    pub fn dust(&mut self, at: Vec3, radius: f32, count: usize) {
        self.motes.burst(count, |dice, i| {
            let turn = (i as f32 + dice.roll()) / count as f32 * std::f32::consts::TAU;
            let way = flat(Vec2::from_angle(turn));
            let start = at + way * radius * dice.between(0.15, 0.55) + Vec3::Y * 0.15;
            Mote::new(Form::Smoke, start)
                .speed(
                    way * radius * dice.between(1.6, 2.8) + Vec3::Y * dice.between(0.2, 0.9),
                    3.4,
                )
                .life(dice.between(0.7, 1.4))
                .size(0.22 + radius * 0.06, 0.55 + radius * 0.20)
                .turn(dice.between(0.0, 6.3), dice.between(-0.8, 0.8))
                .light(DUST * 1.2, DUST * 0.7)
                .cover(0.42, 0.0)
        });
    }

    /// Stones that are thrown up and roll to rest.
    pub fn rubble(&mut self, at: Vec3, radius: f32, count: usize, throw: f32) {
        for _ in 0..count {
            let dice = &mut self.motes.dice;
            let way = flat(Vec2::from_angle(dice.between(0.0, std::f32::consts::TAU)));
            let start = at + way * radius * dice.roll().sqrt() * 0.7 + Vec3::Y * 0.1;
            let size = dice.between(0.55, 1.5);
            let piece = ["chip_1", "chip_2", "chip_3"][dice.below(3)];
            let prop = Prop {
                speed: way * dice.between(0.4, 1.0) * throw * 0.6
                    + Vec3::Y * dice.between(0.5, 1.0) * throw,
                fall: 17.0,
                spin: anywhere(dice) * dice.between(4.0, 14.0),
                life: dice.between(2.2, 4.0),
                ..default()
            };
            let place = Transform::from_translation(start)
                .with_rotation(Quat::from_scaled_axis(anywhere(dice) * 3.0))
                .with_scale(Vec3::splat(size));
            self.workshop.put(&mut self.commands, piece, place, prop);
        }
    }

    /// Sparks that spray around a direction.
    pub fn sparks(&mut self, at: Vec3, way: Vec3, count: usize, speed: f32, hue: Hue) {
        self.motes.burst(count, |dice, _| {
            let spread = (way * 1.1 + anywhere(dice) * 0.95 + Vec3::Y * 0.25).normalize_or(Vec3::Y);
            Mote::new(Form::Spark, at)
                .speed(spread * speed * dice.between(0.35, 1.0), 2.6)
                .lift(-13.0)
                .life(dice.between(0.16, 0.50))
                .size(0.016, 0.007)
                .light(hue.hot * 1.6, hue.body)
                .lands()
        });
    }

    /// Glowing specks that rise and drift.
    pub fn embers(&mut self, at: Vec3, radius: f32, count: usize, hue: Hue) {
        self.motes.burst(count, |dice, _| {
            let start = at + anywhere(dice) * radius * dice.roll();
            Mote::new(Form::Dot, start)
                .speed(
                    anywhere(dice) * dice.between(0.4, 1.8) + Vec3::Y * dice.between(0.8, 2.6),
                    1.3,
                )
                .lift(0.7)
                .life(dice.between(0.6, 1.7))
                .size(dice.between(0.022, 0.05), 0.008)
                .light(hue.hot, hue.body)
        });
    }

    /// Fire that shoots up.
    pub fn flames(&mut self, at: Vec3, radius: f32, count: usize, size: f32, hue: Hue) {
        self.motes.burst(count, |dice, _| {
            let turn = flat(Vec2::from_angle(dice.between(0.0, std::f32::consts::TAU)));
            let share = dice.roll().sqrt();
            Mote::new(Form::Flame, at + turn * radius * share)
                .speed(
                    turn * dice.between(0.1, 0.9) + Vec3::Y * dice.between(0.6, 2.2),
                    1.5,
                )
                .life(dice.between(0.28, 0.65))
                .after(dice.between(0.0, 0.10))
                .size(size * dice.between(0.6, 1.0), size * dice.between(0.5, 0.9))
                .tall(dice.between(1.3, 2.1))
                .light(hue.body, hue.body * 0.6)
                .cover(0.40, 0.12)
        });
    }

    pub fn smoke(&mut self, at: Vec3, radius: f32, count: usize, size: f32, heat: f32) {
        self.motes.burst(count, |dice, _| {
            let start = at + anywhere(dice) * radius * dice.roll();
            Mote::new(Form::Smoke, start)
                .speed(
                    anywhere(dice) * dice.between(0.2, 1.4) + Vec3::Y * dice.between(0.7, 2.0),
                    1.6,
                )
                .life(dice.between(0.8, 1.9))
                .size(size * 0.5, size * dice.between(1.1, 1.7))
                .turn(dice.between(0.0, 6.3), dice.between(-0.7, 0.7))
                .light(SOOT, SOOT * 0.8)
                .cover(0.62, 0.0)
                .heat(heat)
        });
    }

    /// The bright moment of a hit.
    pub fn star(&mut self, at: Vec3, size: f32, light: Vec3) {
        let turn = self.motes.dice.between(0.0, 6.3);
        self.motes.add(
            Mote::new(Form::Star, at)
                .life(0.10)
                .size(size * 0.6, size)
                .turn(turn, 0.0)
                .light(light, light * 0.4),
        );
    }

    /// Shakes the picture, less the farther away it happens.
    pub fn shake(&mut self, at: Vec3, power: f32) {
        self.view.shake(at, power);
    }
}

/// What was shown for one frame is shown again only if somebody asks for it again.
fn forget(mut motes: ResMut<Motes>, mut marks: ResMut<MarkList>) {
    motes.forget();
    marks.forget();
}

fn pass(
    time: Res<Time>,
    ground: Res<Ground>,
    mut motes: ResMut<Motes>,
    mut marks: ResMut<MarkList>,
) {
    let dt = time.delta_secs();
    motes.fly(dt, &ground);
    marks.pass(dt);
}

fn draw(
    mut canvas: ResMut<Canvas>,
    motes: Res<Motes>,
    marks: Res<MarkList>,
    traces: Res<Traces>,
    ground: Res<Ground>,
    eye: Query<&GlobalTransform, With<Camera3d>>,
    places: Query<&GlobalTransform>,
) {
    let Ok(eye) = eye.single() else { return };
    marks.draw(&mut canvas.ground, &ground);
    motes.draw(&mut canvas.air, eye, &places);
    traces.draw(&mut canvas.air);
}

fn sweep_out(
    mut motes: ResMut<Motes>,
    mut marks: ResMut<MarkList>,
    mut traces: ResMut<Traces>,
    mut flashes: ResMut<Flashes>,
) {
    motes.clear();
    marks.clear();
    traces.clear();
    flashes.clear();
}
