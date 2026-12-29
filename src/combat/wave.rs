//! Rings that run outwards along the ground: the toll of a bell, a wail. A ring hits whom
//! it passes at the moment it passes them; walls and pillars throw a shadow. And wards that
//! the singers lay on those beside them.

use super::attack::{Payload, Targets, touched};
use super::blow::{Blow, Vitals};
use super::shape::Shape;
use crate::dice::Dice;
use crate::world::Ground;
use bevy::prelude::*;

#[derive(Component, Debug)]
pub struct Wave {
    pub load: Payload,
    /// Where it ends, and how fast it runs there.
    pub range: f32,
    pub speed: f32,
    /// How far it has come.
    pub radius: f32,
    /// Whom it has struck: its push carries them along with it.
    struck: Vec<Entity>,
}

impl Wave {
    pub fn bundle(load: Payload, range: f32, speed: f32, at: Vec2) -> impl Bundle {
        (
            Self {
                load,
                range,
                speed,
                radius: 0.0,
                struck: Vec::new(),
            },
            Transform::from_xyz(at.x, 0.0, at.y),
            Visibility::default(),
            DespawnOnExit(crate::GameState::Playing),
        )
    }
}

pub fn spread(
    mut commands: Commands,
    time: Res<Time>,
    ground: Res<Ground>,
    mut dice: ResMut<Dice>,
    mut blows: MessageWriter<Blow>,
    mut waves: Query<(Entity, &mut Wave, &mut Transform), Without<Vitals>>,
    targets: Targets,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut wave, mut place) in &mut waves {
        let at = place.translation.xz();
        place.translation.y = ground.height(at);
        let last = wave.radius;
        wave.radius += wave.speed * dt;
        let now = Shape::Ring {
            radius: wave.radius,
        };
        let load = wave.load;
        for (body, there) in touched(&targets, &ground, load.side, now, at, Vec2::Y, true) {
            let far = there.distance(at);
            if far > last && far <= wave.radius && !wave.struck.contains(&body) {
                wave.struck.push(body);
                let away = (there - at).normalize_or(Vec2::Y);
                blows.write(load.blow(body, there, away, &mut dice));
            }
        }
        if wave.radius >= wave.range {
            commands.entity(entity).despawn();
        }
    }
}

/// Someone has been given a barrier: a share of their life.
#[derive(Message, Clone, Copy, Debug)]
pub struct Warded {
    pub to: Entity,
    pub share: f32,
}

pub fn ward(mut warded: MessageReader<Warded>, mut bodies: Query<&mut Vitals>) {
    for ward in warded.read() {
        if let Ok(mut vitals) = bodies.get_mut(ward.to)
            && !vitals.dead
        {
            vitals.barrier = vitals.barrier.max(vitals.most * ward.share);
        }
    }
}
