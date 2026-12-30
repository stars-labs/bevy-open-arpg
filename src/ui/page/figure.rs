//! The hero on their own page: the eye comes close, the hero turns to it and breathes, and
//! two lamps are lit that belong to nobody.

use super::Turned;
use crate::actor::{Body, Looks, Portrait};
use crate::hero::Hero;
use crate::ui::look::Form;
use crate::world::{FireMaterial, Ground, ViewRig, from_screen, lens};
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
        (Vec2::new(size.x / 2.0, 196.0), 236.0)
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

/// Somebody, or the flame of a lamp, that is not seen while the hero is looked at.
#[derive(Component)]
struct Aside;

type Others = (
    Or<(With<Looks>, With<MeshMaterial3d<FireMaterial>>)>,
    Without<Hero>,
    Without<Aside>,
);

/// Nobody stands beside the hero, and nothing burns before them: a lamp that stands there is
/// not drawn (`opened_on_page` in `assets/shaders/world.wgsl`).
fn step_aside(
    mut commands: Commands,
    rig: Res<ViewRig>,
    hero: Query<&Transform, With<Hero>>,
    mut others: Query<(Entity, &GlobalTransform, Has<Looks>, &mut Visibility), Others>,
) {
    let Ok(hero) = hero.single() else {
        return;
    };
    for (other, place, somebody, mut shown) in &mut others {
        let off = place.translation() - hero.translation;
        let before = off.dot(rig.back()) > 0.3 && off.length() < FAR;
        let beside = somebody && off.length() < ALONE;
        if (before || beside) && *shown != Visibility::Hidden {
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

/// Puts the eye where the hero fills the place that is kept free on the page.
fn look_close(
    form: Res<Form>,
    ground: Res<Ground>,
    mut rig: ResMut<ViewRig>,
    hero: Query<&Transform, (With<Hero>, With<Body>)>,
) {
    let Ok(hero) = hero.single() else {
        return;
    };
    let (middle, high) = stage(&form);
    let metres = TALL / high;
    let distance = metres * form.size.y / (2.0 * (lens(form.size.x / form.size.y) / 2.0).tan());
    let pitch = pitch_over(&ground, hero.translation, rig.back() * distance);
    let off = (form.size / 2.0 - middle) * metres;
    let focus = hero.translation
        + Vec3::Y * (TALL * 0.49 - off.y / pitch.to_radians().cos())
        + from_screen(Vec3::X) * off.x;
    rig.stay(Some((focus, distance, pitch)));
}

/// Degrees the eye looks down: over ground that rises towards it.
fn pitch_over(ground: &Ground, feet: Vec3, to_eye: Vec3) -> f32 {
    const POINTS: usize = 12;
    let steepest = (1..=POINTS)
        .map(|i| to_eye * (i as f32 / POINTS as f32))
        .map(|off| (ground.height((feet + off).xz()) - feet.y - 0.15) / off.length())
        .fold(0.0, f32::max);
    (steepest.atan().to_degrees() + 5.0).clamp(11.0, 45.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_eye_looks_over_ground_that_rises_towards_it() {
        let pitch = |rise: f32| {
            let ground = Ground::slope(rise);
            pitch_over(&ground, ground.place(Vec2::splat(4.0)), Vec3::Z * 6.0)
        };
        assert_eq!([pitch(-0.5), pitch(0.0)], [11.0; 2]);
        assert!(pitch(0.5) > 0.5f32.atan().to_degrees());
    }
}
