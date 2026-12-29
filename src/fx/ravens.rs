//! Ravens sit where the dead lie. When the hero comes too close they all take off.

use super::Fx;
use crate::GameState;
use crate::chapter::ActiveChapter;
use crate::hero::Hero;
use crate::sound::Cue;
use crate::world::{Reached, place};
use bevy::prelude::*;

/// Metres at which the first one takes fright, and how far that spreads.
const SHY: f32 = 5.5;
const FLOCK: f32 = 9.0;
/// Metres from which they are there at all.
const SEEN: f32 = 34.0;
/// Seconds a bird is still seen after it took off, and beats of its wings in a second.
const GONE: f32 = 3.4;
const BEATS: f32 = 5.6;
const SIZE: f32 = 1.25;

/// A flock that settles as soon as there is ground.
#[derive(Component)]
pub struct Flock(Vec2);

#[derive(Component)]
pub struct Raven {
    sitting: Entity,
    flying: Entity,
    wings: [Entity; 2],
    /// Until it hops or pecks again, and what it does now.
    wait: f32,
    pecks: bool,
    clock: f32,
    /// Seconds until it takes off, and since then; it flies this way.
    flight: Option<(f32, Vec3)>,
}

pub fn expect(mut commands: Commands, chapter: Res<ActiveChapter>) {
    for anchor in place(chapter.0).anchors("ravens_") {
        commands.spawn((Flock(anchor.at()), DespawnOnExit(GameState::Playing)));
    }
}

/// Two of three places in the wilderness have a flock as well.
pub fn gather(mut fx: Fx, mut reached: MessageReader<Reached>) {
    for Reached(site) in reached.read() {
        if fx.motes.dice.chance(0.66) {
            let spot = site.at + fx.motes.dice.spot(site.radius() * 0.6);
            let flock = (Flock(spot), DespawnOnExit(GameState::Playing));
            fx.commands.spawn(flock);
        }
    }
}

pub fn settle(mut fx: Fx, hero: Query<&Transform, With<Hero>>, flocks: Query<(Entity, &Flock)>) {
    let Ok(hero) = hero.single() else { return };
    for (entity, Flock(at)) in &flocks {
        if !fx.ground.there(*at) || at.distance(hero.translation.xz()) > SEEN {
            continue;
        }
        fx.commands.entity(entity).despawn();
        for _ in 0..4 + fx.motes.dice.below(3) {
            let dice = &mut fx.motes.dice;
            let spot = fx.ground.free_near(*at + dice.spot(2.6), 0.2);
            let turn = Quat::from_rotation_y(dice.between(0.0, 6.3));
            let (wait, clock) = (dice.between(0.2, 4.0), dice.between(0.0, 1.0));
            let stand = Transform::from_translation(fx.ground.place(spot))
                .with_rotation(turn)
                .with_scale(Vec3::splat(SIZE * dice.between(0.9, 1.08)));
            let bird = fx
                .commands
                .spawn((
                    stand,
                    Visibility::default(),
                    DespawnOnExit(GameState::Playing),
                ))
                .id();
            let mut part = |piece: &str, at: Transform, on: Entity, sight: Visibility| {
                let looks = fx.workshop.piece(piece);
                fx.commands.spawn((looks, at, sight, ChildOf(on))).id()
            };
            let sitting = part("raven", Transform::default(), bird, Visibility::Inherited);
            let flying = part("raven_body", Transform::default(), bird, Visibility::Hidden);
            let wings = [1.0, -1.0].map(|side: f32| {
                let at = Transform::from_xyz(side * 0.04, 0.02, 0.04);
                part("raven_wing", at, flying, Visibility::Inherited)
            });
            fx.commands.entity(bird).insert(Raven {
                sitting,
                flying,
                wings,
                wait,
                pecks: false,
                clock,
                flight: None,
            });
        }
    }
}

pub fn live(
    time: Res<Time>,
    mut fx: Fx,
    mut cues: MessageWriter<Cue>,
    hero: Query<&Transform, (With<Hero>, Without<Raven>)>,
    mut birds: Query<(Entity, &mut Raven, &mut Transform)>,
    mut parts: Query<(&mut Transform, &mut Visibility), (Without<Raven>, Without<Hero>)>,
) {
    let Ok(hero) = hero.single() else { return };
    let dt = time.delta_secs();
    let shocked = birds
        .iter()
        .filter(|(_, bird, _)| bird.flight.is_none())
        .map(|(.., place)| place.translation)
        .find(|at| at.distance(hero.translation) < SHY);
    if let Some(at) = shocked {
        cues.write(Cue::at("ravens", at));
    }
    for (entity, mut bird, mut place) in &mut birds {
        bird.clock += dt;
        if let Some(from) = shocked
            && bird.flight.is_none()
            && place.translation.distance(from) < FLOCK
        {
            let away = (place.translation - hero.translation)
                .with_y(0.0)
                .normalize_or(Vec3::X);
            let dice = &mut fx.motes.dice;
            let aside = Quat::from_rotation_y(dice.between(-0.7, 0.7));
            let way = aside * away * dice.between(3.6, 5.4) + Vec3::Y * dice.between(2.6, 3.8);
            bird.flight = Some((-dice.between(0.0, 0.32), way));
        }
        if let Some((since, way)) = &mut bird.flight {
            let sat = *since < 0.0;
            *since += dt;
            if *since < 0.0 {
                continue;
            }
            let (since, way) = (*since, *way);
            if since > GONE {
                fx.commands.entity(entity).despawn();
                continue;
            }
            if sat {
                show(&mut parts, bird.sitting, Visibility::Hidden);
                show(&mut parts, bird.flying, Visibility::Inherited);
                fx.dust(place.translation, 0.3, 2);
            }
            // It pushes itself off, then gains speed with every beat.
            let speed = way * (0.45 + 0.55 * (since / 0.8).min(1.0));
            let beat = (since * BEATS * std::f32::consts::TAU).sin();
            place.translation += (speed + Vec3::Y * beat * 0.7) * dt;
            place.look_to(-way.with_y(way.y * 0.45), Vec3::Y);
            for (wing, side) in bird.wings.into_iter().zip([1.0, -1.0]) {
                if let Ok((mut wing, _)) = parts.get_mut(wing) {
                    // The second wing is the first one turned over.
                    let over = if side < 0.0 {
                        std::f32::consts::PI
                    } else {
                        0.0
                    };
                    let lift = side * (0.15 + 0.95 * beat);
                    wing.rotation = Quat::from_rotation_z(over + lift);
                }
            }
            continue;
        }
        // On the ground it hops about and pecks.
        bird.wait -= dt;
        if bird.wait <= 0.0 {
            let dice = &mut fx.motes.dice;
            (bird.wait, bird.clock) = (dice.between(1.2, 4.5), 0.0);
            bird.pecks = dice.chance(0.6);
            if !bird.pecks {
                place.rotate_y(dice.between(-1.4, 1.4));
            }
        }
        let t = bird.clock;
        let hop = if bird.pecks || t > 0.28 {
            0.0
        } else {
            (t / 0.28 * std::f32::consts::PI).sin()
        };
        if hop > 0.0 {
            let ahead = place.rotation * Vec3::Z * 0.55 * dt;
            place.translation = fx.ground.place((place.translation + ahead).xz());
        }
        let dip = if bird.pecks && t < 0.9 {
            (t / 0.9 * std::f32::consts::TAU * 1.5).sin().max(0.0)
        } else {
            0.0
        };
        if let Ok((mut body, _)) = parts.get_mut(bird.sitting) {
            body.translation.y = hop * 0.10;
            body.rotation = Quat::from_rotation_x(dip * 0.75);
        }
    }
}

fn show(
    parts: &mut Query<(&mut Transform, &mut Visibility), (Without<Raven>, Without<Hero>)>,
    part: Entity,
    sight: Visibility,
) {
    if let Ok((_, mut now)) = parts.get_mut(part) {
        *now = sight;
    }
}
