//! The eye of the player: where the camera stands and what is up on the screen.

use super::{Ground, Realm};
use crate::actor::Looks;
use crate::combat::Vitals;
use crate::foe::{Foe, Mind, Rank};
use crate::hero::Hero;
use crate::input::Intent;
use crate::settings::Settings;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// Direction the camera looks, seen from above: north-east.
const HEADING: Vec2 = Vec2::new(0.6402, -0.7682);
/// Metres to the hero and degrees it looks down, close by and far away.
const CLOSE: (f32, f32) = (10.5, 34.0);
const FAR: (f32, f32) = (18.5, 44.0);
/// Where it stands between the two before the player turns the wheel.
const USUAL: f32 = 0.5;
/// What one notch of the wheel does.
const NOTCH: f32 = 0.125;
/// Vertical field of view in degrees in a wide window and in an upright one, and how much
/// farther the eye stands from an upright one: there it has to see as much beside the hero.
const LENS: (f32, f32) = (34.0, 50.0);
const STEP_BACK: f32 = 1.45;
/// How far below the hero the middle of the picture lies, as a share of the way to the eye:
/// the lower edge belongs to the interface.
const SINK: (f32, f32) = (0.083, 0.13);
/// How fast the camera catches up with the hero, per second.
const CHASE: f32 = 7.0;

/// Before a boss both bodies stay on the stage, the part of the picture without bars and
/// buttons: so far it reaches from the middle to the sides, down and up, as shares of half
/// the picture.
const STAGE: (f32, f32, f32) = (0.80, 0.44, 0.64);
/// For that the eye stands back by a factor between these two and looks down by so many
/// degrees more; a boss counts as if it stood no farther away than this.
const AWE: (f32, f32) = (1.2, 1.8);
const STOOP: f32 = 3.0;
const REACH: f32 = 10.0;
/// How fast it gets there, per second.
const HEED: f32 = 2.0;
/// Metres from the feet of a hero to their heart, and from there to the crown of the head.
const HEART: f32 = 0.9;

/// How upright a window of this width by its height is, 0 to 1.
fn upright(shape: f32) -> f32 {
    ((1.5 - shape) / 1.0).clamp(0.0, 1.0)
}

/// Vertical field of view in radians in a window of this width by its height.
pub fn lens(shape: f32) -> f32 {
    LENS.0.lerp(LENS.1, upright(shape)).to_radians()
}

#[derive(Resource)]
pub struct ViewRig {
    /// The heart of the hero, and the point the camera looks at.
    hero: Vec3,
    focus: Vec3,
    /// Width of the window by its height.
    shape: f32,
    /// How far the eye leans towards a boss, and what it stands back for that, as a share of
    /// its usual distance.
    lean: Vec3,
    awe: f32,
    /// Where it stands between `CLOSE` and `FAR`, 0 to 1, and where the player wants it.
    zoom: f32,
    wanted: f32,
    /// A stand of its own, for pictures: metres, degrees, and how far above the heart of the
    /// hero it looks.
    posed: Option<(f32, f32, f32)>,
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
    /// The view with which a story begins: it lasts until the hero sets out.
    first: bool,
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
            hero: Vec3::ZERO,
            focus: Vec3::ZERO,
            shape: 16.0 / 9.0,
            lean: Vec3::ZERO,
            awe: 0.0,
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

    /// How far it has come close to the hero for their page, 0 to 1.
    pub fn nearness(&self) -> f32 {
        self.stay.as_ref().map_or(0.0, Stay::share)
    }

    /// How far it has turned away from the hero to show another place, 0 to 1.
    pub fn away(&self) -> f32 {
        let elsewhere = |glance: &&Glance| glance.at.distance(self.hero) > 3.0;
        self.glance
            .as_ref()
            .filter(elsewhere)
            .map_or(0.0, Glance::share)
    }

    /// Metres to the hero and degrees it looks down as long as there is no boss.
    fn usual(&self) -> (f32, f32) {
        (
            CLOSE.0.lerp(FAR.0, self.zoom) * 1.0f32.lerp(STEP_BACK, upright(self.shape)),
            CLOSE.1.lerp(FAR.1, self.zoom),
        )
    }

    /// Metres to what it looks at and degrees it looks down.
    fn reach(&self) -> (f32, f32) {
        if let Some((distance, pitch, _)) = self.posed {
            return (distance, pitch);
        }
        let (distance, pitch) = self.usual();
        let awe = (self.awe / (AWE.0 - 1.0)).min(1.0);
        (distance * (1.0 + self.awe), pitch + STOOP * awe)
    }

    /// A little below the hero, so that what comes from there is seen.
    fn below(&self) -> Vec3 {
        let sink = SINK.0.lerp(SINK.1, upright(self.shape));
        self.hero + self.back() * self.usual().0 * sink
    }

    /// What the eye looks at when nothing else calls it.
    fn heed(&self) -> Vec3 {
        if let Some((.., above)) = self.posed {
            return self.hero + Vec3::Y * above;
        }
        self.below() + self.lean
    }

    /// Where the eye has to look, and by which factor to stand back, to have the hero and a
    /// boss of this height on the stage.
    fn stage(&self, boss: Vec3, tall: f32) -> (Vec3, f32) {
        let feet = self.hero - Vec3::Y * HEART;
        let boss = feet + (boss - feet).clamp_length_max(REACH);
        let ends = [
            feet,
            self.hero + Vec3::Y * HEART,
            boss,
            boss + Vec3::Y * tall,
        ];
        let (usual, pitch) = self.usual();
        let pitch = pitch + STOOP;
        let half = (lens(self.shape) / 2.0).tan();
        let half = Vec2::new(half * self.shape, half);
        let room = Vec2::new(2.0 * STAGE.0, STAGE.1 + STAGE.2);
        let middle = Vec2::new(0.0, (STAGE.2 - STAGE.1) / 2.0);
        let right = from_screen(Vec3::X);
        let up = from_screen(Vec3::NEG_Z) / pitch.to_radians().sin();
        let (mut focus, mut back) = ((self.hero + boss) / 2.0, AWE.0);
        // Each round looks at the picture and moves the eye; it soon stands still.
        for _ in 0..8 {
            let eye = stand_at(focus, usual * back, pitch).to_matrix().inverse();
            let seen = ends.map(|end| {
                let place = eye.transform_point3(end);
                place.truncate() / (half * -place.z)
            });
            let low = seen.into_iter().fold(Vec2::MAX, Vec2::min);
            let high = seen.into_iter().fold(Vec2::MIN, Vec2::max);
            let off = ((low + high) / 2.0 - middle) * half * usual * back;
            focus += right * off.x + up * off.y;
            back = (back * ((high - low) / room).max_element()).clamp(AWE.0, AWE.1);
        }
        (focus, back)
    }

    /// The heart of the hero, wherever the eye looks.
    pub fn hero(&self) -> Vec3 {
        self.hero
    }

    /// Where the eye stands.
    pub fn eye(&self) -> Vec3 {
        self.stand().translation
    }

    /// Whether the player sees a body that stands there: nobody strikes from outside the
    /// picture. At its lower edge the interface hides what is there.
    pub fn shows(&self, feet: Vec3) -> bool {
        let (distance, pitch) = self.reach();
        let eye = stand_at(self.heed(), distance, pitch).to_matrix().inverse();
        let place = eye.transform_point3(feet + Vec3::Y * 0.9);
        let high = -place.z * (lens(self.shape) / 2.0).tan();
        let (x, y) = (place.x / (high * self.shape), place.y / high);
        place.z < 0.0 && x.abs() < 0.95 && y < 0.98 && y > -0.74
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
            first: false,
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
            glance.first = true;
        }
    }

    /// Whether a story is just beginning: nothing lies over the picture yet.
    pub fn opening(&self) -> bool {
        let first = self.glance.as_ref().filter(|glance| glance.first);
        first.is_some_and(|glance| glance.time < SWING + glance.hold)
    }

    /// Stands somewhere else than the player may go, and looks at this height above the feet.
    #[cfg(feature = "harness")]
    pub fn pose(&mut self, distance: f32, pitch: f32, height: Option<f32>) {
        self.posed = Some((distance, pitch, height.map_or(0.0, |height| height - HEART)));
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

    /// Goes on by a moment: towards the hero, and towards the boss that fights them: its feet
    /// and its height.
    fn follow(&mut self, hero: Vec3, boss: Option<(Vec3, f32)>, dt: f32) {
        self.hero = hero;
        let (lean, awe) = match boss {
            Some((boss, tall)) => {
                let (focus, back) = self.stage(boss, tall);
                (focus - self.below(), back - 1.0)
            }
            None => (Vec3::ZERO, 0.0),
        };
        if self.settled {
            let share = 1.0 - (-HEED * dt).exp();
            self.lean = self.lean.lerp(lean, share);
            self.awe = self.awe.lerp(awe, share);
            let share = 1.0 - (-CHASE * dt).exp();
            self.zoom = self.zoom.lerp(self.wanted, share);
            self.focus = self.focus.lerp(self.heed(), share);
        } else {
            (self.lean, self.awe) = (lean, awe);
            self.zoom = self.wanted;
            self.focus = self.heed();
            self.settled = true;
        }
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
        stand_at(focus, distance, pitch)
    }
}

/// The eye that looks at a point from so many metres and degrees.
fn stand_at(focus: Vec3, distance: f32, pitch: f32) -> Transform {
    let (sin, cos) = pitch.to_radians().sin_cos();
    let back = Vec3::new(-HEADING.x * cos, sin, -HEADING.y * cos) * distance;
    Transform::from_translation(focus + back).looking_at(focus, Vec3::Y)
}

/// Turns a direction on the screen (x right, z down) into one in the world.
pub fn from_screen(axis: Vec3) -> Vec3 {
    let up = Vec3::new(HEADING.x, 0.0, HEADING.y);
    let right = Vec3::new(-HEADING.y, 0.0, HEADING.x);
    right * axis.x - up * axis.z
}

/// Whoever could be the boss that fights the hero.
pub type Rival = (
    &'static Foe,
    &'static Vitals,
    &'static Mind,
    &'static Transform,
    &'static Looks,
);

/// The boss that fights the hero.
pub fn rival<'a>(
    foes: &'a Query<Rival, impl bevy::ecs::query::QueryFilter>,
) -> Option<(&'a Transform, &'a Looks)> {
    let mut foes = foes.iter();
    foes.find(|(foe, own, mind, ..)| foe.rank == Rank::Boss && !own.dead && mind.fights())
        .map(|(.., place, looks)| (place, looks))
}

/// Behind the painting before a chapter the view rests where the hero will come: the graphics
/// card learns to draw the land as it is put up, not all of it in the first picture.
pub fn await_hero(
    realm: Res<Realm>,
    ground: Res<Ground>,
    mut rig: ResMut<ViewRig>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
) {
    rig.jump();
    rig.follow(ground.place(realm.arrival) + Vec3::Y * HEART, None, 0.0);
    **camera = rig.stand();
}

/// Runs without a camera too: what the picture shows is part of the rules.
pub fn follow_hero(
    time: Res<Time>,
    settings: Res<Settings>,
    intent: Res<Intent>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut rig: ResMut<ViewRig>,
    hero: Query<&Transform, (With<Hero>, Without<Camera3d>)>,
    foes: Query<Rival, Without<Camera3d>>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok(hero) = hero.single() else {
        return;
    };
    let dt = time.delta_secs();
    if let Ok(window) = windows.single() {
        rig.shape = window.width() / window.height().max(1.0);
    }
    rig.wanted = (rig.wanted - intent.zoom * NOTCH).clamp(0.0, 1.0);
    let boss = rival(&foes).map(|(place, looks)| (place.translation, looks.tall()));
    rig.follow(hero.translation + Vec3::Y * HEART, boss, dt);
    let sets_out = intent.walk != Vec2::ZERO || intent.main.new;
    if let Some(glance) = &mut rig.glance {
        glance.time += dt;
        if glance.first && sets_out {
            glance.time = glance.time.max(SWING + glance.hold);
        }
        if glance.time > 2.0 * SWING + glance.hold {
            rig.glance = None;
        }
    }
    if let Some(stay) = &mut rig.stay {
        let way = if stay.ends { -1.0 } else { 1.0 };
        stay.spent = (stay.spent + way * dt / NEARING).clamp(0.0, 1.0);
        if stay.ends && stay.spent == 0.0 {
            rig.stay = None;
        }
    }
    let tremble = rig.tremble(dt);
    if let Ok(mut camera) = camera.single_mut() {
        *camera = rig.stand();
        camera.translation += tremble * settings.shaking;
    }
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

    /// The eye in a window of this shape once it has come to rest, with a boss somewhere.
    fn at_rest(shape: f32, boss: Option<(Vec3, f32)>) -> ViewRig {
        let mut rig = ViewRig { shape, ..default() };
        rig.follow(Vec3::Y * HEART, boss, 0.1);
        rig
    }

    /// Where a point lies in the picture: right and up, -1 to 1.
    fn seen(rig: &ViewRig, at: Vec3) -> Vec2 {
        let place = rig.stand().to_matrix().inverse().transform_point3(at);
        let high = -place.z * (lens(rig.shape) / 2.0).tan();
        Vec2::new(place.x / (high * rig.shape), place.y / high)
    }

    #[test]
    fn the_hero_stands_a_little_above_the_middle_of_the_picture() {
        for shape in [16.0 / 9.0, 4.0 / 3.0, 0.46] {
            let hero = seen(&at_rest(shape, None), Vec3::Y * 0.9);
            assert!(hero.x.abs() < 1e-3, "{hero}");
            assert!((0.08..0.25).contains(&hero.y), "{hero} at {shape}");
        }
    }

    #[test]
    fn an_upright_window_shows_enough_beside_the_hero() {
        let right = from_screen(Vec3::X);
        for shape in [16.0 / 9.0, 4.0 / 3.0, 0.75, 0.46] {
            let edge = seen(&at_rest(shape, None), right * 4.2 + Vec3::Y * 0.9);
            assert!(edge.x < 1.0, "{edge} at {shape}");
        }
    }

    #[test]
    fn only_what_is_in_the_picture_is_shown() {
        let rig = at_rest(16.0 / 9.0, None);
        let (right, up) = (from_screen(Vec3::X), from_screen(Vec3::NEG_Z));
        assert!(rig.shows(Vec3::ZERO) && rig.shows(right * 6.5) && rig.shows(up * 9.0));
        assert!(rig.shows(up * -3.0));
        assert!(!rig.shows(right * 10.0) && !rig.shows(up * -6.5) && !rig.shows(up * 24.0));
    }

    #[test]
    fn hero_and_boss_stand_where_no_bar_and_no_button_is() {
        const TALL: f32 = 3.4;
        for shape in [16.0 / 9.0, 4.0 / 3.0, 0.46] {
            for (turn, far) in (0..12).flat_map(|turn| [1.5, 5.0, 9.0].map(|far| (turn, far))) {
                let turn = turn as f32 * std::f32::consts::TAU / 12.0;
                let boss = Quat::from_rotation_y(turn) * Vec3::X * far;
                let rig = at_rest(shape, Some((boss, TALL)));
                let ends = [Vec3::ZERO, Vec3::Y * 1.8, boss, boss + Vec3::Y * TALL];
                for end in ends.map(|end| seen(&rig, end)) {
                    let inside = end.x.abs() < STAGE.0 + 0.04
                        && end.y > -STAGE.1 - 0.04
                        && end.y < STAGE.2 + 0.04;
                    assert!(inside, "{end} in {shape}, boss at {boss}");
                }
                assert!(rig.shows(boss), "{boss}");
            }
        }
    }
}
