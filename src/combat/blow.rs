//! Who can be hurt, and what a blow does to them.

use super::attack::Source;
use crate::actor::{Act, Body, Deed, Fall, Marks};
use crate::dice::Dice;
use bevy::prelude::*;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    /// The hero and whoever fights beside them.
    Hero,
    Foe,
}

/// What a blow is made of: decides its colour, its sound and what it leaves behind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
pub enum Kind {
    #[default]
    Steel,
    Bone,
    Ember,
    Frost,
    Soul,
    Storm,
}

/// What a blow does beside the damage. Shares are of its damage, for each second.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Gift {
    /// Seconds of slow legs and arms.
    pub chill: f32,
    pub burn: f32,
    pub bleed: f32,
    /// Seconds in which every blow hurts more.
    pub expose: f32,
    /// Share of their own life that comes back to whoever strikes.
    pub reap: f32,
}

impl Gift {
    /// Both at once.
    pub fn and(self, other: Self) -> Self {
        Self {
            chill: self.chill.max(other.chill),
            burn: self.burn + other.burn,
            bleed: self.bleed + other.bleed,
            expose: self.expose.max(other.expose),
            reap: self.reap + other.reap,
        }
    }
}

/// How long burning and bleeding last.
const DRAIN_SECS: f32 = 3.0;
/// A chilled body does everything at this share of its pace.
pub const CHILLED: f32 = 0.6;
const EXPOSED: f32 = 1.25;
/// Up to this share of life a barrier takes in what is healed beyond full life.
const SPILL: f32 = 0.25;

#[derive(Clone, Copy, Debug, Default)]
struct Drain {
    per_second: f32,
    left: f32,
    due: f32,
}

impl Drain {
    /// A further wound. Those of a foe add up, and nothing of any is lost; of those of the
    /// hero only the worst counts, for they can no longer be evaded.
    fn add(&mut self, per_second: f32, side: Side) {
        if per_second <= 0.0 {
            return;
        }
        self.per_second = match side {
            Side::Foe => self.per_second * self.left / DRAIN_SECS + per_second,
            Side::Hero => self.per_second.max(per_second),
        };
        self.left = DRAIN_SECS;
    }

    /// Damage that falls due now; twice a second, so that the numbers can be read.
    fn pass(&mut self, dt: f32) -> f32 {
        if self.left <= 0.0 {
            return 0.0;
        }
        let dt = dt.min(self.left);
        self.left -= dt;
        self.due += self.per_second * dt;
        if self.left <= 0.0 || self.due >= self.per_second * 0.5 {
            if self.left <= 0.0 {
                self.per_second = 0.0;
            }
            std::mem::take(&mut self.due)
        } else {
            0.0
        }
    }
}

/// Life and what guards it.
#[derive(Component, Clone, Debug)]
pub struct Vitals {
    pub side: Side,
    pub life: f32,
    pub most: f32,
    /// Taken before life is.
    pub barrier: f32,
    /// Share of the damage that does not arrive.
    pub armour: f32,
    /// How much shaking it takes to throw the body off balance, and what is left of it.
    pub poise: f32,
    poise_left: f32,
    /// Seconds in which nothing touches the body.
    pub elusive: f32,
    /// The share of life that comes back, once, instead of death.
    pub spare: Option<f32>,
    pub dead: bool,
    pub chill: f32,
    pub expose: f32,
    burn: Drain,
    bleed: Drain,
}

impl Vitals {
    pub fn new(side: Side, life: f32, poise: f32) -> Self {
        Self {
            side,
            life,
            most: life,
            barrier: 0.0,
            armour: 0.0,
            poise,
            poise_left: poise,
            elusive: 0.0,
            spare: None,
            dead: false,
            chill: 0.0,
            expose: 0.0,
            burn: Drain::default(),
            bleed: Drain::default(),
        }
    }

    pub fn share(&self) -> f32 {
        (self.life / self.most).clamp(0.0, 1.0)
    }

    pub fn heal(&mut self, life: f32) {
        if !self.dead {
            self.life = (self.life + life).min(self.most);
        }
    }

    /// Heals a share of the whole life; what is too much becomes a barrier.
    pub fn restore(&mut self, share: f32) {
        let life = self.most * share;
        let spare = self.life + life - self.most;
        self.heal(life);
        let room = self.most * SPILL - self.barrier;
        self.barrier += spare.min(room).max(0.0);
    }

    /// How fast the body does things.
    pub fn pace(&self) -> f32 {
        if self.chill > 0.0 { CHILLED } else { 1.0 }
    }

    pub fn burning(&self) -> bool {
        self.burn.left > 0.0
    }

    pub fn bleeding(&self) -> bool {
        self.bleed.left > 0.0
    }

    /// Washes off everything that harms.
    pub fn cleanse(&mut self) {
        self.chill = 0.0;
        self.expose = 0.0;
        self.burn = Drain::default();
        self.bleed = Drain::default();
    }

    /// Takes damage; says how much of it reached life and what came of it.
    fn suffer(&mut self, damage: f32) -> (f32, End) {
        let caught = damage.min(self.barrier);
        self.barrier -= caught;
        let hurt = damage - caught;
        self.life -= hurt;
        if self.life > 0.0 || self.dead {
            return (hurt, End::Alive);
        }
        if let Some(share) = self.spare.take() {
            self.life = self.most * share;
            self.elusive = self.elusive.max(SPARED);
            self.cleanse();
            return (hurt, End::Spared);
        }
        self.life = 0.0;
        self.dead = true;
        (hurt, End::Dead)
    }
}

/// What a wound led to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Alive,
    Spared,
    Dead,
}

/// Seconds in which nothing touches a body that has just come back.
const SPARED: f32 = 1.2;

/// Something hits a body.
#[derive(Message, Clone, Copy, Debug)]
pub struct Blow {
    pub by: Option<Entity>,
    pub to: Entity,
    pub damage: f32,
    pub kind: Kind,
    pub crit: bool,
    /// Metres per second it is thrown.
    pub push: Vec2,
    /// How hard it shakes.
    pub shake: f32,
    pub gift: Gift,
    pub source: Source,
}

/// A blow has landed; for everything that shows, sounds or counts it.
#[derive(Message, Clone, Copy, Debug)]
pub struct Hurt {
    pub by: Option<Entity>,
    pub to: Entity,
    pub side: Side,
    /// What was taken from life, and what the barrier caught.
    pub life: f32,
    pub barrier: f32,
    pub kind: Kind,
    pub crit: bool,
    pub killed: bool,
    /// It would have been the end, but life came back.
    pub spared: bool,
    /// Burning or bleeding, not a blow.
    pub drain: bool,
    pub source: Source,
    /// How hard it hit, 0 to 1 and beyond: a scratch, a cut, a hammer.
    pub weight: f32,
    pub at: Vec3,
    pub way: Vec2,
}

/// Metres per second at which a body that has lost its balance is thrown on its back.
const THROWN: f32 = 5.5;

/// How long the two bodies stand still when a blow lands.
fn stop_of(weight: f32, crit: bool) -> f32 {
    (0.030 + 0.045 * weight.min(1.4)) * if crit { 1.35 } else { 1.0 }
}

type Fighter<'a> = (
    &'a mut Vitals,
    &'a mut Act,
    &'a mut Body,
    &'a Transform,
    Option<&'a mut Marks>,
);

/// Lets the blows of this frame land.
pub fn land(
    mut blows: MessageReader<Blow>,
    mut hurts: MessageWriter<Hurt>,
    mut dice: ResMut<Dice>,
    mut bodies: Query<Fighter>,
) {
    for blow in blows.read() {
        let Ok((mut vitals, mut act, mut body, place, marks)) = bodies.get_mut(blow.to) else {
            continue;
        };
        if vitals.dead || vitals.elusive > 0.0 {
            continue;
        }
        let expose = if vitals.expose > 0.0 { EXPOSED } else { 1.0 };
        let damage = blow.damage * (1.0 - vitals.armour) * expose;
        let before = vitals.barrier;
        let (life, end) = vitals.suffer(damage);
        let killed = end == End::Dead;
        let barrier = before - vitals.barrier;
        let gift = blow.gift;
        vitals.chill = vitals.chill.max(gift.chill);
        vitals.expose = vitals.expose.max(gift.expose);
        let side = vitals.side;
        vitals.burn.add(gift.burn * blow.damage, side);
        vitals.bleed.add(gift.bleed * blow.damage, side);

        // How hard it hit, compared with what this body can take.
        let weight = (blow.shake / vitals.poise.max(1.0)).min(1.5);
        vitals.poise_left -= blow.shake;
        let staggered = vitals.poise_left <= 0.0 && !killed;
        let way = blow.push.normalize_or_zero();
        act.jolt += way * (2.2 + 4.5 * weight);
        let heft = (90.0 / body.weight).clamp(0.15, 1.6);
        body.shove += blow.push * heft;
        if let Some(mut marks) = marks {
            marks.flash = 1.0;
        }
        if killed {
            act.stop();
            act.posture = None;
            // Falls away from the blow.
            body.look_along(-way);
            body.facing = body.look;
            body.wish = Vec2::ZERO;
            body.solid = false;
            let falls = ["death_a", "death_b", "death_c", "death_d"];
            act.fall = Some(Fall {
                clip: falls[dice.below(falls.len())],
                time: 0.0,
            });
        } else if staggered {
            vitals.poise_left = vitals.poise;
            body.look_along(-way);
            // A hero keeps standing: being unable to act is no fun.
            let thrown = vitals.side == Side::Foe && blow.push.length() * heft >= THROWN;
            act.begin(if thrown {
                body.facing = body.look;
                Deed::new("knocked", 0.0, 1.15)
            } else {
                let reels = ["hit_chest", "hit_head"];
                Deed::new(reels[dice.below(reels.len())], 0.0, 0.42)
            });
        }
        let stop = stop_of(weight, blow.crit || killed);
        act.hold(stop);
        let at = place.translation + Vec3::Y * 1.15 - Vec3::new(way.x, 0.0, way.y) * body.radius;
        hurts.write(Hurt {
            by: blow.by,
            to: blow.to,
            side: vitals.side,
            life,
            barrier,
            kind: blow.kind,
            crit: blow.crit,
            killed,
            spared: end == End::Spared,
            drain: false,
            source: blow.source,
            weight,
            at,
            way,
        });
        if let Some(by) = blow.by
            && by != blow.to
            && let Ok((mut own, mut act, ..)) = bodies.get_mut(by)
        {
            // The one who strikes feels it too.
            act.hold(stop * 0.8);
            own.restore(gift.reap);
        }
    }
}

/// Lets time work on everybody: balance comes back, fire and wounds drain.
pub fn endure(
    time: Res<Time>,
    mut hurts: MessageWriter<Hurt>,
    mut bodies: Query<(Entity, Fighter)>,
) {
    let dt = time.delta_secs();
    for (entity, (mut vitals, mut act, mut body, place, marks)) in &mut bodies {
        vitals.elusive = (vitals.elusive - dt).max(0.0);
        vitals.chill = (vitals.chill - dt).max(0.0);
        vitals.expose = (vitals.expose - dt).max(0.0);
        let balance = vitals.poise * 0.25 * dt;
        vitals.poise_left = (vitals.poise_left + balance).min(vitals.poise);
        if let Some(mut marks) = marks {
            let toward =
                |now: f32, on: bool| (now + if on { dt * 5.0 } else { -dt * 2.5 }).clamp(0.0, 1.0);
            marks.frost = toward(marks.frost, vitals.chill > 0.0);
            marks.fire = toward(marks.fire, vitals.burning() && !vitals.dead);
        }
        if vitals.dead {
            continue;
        }
        for (kind, due) in [
            (Kind::Ember, vitals.burn.pass(dt)),
            (Kind::Steel, vitals.bleed.pass(dt)),
        ] {
            if due <= 0.0 || vitals.dead {
                continue;
            }
            let before = vitals.barrier;
            let (life, end) = vitals.suffer(due);
            let killed = end == End::Dead;
            if killed {
                act.stop();
                act.posture = None;
                body.wish = Vec2::ZERO;
                body.solid = false;
                act.fall = Some(Fall {
                    clip: "death_d",
                    time: 0.0,
                });
            }
            hurts.write(Hurt {
                by: None,
                to: entity,
                side: vitals.side,
                life,
                barrier: before - vitals.barrier,
                kind,
                crit: false,
                killed,
                spared: end == End::Spared,
                drain: true,
                source: Source::Virtue,
                weight: 0.1,
                at: place.translation + Vec3::Y * 1.2,
                way: Vec2::ZERO,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_barrier_is_used_up_before_life() {
        let mut vitals = Vitals::new(Side::Hero, 100.0, 20.0);
        vitals.barrier = 30.0;
        assert_eq!(vitals.suffer(20.0), (0.0, End::Alive));
        assert_eq!(vitals.suffer(20.0), (10.0, End::Alive));
        assert_eq!((vitals.life, vitals.barrier), (90.0, 0.0));
        assert_eq!(vitals.suffer(200.0), (200.0, End::Dead));
        assert_eq!(vitals.life, 0.0);
    }

    #[test]
    fn who_is_spared_comes_back_once() {
        let mut vitals = Vitals::new(Side::Hero, 100.0, 20.0);
        vitals.spare = Some(0.3);
        assert_eq!(vitals.suffer(200.0).1, End::Spared);
        assert!((vitals.life - 30.0).abs() < 1e-3);
        assert_eq!(vitals.suffer(200.0).1, End::Dead);
    }

    /// What three wounds of ten a second, one second apart, take in the end.
    fn drained(side: Side) -> f32 {
        let mut drain = Drain::default();
        let steps = (0..600).map(|step| {
            if step % 60 == 0 && step < 180 {
                drain.add(10.0, side);
            }
            drain.pass(1.0 / 60.0)
        });
        steps.sum()
    }

    #[test]
    fn a_foe_burns_for_every_blow() {
        let total = drained(Side::Foe);
        assert!((total - 3.0 * 10.0 * DRAIN_SECS).abs() < 0.1, "{total}");
    }

    #[test]
    fn the_hero_burns_only_for_the_worst_blow() {
        let total = drained(Side::Hero);
        assert!((total - 10.0 * (2.0 + DRAIN_SECS)).abs() < 0.1, "{total}");
    }

    #[test]
    fn healing_beyond_full_life_becomes_a_barrier_that_has_an_end() {
        let mut vitals = Vitals::new(Side::Hero, 100.0, 20.0);
        vitals.life = 95.0;
        vitals.restore(0.12);
        assert_eq!((vitals.life, vitals.barrier), (100.0, 7.0));
        for _ in 0..9 {
            vitals.restore(0.12);
        }
        assert_eq!(vitals.barrier, 25.0);
        // A greater one is left as it is.
        vitals.barrier = 40.0;
        vitals.restore(0.12);
        assert_eq!(vitals.barrier, 40.0);
    }
}
