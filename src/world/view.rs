//! The eye of the player: where the camera stands and what is up on the screen.

use crate::hero::Hero;
use crate::input::Intent;
use crate::settings::Settings;
use bevy::prelude::*;

/// Direction the camera looks, seen from above: north-east.
const HEADING: Vec2 = Vec2::new(0.6402, -0.7682);
/// Metres to the hero and degrees it looks down, close by and far away.
const CLOSE: (f32, f32) = (10.5, 34.0);
const FAR: (f32, f32) = (18.5, 44.0);
/// Where it stands between the two before the player turns the wheel.
const USUAL: f32 = 0.5;
/// What one notch of the wheel does.
const NOTCH: f32 = 0.125;
/// Vertical field of view in degrees.
pub const LENS: f32 = 34.0;
/// How fast the camera catches up with the hero, per second.
const CHASE: f32 = 7.0;

#[derive(Resource)]
pub struct ViewRig {
    /// The point the camera looks at.
    focus: Vec3,
    /// Where it stands between `CLOSE` and `FAR`, 0 to 1, and where the player wants it.
    zoom: f32,
    wanted: f32,
    /// A stand of its own, for pictures.
    posed: Option<(f32, f32)>,
    settled: bool,
    glance: Option<Glance>,
    stay: Option<Stay>,
    /// How hard the picture shakes, 0 to 1, and the clock of the shaking.
    tremor: f32,
    clock: f32,
}

/// A look at something that matters: the eye goes there, stays, and comes back.
struct Glance {
    at: Vec3,
    distance: f32,
    pitch: f32,
    hold: f32,
    time: f32,
}

/// Seconds the eye takes to go there, and to come back.
const SWING: f32 = 1.1;

/// A look that lasts until it is ended: the hero on their page.
struct Stay {
    at: Vec3,
    distance: f32,
    pitch: f32,
    /// How much of the way there the eye has spent, 0 to 1.
    spent: f32,
    ends: bool,
}

impl Stay {
    /// How far the eye has come there, 0 to 1.
    fn share(&self) -> f32 {
        self.spent * self.spent * (3.0 - 2.0 * self.spent)
    }
}

/// Seconds the eye takes to come close, and to leave again.
const NEARING: f32 = 0.4;

impl Glance {
    /// How far the eye has come, 0 to 1.
    fn share(&self) -> f32 {
        let back = 2.0 * SWING + self.hold - self.time;
        let t = (self.time.min(back) / SWING).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

impl Default for ViewRig {
    fn default() -> Self {
        Self {
            focus: Vec3::ZERO,
            zoom: USUAL,
            wanted: USUAL,
            posed: None,
            settled: false,
            glance: None,
            stay: None,
            tremor: 0.0,
            clock: 0.0,
        }
    }
}

impl ViewRig {
    /// Metres from the eye to what it looks at.
    pub fn distance(&self) -> f32 {
        let mut distance = self.reach().0;
        if let Some(glance) = &self.glance {
            distance = distance.lerp(glance.distance, glance.share());
        }
        if let Some(stay) = &self.stay {
            distance = distance.lerp(stay.distance, stay.share());
        }
        distance
    }

    /// How far it has turned away from the hero to show another place, 0 to 1.
    pub fn away(&self) -> f32 {
        let elsewhere = |glance: &&Glance| glance.at.distance(self.focus) > 3.0;
        self.glance
            .as_ref()
            .filter(elsewhere)
            .map_or(0.0, Glance::share)
    }

    /// Metres to the hero and degrees it looks down.
    fn reach(&self) -> (f32, f32) {
        self.posed.unwrap_or((
            CLOSE.0.lerp(FAR.0, self.zoom),
            CLOSE.1.lerp(FAR.1, self.zoom),
        ))
    }

    /// The next frame starts at the hero instead of gliding there.
    pub fn jump(&mut self) {
        self.settled = false;
        self.glance = None;
        self.stay = None;
    }

    /// Looks at a point from so many metres and degrees until it is told `None`.
    pub fn stay(&mut self, stand: Option<(Vec3, f32, f32)>) {
        let Some((at, distance, pitch)) = stand else {
            if let Some(stay) = &mut self.stay {
                stay.ends = true;
            }
            return;
        };
        let spent = self.stay.as_ref().map_or(0.0, |stay| stay.spent);
        self.stay = Some(Stay {
            at,
            distance,
            pitch,
            spent,
            ends: false,
        });
    }

    /// Shows a place for some seconds.
    pub fn glance(&mut self, at: Vec3, distance: f32, pitch: f32, hold: f32) {
        self.glance = Some(Glance {
            at,
            distance,
            pitch,
            hold,
            time: 0.0,
        });
    }

    /// Comes back to the hero before the time is up, if it is still away at that place.
    pub fn look_back(&mut self, from: Vec3) {
        if let Some(glance) = self.glance.as_mut().filter(|glance| glance.at == from) {
            let back = SWING * 2.0 + glance.hold - glance.time.min(SWING);
            glance.time = glance.time.max(back);
        }
    }

    /// Begins close to something; then the eye rises to its place.
    pub fn open(&mut self, at: Vec3, distance: f32, pitch: f32, hold: f32) {
        self.jump();
        self.glance(at, distance, pitch, hold);
        if let Some(glance) = &mut self.glance {
            glance.time = SWING;
        }
    }

    /// Stands somewhere else than the player may go.
    #[cfg(feature = "harness")]
    pub fn pose(&mut self, distance: f32, pitch: f32) {
        self.posed = Some((distance, pitch));
    }

    /// Level direction from the hero to the eye.
    pub fn back(&self) -> Vec3 {
        Vec3::new(-HEADING.x, 0.0, -HEADING.y)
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
        let mut focus = self.focus;
        let distance = self.distance();
        let mut pitch = self.reach().1;
        if let Some(glance) = &self.glance {
            let share = glance.share();
            focus = focus.lerp(glance.at, share);
            pitch = pitch.lerp(glance.pitch, share);
        }
        if let Some(stay) = &self.stay {
            focus = focus.lerp(stay.at, stay.share());
            pitch = pitch.lerp(stay.pitch, stay.share());
        }
        let (sin, cos) = pitch.to_radians().sin_cos();
        let back = Vec3::new(-HEADING.x * cos, sin, -HEADING.y * cos) * distance;
        Transform::from_translation(focus + back).looking_at(focus, Vec3::Y)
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
    settings: Res<Settings>,
    intent: Res<Intent>,
    mut rig: ResMut<ViewRig>,
    hero: Query<&Transform, (With<Hero>, Without<Camera3d>)>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
) {
    let (Ok(hero), Ok(mut camera)) = (hero.single(), camera.single_mut()) else {
        return;
    };
    let goal = hero.translation + Vec3::Y * 0.9;
    rig.wanted = (rig.wanted - intent.zoom * NOTCH).clamp(0.0, 1.0);
    if rig.settled {
        let share = 1.0 - (-CHASE * time.delta_secs()).exp();
        rig.focus = rig.focus.lerp(goal, share);
        rig.zoom = rig.zoom.lerp(rig.wanted, share);
    } else {
        rig.focus = goal;
        rig.zoom = rig.wanted;
        rig.settled = true;
    }
    if let Some(glance) = &mut rig.glance {
        glance.time += time.delta_secs();
        if glance.time > 2.0 * SWING + glance.hold {
            rig.glance = None;
        }
    }
    if let Some(stay) = &mut rig.stay {
        let way = if stay.ends { -1.0 } else { 1.0 };
        stay.spent = (stay.spent + way * time.delta_secs() / NEARING).clamp(0.0, 1.0);
        if stay.ends && stay.spent == 0.0 {
            rig.stay = None;
        }
    }
    let tremble = rig.tremble(time.delta_secs());
    *camera = rig.stand();
    camera.translation += tremble * settings.shaking;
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
    fn a_glance_goes_there_and_comes_back() {
        let mut rig = ViewRig::default();
        let home = rig.stand();
        rig.glance(Vec3::new(10.0, 0.0, 0.0), 25.0, 30.0, 2.0);
        assert_eq!(rig.stand(), home);
        rig.glance.as_mut().unwrap().time = SWING + 1.0;
        assert!(rig.stand().translation.distance(home.translation) > 8.0);
        rig.glance.as_mut().unwrap().time = 2.0 * SWING + 2.0;
        assert!(rig.stand().translation.distance(home.translation) < 1e-3);
    }

    #[test]
    fn a_look_that_stays_ends_when_it_is_told_to() {
        let mut rig = ViewRig::default();
        let home = rig.stand();
        rig.stay(Some((Vec3::Y, 4.0, 10.0)));
        assert_eq!(rig.stand(), home);
        rig.stay.as_mut().unwrap().spent = 1.0;
        rig.stay(Some((Vec3::Y, 4.5, 10.0)));
        assert!((rig.stand().translation.distance(Vec3::Y) - 4.5).abs() < 1e-3);
        rig.stay(None);
        assert!(rig.stay.as_ref().unwrap().ends);
    }

    #[test]
    fn the_hero_is_in_the_middle_of_the_picture() {
        let stand = ViewRig::default().stand();
        let to_hero = (Vec3::ZERO - stand.translation).normalize();
        assert!(to_hero.dot(stand.forward().as_vec3()) > 0.9999);
        assert!((stand.translation.length() - ViewRig::default().distance()).abs() < 1e-3);
    }
}
