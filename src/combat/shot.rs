//! Things that fly: arrows, bolts, waves of a blade.

use super::attack::{Payload, Targets, Volley, touched};
use super::blow::Blow;
use super::shape::Shape;
use crate::dice::Dice;
use crate::world::{Ground, TALL};
use bevy::prelude::*;

/// Height at which things fly, above the ground.
const HEIGHT: f32 = 1.15;

#[derive(Component, Debug)]
pub struct Shot {
    pub load: Payload,
    pub volley: Volley,
    pub way: Vec2,
    /// Metres it still flies.
    left: f32,
    prey: Option<Entity>,
    /// Whom it has passed through already.
    hit: Vec<Entity>,
}

/// A shot has ended here; with a burst if it carries one.
#[derive(Message, Clone, Copy, Debug)]
pub struct Landed {
    pub at: Vec3,
    pub way: Vec2,
    pub burst: f32,
    pub load: Payload,
    /// It met a wall or the ground, not a body.
    pub missed: bool,
}

impl Shot {
    pub fn bundle(
        load: Payload,
        volley: Volley,
        from: Vec2,
        way: Vec2,
        prey: Option<Entity>,
        radius: f32,
    ) -> impl Bundle {
        let start = from + way * (radius + 0.25);
        (
            Self {
                load,
                volley,
                way,
                left: volley.range,
                prey,
                hit: Vec::new(),
            },
            // The first step puts it at its height above the ground.
            Transform::from_xyz(start.x, f32::NAN, start.y)
                .with_rotation(Quat::from_rotation_y(way.x.atan2(way.y))),
            Visibility::default(),
            DespawnOnExit(crate::GameState::Playing),
        )
    }
}

pub fn fly(
    mut commands: Commands,
    time: Res<Time>,
    ground: Res<Ground>,
    mut dice: ResMut<Dice>,
    mut blows: MessageWriter<Blow>,
    mut landed: MessageWriter<Landed>,
    mut shots: Query<(Entity, &mut Shot, &mut Transform), Without<super::Vitals>>,
    targets: Targets,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut shot, mut place) in &mut shots {
        let shot = &mut *shot;
        let from = place.translation.xz();
        let floor = ground.height(from);
        if place.translation.y.is_nan() {
            place.translation.y = floor + HEIGHT;
        }
        if shot.volley.seek > 0.0
            && let Some(prey) = shot.prey
            && let Ok((_, vitals, _, there)) = targets.get(prey)
            && !vitals.dead
        {
            let want = (there.translation.xz() - from).normalize_or(shot.way);
            let most = shot.volley.seek.to_radians() * dt;
            let turn = shot.way.angle_to(want).clamp(-most, most);
            shot.way = Vec2::from_angle(turn).rotate(shot.way);
            place.rotation = Quat::from_rotation_y(shot.way.x.atan2(shot.way.y));
        }
        let step = (shot.volley.speed * dt).min(shot.left);
        shot.left -= step;
        let mut to = from + shot.way * step;
        let wall = ground.first_hit(from, to, TALL);
        if let Some(wall) = wall {
            to = wall;
        }
        // The nearest first: a shot that ends in one body does not reach the next.
        let lane = Shape::Lane {
            length: from.distance(to),
            width: shot.volley.radius * 2.0,
        };
        let side = shot.load.side;
        let mut met: Vec<(Entity, Vec2)> =
            touched(&targets, &ground, side, lane, from, shot.way, false)
                .filter(|(body, _)| !shot.hit.contains(body))
                .collect();
        met.sort_by(|a, b| {
            let along = |at: Vec2| (at - from).dot(shot.way);
            along(a.1).total_cmp(&along(b.1))
        });
        let mut stopped = false;
        for (body, there) in met {
            shot.hit.push(body);
            blows.write(shot.load.blow(body, there, shot.way, &mut dice));
            if !shot.volley.pierce {
                to = there - shot.way * 0.3;
                stopped = true;
                break;
            }
        }
        // Follows the ground, but does not jump up every step.
        let height = ground.height(to) + HEIGHT;
        let y = place.translation.y;
        place.translation = Vec3::new(to.x, y + (height - y) * (dt * 9.0).min(1.0), to.y);
        if !stopped && wall.is_none() && shot.left > 0.0 {
            continue;
        }
        let burst = shot.volley.burst;
        if burst > 0.0 {
            let ring = Shape::Ring { radius: burst };
            for (body, there) in touched(&targets, &ground, side, ring, to, shot.way, false) {
                if !shot.hit.contains(&body) {
                    let away = (there - to).normalize_or(shot.way);
                    blows.write(shot.load.blow(body, there, away, &mut dice));
                }
            }
        }
        landed.write(Landed {
            at: place.translation,
            way: shot.way,
            burst,
            load: shot.load,
            missed: !stopped,
        });
        commands.entity(entity).despawn();
    }
}
