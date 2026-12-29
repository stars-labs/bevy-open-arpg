//! Places where something is about to fall, and ground that stays harmful.

use super::attack::{Blast, Payload, Targets, touched};
use super::blow::Blow;
use super::shape::Shape;
use crate::dice::Dice;
use crate::world::Ground;
use bevy::prelude::*;

/// Seconds between the wounds that harmful ground gives.
const BEAT: f32 = 0.5;

#[derive(Component, Debug)]
pub struct Zone {
    pub load: Payload,
    pub radius: f32,
    /// Seconds before it is marked, from the marking to the blow, and since then.
    wait: f32,
    pub delay: f32,
    pub time: f32,
    pub stay: f32,
    fallen: bool,
    next: f32,
}

/// A blast has fallen.
#[derive(Message, Clone, Copy, Debug)]
pub struct Fallen {
    pub at: Vec3,
    pub radius: f32,
    pub stay: f32,
    pub load: Payload,
}

impl Zone {
    pub fn bundle(load: Payload, blast: Blast, at: Vec2, index: u32) -> impl Bundle {
        (
            Self {
                load,
                radius: blast.radius,
                wait: blast.every * index as f32,
                delay: blast.delay,
                time: 0.0,
                stay: blast.stay,
                fallen: false,
                next: BEAT,
            },
            Transform::from_xyz(at.x, 0.0, at.y),
            Visibility::default(),
            DespawnOnExit(crate::GameState::Playing),
        )
    }

    /// Ground that a blow has left harmful.
    pub fn lingering(load: Payload, radius: f32, stay: f32, at: Vec2) -> impl Bundle {
        (
            Self {
                load,
                radius,
                wait: 0.0,
                delay: 0.0,
                time: 0.0,
                stay,
                fallen: true,
                next: BEAT,
            },
            Transform::from_xyz(at.x, 0.0, at.y),
            Visibility::default(),
            DespawnOnExit(crate::GameState::Playing),
        )
    }

    /// Seconds until the blow.
    pub fn until(&self) -> f32 {
        if self.fallen {
            0.0
        } else {
            self.wait.max(0.0) + self.delay - self.time
        }
    }

    /// Whether it can be seen coming, and how near the blow is, 0 to 1.
    pub fn nearing(&self) -> Option<f32> {
        (self.wait <= 0.0 && !self.fallen).then(|| (self.time / self.delay.max(1e-3)).min(1.0))
    }
}

pub fn fall(
    mut commands: Commands,
    time: Res<Time>,
    ground: Res<Ground>,
    mut dice: ResMut<Dice>,
    mut blows: MessageWriter<Blow>,
    mut fallen: MessageWriter<Fallen>,
    mut zones: Query<(Entity, &mut Zone, &mut Transform), Without<super::Vitals>>,
    targets: Targets,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut zone, mut place) in &mut zones {
        let at = place.translation.xz();
        place.translation.y = ground.height(at);
        if zone.wait > 0.0 {
            zone.wait -= dt;
            continue;
        }
        zone.time += dt;
        let ring = Shape::Ring {
            radius: zone.radius,
        };
        let hit = |load: Payload, blows: &mut MessageWriter<Blow>, dice: &mut Dice| {
            for (body, there) in touched(&targets, &ground, load.side, ring, at, Vec2::Y, true) {
                let away = (there - at).normalize_or(Vec2::Y);
                blows.write(load.blow(body, there, away, dice));
            }
        };
        if !zone.fallen {
            if zone.time < zone.delay {
                continue;
            }
            zone.fallen = true;
            zone.time = 0.0;
            hit(zone.load, &mut blows, &mut dice);
            fallen.write(Fallen {
                at: place.translation,
                radius: zone.radius,
                stay: zone.stay,
                load: zone.load,
            });
        }
        if zone.time >= zone.next {
            zone.next += BEAT;
            let mut load = zone.load;
            load.damage *= 0.22;
            load.push = 0.0;
            load.shake = 0.0;
            hit(load, &mut blows, &mut dice);
        }
        if zone.time >= zone.stay {
            commands.entity(entity).despawn();
        }
    }
}
