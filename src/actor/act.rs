//! What a body is doing. The rules move it on, the picture is a function of it, so a
//! blow counts at the very moment it is seen to land.

use crate::running;
use bevy::prelude::*;

/// Something with a beginning, a moment that counts, and an end.
#[derive(Clone, Copy, Debug)]
pub struct Deed {
    /// Which move of the library shows it.
    pub clip: &'static str,
    /// Seconds until the moment that counts.
    pub windup: f32,
    /// Further moments that count, and the seconds between them.
    pub again: (u32, f32),
    /// Seconds after the last of them until the body is free again.
    pub recovery: f32,
    /// Seconds since it began.
    pub time: f32,
}

impl Deed {
    pub fn new(clip: &'static str, windup: f32, recovery: f32) -> Self {
        Self {
            clip,
            windup,
            again: (0, 1.0),
            recovery,
            time: 0.0,
        }
    }

    pub fn over(&self) -> bool {
        self.time >= self.last_beat() + self.recovery
    }

    /// Seconds until the last moment that counts.
    pub fn last_beat(&self) -> f32 {
        self.windup + self.again.0 as f32 * self.again.1
    }

    /// How many of its moments have come.
    fn moments(&self) -> u32 {
        if self.time < self.windup {
            return 0;
        }
        let (count, gap) = self.again;
        1 + (((self.time - self.windup) / gap) as u32).min(count)
    }
}

/// How a body falls.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub clip: &'static str,
    pub time: f32,
}

/// How a body waits while it has nothing to do.
#[derive(Clone, Copy, Debug)]
pub struct Posture {
    pub clip: &'static str,
    /// Stays at this share of the clip instead of playing it.
    pub still: Option<f32>,
}

#[derive(Component, Debug, Default)]
pub struct Act {
    deed: Option<Deed>,
    /// Counts the deeds, so that the picture notices when the same one starts again.
    serial: u32,
    /// Seconds in which everything about this body stands still: a blow landed.
    hold: f32,
    pub fall: Option<Fall>,
    /// Kneels, sits or floats instead of standing.
    pub posture: Option<Posture>,
    /// A shove of the upper body in the world, spent by the picture.
    pub jolt: Vec2,
}

impl Act {
    /// Stands about in its own way.
    pub fn standing(clip: &'static str) -> Self {
        let mut act = Self::default();
        act.stand(clip);
        act
    }

    /// From now on it waits like this.
    pub fn stand(&mut self, clip: &'static str) {
        self.posture = Some(Posture { clip, still: None });
    }

    pub fn begin(&mut self, deed: Deed) {
        self.deed = Some(deed);
        self.serial = self.serial.wrapping_add(1);
    }

    pub fn stop(&mut self) {
        self.deed = None;
    }

    pub fn deed(&self) -> Option<&Deed> {
        self.deed.as_ref()
    }

    pub fn serial(&self) -> u32 {
        self.serial
    }

    /// The last blow of the deed is falling, or has fallen.
    pub fn is_last_beat(&self) -> bool {
        self.deed
            .as_ref()
            .is_some_and(|deed| deed.time + 1e-3 >= deed.last_beat())
    }

    pub fn busy(&self) -> bool {
        self.deed.is_some() || self.fall.is_some()
    }

    pub fn holding(&self) -> bool {
        self.hold > 0.0
    }

    /// Freezes the body for a moment; a longer hold wins.
    pub fn hold(&mut self, seconds: f32) {
        self.hold = self.hold.max(seconds);
    }

    /// Moves everything on. Says how many moments that count have come.
    fn pass(&mut self, mut dt: f32) -> u32 {
        if self.hold > 0.0 {
            let held = self.hold.min(dt);
            self.hold -= held;
            dt -= held;
        }
        if let Some(fall) = &mut self.fall {
            fall.time += dt;
        }
        let Some(deed) = &mut self.deed else {
            return 0;
        };
        let before = deed.moments();
        // A deed without wind-up counts as soon as it has begun.
        let new = deed.time == 0.0 && dt > 0.0;
        deed.time += dt;
        let struck = deed.moments() - if new { 0 } else { before };
        if deed.over() {
            self.deed = None;
        }
        struck
    }
}

/// The moment of a deed that counts has come.
#[derive(Message, Clone, Copy, Debug)]
pub struct Struck(pub Entity);

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActSet;

pub fn plugin(app: &mut App) {
    app.add_message::<Struck>()
        .add_systems(Update, pass.in_set(ActSet).run_if(running));
}

fn pass(time: Res<Time>, mut acts: Query<(Entity, &mut Act)>, mut struck: MessageWriter<Struck>) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut act) in &mut acts {
        for _ in 0..act.pass(dt) {
            struck.write(Struck(entity));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    /// The times at which a deed counts.
    fn moments(act: &mut Act) -> Vec<f32> {
        (1..=90)
            .flat_map(|i| std::iter::repeat_n(i as f32 * STEP, act.pass(STEP) as usize))
            .collect()
    }

    #[test]
    fn a_deed_counts_once_and_then_ends() {
        let mut act = Act::default();
        act.begin(Deed::new("slash_a", 0.3, 0.2));
        let moments = moments(&mut act);
        assert_eq!(moments.len(), 1);
        assert!((moments[0] - 0.3).abs() < 1.5 * STEP);
        assert!(!act.busy());
    }

    #[test]
    fn a_held_body_loses_no_moment() {
        let mut act = Act::default();
        act.begin(Deed::new("slash_a", 0.1, 0.1));
        act.hold(0.2);
        let first = moments(&mut act)[0];
        assert!((first - 0.3).abs() < 1.5 * STEP, "struck after {first}");
    }

    #[test]
    fn a_deed_without_windup_counts_at_once() {
        let mut act = Act::default();
        act.begin(Deed::new("burst", 0.0, 0.3));
        assert_eq!(moments(&mut act), [STEP]);
    }

    #[test]
    fn a_whirl_counts_again_and_again_before_it_ends() {
        let mut act = Act::default();
        act.begin(Deed {
            again: (3, 0.2),
            ..Deed::new("whirl", 0.1, 0.3)
        });
        let moments = moments(&mut act);
        assert_eq!(moments.len(), 4);
        assert!((moments[3] - 0.7).abs() < 2.0 * STEP);
        assert!(!act.busy());
    }
}
