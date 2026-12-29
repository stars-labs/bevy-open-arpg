//! What drifts through the air of a place even when nobody fights: ash over the
//! reliquary, lost light over the bastion.

use super::{Form, Fx, Mote};
use crate::chapter::{ActiveChapter, ChapterId};
use crate::hero::Hero;
use bevy::prelude::*;

/// How many flakes are in the picture at a time, and how many seconds one of them lives.
const FLAKES: f32 = if cfg!(target_arch = "wasm32") {
    45.0
} else {
    110.0
};
const LIFE: f32 = 7.0;
/// Half the ground that the camera sees, and how high the flakes begin.
const SPREAD: Vec2 = Vec2::new(15.0, 12.0);
const HIGH: f32 = 5.0;
/// Metres per second: the wind blows from the sea towards the hills.
const WIND: Vec3 = Vec3::new(0.62, 0.0, -0.30);

pub fn drift(
    time: Res<Time>,
    chapter: Res<ActiveChapter>,
    mut due: Local<f32>,
    mut fx: Fx,
    hero: Query<&Transform, With<Hero>>,
) {
    let Ok(hero) = hero.single() else { return };
    // The first moment already has its flakes in the air.
    if *due == 0.0 && fx.motes.is_empty() {
        *due = FLAKES;
    }
    *due += time.delta_secs() * FLAKES / LIFE;
    let count = due.floor();
    *due -= count;
    let from = hero.translation - WIND * LIFE * 0.4;
    fx.motes.burst(count as usize, |dice, _| {
        let side = Vec3::new(
            dice.between(-SPREAD.x, SPREAD.x),
            0.0,
            dice.between(-SPREAD.y, SPREAD.y),
        );
        let gust = WIND * dice.between(0.6, 1.5);
        let turn = dice.between(0.0, 6.3);
        // Some have already been falling for a while.
        let life = dice.between(0.6, 1.2) * LIFE;
        match chapter.0 {
            ChapterId::AshenReliquary => {
                let size = dice.between(0.010, 0.027);
                let at = from + side + Vec3::Y * dice.between(0.8, HIGH);
                let ash = Mote::new(Form::Flake, at)
                    .speed(gust - Vec3::Y * dice.between(0.15, 0.45), 0.0)
                    .life(life)
                    .size(size, size)
                    .turn(turn, dice.between(-1.6, 1.6))
                    .cover(0.75, 0.6);
                // One in nine is still glowing.
                if dice.chance(0.11) {
                    ash.light(Vec3::new(2.6, 0.62, 0.10), Vec3::new(0.7, 0.10, 0.02))
                } else {
                    ash.light(Vec3::new(0.12, 0.13, 0.15), Vec3::new(0.09, 0.10, 0.12))
                }
            }
            ChapterId::HollowBastion => {
                let size = dice.between(0.012, 0.030);
                let at = from + side + Vec3::Y * dice.between(0.0, HIGH * 0.5);
                let hue = if dice.chance(0.25) {
                    Vec3::new(0.75, 0.52, 0.18)
                } else {
                    Vec3::new(0.05, 0.42, 0.38)
                };
                Mote::new(Form::Dot, at)
                    .speed(gust * 0.4 + Vec3::Y * dice.between(0.08, 0.32), 0.0)
                    .life(life)
                    .size(size, size * 1.3)
                    .light(hue, hue)
            }
        }
    });
}
