//! The path a weapon leaves in the air, drawn through the points where its hilt and its
//! point have really been.

use super::canvas::{Paint, Sheet};
use crate::actor::{Act, Looks, Rig};
use crate::combat::{Kind, Side, Swing, Vitals, What};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// Seconds the path stays in the air.
const STAY: f32 = 0.16;
/// Seconds before and after the blow in which the weapon leaves it.
const WINDOW: (f32, f32) = (0.15, 0.13);
/// Seconds in which it grows out of nothing and thins out again; as long is the point in which
/// its end runs out.
const TIP: f32 = 0.07;

struct Trace {
    /// Hilt, point, age and how clearly it is seen, the newest last.
    points: Vec<(Vec3, Vec3, f32, f32)>,
    light: Vec3,
    cover: f32,
    heat: f32,
    seed: f32,
}

#[derive(Resource, Default)]
pub struct Traces(HashMap<(Entity, usize), Trace>);

fn light_of(kind: Kind, side: Side) -> (Vec3, f32, f32) {
    match (kind, side) {
        (Kind::Ember, _) => (Vec3::new(2.4, 0.66, 0.10), 0.10, 0.5),
        (Kind::Frost, _) => (Vec3::new(0.5, 1.1, 1.9), 0.10, 0.2),
        (Kind::Soul, _) => (Vec3::new(0.15, 1.3, 1.15), 0.10, 0.3),
        (Kind::Storm, _) => (Vec3::new(0.9, 0.7, 2.2), 0.10, 0.3),
        (Kind::Steel | Kind::Bone, Side::Hero) => (Vec3::new(0.95, 1.05, 1.25), 0.12, 0.15),
        (Kind::Steel | Kind::Bone, Side::Foe) => (Vec3::new(0.95, 0.50, 0.34), 0.14, 0.0),
    }
}

/// Follows every weapon that is being swung.
pub fn trace(
    time: Res<Time>,
    mut traces: ResMut<Traces>,
    fighters: Query<(Entity, &Act, &Swing, &Vitals, &Looks, &Rig, &Transform)>,
) {
    let dt = time.delta_secs();
    traces.0.retain(|_, trace| {
        for point in &mut trace.points {
            point.2 += dt;
        }
        trace.points.retain(|point| point.2 < STAY);
        !trace.points.is_empty()
    });
    for (entity, act, swing, vitals, looks, rig, place) in &fighters {
        let (Some(deed), Some(active)) = (act.deed(), swing.active()) else {
            continue;
        };
        let melee = matches!(
            active.attack.what,
            What::Strike(_) | What::Rush { .. } | What::Leap { .. }
        );
        let last = deed.windup + deed.again.0 as f32 * deed.again.1;
        if !melee
            || active.attack.look == "roar"
            || deed.time < deed.windup - WINDOW.0
            || deed.time > last + WINDOW.1
        {
            continue;
        }
        let (light, cover, heat) = light_of(active.attack.kind, vitals.side);
        let ends = (deed.time - deed.windup + WINDOW.0).min(last + WINDOW.1 - deed.time);
        let clear = (ends / TIP).clamp(0.0, 1.0);
        for hand in 0..2 {
            let Some((hilt, point)) = rig.blade(hand, looks, place) else {
                continue;
            };
            let trace = traces.0.entry((entity, hand)).or_insert_with(|| Trace {
                points: Vec::new(),
                light,
                cover,
                heat,
                seed: (entity.to_bits() as f32 * 0.137).fract(),
            });
            trace.points.push((hilt, point, 0.0, clear));
        }
    }
}

fn between(a: Vec3, b: Vec3, c: Vec3, d: Vec3, t: f32) -> Vec3 {
    // Catmull-Rom
    let (t2, t3) = (t * t, t * t * t);
    0.5 * (2.0 * b
        + (c - a) * t
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
        + (3.0 * b - a - 3.0 * c + d) * t3)
}

/// A blade turns about its hilt: however far it gets between two pictures, its point goes on
/// a round and not straight through the air.
fn turned(from: Vec3, to: Vec3, t: f32) -> Vec3 {
    let (Some(a), Some(b)) = (from.try_normalize(), to.try_normalize()) else {
        return from.lerp(to, t);
    };
    let turn = Quat::IDENTITY.slerp(Quat::from_rotation_arc(a, b), t);
    turn * a * from.length().lerp(to.length(), t)
}

impl Traces {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn draw(&self, sheet: &mut Sheet) {
        const CUTS: usize = 8;
        for trace in self.0.values() {
            let points = &trace.points;
            if points.len() < 2 {
                continue;
            }
            let newest = points.len() - 1;
            // Slow movement leaves nothing in the air.
            let strong: Vec<f32> = (0..=newest)
                .map(|i| {
                    let (a, b) = (points[i.saturating_sub(2)], points[(i + 2).min(newest)]);
                    let quick = a.1.distance(b.1) / (a.2 - b.2).max(1e-3);
                    ((quick - 5.0) / 16.0).clamp(0.0, 1.0)
                })
                .collect();
            let mut last: Option<(u32, u32)> = None;
            for i in 0..newest {
                let at = |k: isize| points[k.clamp(0, newest as isize) as usize];
                let k = i as isize;
                let (a, b, c, d) = (at(k - 1), at(k), at(k + 1), at(k + 2));
                let steps = if i + 1 == newest { CUTS + 1 } else { CUTS };
                for step in 0..steps {
                    let t = step as f32 / CUTS as f32;
                    let hilt = between(a.0, b.0, c.0, d.0, t);
                    let point = hilt + turned(b.1 - b.0, c.1 - c.0, t);
                    let age = b.2.lerp(c.2, t);
                    // The older end is a point, not the width of the blade.
                    let grown = ((points[0].2 - age) / TIP).clamp(0.0, 1.0);
                    let age = age / STAY;
                    let strength = strong[i].lerp(strong[i + 1], t) * b.3.lerp(c.3, t) * grown;
                    let paint = Paint {
                        form: [8.0, trace.seed, age, trace.heat],
                        more: [0.0; 4],
                        colour: (trace.light * strength).extend(trace.cover * strength),
                    };
                    let inner = hilt.lerp(point, 1.0 - 0.60 * grown);
                    let low = sheet.point(inner, Vec2::new(age, 0.0), &paint);
                    let high = sheet.point(point, Vec2::new(age, 1.0), &paint);
                    if let Some((before_low, before_high)) = last {
                        sheet.join([before_low, before_high, low]);
                        sheet.join([low, before_high, high]);
                    }
                    last = Some((low, high));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blade_keeps_its_length_on_its_way() {
        let (low, high) = (Vec3::new(1.2, -0.6, 0.2), Vec3::new(-0.5, 1.2, 0.3));
        for step in 0..=8 {
            let t = step as f32 / 8.0;
            let long = low.length().lerp(high.length(), t);
            assert!((turned(low, high, t).length() - long).abs() < 1e-3);
        }
        assert!(turned(low, high, 0.0).distance(low) < 1e-3);
        assert!(turned(low, high, 1.0).distance(high) < 1e-3);
    }
}
