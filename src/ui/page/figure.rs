//! The hero on their own page: the eye comes close, the hero turns to it and breathes, and
//! two lamps are lit that belong to nobody.

use super::Turned;
use crate::actor::{Looks, Portrait, Rig};
use crate::hero::Hero;
use crate::ui::look::Form;
use crate::world::{Ground, ViewRig, from_screen, lens};
use crate::{GameState, Page};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Page::Hero), sit)
        .add_systems(OnExit(Page::Hero), rise)
        .add_systems(
            Update,
            (look_close, step_aside)
                .after(Turned)
                .run_if(in_state(GameState::Playing))
                .run_if(in_state(Page::Hero)),
        );
}

/// How tall a figure is thought to be, in metres.
const TALL: f32 = 1.95;

/// Where the hero stands on the page: the middle of the body, and how high it is drawn,
/// in pixels of the design.
pub fn stage(form: &Form) -> (Vec2, f32) {
    let size = form.size;
    if !form.touch {
        (Vec2::new(size.x / 2.0 - 316.0, size.y * 0.53), 600.0)
    } else if form.tall() {
        (Vec2::new(size.x / 2.0, 184.0), 212.0)
    } else {
        (Vec2::new(178.0, size.y * 0.56), 276.0)
    }
}

/// A lamp of the page.
#[derive(Component)]
struct Lamp;

fn sit(mut commands: Commands, rig: Res<ViewRig>, hero: Query<(Entity, &Transform), With<Hero>>) {
    let Ok((hero, place)) = hero.single() else {
        return;
    };
    let to_eye = rig.back();
    commands
        .entity(hero)
        .insert(Portrait(to_eye.x.atan2(to_eye.z) + 0.16));
    let right = from_screen(Vec3::X);
    let at = place.translation;
    // Warm from the upper left, a cold rim from the upper right behind.
    for (offset, colour, power, range) in [
        (
            to_eye * 2.6 - right * 1.9 + Vec3::Y * 2.7,
            Color::srgb(1.0, 0.72, 0.46),
            62_000.0,
            7.0,
        ),
        (
            -to_eye * 1.7 + right * 1.5 + Vec3::Y * 2.5,
            Color::srgb(0.46, 0.66, 1.0),
            90_000.0,
            6.0,
        ),
    ] {
        commands.spawn((
            Lamp,
            PointLight {
                color: colour,
                intensity: power,
                range,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(at + offset),
            DespawnOnExit(GameState::Playing),
        ));
    }
}

/// Metres around the hero in which nobody else is in the picture.
const ALONE: f32 = 5.5;
/// Farther away than this the eye never stands.
const FAR: f32 = 9.0;

/// Somebody who is not seen while the hero is looked at.
#[derive(Component)]
struct Aside;

type Others = (With<Looks>, Without<Hero>, Without<Aside>);

/// Nobody stands beside the hero or before them. The things of the world do that by
/// themselves (`src/world/cover.rs`).
fn step_aside(
    mut commands: Commands,
    rig: Res<ViewRig>,
    hero: Query<&Transform, With<Hero>>,
    mut others: Query<(Entity, &GlobalTransform, &mut Visibility), Others>,
) {
    let Ok(hero) = hero.single() else {
        return;
    };
    for (other, place, mut shown) in &mut others {
        let off = place.translation() - hero.translation;
        let before = off.dot(rig.back()) > 0.3 && off.length() < FAR;
        if (before || off.length() < ALONE) && *shown != Visibility::Hidden {
            *shown = Visibility::Hidden;
            commands.entity(other).insert(Aside);
        }
    }
}

fn rise(
    mut commands: Commands,
    mut rig: ResMut<ViewRig>,
    hero: Query<Entity, With<Hero>>,
    lamps: Query<Entity, With<Lamp>>,
    mut others: Query<(Entity, &mut Visibility), With<Aside>>,
) {
    rig.stay(None);
    for (other, mut shown) in &mut others {
        *shown = Visibility::Inherited;
        commands.entity(other).remove::<Aside>();
    }
    for hero in &hero {
        commands.entity(hero).remove::<Portrait>();
    }
    for lamp in &lamps {
        commands.entity(lamp).despawn();
    }
}

/// So far below the soles, as a share of the figure, the point of a weapon may reach: what is
/// written under the figure stays free.
const POINT: f32 = 0.02;

/// Puts the eye where the hero fills the place that is kept free on the page, with all that
/// they hold before their feet.
fn look_close(
    time: Res<Time<Real>>,
    form: Res<Form>,
    ground: Res<Ground>,
    mut rig: ResMut<ViewRig>,
    hero: Query<(&Transform, &Looks, &Rig), With<Hero>>,
    mut below: Local<f32>,
) {
    let Ok((hero, looks, figure)) = hero.single() else {
        return;
    };
    let (view, feet) = (View::of(&form), hero.translation);
    let pitch = view.pitch_over(&ground, feet);
    let blade = figure.blade(0, looks, hero);
    let point = blade.map_or(feet, |(_, point)| point);
    let now = (view.below(point, feet, pitch) - POINT).max(0.0);
    // It goes along with another weapon, but not with every breath.
    let quick = 1.0 - (-3.0 * time.delta_secs()).exp();
    *below += (now - *below) * if rig.nearness() > 0.0 { quick } else { 1.0 };
    let view = view.with_room(*below);
    rig.stay(Some((view.focus(feet, pitch), view.distance(), pitch)));
}

/// How the hero lies in the picture: its size, the middle of the body and how high they are
/// drawn, in pixels of the design.
#[derive(Clone, Copy)]
struct View {
    size: Vec2,
    middle: Vec2,
    high: f32,
}

impl View {
    fn of(form: &Form) -> Self {
        let (middle, high) = stage(form);
        let size = form.size;
        Self { size, middle, high }
    }

    /// So much smaller that this share of the figure has room below it, the head where it was.
    fn with_room(self, share: f32) -> Self {
        let high = self.high / (1.0 + share);
        let middle = self.middle - Vec2::Y * (self.high - high) / 2.0;
        Self {
            middle,
            high,
            ..self
        }
    }

    /// How many metres at the hero one pixel is.
    fn metres(&self) -> f32 {
        TALL / self.high
    }

    /// From how far the hero is seen as large as that.
    fn distance(&self) -> f32 {
        let half = lens(self.size.x / self.size.y) / 2.0;
        self.metres() * self.size.y / (2.0 * half.tan())
    }

    /// What lies in the middle of the picture then.
    fn focus(&self, feet: Vec3, pitch: f32) -> Vec3 {
        let off = (self.size / 2.0 - self.middle) * self.metres();
        let up = TALL * 0.49 - off.y / pitch.to_radians().cos();
        feet + Vec3::Y * up + from_screen(Vec3::X) * off.x
    }

    fn eye(&self, feet: Vec3, pitch: f32) -> Vec3 {
        let (sin, cos) = pitch.to_radians().sin_cos();
        self.focus(feet, pitch) + (from_screen(Vec3::Z) * cos + Vec3::Y * sin) * self.distance()
    }

    /// How far below the feet a point is drawn, as a share of the figure.
    fn below(&self, point: Vec3, feet: Vec3, pitch: f32) -> f32 {
        let (sin, cos) = pitch.to_radians().sin_cos();
        let back = from_screen(Vec3::Z);
        let (up, near) = (Vec3::Y * cos - back * sin, Vec3::Y * sin + back * cos);
        let far = self.distance();
        let high = |at: Vec3| {
            let off = at - self.focus(feet, pitch);
            off.dot(up) * far / (far - off.dot(near))
        };
        (high(feet) - high(point)) / TALL
    }

    /// Degrees the eye looks down: as few as let it see the feet over ground that rises towards
    /// it, and stand high enough to have ground before itself down to the edge of the picture.
    fn pitch_over(&self, ground: &Ground, feet: Vec3) -> f32 {
        const POINTS: usize = 12;
        /// Metres from the ground to the eye.
        const HIGH: f32 = 1.15;
        let clear = |pitch: &f32| {
            let eye = self.eye(feet, *pitch);
            let mut way = (1..=POINTS).map(|i| feet.lerp(eye, i as f32 / POINTS as f32));
            eye.y - ground.height(eye.xz()) > HIGH
                && way.all(|point| ground.height(point.xz()) < point.y + 0.15)
        };
        let mut all = (11..45).map(|pitch| pitch as f32);
        all.find(clear).unwrap_or(45.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::NEAR;

    #[test]
    fn the_ground_is_seen_down_to_the_edge_of_the_page() {
        for (size, touch) in [
            (Vec2::new(1280.0, 800.0), false),
            (Vec2::new(844.0, 390.0), true),
            (Vec2::new(390.0, 844.0), true),
        ] {
            let view = View::of(&Form::of(size, 1.0, touch));
            for rise in [-0.4, 0.0, 0.4] {
                let ground = Ground::slope(rise);
                let feet = ground.place(Vec2::splat(16.0));
                let pitch = view.pitch_over(&ground, feet);
                let half = lens(size.x / size.y) / 2.0;
                let low = pitch.to_radians() + half;
                let way = from_screen(Vec3::NEG_Z) * low.cos() - Vec3::Y * low.sin();
                let first = view.eye(feet, pitch) + way * NEAR / half.cos();
                let over = first.y - ground.height(first.xz());
                assert!(over > 0.0, "{size} {rise}: {over} at {pitch} degrees");
            }
        }
    }

    #[test]
    fn the_point_of_a_blade_before_the_feet_finds_room_on_the_page() {
        let view = View::of(&Form::of(Vec2::new(1280.0, 800.0), 1.0, false));
        let below = |view: &View, right: f32, up: f32, near: f32| {
            let point = from_screen(Vec3::new(right, 0.0, near)) + Vec3::Y * up;
            view.below(point, Vec3::ZERO, 11.0)
        };
        assert_eq!(below(&view, 0.0, 0.0, 0.0), 0.0);
        assert!(below(&view, 0.3, 0.4, 0.0) < -0.1);
        let deep = below(&view, 0.0, 0.0, 0.6);
        assert!(deep > 0.05, "{deep}");
        // Drawn smaller, the figure ends higher by as much as the point needs.
        let small = view.with_room(deep);
        let end = |view: &View, share: f32| view.middle.y + view.high * (0.5 + share);
        assert!((end(&small, below(&small, 0.0, 0.0, 0.6)) - end(&view, 0.0)).abs() < 12.0);
    }

    #[test]
    fn the_eye_looks_over_ground_that_rises_towards_it() {
        let view = View::of(&Form::of(Vec2::new(1280.0, 800.0), 1.0, false));
        let pitch = |rise: f32| {
            let ground = Ground::slope(rise);
            view.pitch_over(&ground, ground.place(Vec2::splat(16.0)))
        };
        assert_eq!([pitch(-0.4), pitch(0.0)], [11.0; 2]);
        assert!(pitch(0.4) > 14.0, "{}", pitch(0.4));
    }
}
