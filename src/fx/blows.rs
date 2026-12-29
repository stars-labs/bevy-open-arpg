//! What a blow does to a body, to be seen: sparks, chips, fire, and at the end ashes.

use super::{Form, Fx, Mark, Mote, Sign, anywhere, flat, hue_of};
use crate::actor::{Body, Marks};
use crate::combat::{Hurt, Kind, Side, Vitals};
use crate::hero::Hero;
use bevy::prelude::*;

const ASH: Vec3 = Vec3::new(0.075, 0.072, 0.078);
const BONE: Vec3 = Vec3::new(0.62, 0.55, 0.43);

pub fn show_blows(mut hurts: MessageReader<Hurt>, mut fx: Fx, heroes: Query<(), With<Hero>>) {
    for hurt in hurts.read() {
        let hue = hue_of(hurt.kind);
        let at = hurt.at;
        let way = flat(hurt.way);
        if hurt.drain {
            if hurt.kind == Kind::Ember {
                fx.embers(at, 0.3, 3, hue);
            }
            continue;
        }
        let weight = hurt.weight.min(1.3);
        let big = if hurt.crit { 1.5 } else { 1.0 };
        let caught = hurt.life <= 0.0;
        // Steel on a barrier rings instead of cutting.
        let star = if caught {
            Vec3::new(0.8, 1.6, 2.6)
        } else {
            hue.hot * 0.55
        };
        fx.star(at, (0.42 + 0.45 * weight) * big, star);
        fx.flashes
            .add(at, hue.lamp, 60_000.0 + 160_000.0 * weight * big, 6.0, 0.16);
        match hurt.kind {
            Kind::Steel | Kind::Bone => {
                fx.sparks(at, way, (5.0 + 11.0 * weight * big) as usize, 9.0, hue);
                chips(&mut fx, at, way, (3.0 + 6.0 * weight) as usize, hurt.side);
            }
            Kind::Ember => {
                fx.flames(
                    at - Vec3::Y * 0.4,
                    0.28,
                    3 + (4.0 * weight) as usize,
                    0.34,
                    hue,
                );
                fx.sparks(at, way, 5 + (6.0 * weight) as usize, 7.0, hue);
                fx.embers(at, 0.3, 6 + (6.0 * weight) as usize, hue);
            }
            Kind::Frost => {
                fx.motes.burst(6 + (7.0 * weight) as usize, |dice, _| {
                    let spread = (way + anywhere(dice) * 0.9).normalize_or(Vec3::Y);
                    Mote::new(Form::Splinter, at)
                        .speed(spread * dice.between(2.0, 6.5) + Vec3::Y, 1.2)
                        .lift(-12.0)
                        .life(dice.between(0.4, 0.9))
                        .size(dice.between(0.03, 0.075), 0.02)
                        .tall(dice.between(1.6, 3.0))
                        .turn(dice.between(0.0, 6.3), dice.between(-9.0, 9.0))
                        .light(Vec3::new(0.7, 1.05, 1.5), Vec3::new(0.35, 0.6, 1.0))
                        .cover(0.7, 0.5)
                        .lands()
                });
                fx.motes.burst(3, |dice, _| {
                    Mote::new(Form::Smoke, at)
                        .speed(anywhere(dice) * 0.9 + way, 2.0)
                        .life(dice.between(0.5, 0.9))
                        .size(0.2, 0.55)
                        .turn(dice.between(0.0, 6.3), 0.5)
                        .light(Vec3::new(0.18, 0.28, 0.42), Vec3::new(0.10, 0.17, 0.28))
                        .cover(0.25, 0.0)
                });
            }
            Kind::Soul => {
                fx.motes.burst(4 + (4.0 * weight) as usize, |dice, _| {
                    let spread = (way + anywhere(dice) * 0.8 + Vec3::Y * 0.4).normalize_or(Vec3::Y);
                    Mote::new(Form::Wisp, at)
                        .speed(spread * dice.between(1.6, 4.4), 1.8)
                        .lift(1.6)
                        .life(dice.between(0.35, 0.8))
                        .size(0.11, 0.05)
                        .tall(3.6)
                        .light(hue.body, hue.body * 0.3)
                });
                fx.embers(at, 0.25, 6, hue);
            }
            Kind::Storm => fx.sparks(at, way, 14, 12.0, hue),
        }
        if hurt.crit && heroes.get(hurt.to).is_err() {
            fx.motes.add(
                Mote::new(Form::Star, at)
                    .life(0.16)
                    .size(0.9, 1.5)
                    .light(hue.hot * 0.45, Vec3::ZERO),
            );
        }
        if hurt.killed {
            // The body is only ashes held together by a will.
            fx.motes.burst(12, |dice, _| {
                Mote::new(Form::Flake, at + anywhere(dice) * 0.3)
                    .speed(way * dice.between(0.6, 3.2) + anywhere(dice) * 1.7, 1.5)
                    .lift(-1.6)
                    .life(dice.between(0.8, 1.9))
                    .size(dice.between(0.02, 0.055), 0.015)
                    .turn(dice.between(0.0, 6.3), dice.between(-6.0, 6.0))
                    .light(ASH, ASH)
                    .cover(1.0, 0.8)
                    .heat(1.0)
                    .lands()
            });
            fx.motes.burst(3, |dice, _| {
                Mote::new(Form::Smoke, at)
                    .speed(way * dice.between(0.5, 1.6) + anywhere(dice) * 0.5, 2.2)
                    .life(dice.between(0.6, 1.1))
                    .size(0.25, 0.75)
                    .turn(dice.between(0.0, 6.3), 0.4)
                    .light(ASH, ASH * 0.7)
                    .cover(0.5, 0.0)
                    .heat(0.7)
            });
        }
        let shake = 0.10 + 0.22 * weight * big;
        fx.shake(
            at,
            if hurt.side == Side::Hero {
                shake * 1.5
            } else {
                shake
            },
        );
    }
}

/// Bits of bone and mail.
fn chips(fx: &mut Fx, at: Vec3, way: Vec3, count: usize, side: Side) {
    let hue = if side == Side::Foe {
        BONE
    } else {
        Vec3::new(0.30, 0.31, 0.34)
    };
    fx.motes.burst(count, |dice, _| {
        let spread = (way * 1.2 + anywhere(dice)).normalize_or(Vec3::Y);
        Mote::new(Form::Splinter, at)
            .speed(spread * dice.between(1.5, 5.5) + Vec3::Y * 1.6, 0.9)
            .lift(-14.0)
            .life(dice.between(0.5, 1.4))
            .size(dice.between(0.018, 0.045), 0.02)
            .tall(dice.between(1.0, 2.4))
            .turn(dice.between(0.0, 6.3), dice.between(-14.0, 14.0))
            .light(hue, hue * 0.7)
            .cover(1.0, 1.0)
            .lands()
    });
}

/// A fallen body glows, crumbles and is carried off by the wind.
pub fn ashes(time: Res<Time>, mut fx: Fx, bodies: Query<(&Marks, &Body, &Transform)>) {
    let hue = hue_of(Kind::Ember);
    for (marks, body, place) in &bodies {
        if marks.ash <= 0.0 || marks.ash >= 1.0 {
            continue;
        }
        let wide = body.radius * 2.2;
        let most = wide * 60.0 * time.delta_secs() * (1.0 - marks.ash * 0.6);
        let count = (most + fx.motes.dice.roll()) as usize;
        let at = place.translation + Vec3::Y * 0.12;
        fx.motes.burst(count, |dice, i| {
            let start = at + anywhere(dice) * Vec3::new(wide, 0.12, wide) * 0.5;
            let wind = Vec3::new(0.55, 0.0, 0.35);
            if i % 3 == 0 {
                Mote::new(Form::Dot, start)
                    .speed(wind + Vec3::Y * dice.between(0.6, 1.6), 0.7)
                    .life(dice.between(0.6, 1.5))
                    .size(0.028, 0.008)
                    .light(hue.hot, hue.body)
            } else {
                Mote::new(Form::Flake, start)
                    .speed(
                        wind * dice.between(0.6, 1.8) + Vec3::Y * dice.between(0.5, 1.3),
                        0.5,
                    )
                    .life(dice.between(0.9, 2.0))
                    .size(dice.between(0.015, 0.045), 0.012)
                    .turn(dice.between(0.0, 6.3), dice.between(-5.0, 5.0))
                    .light(ASH, ASH * 0.8)
                    .cover(0.95, 0.4)
                    .heat(0.8)
            }
        });
        if marks.ash < 0.06 {
            let stain = Mark::round(Sign::Stain, place.translation.xz(), wide * 0.8)
                .light(ASH * 0.4)
                .cover(0.75)
                .life(14.0);
            fx.marks.add(stain);
        }
    }
}

/// Burning, bleeding and freezing can be seen on the body.
pub fn afflicted(time: Res<Time>, mut fx: Fx, bodies: Query<(&Vitals, &Body, &Transform)>) {
    let dt = time.delta_secs();
    for (vitals, body, place) in &bodies {
        if vitals.dead {
            continue;
        }
        let spot = |dice: &mut crate::dice::Dice, high: f32| {
            place.translation
                + anywhere(dice) * Vec3::new(body.radius, 0.0, body.radius) * 0.8
                + Vec3::Y * dice.between(0.3, high)
        };
        if vitals.burning() {
            let hue = hue_of(Kind::Ember);
            if fx.motes.dice.chance(dt * 16.0) {
                let at = spot(&mut fx.motes.dice, 1.5);
                let size = fx.motes.dice.between(0.11, 0.24);
                fx.flames(at, 0.05, 1, size, hue);
            }
            if fx.motes.dice.chance(dt * 9.0) {
                let at = spot(&mut fx.motes.dice, 1.7);
                fx.embers(at, 0.1, 1, hue);
            }
        }
        if vitals.chill > 0.0 && fx.motes.dice.chance(dt * 9.0) {
            let at = spot(&mut fx.motes.dice, 1.5);
            fx.motes.add(
                Mote::new(Form::Smoke, at)
                    .speed(Vec3::Y * -0.35, 0.5)
                    .life(0.8)
                    .size(0.10, 0.30)
                    .light(Vec3::new(0.16, 0.26, 0.40), Vec3::new(0.10, 0.18, 0.30))
                    .cover(0.20, 0.0),
            );
        }
        if vitals.bleeding() && fx.motes.dice.chance(dt * 12.0) {
            let at = spot(&mut fx.motes.dice, 1.2);
            let dark = Vec3::new(0.16, 0.012, 0.010);
            fx.motes.add(
                Mote::new(Form::Splinter, at)
                    .speed(Vec3::Y * 0.4, 0.2)
                    .lift(-9.0)
                    .life(1.6)
                    .size(0.028, 0.034)
                    .light(dark, dark * 0.6)
                    .cover(1.0, 1.0)
                    .lands(),
            );
        }
        if vitals.expose > 0.0 && fx.motes.dice.chance(dt * 5.0) {
            let at = place.translation + Vec3::Y * 2.15;
            fx.motes.add(
                Mote::new(Form::Splinter, at)
                    .life(0.5)
                    .size(0.09, 0.05)
                    .tall(1.5)
                    .light(Vec3::new(1.5, 0.35, 0.20), Vec3::new(0.8, 0.12, 0.05))
                    .cover(0.3, 0.0),
            );
        }
    }
}
