//! The signs of virtues and curses: jumping lightning, the bell, rings at the feet of
//! champions.

use super::casts::shock;
use super::{Form, Fx, Mark, Mote, Sign, hue_of};
use crate::combat::{Kind, Vitals};
use crate::foe::{Curse, Foe, Rank};
use crate::hero::{Arced, Hero, Tolled};
use bevy::prelude::*;

pub fn arcs(mut arced: MessageReader<Arced>, mut fx: Fx) {
    let hue = hue_of(Kind::Storm);
    for Arced(points) in arced.read() {
        for (i, pair) in points.windows(2).enumerate() {
            let wait = i as f32 * 0.035;
            for (size, light, life) in [(0.42, hue.body, 0.22), (0.22, hue.hot, 0.13)] {
                fx.motes.add(
                    Mote::new(Form::Bolt, pair[0])
                        .span(pair[1])
                        .size(size, size * 0.7)
                        .after(wait)
                        .life(life)
                        .light(light, light * 0.5),
                );
            }
            fx.star(pair[1], 0.7, hue.hot * 0.8);
            fx.sparks(pair[1], Vec3::Y, 5, 5.0, hue);
            fx.flashes.add(pair[1], hue.lamp, 240_000.0, 7.0, 0.18);
        }
    }
}

pub fn bell(mut tolled: MessageReader<Tolled>, mut fx: Fx) {
    let hue = hue_of(Kind::Soul);
    for Tolled(at) in tolled.read() {
        for (radius, seconds) in [(5.2, 0.55), (3.4, 0.45)] {
            shock(&mut fx, *at, radius, hue.body * 0.8, seconds);
        }
        fx.motes.add(
            Mote::new(Form::Shell, *at + Vec3::Y * 1.1)
                .size(0.8, 3.4)
                .life(0.38)
                .light(hue.body * 0.7, hue.body * 0.1),
        );
        fx.flashes
            .add(*at + Vec3::Y * 1.5, hue.lamp, 700_000.0, 10.0, 0.5);
        fx.shake(*at, 0.35);
    }
}

/// The night on the ground around the hero.
const FAINT: Vec3 = Vec3::new(0.62, 0.74, 0.95);

/// A hair of light where the hero stands: faint on an empty road, strong in a crowd, so that
/// the eye finds its own body again.
pub fn stands(
    time: Res<Time>,
    mut fx: Fx,
    mut crowd: Local<f32>,
    heroes: Query<(&Vitals, &Transform), With<Hero>>,
    others: Query<(&Vitals, &Transform), Without<Hero>>,
) {
    let Ok((own, place)) = heroes.single() else {
        return;
    };
    if own.dead {
        return;
    }
    let at = place.translation;
    let near = others
        .iter()
        .filter(|(vitals, other)| !vitals.dead && other.translation.distance(at) < 5.0)
        .count();
    let wish = (near as f32 / 4.0).min(1.0);
    *crowd += (wish - *crowd) * (1.0 - (-5.0 * time.delta_secs()).exp());
    let light = FAINT * (0.14 + 0.60 * *crowd);
    fx.marks
        .show(Mark::round(Sign::Stand, at.xz(), 0.62).light(light));
}

/// Champions and elites stand in the light of what they bear.
pub fn curses(
    mut fx: Fx,
    foes: Query<(&Foe, &Vitals, &Transform)>,
    mut frame: Local<f32>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    *frame += dt;
    for (foe, vitals, place) in &foes {
        if vitals.dead || foe.rank == Rank::Common || foe.rank == Rank::Boss {
            continue;
        }
        let at = place.translation;
        let size = if foe.rank == Rank::Elite { 1.2 } else { 1.0 };
        for (i, curse) in foe.curses.iter().flatten().enumerate() {
            let light = curse.light();
            let radius = (foe.kind.radius * 1.5 + 0.25) * size - i as f32 * 0.16;
            let ring = Mark::round(Sign::Halo, at.xz(), radius).light(light * 0.4);
            fx.marks.show(ring);
            trail(&mut fx, *curse, at, dt);
        }
    }
}

/// What rises from a cursed body all the time.
fn trail(fx: &mut Fx, curse: Curse, at: Vec3, dt: f32) {
    let light = curse.light();
    let dice = &mut fx.motes.dice;
    let rate = match curse {
        Curse::Ablaze => 14.0,
        Curse::Frostbound | Curse::Raiser => 7.0,
        Curse::Swift | Curse::Warded => 4.0,
    };
    if !dice.chance(dt * rate) {
        return;
    }
    let from = at + super::flat(dice.spot(0.5)) + Vec3::Y * dice.between(0.1, 1.5);
    let mote = match curse {
        Curse::Frostbound => Mote::new(Form::Smoke, from)
            .speed(Vec3::Y * -0.25, 0.4)
            .life(1.1)
            .size(0.14, 0.42)
            .light(light * 0.22, light * 0.12)
            .cover(0.18, 0.0),
        Curse::Raiser => Mote::new(Form::Wisp, from)
            .speed(Vec3::Y * dice.between(0.5, 1.1), 0.2)
            .life(0.9)
            .size(0.09, 0.05)
            .tall(2.6)
            .light(light, light * 0.4),
        _ => Mote::new(Form::Dot, from)
            .speed(Vec3::Y * dice.between(0.6, 1.6), 0.3)
            .life(dice.between(0.5, 1.1))
            .size(0.035, 0.010)
            .light(light * 1.8, light),
    };
    fx.motes.add(mote);
}
