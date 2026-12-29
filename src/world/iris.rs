//! What stands between the eye and the hero, or the boss that fights them, opens like an
//! iris, as long as it hides them.

use super::view::{Rival, ViewRig, from_screen, rival};
use crate::foe::Alarm;
use crate::hero::Hero;
use bevy::camera::primitives::Aabb;
use bevy::prelude::*;

/// A piece of the world that is large enough to hide somebody.
#[derive(Component)]
pub struct Hides;

/// Metres it has to rise for that.
pub const HIGH: f32 = 1.9;
/// Farther from somebody nothing is in the way.
const NEAR: f32 = 16.0;
/// In a fight it opens wider, so that whoever comes near is seen as well.
const WARY: f32 = 1.45;
/// How fast it opens and closes, per second, and how long it waits before it closes.
const OPENS: f32 = 9.0;
const CLOSES: f32 = 4.0;
const WAITS: f32 = 0.5;

#[derive(Resource, Default)]
pub struct Iris {
    pub hero: Opening,
    pub boss: Opening,
}

#[derive(Default)]
pub struct Opening {
    /// Where the body stands that is seen through it.
    pub feet: Vec3,
    /// 0 is closed; 1 shows a hero and what is within arm's reach.
    pub open: f32,
    rest: f32,
}

/// Points of a hero's body, right and up from the feet: it is hidden once two of them are.
const BODY: [(f32, f32); 5] = [(0.0, 0.3), (0.0, 1.0), (0.0, 1.7), (-0.4, 1.1), (0.4, 1.1)];

pub fn turn(
    time: Res<Time>,
    rig: Res<ViewRig>,
    alarm: Res<Alarm>,
    mut iris: ResMut<Iris>,
    hero: Query<&Transform, With<Hero>>,
    foes: Query<Rival>,
    walls: Query<(&Aabb, &GlobalTransform), With<Hides>>,
) {
    let (dt, eye) = (time.delta_secs(), rig.eye());
    // Nobody has to be seen while the eye shows a place: the walls there stay whole.
    let here = 1.0 - rig.away();
    let wide = here * if alarm.rings() { WARY } else { 1.0 };
    let hero = hero.single().ok().map(|place| (place.translation, 1.0));
    iris.hero.follow(hero, wide, eye, &walls, dt);
    let boss = rival(&foes).map(|(place, looks)| (place.translation, looks.scale()));
    let wide = boss.map_or(0.0, |(_, scale)| scale * here);
    iris.boss.follow(boss, wide, eye, &walls, dt);
}

impl Opening {
    /// Goes on by a moment: with a body, its feet and its size, or with nobody.
    fn follow(
        &mut self,
        body: Option<(Vec3, f32)>,
        wide: f32,
        eye: Vec3,
        walls: &Query<(&Aabb, &GlobalTransform), With<Hides>>,
        dt: f32,
    ) {
        if let Some((feet, _)) = body {
            self.feet = feet;
        }
        self.rest = if body.is_some_and(|(feet, scale)| is_hidden(feet, scale, eye, walls)) {
            WAITS
        } else {
            (self.rest - dt).max(0.0)
        };
        let goal = if self.rest > 0.0 { wide } else { 0.0 };
        let pace = if goal > self.open { OPENS } else { CLOSES };
        self.open += (goal - self.open) * (1.0 - (-pace * dt).exp());
    }
}

fn is_hidden(
    feet: Vec3,
    scale: f32,
    eye: Vec3,
    walls: &Query<(&Aabb, &GlobalTransform), With<Hides>>,
) -> bool {
    let across = from_screen(Vec3::X);
    let mut hidden = [false; BODY.len()];
    for (bounds, place) in walls {
        if place.translation().xz().distance(feet.xz()) > NEAR {
            continue;
        }
        let into = place.affine().inverse();
        let from = into.transform_point3(eye);
        for (hidden, (right, up)) in hidden.iter_mut().zip(BODY) {
            let point = feet + (across * right + Vec3::Y * up) * scale;
            *hidden |= crosses(bounds, from, into.transform_point3(point));
        }
    }
    hidden.iter().filter(|hidden| **hidden).count() > 1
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
