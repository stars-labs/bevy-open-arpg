//! Walking bodies. Whoever steers sets `wish`; the ground and the other bodies
//! decide where it ends.

use crate::running;
use crate::world::Ground;
use bevy::prelude::*;

/// Bodies move here; steering runs before, whatever needs the new places after.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BodySet;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (walk, make_room, stand)
            .chain()
            .in_set(BodySet)
            .run_if(running),
    );
}

#[derive(Component, Debug, Clone)]
pub struct Body {
    pub radius: f32,
    /// How hard it is to push aside.
    pub weight: f32,
    /// Where it wants to go, metres per second.
    pub wish: Vec2,
    /// Thrown by a blow, metres per second; dies away.
    pub shove: Vec2,
    /// Metres that blows can carry it until it takes a step of its own.
    pub slip: f32,
    /// Metres that they have carried it.
    pub(super) slipped: f32,
    /// How fast it went on its own legs.
    pub velocity: Vec2,
    /// Metres above the ground: leaping or floating. Low things do not stop it then.
    pub lift: f32,
    /// Is somewhere else in the next moment.
    pub jump: Option<Vec2>,
    /// Direction it looks, radians about the vertical; 0 looks to +z.
    pub facing: f32,
    /// Direction it wants to look.
    pub look: f32,
    /// Radians per second it turns.
    pub turning: f32,
    /// Bodies that do not stand in each other's way: the dead, ghosts, a dash.
    pub solid: bool,
}

impl Body {
    pub fn new(radius: f32, weight: f32) -> Self {
        Self {
            radius,
            weight,
            wish: Vec2::ZERO,
            shove: Vec2::ZERO,
            slip: f32::INFINITY,
            slipped: 0.0,
            lift: 0.0,
            jump: None,
            velocity: Vec2::ZERO,
            facing: 0.0,
            look: 0.0,
            turning: 12.0,
            solid: true,
        }
    }

    pub fn look_along(&mut self, way: Vec2) {
        if way.length_squared() > 1e-6 {
            self.look = way.x.atan2(way.y);
        }
    }

    pub fn way(&self) -> Vec2 {
        Vec2::new(self.facing.sin(), self.facing.cos())
    }
}

fn walk(time: Res<Time>, ground: Res<Ground>, mut bodies: Query<(&mut Body, &mut Transform)>) {
    let dt = time.delta_secs().min(0.05);
    if dt <= 0.0 {
        return;
    }
    for (mut body, mut place) in &mut bodies {
        let from = body.jump.take().unwrap_or(place.translation.xz());
        let mut to = from;
        if body.lift > 0.3 {
            // Over the low things, not through the walls.
            if ground.sees(from, from + body.wish * dt * 2.0) {
                to += body.wish * dt;
            }
        } else if body.wish.length_squared() > 1e-6 {
            to = ground.walk(from, body.wish * dt, body.radius);
        }
        body.velocity = (to - from) / dt;
        if body.wish.length_squared() > 1e-6 {
            body.slipped = 0.0;
        }
        if body.shove.length_squared() > 0.01 {
            let before = to;
            let left = (1.0 - body.slipped / body.slip).max(0.0);
            to = ground.walk(to, body.shove * dt * left, body.radius);
            body.slipped += to.distance(before);
            body.shove *= (-7.0 * dt).exp();
        } else {
            body.shove = Vec2::ZERO;
        }
        place.translation.x = to.x;
        place.translation.z = to.y;
        let turn = (body.look - body.facing + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let most = body.turning * dt;
        body.facing += turn.clamp(-most, most);
    }
}

/// Bodies push each other apart, the lighter one more.
fn make_room(ground: Res<Ground>, mut bodies: Query<(Entity, &Body, &mut Transform)>) {
    let mut row: Vec<(Entity, Vec2, f32, f32)> = bodies
        .iter()
        .filter(|(_, body, _)| body.solid)
        .map(|(entity, body, place)| (entity, place.translation.xz(), body.radius, body.weight))
        .collect();
    row.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
    let widest = row.iter().fold(0.0f32, |most, body| most.max(body.2));
    let mut push = vec![Vec2::ZERO; row.len()];
    for i in 0..row.len() {
        for j in i + 1..row.len() {
            let (a, b) = (row[i], row[j]);
            if b.1.x - a.1.x > a.2 + widest {
                break;
            }
            let gap = b.1 - a.1;
            let distance = gap.length();
            let overlap = a.2 + b.2 - distance;
            if overlap <= 0.0 {
                continue;
            }
            let way = if distance > 1e-4 {
                gap / distance
            } else {
                Vec2::from_angle(i as f32 * 2.4)
            };
            let share = b.3 / (a.3 + b.3);
            push[i] -= way * overlap * share;
            push[j] += way * overlap * (1.0 - share);
        }
    }
    for ((entity, at, radius, _), push) in row.into_iter().zip(push) {
        if push == Vec2::ZERO {
            continue;
        }
        if let Ok((_, _, mut place)) = bodies.get_mut(entity) {
            // Half of it a frame: no trembling in a crowd.
            let to = ground.walk(at, push * 0.5, radius);
            place.translation.x = to.x;
            place.translation.z = to.y;
        }
    }
}

fn stand(ground: Res<Ground>, mut bodies: Query<(&Body, &mut Transform)>) {
    for (body, mut place) in &mut bodies {
        place.translation.y = ground.height(place.translation.xz()) + body.lift;
        place.rotation = Quat::from_rotation_y(body.facing);
    }
}
