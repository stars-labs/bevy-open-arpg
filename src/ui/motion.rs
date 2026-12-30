//! How things come and go: nothing in the interface jumps into being.

use super::paint::Fade;
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (come, go, shake, beckon));
}

/// Comes in from a little aside, in the time a glance takes.
#[derive(Component, Clone, Copy, Debug)]
#[require(Fade = Fade(0.0), UiTransform)]
pub struct Comes {
    age: f32,
    wait: f32,
    time: f32,
    from: Vec2,
    size: f32,
}

impl Comes {
    pub fn from(x: f32, y: f32) -> Self {
        Self {
            age: 0.0,
            wait: 0.0,
            time: 0.18,
            from: Vec2::new(x, y),
            size: 1.0,
        }
    }

    pub fn softly() -> Self {
        Self::from(0.0, 0.0)
    }

    pub fn after(mut self, seconds: f32) -> Self {
        self.wait = seconds;
        self
    }

    pub fn within(mut self, seconds: f32) -> Self {
        self.time = seconds;
        self
    }

    pub fn grown(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

/// Goes, and is gone.
#[derive(Component, Clone, Copy, Debug)]
#[require(Fade = Fade(1.0), UiTransform)]
pub struct Goes {
    age: f32,
    time: f32,
    to: Vec2,
    from: Option<f32>,
}

impl Goes {
    pub fn to(x: f32, y: f32) -> Self {
        Self {
            age: 0.0,
            time: 0.16,
            to: Vec2::new(x, y),
            from: None,
        }
    }

    pub fn within(mut self, seconds: f32) -> Self {
        self.time = seconds;
        self
    }
}

/// A refusal.
#[derive(Component, Clone, Copy, Debug)]
#[require(UiTransform)]
pub struct Shakes(pub f32);

/// A ring that goes out from something again and again: this is meant.
#[derive(Component, Clone, Copy, Debug, Default)]
#[require(Fade = Fade(0.0), UiTransform)]
pub struct Beckons(f32);

pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Fast at first, then settling.
pub fn settle(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn come(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut coming: Query<(Entity, &mut Comes, &mut Fade, &mut UiTransform)>,
) {
    for (entity, mut come, mut fade, mut place) in &mut coming {
        come.age += time.delta_secs();
        let share = settle((come.age - come.wait) / come.time);
        fade.0 = share;
        let off = come.from * (1.0 - share);
        place.translation = Val2::px(off.x, off.y);
        place.scale = Vec2::splat(come.size + (1.0 - come.size) * share);
        if share >= 1.0 {
            commands.entity(entity).try_remove::<(Comes, Fade)>();
        }
    }
}

fn go(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut going: Query<(Entity, &mut Goes, &mut Fade, &mut UiTransform), Without<Comes>>,
) {
    for (entity, mut gone, mut fade, mut place) in &mut going {
        gone.age += time.delta_secs();
        let from = *gone.from.get_or_insert(fade.0);
        let share = smooth(gone.age / gone.time);
        fade.0 = from * (1.0 - share);
        let off = gone.to * share;
        place.translation = Val2::px(off.x, off.y);
        if share >= 1.0 {
            commands.entity(entity).try_despawn();
        }
    }
}

fn shake(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut shaken: Query<(Entity, &mut Shakes, &mut UiTransform), Without<Comes>>,
) {
    for (entity, mut shakes, mut place) in &mut shaken {
        shakes.0 += time.delta_secs();
        let rest = (1.0 - shakes.0 / 0.32).max(0.0);
        place.translation = Val2::px((shakes.0 * 62.0).sin() * 5.0 * rest * rest, 0.0);
        if rest <= 0.0 {
            place.translation = Val2::ZERO;
            commands.entity(entity).try_remove::<Shakes>();
        }
    }
}

fn beckon(
    time: Res<Time<Real>>,
    mut rings: Query<(&mut Beckons, &mut Fade, &mut UiTransform), (Without<Comes>, Without<Goes>)>,
) {
    for (mut ring, mut fade, mut place) in &mut rings {
        ring.0 += time.delta_secs();
        let share = (ring.0 / 1.4).fract();
        fade.0 = (share * 8.0).min(1.0) * (1.0 - share);
        place.scale = Vec2::splat(0.94 + 0.46 * settle(share));
    }
}
