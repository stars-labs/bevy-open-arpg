//! What stands between the eye and the hero opens like an iris, as long as it hides them.

use super::view::{ViewRig, from_screen};
use crate::foe::Alarm;
use crate::hero::Hero;
use bevy::camera::primitives::Aabb;
use bevy::prelude::*;

/// A piece of the world that is large enough to hide somebody.
#[derive(Component)]
pub struct Hides;

/// Metres it has to rise for that.
pub const HIGH: f32 = 1.9;
/// Farther from the hero nothing is in the way.
const NEAR: f32 = 16.0;
/// In a fight it opens wider, so that whoever comes near is seen as well.
const WARY: f32 = 1.45;
/// How fast it opens and closes, per second, and how long it waits before it closes.
const OPENS: f32 = 9.0;
const CLOSES: f32 = 4.0;
const WAITS: f32 = 0.5;

#[derive(Resource, Default)]
pub struct Iris {
    /// 0 is closed; 1 shows the hero and what is within arm's reach.
    pub open: f32,
    rest: f32,
}

/// Points of a body, right and up from its feet: hidden is who hides at least two of them.
const BODY: [(f32, f32); 5] = [(0.0, 0.3), (0.0, 1.0), (0.0, 1.7), (-0.4, 1.1), (0.4, 1.1)];

pub fn turn(
    time: Res<Time>,
    rig: Res<ViewRig>,
    alarm: Res<Alarm>,
    mut iris: ResMut<Iris>,
    hero: Query<&Transform, With<Hero>>,
    walls: Query<(&Aabb, &GlobalTransform), With<Hides>>,
) {
    let Ok(hero) = hero.single() else {
        iris.open = 0.0;
        return;
    };
    let (feet, eye) = (hero.translation, rig.eye());
    let across = from_screen(Vec3::X);
    let mut hidden = [false; BODY.len()];
    for (bounds, place) in &walls {
        if place.translation().xz().distance(feet.xz()) > NEAR {
            continue;
        }
        let into = place.affine().inverse();
        let from = into.transform_point3(eye);
        for (hidden, (right, up)) in hidden.iter_mut().zip(BODY) {
            let to = into.transform_point3(feet + across * right + Vec3::Y * up);
            *hidden |= crosses(bounds, from, to);
        }
    }
    let dt = time.delta_secs();
    iris.rest = if hidden.iter().filter(|hidden| **hidden).count() > 1 {
        WAITS
    } else {
        (iris.rest - dt).max(0.0)
    };
    // Nobody has to be seen while it shows a place: the walls there stay whole.
    let wide = if alarm.rings() { WARY } else { 1.0 };
    let goal = if iris.rest > 0.0 {
        wide * (1.0 - rig.away())
    } else {
        0.0
    };
    let pace = if goal > iris.open { OPENS } else { CLOSES };
    iris.open += (goal - iris.open) * (1.0 - (-pace * dt).exp());
}

/// Whether the way from one point to another leads through a box.
fn crosses(bounds: &Aabb, from: Vec3, to: Vec3) -> bool {
    let way = to - from;
    let (a, b) = (
        (Vec3::from(bounds.min()) - from) / way,
        (Vec3::from(bounds.max()) - from) / way,
    );
    let first = a.min(b).max_element().max(0.0);
    let last = a.max(b).min_element().min(1.0);
    first < last
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_stands_on_the_way_is_crossed() {
        let wall = Aabb::from_min_max(Vec3::new(-4.0, 0.0, -0.5), Vec3::new(4.0, 5.0, 0.5));
        let eye = Vec3::new(0.0, 10.0, 11.0);
        let behind = |far: f32| crosses(&wall, eye, Vec3::new(0.3, 1.0, -far));
        assert!(behind(2.0) && behind(4.0));
        assert!(!behind(12.0), "it is seen over the wall");
        assert!(!crosses(&wall, eye, Vec3::new(0.3, 1.0, 3.0)), "before it");
        assert!(!crosses(&wall, eye, Vec3::new(9.0, 1.0, -2.0)), "beside it");
    }
}
