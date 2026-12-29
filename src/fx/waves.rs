//! Rings that run over the ground: the toll of a bell, a wail.

use super::{Form, Fx, Mark, Mote, Sign, flat, hue_of};
use crate::combat::{Side, Wave};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// What harms the hero has a red edge.
const HARM: Vec3 = Vec3::new(1.10, 0.09, 0.05);

pub fn waves(mut fx: Fx, waves: Query<(&Wave, &Transform)>, time: Res<Time>) {
    let dt = time.delta_secs();
    for (wave, place) in &waves {
        let at = place.translation;
        let hue = hue_of(wave.load.kind);
        // It dies away over the last part of its way.
        let left = ((1.0 - wave.radius / wave.range) * 4.0).min(1.0);
        let ring = |light: Vec3, crest: f32| {
            Mark::round(Sign::Wave, at.xz(), wave.range + 0.5)
                .crest(crest)
                .light(light * left)
        };
        fx.marks
            .show(ring(hue.body * 0.9, wave.radius).cover(0.30 * left));
        if wave.load.side == Side::Foe {
            fx.marks.show(ring(HARM, wave.radius + 0.13).cover(0.0));
        }
        // The crest tears dust and light from the ground.
        for _ in 0..4 {
            let dice = &mut fx.motes.dice;
            if !dice.chance(dt * (12.0 + wave.radius * 9.0)) {
                continue;
            }
            let way = Vec2::from_angle(dice.between(0.0, TAU));
            let from = fx.ground.place(at.xz() + way * wave.radius) + Vec3::Y * 0.1;
            let rise = flat(way) * wave.speed * 0.45 + Vec3::Y * dice.between(0.8, 2.2);
            let mote = Mote::new(Form::Wisp, from)
                .speed(rise, 2.2)
                .life(dice.between(0.35, 0.7))
                .size(0.10, 0.03)
                .tall(3.0)
                .light(hue.body * left, hue.body * 0.2);
            fx.motes.add(mote);
        }
    }
}
