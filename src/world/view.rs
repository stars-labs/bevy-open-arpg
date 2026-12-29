//! The eye of the player: where the camera stands and what is up on the screen.

use crate::hero::Hero;
use bevy::prelude::*;

/// Direction the camera looks, seen from above: north-east.
const HEADING: Vec2 = Vec2::new(0.6402, -0.7682);
/// Degrees it looks down.
const PITCH: f32 = 42.0;
const DISTANCE: f32 = 19.5;
/// Vertical field of view in degrees.
pub const LENS: f32 = 34.0;
/// How fast the camera catches up with the hero, per second.
const CHASE: f32 = 7.0;

#[derive(Resource)]
pub struct ViewRig {
    /// The point the camera looks at.
    focus: Vec3,
    distance: f32,
    pitch: f32,
    settled: bool,
    /// How hard the picture shakes, 0 to 1, and the clock of the shaking.
    tremor: f32,
    clock: f32,
}

impl Default for ViewRig {
    fn default() -> Self {
        Self {
            focus: Vec3::ZERO,
            distance: DISTANCE,
            pitch: PITCH,
            settled: false,
            tremor: 0.0,
            clock: 0.0,
        }
    }
}

impl ViewRig {
    pub fn distance(&self) -> f32 {
        self.distance
    }

    /// The next frame starts at the hero instead of gliding there.
    pub fn jump(&mut self) {
        self.settled = false;
    }

    /// Steps closer or farther away.
    pub fn step_to(&mut self, distance: f32, pitch: f32) {
        self.distance = distance;
        self.pitch = pitch;
    }

    /// Something heavy has happened at a place; far away it is felt less.
    pub fn shake(&mut self, at: Vec3, power: f32) {
        let near = 1.0 - (at.distance(self.focus) / 18.0).min(1.0);
        self.tremor = (self.tremor + power * near).min(1.0);
    }

    /// Lets the shaking die away; says how far the eye is off its place.
    fn tremble(&mut self, dt: f32) -> Vec3 {
        self.clock += dt;
        self.tremor = (self.tremor - 1.9 * dt).max(0.0);
        let t = self.clock * 23.0;
        let wave = |phase: f32| (t + phase).sin() * 0.6 + (t * 1.73 + phase * 2.1).sin() * 0.4;
        Vec3::new(wave(0.0), wave(1.9) * 0.7, wave(4.1)) * self.tremor * self.tremor * 0.42
    }

    fn stand(&self) -> Transform {
        let (sin, cos) = self.pitch.to_radians().sin_cos();
        let back = Vec3::new(-HEADING.x * cos, sin, -HEADING.y * cos) * self.distance;
        Transform::from_translation(self.focus + back).looking_at(self.focus, Vec3::Y)
    }
}

/// Turns a direction on the screen (x right, z down) into one in the world.
pub fn from_screen(axis: Vec3) -> Vec3 {
    let up = Vec3::new(HEADING.x, 0.0, HEADING.y);
    let right = Vec3::new(-HEADING.y, 0.0, HEADING.x);
    right * axis.x - up * axis.z
}

pub fn follow_hero(
    time: Res<Time>,
    mut rig: ResMut<ViewRig>,
    hero: Query<&Transform, (With<Hero>, Without<Camera3d>)>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
) {
    let (Ok(hero), Ok(mut camera)) = (hero.single(), camera.single_mut()) else {
        return;
    };
    let goal = hero.translation + Vec3::Y * 0.9;
    if rig.settled {
        let share = 1.0 - (-CHASE * time.delta_secs()).exp();
        rig.focus = rig.focus.lerp(goal, share);
    } else {
        rig.focus = goal;
        rig.settled = true;
    }
    let tremble = rig.tremble(time.delta_secs());
    *camera = rig.stand();
    camera.translation += tremble;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_on_the_screen_leads_away_from_the_camera() {
        let stand = ViewRig::default().stand();
        let forward = stand.forward().as_vec3();
        let up = from_screen(Vec3::NEG_Z);
        let right = from_screen(Vec3::X);
        assert!(up.dot(Vec3::new(forward.x, 0.0, forward.z).normalize()) > 0.999);
        assert!(right.dot(stand.right().as_vec3()) > 0.999);
    }

    #[test]
    fn the_hero_is_in_the_middle_of_the_picture() {
        let stand = ViewRig::default().stand();
        let to_hero = (Vec3::ZERO - stand.translation).normalize();
        assert!(to_hero.dot(stand.forward().as_vec3()) > 0.9999);
        assert!((stand.translation.length() - DISTANCE).abs() < 1e-3);
    }
}
