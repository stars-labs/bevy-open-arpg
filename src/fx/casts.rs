//! What attacks and spells look like, by the name of their look in the data files.

use super::{
    DUST, Form, Fx, Hue, Landing, Mark, Mote, Prop, SOOT, Sign, anywhere, canvas::Canvas,
    canvas::Paint, flat, hue_of, ice::ICE,
};
use crate::actor::{Act, Body};
use crate::combat::{
    Fallen, Kind, Landed, Performed, Shape, Shot, Side, Swing, Vitals, Warded, What, Zone,
};
use crate::hero::Hero;
use crate::world::Ground;
use bevy::prelude::*;

/// The colour of danger on the ground.
const DANGER: Vec3 = Vec3::new(0.90, 0.050, 0.018);
/// The light of the Stalker's bone arrows: their heart, and the veil around it.
const BONE_LIGHT: Vec3 = Vec3::new(2.3, 2.1, 1.9);
const BONE_VEIL: Vec3 = Vec3::new(0.62, 0.48, 1.35);

/// The moment of an attack has come.
pub fn performed(mut done: MessageReader<Performed>, mut fx: Fx, heroes: Query<(), With<Hero>>) {
    for cast in done.read() {
        let ember = hue_of(Kind::Ember);
        let from = fx.ground.place(cast.from);
        let aim = fx.ground.place(cast.aim);
        let way = flat(cast.way);
        match cast.look {
            "heavy_cut" => {
                let at = fx.ground.place(cast.from + cast.way * 1.6);
                fx.dust(at, 1.2, 7);
                fx.shake(at, 0.20);
            }
            "pounce" => {
                fx.dust(from, 1.6, 10);
                fx.shake(from, 0.25);
            }
            "quake" => {
                let radius = reach(cast.what, 3.4);
                ground_breaks(&mut fx, from, radius, ember, 0.75);
            }
            "roar" => {
                let radius = reach(cast.what, 5.0);
                for i in 0..3 {
                    let wave = Mark::round(Sign::Shock, cast.from, radius * 1.15)
                        .light(Vec3::new(1.0, 0.62, 0.36) * (1.0 - i as f32 * 0.25))
                        .cover(0.10)
                        .after(i as f32 * 0.09)
                        .life(0.5);
                    fx.marks.add(wave);
                }
                fx.dust(from, radius * 0.7, 20);
                fx.shake(from, 0.55);
            }
            "rupture" | "fissure" => {
                let (length, width) = match cast.what {
                    What::Strike(Shape::Lane { length, width }) => (length, width),
                    _ => (6.0, 2.0),
                };
                line_breaks(
                    &mut fx,
                    cast.from + cast.way * 0.7,
                    cast.way,
                    length,
                    width,
                    ember,
                );
            }
            "nova" => {
                let radius = reach(cast.what, 3.8);
                fire_ring(&mut fx, from, radius, ember);
            }
            "frost" => {
                let radius = reach(cast.what, 4.8);
                ice_ring(&mut fx, from, radius);
            }
            "ward" => shell(&mut fx, cast.by, from, ember),
            "ward_soul" => shell(&mut fx, cast.by, from, hue_of(Kind::Soul)),
            "blink" => {
                for (at, back) in [(from, false), (aim, true)] {
                    fx.smoke(at + Vec3::Y * 0.9, 0.5, 9, 0.6, 1.0);
                    fx.embers(at + Vec3::Y, 0.6, 24, ember);
                    fx.flashes
                        .add(at + Vec3::Y * 1.2, ember.lamp, 380_000.0, 8.0, 0.3);
                    if !back {
                        let radius = reach(cast.what, 3.0);
                        fx.flames(at, radius * 0.7, 20, 0.5, ember);
                        shock(&mut fx, at, radius, ember.body * 0.8, 0.35);
                        burnt(&mut fx, at, radius * 0.8);
                    }
                }
                fx.shake(from, 0.18);
            }
            "recall" | "covenant" | "order" | "exchange" => {
                let soul = hue_of(Kind::Soul);
                for at in [from, aim]
                    .into_iter()
                    .take(1 + (cast.look != "covenant") as usize)
                {
                    let seal = Mark::round(Sign::Seal, at.xz(), 1.5)
                        .light(soul.body * 0.9)
                        .cover(0.5)
                        .life(0.9);
                    fx.marks.add(seal);
                    wisps(&mut fx, at, 1.0, 10, soul);
                }
                fx.flashes
                    .add(from + Vec3::Y, soul.lamp, 260_000.0, 8.0, 0.4);
                if cast.look == "recall" {
                    shock(&mut fx, from, 3.4, soul.body * 0.8, 0.35);
                    fx.dust(from, 2.0, 10);
                }
            }
            // One of the hero's own comes, and goes.
            "gather" | "part" => {
                let soul = hue_of(Kind::Soul);
                let comes = cast.look == "gather";
                let seal = Mark::round(Sign::Seal, cast.from, 0.85)
                    .light(soul.body * 0.6)
                    .cover(0.4)
                    .life(if comes { 0.8 } else { 0.45 });
                fx.marks.add(seal);
                wisps(&mut fx, from, 0.7, if comes { 18 } else { 26 }, soul);
                if comes {
                    fx.motes.add(
                        Mote::new(Form::Pillar, from)
                            .life(0.55)
                            .size(0.55, 0.9)
                            .tall(3.4)
                            .light(soul.body * 0.8, soul.body * 0.1),
                    );
                }
                fx.flashes
                    .add(from + Vec3::Y, soul.lamp, 220_000.0, 7.0, 0.4);
            }
            "spirit_leap" => {
                let soul = hue_of(Kind::Soul);
                ground_breaks(&mut fx, from, reach(cast.what, 3.0), soul, 0.5);
                wisps(&mut fx, from, 1.6, 16, soul);
            }
            "spirit_burst" => {
                let soul = hue_of(Kind::Soul);
                let radius = reach(cast.what, 4.2);
                explosion(&mut fx, from, radius, soul);
                wisps(&mut fx, from, radius * 0.7, 40, soul);
                fx.shake(from, 0.75);
            }
            "choir" => {
                let soul = hue_of(Kind::Soul);
                let radius = reach(cast.what, 5.0);
                let seal = Mark::round(Sign::Seal, cast.from, radius)
                    .light(soul.body * 1.2)
                    .cover(0.7)
                    .life(2.6);
                fx.marks.add(seal);
                shock(&mut fx, from, radius, soul.body, 0.5);
                wisps(&mut fx, from, radius * 0.8, 40, soul);
                fx.flashes
                    .add(from + Vec3::Y * 1.5, soul.lamp, 1_200_000.0, 14.0, 0.8);
                fx.shake(from, 0.6);
            }
            "verdict" => {
                let seal = Mark::round(Sign::Seal, cast.aim, 5.0)
                    .light(ember.body * 0.8)
                    .cover(0.6)
                    .life(1.15);
                fx.marks.add(seal);
                fx.motes.add(
                    Mote::new(Form::Pillar, aim)
                        .life(0.85)
                        .size(0.5, 1.5)
                        .tall(9.0)
                        .light(ember.body * 0.8, ember.body * 1.6),
                );
            }
            "ember_bolt" | "flame" | "lance" | "cinder" | "comet" | "burst_arrow" => {
                let at = from + way * 0.8 + Vec3::Y * 1.2;
                fx.star(at, 0.5, ember.hot * 0.35);
                fx.embers(at, 0.15, 6, ember);
                fx.flashes.add(at, ember.lamp, 160_000.0, 6.0, 0.18);
            }
            "soul_bolt" => {
                let soul = hue_of(Kind::Soul);
                let at = from + way * 0.8 + Vec3::Y * 1.2;
                fx.star(at, 0.45, soul.hot * 0.35);
                fx.flashes.add(at, soul.lamp, 130_000.0, 6.0, 0.18);
            }
            "arrow" if heroes.contains(cast.by) => {
                let at = from + way * 0.7 + Vec3::Y * 1.25;
                fx.star(at, 0.42, BONE_VEIL * 1.4);
            }
            "piercer" => {
                let at = from + way * 0.7 + Vec3::Y * 1.25;
                fx.star(at, 1.2, BONE_LIGHT * 0.9);
                fx.motes.add(
                    Mote::new(Form::Shell, at)
                        .life(0.22)
                        .size(0.25, 0.95)
                        .light(BONE_VEIL * 1.2, BONE_VEIL * 0.1),
                );
                shock(&mut fx, from, 1.9, BONE_VEIL * 0.7, 0.28);
                fx.dust(from, 1.1, 8);
                fx.flashes.add(at, BONE_VEIL, 260_000.0, 7.0, 0.22);
                fx.shake(from, 0.18);
            }
            // The volley leaves the bow, and the ground shows where it will come down.
            "rain" => {
                let What::Blast(blast) = cast.what else {
                    continue;
                };
                let secs = blast.delay + blast.every * blast.count as f32;
                let circle = Mark::round(Sign::Stand, cast.aim, blast.scatter + blast.radius)
                    .light(BONE_VEIL * 1.1)
                    .life(secs + 0.3);
                fx.marks.add(circle);
                let bow = from + way * 0.4 + Vec3::Y * 1.7;
                fx.star(bow, 0.9, BONE_LIGHT * 0.7);
                fx.flashes.add(bow, BONE_VEIL, 180_000.0, 7.0, 0.25);
                fx.motes.burst(9, |dice, i| {
                    let rise = (Vec3::Y + way * 0.30 + anywhere(dice) * 0.10).normalize();
                    Mote::new(Form::Spark, bow)
                        .speed(rise * 30.0, 0.0)
                        .after(i as f32 * 0.018)
                        .life(0.42)
                        .size(0.055, 0.040)
                        .light(BONE_LIGHT, BONE_VEIL)
                });
            }
            "wave" => {
                fx.dust(from + way, 1.2, 6);
                fx.shake(from, 0.22);
            }
            // The bell hammer meets the ground; its ring is drawn in `waves`.
            "toll" => {
                let soul = hue_of(Kind::Soul);
                let at = fx.ground.place(cast.from + cast.way * 1.7);
                ground_breaks(&mut fx, at, 1.5, soul, 0.35);
                fx.star(at + Vec3::Y * 0.4, 1.7, soul.hot);
                fx.motes.add(
                    Mote::new(Form::Pillar, at)
                        .life(0.5)
                        .size(0.7, 1.3)
                        .tall(4.5)
                        .light(soul.body * 0.9, soul.body * 0.1),
                );
                fx.flashes
                    .add(at + Vec3::Y * 1.4, soul.lamp, 900_000.0, 13.0, 0.5);
                fx.shake(at, 0.4);
            }
            "wail" => {
                let soul = hue_of(Kind::Soul);
                let mouth = from + Vec3::Y * 1.7;
                fx.motes.add(
                    Mote::new(Form::Shell, mouth)
                        .life(0.45)
                        .size(0.4, 2.8)
                        .light(soul.body * 0.9, soul.body * 0.1),
                );
                fx.star(mouth, 1.1, soul.hot * 0.5);
                wisps(&mut fx, from, 1.3, 22, soul);
                fx.flashes.add(mouth, soul.lamp, 620_000.0, 12.0, 0.6);
                fx.shake(from, 0.28);
            }
            "choir_ward" => {
                let soul = hue_of(Kind::Soul);
                let seal = Mark::round(Sign::Seal, cast.from, 2.2)
                    .light(soul.body * 0.9)
                    .cover(0.5)
                    .life(1.4);
                fx.marks.add(seal);
                wisps(&mut fx, from, 1.4, 20, soul);
                fx.flashes
                    .add(from + Vec3::Y * 1.6, soul.lamp, 380_000.0, 9.0, 0.7);
            }
            // Gone in black smoke, and there again.
            "shade" => {
                let soul = hue_of(Kind::Soul);
                for at in [from, aim] {
                    fx.smoke(at + Vec3::Y * 0.9, 0.6, 12, 0.7, 0.0);
                    wisps(&mut fx, at, 0.6, 12, soul);
                    fx.flashes
                        .add(at + Vec3::Y, soul.lamp, 160_000.0, 6.0, 0.25);
                }
            }
            "reap" => {
                for step in 1..5 {
                    let at = fx.ground.place(cast.from + cast.way * step as f32 * 1.5);
                    fx.dust(at, 0.7, 4);
                }
                fx.shake(from, 0.25);
            }
            _ => {}
        }
    }
}

fn reach(what: What, otherwise: f32) -> f32 {
    match what {
        What::Strike(shape) => shape.reach(),
        What::Leap { radius, .. } | What::Blink { radius, .. } => radius,
        _ => otherwise,
    }
}

pub(super) fn shock(fx: &mut Fx, at: Vec3, radius: f32, light: Vec3, seconds: f32) {
    let wave = Mark::round(Sign::Shock, at.xz(), radius * 1.12)
        .light(light)
        .cover(0.12)
        .life(seconds);
    fx.marks.add(wave);
}

/// What the hero has done to the ground is gone soon: the next danger needs it.
fn burnt(fx: &mut Fx, at: Vec3, radius: f32) {
    let scorch = Mark::round(Sign::Scorch, at.xz(), radius)
        .light(SOOT)
        .cover(0.40)
        .heat(1.0)
        .life(2.6);
    fx.marks.add(scorch);
}

/// A blow that splits the ground all around.
fn ground_breaks(fx: &mut Fx, at: Vec3, radius: f32, hue: Hue, power: f32) {
    let crack = Mark::round(Sign::Crack, at.xz(), radius * 1.05)
        .light(hue.body)
        .cover(0.75)
        .heat(1.0)
        .life(2.8);
    fx.marks.add(crack);
    shock(fx, at, radius, Vec3::new(0.9, 0.62, 0.40), 0.42);
    fx.dust(at, radius, 22);
    fx.rubble(at, radius, 12, 6.0);
    fx.sparks(at + Vec3::Y * 0.2, Vec3::Y, 16, 8.0, hue);
    fx.flashes
        .add(at + Vec3::Y * 0.8, hue.lamp, 420_000.0, 9.0, 0.30);
    fx.shake(at, power);
}

/// A blow that runs along a line and tears the ground open.
fn line_breaks(fx: &mut Fx, from: Vec2, way: Vec2, length: f32, width: f32, hue: Hue) {
    let crack = Mark::lane(Sign::Fissure, from, way, length, width)
        .light(hue.body)
        .cover(0.8)
        .heat(1.0)
        .life(2.6);
    fx.marks.add(crack);
    let steps = (length / 0.55) as usize;
    let side = way.perp();
    for i in 0..steps {
        let share = (i as f32 + 0.5) / steps as f32;
        let wait = share * 0.16;
        let at = fx.ground.place(from + way * length * share);
        let small = 1.0 - share * 0.45;
        for turn in [-1.0f32, 1.0] {
            let dice = &mut fx.motes.dice;
            let lean = flat(side) * turn * dice.between(0.3, 0.7);
            let at = at + flat(side) * turn * width * 0.22;
            let piece = ["chip_1", "chip_2", "chip_3"][dice.below(3)];
            let prop = Prop {
                speed: lean * 5.0 * small
                    + Vec3::Y * dice.between(3.0, 6.5) * small
                    + flat(way) * dice.between(0.5, 2.5),
                fall: 17.0,
                spin: anywhere(dice) * 11.0,
                wait,
                life: dice.between(2.0, 3.4),
                ..default()
            };
            let place = Transform::from_translation(at)
                .with_rotation(Quat::from_scaled_axis(anywhere(dice) * 3.0))
                .with_scale(Vec3::splat(dice.between(0.8, 1.9) * small));
            fx.workshop.put(&mut fx.commands, piece, place, prop);
        }
        fx.motes.burst(2, |dice, _| {
            Mote::new(Form::Smoke, at + Vec3::Y * 0.1)
                .speed(
                    flat(side) * dice.between(-2.0, 2.0) + Vec3::Y * dice.between(1.0, 2.8),
                    2.4,
                )
                .after(wait)
                .life(dice.between(0.6, 1.2))
                .size(0.22, 0.75 * small)
                .turn(dice.between(0.0, 6.3), dice.between(-0.8, 0.8))
                .light(DUST * 1.2, DUST * 0.7)
                .cover(0.48, 0.0)
                .heat(0.7)
        });
        fx.motes.burst(5, |dice, _| {
            Mote::new(Form::Spark, at + Vec3::Y * 0.1)
                .speed(
                    (Vec3::Y * 1.2 + anywhere(dice) * 0.6) * dice.between(3.0, 7.0) * small,
                    1.2,
                )
                .after(wait)
                .lift(-13.0)
                .life(dice.between(0.3, 0.7))
                .size(0.018, 0.007)
                .light(hue.hot * 1.4, hue.body)
                .lands()
        });
    }
    let middle = fx.ground.place(from + way * length * 0.45);
    fx.flashes
        .add(middle + Vec3::Y * 0.7, hue.lamp, 520_000.0, 9.0, 0.45);
    fx.shake(middle, 0.55);
}

/// Fire that runs outwards.
fn fire_ring(fx: &mut Fx, at: Vec3, radius: f32, hue: Hue) {
    shock(fx, at, radius, hue.body * 1.1, 0.34);
    let count = (radius * 15.0) as usize;
    fx.motes.burst(count, |dice, i| {
        let turn = (i as f32 + dice.roll()) / count as f32 * std::f32::consts::TAU;
        let way = flat(Vec2::from_angle(turn));
        Mote::new(Form::Flame, at + way * 0.6)
            .speed(
                way * radius * dice.between(3.4, 4.6) + Vec3::Y * dice.between(0.2, 1.1),
                3.6,
            )
            .life(dice.between(0.30, 0.55))
            .size(0.20, dice.between(0.40, 0.70))
            .tall(dice.between(1.2, 1.9))
            .light(hue.body, hue.body * 0.6)
            .cover(0.40, 0.12)
    });
    fx.embers(at + Vec3::Y * 0.5, radius * 0.8, 18, hue);
    fx.flashes
        .add(at + Vec3::Y * 1.0, hue.lamp, 600_000.0, 11.0, 0.32);
    burnt(fx, at, radius * 0.9);
    fx.shake(at, 0.22);
}

/// Ice that bursts out of the ground.
fn ice_ring(fx: &mut Fx, at: Vec3, radius: f32) {
    let hue = hue_of(Kind::Frost);
    let frost = Mark::round(Sign::Frost, at.xz(), radius * 1.05)
        .light(Vec3::new(0.32, 0.50, 0.74))
        .cover(0.30)
        .life(1.5);
    fx.marks.add(frost);
    shock(fx, at, radius, hue.body * 0.9, 0.38);
    for ring in 0..2 {
        let far = radius * (0.52 + 0.36 * ring as f32);
        let count = 7 + ring * 6;
        for i in 0..count {
            let dice = &mut fx.motes.dice;
            let turn =
                (i as f32 + dice.between(-0.35, 0.35)) / count as f32 * std::f32::consts::TAU;
            let way = Vec2::from_angle(turn);
            let spot = fx
                .ground
                .place(at.xz() + way * far * dice.between(0.88, 1.08));
            let size = dice.between(0.70, 1.45) * (1.15 - 0.25 * ring as f32);
            let lean = Quat::from_rotation_arc(
                Vec3::Y,
                (Vec3::Y + flat(way) * dice.between(0.25, 0.7)).normalize(),
            );
            let piece = ICE[dice.below(ICE.len())];
            let prop = Prop {
                wait: ring as f32 * 0.07 + dice.between(0.0, 0.04),
                grow: 0.12,
                life: dice.between(1.1, 1.7),
                ..default()
            };
            let place = Transform::from_translation(spot)
                .with_rotation(lean * Quat::from_rotation_y(dice.between(0.0, 6.3)))
                .with_scale(Vec3::splat(size));
            fx.workshop.freeze(&mut fx.commands, piece, place, prop);
        }
    }
    fx.motes.burst(26, |dice, _| {
        let way = flat(Vec2::from_angle(dice.between(0.0, 6.3)));
        Mote::new(Form::Smoke, at + way * 0.8 + Vec3::Y * 0.2)
            .speed(
                way * radius * dice.between(1.4, 2.8) + Vec3::Y * dice.between(0.0, 0.7),
                3.0,
            )
            .life(dice.between(0.6, 1.3))
            .size(0.3, 0.95)
            .turn(dice.between(0.0, 6.3), dice.between(-0.6, 0.6))
            .light(Vec3::new(0.20, 0.32, 0.48), Vec3::new(0.10, 0.18, 0.30))
            .cover(0.32, 0.0)
    });
    fx.motes.burst(30, |dice, _| {
        let way = flat(Vec2::from_angle(dice.between(0.0, 6.3)));
        Mote::new(
            Form::Splinter,
            at + way * dice.between(0.5, radius) + Vec3::Y * 0.2,
        )
        .speed(
            way * dice.between(0.5, 3.0) + Vec3::Y * dice.between(1.5, 4.5),
            0.8,
        )
        .lift(-11.0)
        .life(dice.between(0.5, 1.0))
        .size(dice.between(0.025, 0.06), 0.015)
        .tall(2.4)
        .turn(dice.between(0.0, 6.3), dice.between(-9.0, 9.0))
        .light(Vec3::new(0.8, 1.2, 1.7), Vec3::new(0.4, 0.7, 1.1))
        .cover(0.6, 0.4)
        .lands()
    });
    fx.flashes
        .add(at + Vec3::Y, hue.lamp, 520_000.0, 10.0, 0.45);
    fx.shake(at, 0.35);
}

/// A shell of light closes around a body.
fn shell(fx: &mut Fx, body: Entity, at: Vec3, hue: Hue) {
    fx.motes.add(
        Mote::new(Form::Shell, Vec3::Y * 1.05)
            .tied(body)
            .life(0.9)
            .size(1.7, 1.35)
            .light(hue.body * 1.3, hue.body * 0.4)
            .cover(0.25, 0.0),
    );
    shock(fx, at, 3.8, hue.body * 0.9, 0.36);
    fx.embers(at + Vec3::Y * 0.6, 0.9, 20, hue);
    fx.flashes
        .add(at + Vec3::Y * 1.2, hue.lamp, 420_000.0, 9.0, 0.45);
    fx.dust(at, 2.2, 10);
    fx.shake(at, 0.2);
}

fn wisps(fx: &mut Fx, at: Vec3, radius: f32, count: usize, hue: Hue) {
    fx.motes.burst(count, |dice, _| {
        let turn = flat(Vec2::from_angle(dice.between(0.0, std::f32::consts::TAU)));
        Mote::new(
            Form::Wisp,
            at + turn * radius * dice.roll().sqrt() + Vec3::Y * 0.2,
        )
        .speed(
            turn.cross(Vec3::Y) * dice.between(0.3, 1.2) + Vec3::Y * dice.between(1.2, 3.4),
            0.7,
        )
        .life(dice.between(0.5, 1.2))
        .size(0.13, 0.05)
        .tall(4.0)
        .light(hue.body, hue.body * 0.3)
    });
}

/// Something heavy and burning arrives.
fn explosion(fx: &mut Fx, at: Vec3, radius: f32, hue: Hue) {
    let bulk = radius / 3.0;
    fx.star(at + Vec3::Y * 0.6, radius * 0.9, hue.hot * 0.8);
    fx.flames(
        at,
        radius * 0.62,
        (18.0 * bulk) as usize + 8,
        0.42 + 0.22 * bulk,
        hue,
    );
    fx.smoke(
        at + Vec3::Y * 0.5,
        radius * 0.5,
        (9.0 * bulk) as usize + 4,
        0.6 + 0.35 * bulk,
        1.6,
    );
    fx.embers(
        at + Vec3::Y * 0.6,
        radius * 0.5,
        (30.0 * bulk) as usize + 10,
        hue,
    );
    fx.sparks(
        at + Vec3::Y * 0.3,
        Vec3::Y,
        (20.0 * bulk) as usize + 8,
        8.0 + 4.0 * bulk,
        hue,
    );
    fx.rubble(
        at,
        radius * 0.8,
        (7.0 * bulk) as usize + 2,
        5.0 + 2.5 * bulk,
    );
    fx.dust(at, radius, (12.0 * bulk) as usize + 6);
    shock(fx, at, radius, hue.body * 1.2, 0.36);
    burnt(fx, at, radius);
    fx.flashes.add(
        at + Vec3::Y * 1.2,
        hue.lamp,
        900_000.0 * bulk.max(0.5),
        9.0 + radius,
        0.5,
    );
}

/// What is on its way down has to be seen before it arrives.
pub fn coming(mut fx: Fx, zones: Query<(&Zone, &Transform), Added<Zone>>) {
    for (zone, place) in &zones {
        let at = fx.ground.place(place.translation.xz());
        let left = zone.until();
        // Falls from the far left of the screen, so that its way can be seen.
        let from = Vec3::new(-0.55, 1.0, -0.25).normalize();
        let drop = |high: f32, secs: f32, wait: f32| (from * high, -from * high / secs, wait);
        match zone.load.look {
            "cinder" => falling_rock(&mut fx, at, 0.75, drop(13.0, 0.5, (left - 0.5).max(0.0))),
            "comet" => falling_rock(&mut fx, at, 1.9, drop(24.0, 0.9, (left - 0.9).max(0.0))),
            "rain" => {
                for i in 0..2 {
                    let dice = &mut fx.motes.dice;
                    let spot = at + flat(dice.spot(zone.radius * 0.7));
                    let slant = (from + anywhere(dice) * 0.07 + Vec3::Y * 0.6).normalize();
                    let secs = 0.22;
                    let wait = (left - secs + i as f32 * 0.03).max(0.0);
                    let start = Transform::from_translation(spot + slant * 11.0)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, -slant))
                        .with_scale(Vec3::splat(1.25));
                    let prop = Prop {
                        speed: -slant * 11.0 / secs,
                        wait,
                        life: secs + dice.between(1.0, 1.9),
                        landing: Landing::Stick(-0.42),
                        ..default()
                    };
                    fx.workshop.put(&mut fx.commands, "arrow", start, prop);
                    for (size, light) in [(0.14, BONE_VEIL * 0.8), (0.055, BONE_LIGHT)] {
                        fx.motes.add(
                            Mote::new(Form::Spark, spot + slant * 11.0)
                                .speed(-slant * 11.0 / secs, 0.0)
                                .after(wait)
                                .life(secs)
                                .size(size, size)
                                .light(light, light),
                        );
                    }
                }
            }
            "verdict" => {
                let secs = 0.20;
                let high = 26.0;
                let start = Transform::from_translation(at + Vec3::Y * high)
                    .with_rotation(
                        Quat::from_rotation_y(0.7) * Quat::from_rotation_x(std::f32::consts::PI),
                    )
                    .with_scale(Vec3::splat(5.2));
                let prop = Prop {
                    speed: Vec3::NEG_Y * high / secs,
                    wait: (left - secs).max(0.0),
                    life: secs + 2.2,
                    landing: Landing::Stick(-5.6),
                    ..default()
                };
                fx.workshop
                    .put(&mut fx.commands, "greatsword_cinder", start, prop);
            }
            _ => {}
        }
    }
}

/// A burning rock with its tail, on its way down.
fn falling_rock(fx: &mut Fx, at: Vec3, size: f32, (start, speed, wait): (Vec3, Vec3, f32)) {
    let hue = hue_of(Kind::Ember);
    let secs = start.length() / speed.length();
    let place = Transform::from_translation(at + start).with_scale(Vec3::splat(size));
    let prop = Prop {
        speed,
        spin: Vec3::new(5.0, 2.0, 3.0),
        wait,
        life: secs + 0.05,
        landing: Landing::Gone,
        ..default()
    };
    fx.workshop.put(&mut fx.commands, "meteor", place, prop);
    let count = (secs * 110.0) as usize;
    fx.motes.burst(count, |dice, i| {
        let share = i as f32 / count as f32;
        let from = at + start + speed * secs * share;
        let spread = anywhere(dice) * size * 0.35;
        if i % 3 == 0 {
            Mote::new(Form::Smoke, from + spread)
                .speed(anywhere(dice) * 0.6 + speed * 0.03, 1.0)
                .after(wait + share * secs)
                .life(dice.between(0.5, 1.0))
                .size(size * 0.5, size * 1.1)
                .turn(dice.between(0.0, 6.3), 0.5)
                .light(SOOT, SOOT)
                .cover(0.5, 0.0)
                .heat(1.8)
        } else {
            Mote::new(Form::Dot, from + spread)
                .speed(speed * 0.12 + anywhere(dice), 1.5)
                .after(wait + share * secs)
                .life(dice.between(0.18, 0.42))
                .size(size * dice.between(0.7, 1.15), size * 0.2)
                .light(hue.body * 0.8, hue.body * 0.25)
        }
    });
}

/// Those who were given a ward stand in its light for a moment.
pub fn wards(mut warded: MessageReader<Warded>, mut fx: Fx) {
    let soul = hue_of(Kind::Soul);
    for ward in warded.read() {
        fx.motes.add(
            Mote::new(Form::Shell, Vec3::Y * 1.05)
                .tied(ward.to)
                .life(0.8)
                .size(1.5, 1.2)
                .light(soul.body * 1.1, soul.body * 0.3)
                .cover(0.2, 0.0),
        );
    }
}

/// A blast has hit the ground.
pub fn fallen(mut falls: MessageReader<Fallen>, mut fx: Fx) {
    for fall in falls.read() {
        let (at, radius) = (fall.at, fall.radius);
        let hue = hue_of(fall.load.kind);
        match fall.load.look {
            "cinder" => {
                explosion(&mut fx, at, radius, hue);
                fx.shake(at, 0.55);
            }
            "comet" => {
                explosion(&mut fx, at, radius, hue);
                ground_breaks(&mut fx, at, radius, hue, 1.0);
            }
            "verdict" => {
                ground_breaks(&mut fx, at, radius, hue, 1.0);
                fx.flames(at, radius * 0.4, 18, 0.55, hue);
                fx.embers(at + Vec3::Y, radius * 0.7, 60, hue);
                fx.star(at + Vec3::Y * 0.5, 4.0, hue.hot);
                fx.flashes
                    .add(at + Vec3::Y * 1.5, hue.lamp, 2_400_000.0, 16.0, 0.7);
                burnt(&mut fx, at, radius * 0.8);
            }
            "pyre" => {
                // Bursts out of the ground.
                fx.motes.burst(16, |dice, i| {
                    let turn = flat(Vec2::from_angle(i as f32 * 2.4));
                    Mote::new(Form::Flame, at + turn * radius * 0.55 * dice.roll().sqrt())
                        .speed(Vec3::Y * dice.between(2.5, 6.0) + turn * 0.4, 1.8)
                        .life(dice.between(0.35, 0.65))
                        .after(dice.between(0.0, 0.10))
                        .size(0.40, dice.between(0.45, 0.75))
                        .tall(dice.between(1.8, 2.8))
                        .light(hue.body, hue.body * 0.6)
                        .cover(0.40, 0.12)
                });
                fx.motes.add(
                    Mote::new(Form::Pillar, at)
                        .life(0.45)
                        .size(radius * 0.5, radius * 0.75)
                        .tall(2.6)
                        .light(hue.body * 1.2, hue.body * 0.3),
                );
                fx.embers(at + Vec3::Y * 0.5, radius * 0.6, 14, hue);
                fx.smoke(at + Vec3::Y * 0.8, radius * 0.5, 4, 0.6, 1.2);
                burnt(&mut fx, at, radius * 0.95);
                fx.flashes.add(at + Vec3::Y, hue.lamp, 420_000.0, 8.0, 0.4);
                fx.shake(at, 0.22);
            }
            // Black water bursts out of the floor and stays.
            "drown" => {
                fx.motes.burst(22, |dice, i| {
                    let turn = flat(Vec2::from_angle(i as f32 * 2.4));
                    Mote::new(Form::Wisp, at + turn * radius * 0.6 * dice.roll().sqrt())
                        .speed(
                            Vec3::Y * dice.between(3.0, 7.5) + turn * dice.between(0.3, 1.6),
                            0.6,
                        )
                        .lift(-11.0)
                        .life(dice.between(0.5, 0.95))
                        .size(0.13, 0.05)
                        .tall(2.6)
                        .light(hue.body * 0.7, hue.body * 0.15)
                });
                fx.smoke(at + Vec3::Y * 0.7, radius * 0.6, 8, 0.8, 0.0);
                let water = Mark::round(Sign::Stain, at.xz(), radius * 1.15)
                    .light(Vec3::new(0.004, 0.016, 0.018))
                    .cover(0.94)
                    .life(fall.stay.max(1.0) + 0.8);
                fx.marks.add(water);
                fx.flashes.add(at + Vec3::Y, hue.lamp, 300_000.0, 7.0, 0.4);
                fx.shake(at, 0.2);
            }
            // Lit without a sound where the hero has passed.
            "ember_path" => fx.flames(at, radius * 0.6, 5, 0.45, hue),
            "frost_crit" | "frost_death" => {
                ice_ring(&mut fx, at, radius);
                fx.flashes.add(at + Vec3::Y, hue.lamp, 380_000.0, 8.0, 0.4);
                fx.shake(at, 0.2);
            }
            // Its own sign is drawn elsewhere.
            "bell" => {}
            "unburnt" => {
                fire_ring(&mut fx, at, radius, hue);
                fx.motes.add(
                    Mote::new(Form::Pillar, at)
                        .life(0.9)
                        .size(1.2, 1.7)
                        .tall(3.4)
                        .light(hue.body * 1.2, hue.body * 0.3),
                );
                fx.embers(at + Vec3::Y, 1.4, 60, hue);
                fx.flashes
                    .add(at + Vec3::Y * 1.5, hue.lamp, 1_800_000.0, 14.0, 0.9);
                fx.shake(at, 0.7);
            }
            "rain" => {
                fx.dust(at, radius * 0.45, 4);
                fx.star(at + Vec3::Y * 0.15, 0.65, BONE_VEIL * 1.6);
                shock(&mut fx, at, radius * 0.8, BONE_VEIL * 0.55, 0.26);
                fx.motes.burst(5, |dice, _| {
                    Mote::new(Form::Splinter, at + Vec3::Y * 0.1)
                        .speed(anywhere(dice) * 2.6 + Vec3::Y * dice.between(2.0, 4.6), 0.8)
                        .lift(-13.0)
                        .life(dice.between(0.35, 0.8))
                        .size(dice.between(0.02, 0.05), 0.015)
                        .tall(dice.between(1.6, 2.8))
                        .turn(dice.between(0.0, 6.3), dice.between(-12.0, 12.0))
                        .light(hue.body * 1.3, hue.body * 0.7)
                        .cover(0.9, 0.7)
                        .lands()
                });
                fx.flashes
                    .add(at + Vec3::Y * 0.5, BONE_VEIL, 90_000.0, 5.0, 0.16);
            }
            _ => {
                explosion(&mut fx, at, radius, hue);
                fx.shake(at, 0.4);
            }
        }
    }
}

/// Ground that stays on fire.
pub fn still_burning(time: Res<Time>, mut fx: Fx, zones: Query<(&Zone, &Transform)>) {
    let dt = time.delta_secs();
    for (zone, place) in &zones {
        if zone.nearing().is_some() || zone.stay <= 0.0 || zone.until() > 0.0 {
            continue;
        }
        let hue = hue_of(zone.load.kind);
        let radius = zone.radius;
        let fade = ((zone.stay - zone.time) / 0.8).clamp(0.0, 1.0);
        let area = radius * radius;
        let drowned = zone.load.look == "drown";
        let count = (area * 7.0 * dt * fade + fx.motes.dice.roll()) as usize;
        for _ in 0..count {
            let spot = place.translation.xz() + fx.motes.dice.spot(radius * 0.92);
            let at = fx.ground.place(spot);
            if drowned {
                // Hands of mist reach out of the water.
                if fx.motes.dice.chance(0.3) {
                    wisps(&mut fx, at, 0.1, 1, hue);
                }
                continue;
            }
            fx.flames(at, 0.05, 1, 0.42, hue);
            if fx.motes.dice.chance(0.4) {
                fx.embers(at, 0.1, 1, hue);
            }
        }
        let light = 40_000.0 * area.min(24.0) * fade;
        fx.flashes.glow(
            place.translation + Vec3::Y * 0.9,
            hue.lamp,
            light,
            4.0 + radius,
        );
    }
}

/// A shot has met something.
pub fn landed(mut ends: MessageReader<Landed>, mut fx: Fx) {
    for end in ends.read() {
        let hue = hue_of(end.load.kind);
        let back = -flat(end.way);
        if end.burst > 1.8 {
            explosion(&mut fx, end.at - Vec3::Y * 0.9, end.burst, hue);
            fx.shake(end.at, 0.4);
            continue;
        }
        match end.load.look {
            "arrow" | "piercer" => {
                if end.load.side == Side::Hero {
                    fx.star(end.at, 0.75, BONE_VEIL * 1.8);
                    fx.embers(end.at, 0.15, 5, veil_hue());
                }
                if end.missed {
                    fx.sparks(end.at, back, 5, 6.0, hue_of(Kind::Steel));
                    let turn = Quat::from_rotation_arc(Vec3::Y, flat(end.way));
                    let place = Transform::from_translation(end.at - flat(end.way) * 0.25)
                        .with_rotation(turn);
                    let prop = Prop {
                        life: 2.4,
                        ..default()
                    };
                    fx.workshop.put(&mut fx.commands, "arrow", place, prop);
                }
            }
            "wave" => fx.dust(end.at - Vec3::Y, 1.0, 5),
            _ => {
                let size = end.burst.max(0.7);
                fx.star(end.at, 0.55 * size, hue.hot * 0.6);
                if end.load.kind == Kind::Ember {
                    fx.flames(
                        end.at - Vec3::Y * 0.3,
                        0.3 * size,
                        (5.0 * size) as usize,
                        0.36,
                        hue,
                    );
                    fx.smoke(end.at, 0.2, 2, 0.4, 1.0);
                }
                if end.load.kind == Kind::Soul {
                    wisps(&mut fx, end.at - Vec3::Y * 0.4, 0.3, 5, hue);
                }
                fx.embers(end.at, 0.25 * size, 9, hue);
                fx.sparks(end.at, back, 6, 6.0, hue);
                fx.flashes.add(end.at, hue.lamp, 190_000.0, 6.0, 0.22);
            }
        }
    }
}

/// The bodies of shots: drawn anew every frame where the rules have them.
pub fn in_the_air(
    time: Res<Time>,
    mut fx: Fx,
    mut canvas: ResMut<Canvas>,
    eye: Query<&GlobalTransform, With<Camera3d>>,
    shots: Query<(Entity, &Shot, &Transform, Has<Children>)>,
) {
    let Ok(eye) = eye.single() else { return };
    let dt = time.delta_secs();
    let back = eye.back().as_vec3();
    for (entity, shot, place, dressed) in &shots {
        let hue = hue_of(shot.load.kind);
        let at = place.translation;
        let way = flat(shot.way);
        let aside = way.cross(back).normalize_or(Vec3::X);
        let streak =
            |canvas: &mut Canvas, form: Form, long: f32, wide: f32, light: Vec3, cover: f32| {
                let paint = Paint {
                    form: [form as u8 as f32, 0.37, 0.3, 0.6],
                    more: [0.0; 4],
                    colour: light.extend(cover),
                };
                canvas
                    .air
                    .square(at - way * long * 0.82, aside * wide, way * long, &paint);
            };
        match shot.load.look {
            "arrow" | "piercer" | "burst_arrow" => {
                let size = if shot.load.look == "piercer" {
                    1.9
                } else {
                    1.3
                };
                if !dressed {
                    let arrow = fx.workshop.piece("arrow");
                    fx.commands.entity(entity).with_child((
                        arrow,
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        ))
                        .with_scale(Vec3::splat(size)),
                    ));
                }
                let (heart, veil) = if shot.load.side == Side::Hero {
                    (BONE_LIGHT, BONE_VEIL)
                } else {
                    (Vec3::new(1.5, 0.75, 0.45), Vec3::new(0.75, 0.22, 0.08))
                };
                let wide = 0.055 * size;
                streak(&mut canvas, Form::Wisp, 0.95 * size, wide * 4.4, veil, 0.0);
                streak(&mut canvas, Form::Spark, 0.75 * size, wide, heart, 0.0);
                if shot.load.side == Side::Hero {
                    fx.flashes.glow(at, veil, 26_000.0 * size, 4.0);
                }
                if shot.load.look == "burst_arrow" {
                    fx.embers(at, 0.05, 1, hue);
                    fx.flashes.glow(at, hue.lamp, 70_000.0, 5.0);
                    streak(&mut canvas, Form::Wisp, 0.7, 0.28, hue.body, 0.0);
                }
                // The heavy arrow leaves torn rings of air behind it.
                if shot.load.look == "piercer" && fx.motes.dice.chance(dt * 45.0) {
                    fx.motes.add(
                        Mote::new(Form::Shell, at - way * 0.5)
                            .life(0.30)
                            .size(0.12, 0.52)
                            .light(veil * 0.8, veil * 0.1),
                    );
                }
            }
            "wave" => {
                let size = shot.volley.radius * 1.75;
                let paint = Paint {
                    form: [Form::Wave as u8 as f32, 0.21, 0.0, 0.5],
                    more: [0.0; 4],
                    colour: if shot.load.kind == Kind::Steel {
                        Vec4::new(0.85, 1.05, 1.45, 0.25)
                    } else {
                        hue.body.extend(0.15)
                    },
                };
                let side = way.cross(Vec3::Y);
                let lean = (way + Vec3::Y * 0.35).normalize();
                canvas.air.square(
                    at - Vec3::Y * 0.35 - way * 0.4,
                    side * size,
                    lean * size,
                    &paint,
                );
                fx.flashes
                    .glow(at, Vec3::new(0.7, 0.85, 1.0), 90_000.0, 6.0);
                if fx.motes.dice.chance(dt * 40.0) {
                    fx.dust(at - Vec3::Y, 0.8, 2);
                }
            }
            "flame" => {
                fx.motes.burst(1, |dice, _| {
                    Mote::new(Form::Flame, at - Vec3::Y * 0.55 + anywhere(dice) * 0.18)
                        .speed(way * 3.0 + Vec3::Y * 0.7, 2.0)
                        .life(dice.between(0.22, 0.42))
                        .size(0.24, 0.52)
                        .tall(1.5)
                        .light(hue.body, hue.body * 0.5)
                        .cover(0.40, 0.12)
                });
                fx.flashes.glow(at, hue.lamp, 60_000.0, 5.0);
            }
            look => {
                let size = match look {
                    "lance" => 2.1,
                    "soul_bolt" => 0.9,
                    _ => 0.85 + shot.volley.radius * 0.6,
                };
                streak(
                    &mut canvas,
                    Form::Wisp,
                    0.72 * size,
                    0.40 * size,
                    hue.body * 1.2,
                    0.0,
                );
                let paint = Paint {
                    form: [Form::Dot as u8 as f32, 0.0, 0.0, 0.0],
                    more: [0.0; 4],
                    colour: (hue.body * 1.6).extend(0.0),
                };
                let (right, up) = (eye.right().as_vec3(), eye.up().as_vec3());
                let core = 0.17 * size;
                canvas.air.square(at, right * core, up * core, &paint);
                fx.flashes.glow(at, hue.lamp, 85_000.0 * size, 6.0);
                if fx.motes.dice.chance(dt * 40.0) {
                    fx.embers(at - way * 0.3, 0.12, 1, hue);
                }
                if shot.load.kind == Kind::Ember && fx.motes.dice.chance(dt * 26.0) {
                    fx.smoke(at - way * 0.5, 0.08, 1, 0.22 * size, 1.2);
                }
            }
        }
    }
}

/// What glows around the Stalker's arrows, as the colours of a blow.
fn veil_hue() -> Hue {
    Hue {
        hot: BONE_LIGHT,
        body: BONE_VEIL,
        lamp: BONE_VEIL,
    }
}

/// Dust and fire behind those who rush.
pub fn rushing(time: Res<Time>, mut fx: Fx, bodies: Query<(&Swing, &Body, &Vitals, &Transform)>) {
    let dt = time.delta_secs();
    for (swing, body, vitals, place) in &bodies {
        let Some(active) = swing.active() else {
            continue;
        };
        if !matches!(active.attack.what, What::Rush { .. }) || body.wish == Vec2::ZERO {
            continue;
        }
        let at = place.translation;
        let way = flat(active.way);
        let count = (dt * 40.0 + fx.motes.dice.roll()) as usize;
        fx.motes.burst(count, |dice, _| {
            Mote::new(Form::Smoke, at + anywhere(dice) * 0.3 + Vec3::Y * 0.2)
                .speed(way * dice.between(0.5, 3.0) + Vec3::Y * 0.6, 2.8)
                .life(dice.between(0.5, 0.9))
                .size(0.22, 0.65)
                .turn(dice.between(0.0, 6.3), dice.between(-0.8, 0.8))
                .light(DUST * 1.1, DUST * 0.7)
                .cover(0.40, 0.0)
        });
        if vitals.side == Side::Hero {
            fx.motes.burst(2, |dice, _| {
                Mote::new(
                    Form::Spark,
                    at + anywhere(dice) * 0.5 + Vec3::Y * dice.between(0.4, 1.6),
                )
                .speed(way * dice.between(9.0, 16.0), 3.0)
                .life(dice.between(0.12, 0.26))
                .size(0.022, 0.010)
                .light(Vec3::new(0.8, 0.95, 1.3), Vec3::new(0.4, 0.5, 0.8))
            });
        }
    }
}

/// A roll stirs up dust where it begins and where it ends.
pub fn evading(mut fx: Fx, mut last: Local<Option<bool>>, bodies: Query<(&Swing, &Transform)>) {
    let mut rolling = None;
    for (swing, place) in &bodies {
        if swing
            .active()
            .is_some_and(|active| active.attack.look == "evade")
        {
            rolling = Some(place.translation);
        }
    }
    if let Some(at) = rolling
        && *last != Some(true)
    {
        fx.dust(at, 0.7, 7);
    }
    *last = Some(rolling.is_some());
}

/// Shows on the ground where a blow is about to fall.
pub fn warn(
    mut canvas: ResMut<Canvas>,
    ground: Res<Ground>,
    fighters: Query<(&Act, &Swing, &Body, &Vitals)>,
    zones: Query<(&Zone, &Transform)>,
) {
    for (act, swing, body, vitals) in &fighters {
        let (Some(deed), Some(active)) = (act.deed(), swing.active()) else {
            continue;
        };
        if !active.attack.tell || vitals.side == Side::Hero || deed.time >= deed.windup {
            continue;
        }
        if let Some((shape, at)) = active.outline(body.radius) {
            let near = deed.time / deed.windup;
            Mark::warning(shape, at, active.way, DANGER, near).draw(&mut canvas.ground, &ground);
        }
    }
    for (zone, place) in &zones {
        let foul = zone.load.side == Side::Foe;
        let near = match zone.nearing() {
            Some(near) => near,
            // Ground that goes on hurting keeps its edge.
            None if foul && zone.stay > 0.0 => 0.8,
            None => continue,
        };
        let (light, cover) = if foul {
            (
                DANGER * if zone.nearing().is_some() { 1.0 } else { 0.6 },
                1.0,
            )
        } else if zone.load.look == "rain" {
            continue;
        } else {
            (hue_of(zone.load.kind).body * 0.30, 0.3)
        };
        let ring = Shape::Ring {
            radius: zone.radius,
        };
        Mark::warning(ring, place.translation.xz(), Vec2::Y, light, near)
            .cover(cover)
            .draw(&mut canvas.ground, &ground);
    }
}
