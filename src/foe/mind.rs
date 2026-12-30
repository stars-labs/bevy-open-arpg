//! What enemies want: notice, close in, wait for their turn, strike, step back. Nobody
//! strikes the hero from outside the picture.

use super::Foe;
use super::kind::{FoeAttack, FoeKind, Role};
use crate::actor::{Act, Body};
use crate::combat::{Hurt, Swing, Vitals, What, start};
use crate::dice::Dice;
use crate::hero::{Hero, LURE, Spirit, lures};
use crate::world::{Ground, Trail, ViewRig, way_to};
use bevy::platform::collections::HashSet;
use bevy::prelude::*;

/// How many may strike at the same time, hand to hand and from afar.
const TURNS: [usize; 2] = [2, 2];
/// From how many on, and how many then.
const CROWD: (usize, [usize; 2]) = (6, [4, 3]);
/// Where those wait whose turn it is not.
const RING: f32 = 3.5;
/// Seconds between two blows that are announced on the ground: whoever leaps out of the way of
/// one sees the next. Only those of a boss have their own time.
const APART: f32 = 0.9;
/// Seconds in which those who come out of the ground look round before they join the fight.
const COMES_TO: f32 = 0.6;
/// Seconds without a sight of the hero until a foe gives up.
const PATIENCE: f32 = 7.0;
/// Farther from home than this nobody follows, and whoever has turned back does not turn
/// again before this.
const LEASH: f32 = 34.0;
const CALM: f32 = 24.0;
/// Metres of way within which those who have met the hero hear them behind any wall: nobody is
/// left standing round a corner after the others have fallen.
const HEARS: f32 = 24.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Resting,
    /// Has noticed something; seconds until it moves.
    Startled(f32),
    Fighting,
    Returning,
}

#[derive(Component, Debug)]
pub struct Mind {
    pub state: State,
    pub home: Vec2,
    /// Seconds until each attack can be used again.
    ready: Vec<f32>,
    /// Seconds until the next attack is thought of.
    pause: f32,
    /// It is this one's turn to strike.
    turn: bool,
    /// Which way it circles, and seconds until it thinks better of it.
    side: f32,
    swap: f32,
    /// Seconds since it last saw or heard the hero.
    lost: f32,
    /// Has met the hero, and listens from now on.
    wary: bool,
    /// How many changes of a long fight have happened.
    pub turned: usize,
}

impl Mind {
    pub fn new(kind: &FoeKind, home: Vec2, dice: &mut Dice) -> Self {
        Self {
            state: State::Resting,
            home,
            ready: kind
                .attacks
                .iter()
                .map(|attack| attack.wait * dice.between(0.0, 0.5))
                .collect(),
            pause: dice.between(0.1, 0.6),
            turn: false,
            side: if dice.chance(0.5) { 1.0 } else { -1.0 },
            swap: dice.between(1.0, 3.0),
            lost: 0.0,
            wary: false,
            turned: 0,
        }
    }

    /// Of somebody who is called into a fight.
    pub fn called(kind: &FoeKind, home: Vec2, dice: &mut Dice) -> Self {
        let mut own = Self::new(kind, home, dice);
        own.startle(COMES_TO);
        own
    }

    pub fn fights(&self) -> bool {
        matches!(self.state, State::Fighting | State::Startled(_))
    }

    /// Has only just noticed the hero.
    pub fn is_startled(&self) -> bool {
        matches!(self.state, State::Startled(_))
    }

    /// Joins the fight after a moment.
    pub fn startle(&mut self, delay: f32) {
        if matches!(self.state, State::Resting | State::Returning) {
            self.state = State::Startled(delay);
            self.lost = 0.0;
            self.wary = true;
        }
    }
}

/// While another pack fights, somebody with this only minds who comes very close.
#[derive(Component)]
pub struct Patient;

/// Metres that count as very close.
const CLOSE: f32 = 5.0;

fn hears(trail: &Trail, at: Vec2) -> bool {
    trail.distance(at).is_some_and(|way| way < HEARS)
}

/// Eyes and ears: who notices the hero or is hurt wakes the whole pack.
pub fn notice(
    ground: Res<Ground>,
    trail: Res<Trail>,
    mut dice: ResMut<Dice>,
    mut hurts: MessageReader<Hurt>,
    hero: Query<(&Transform, &Vitals), With<Hero>>,
    mut foes: Query<(Entity, &Foe, &Vitals, &Transform, &mut Mind, Has<Patient>)>,
) {
    let Ok((hero, hero_vitals)) = hero.single() else {
        return;
    };
    let there = hero.translation.xz();
    let hurt: HashSet<Entity> = hurts.read().map(|hurt| hurt.to).collect();
    let fighting: HashSet<u32> = foes
        .iter()
        .filter(|(_, foe, vitals, _, mind, _)| {
            !vitals.dead && mind.fights() && foe.kind.role != Role::Thief
        })
        .map(|(_, foe, ..)| foe.pack)
        .collect();
    let mut woken: Vec<(u32, Vec2)> = Vec::new();
    let astray = |mind: &Mind, at: Vec2| at.distance(mind.home) > CALM;
    for (entity, foe, vitals, place, mind, patient) in &foes {
        let at = place.translation.xz();
        if vitals.dead || mind.fights() || astray(mind, at) {
            continue;
        }
        let waits = patient && fighting.iter().any(|pack| *pack != foe.pack);
        let sight = if waits { CLOSE } else { foe.kind.sight };
        let sees = at.distance(there) < sight && ground.sees(at, there);
        let hears = mind.wary && !waits && hears(&trail, at);
        let notices = !hero_vitals.dead && (sees || hears);
        if notices || hurt.contains(&entity) {
            woken.push((foe.pack, at));
        }
    }
    if woken.is_empty() {
        return;
    }
    for (_, foe, vitals, place, mut mind, _) in &mut foes {
        let at = place.translation.xz();
        let near = woken
            .iter()
            .filter(|(pack, _)| *pack == foe.pack)
            .map(|(_, from)| from.distance(at))
            .min_by(f32::total_cmp);
        if let Some(near) = near
            && !vitals.dead
            && !astray(&mind, at)
        {
            mind.startle(0.15 + near * 0.05 + dice.between(0.0, 0.25));
        }
    }
}

/// Whether a fight is on. It is over a moment after the last enemy near the hero has fallen
/// or turned away.
#[derive(Resource, Default, Debug)]
pub struct Alarm(f32);

impl Alarm {
    /// Metres around the hero, and seconds until it is quiet again.
    const NEAR: f32 = 16.0;
    const FADES: f32 = 1.5;

    pub fn rings(&self) -> bool {
        self.0 > 0.0
    }

    #[cfg(test)]
    pub fn rung() -> Self {
        Self(Self::FADES)
    }
}

pub fn ring(
    time: Res<Time>,
    mut alarm: ResMut<Alarm>,
    hero: Query<&Transform, With<Hero>>,
    foes: Query<(&Mind, &Vitals, &Transform)>,
) {
    let Ok(hero) = hero.single() else {
        return;
    };
    let near = |place: &Transform| place.translation.distance(hero.translation) < Alarm::NEAR;
    let fights = foes
        .iter()
        .any(|(mind, own, place)| mind.fights() && !own.dead && near(place));
    alarm.0 = if fights {
        Alarm::FADES
    } else {
        (alarm.0 - time.delta_secs()).max(0.0)
    };
}

/// On which side of someone who stands before the hero their companions crowd: above zero
/// toward `out.perp()`. Whoever stands close counts most, whoever stands opposite not at all.
fn crowding(out: Vec2, others: impl Iterator<Item = Vec2>) -> f32 {
    others
        .map(Vec2::normalize_or_zero)
        .map(|way| out.perp().dot(way).signum() * (1.0 + out.dot(way)))
        .sum()
}

/// Decides whose turn it is to strike. The nearest that is ready goes first.
pub fn take_turns(
    rig: Res<ViewRig>,
    hero: Query<&Transform, With<Hero>>,
    mut foes: Query<(Entity, &Foe, &Vitals, &Act, &Transform, &mut Mind)>,
) {
    let Ok(hero) = hero.single() else { return };
    let there = hero.translation.xz();
    let fights = |(_, _, vitals, _, _, mind): &(_, _, &Vitals, _, _, &Mind)| {
        !vitals.dead && mind.state == State::Fighting
    };
    let crowd = foes.iter().filter(fights).count() >= CROWD.0;
    let turns = if crowd { CROWD.1 } else { TURNS };
    for (group, most) in turns.into_iter().enumerate() {
        let belongs = |role: Role| match role {
            Role::Fighter | Role::Prowler => group == 0,
            Role::Shooter => group == 1,
            Role::Heavy | Role::Thief | Role::Boss => false,
        };
        let mut taken = 0;
        let mut waiting: Vec<(f32, Entity)> = Vec::new();
        for (entity, foe, vitals, act, place, mut mind) in &mut foes {
            if !belongs(foe.kind.role) {
                continue;
            }
            if vitals.dead || mind.state != State::Fighting {
                mind.turn = false;
            } else if mind.turn || act.deed().is_some() {
                // A turn lasts until the attack is over.
                taken += 1;
            } else if mind.pause <= 0.0
                && !act.busy()
                && mind.ready.iter().any(|wait| *wait <= 0.0)
                && rig.shows(place.translation)
            {
                waiting.push((place.translation.xz().distance(there), entity));
            }
        }
        waiting.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (distance, entity) in waiting.into_iter().take(most.saturating_sub(taken)) {
            if distance < 14.0
                && let Ok((.., mut mind)) = foes.get_mut(entity)
            {
                mind.turn = true;
            }
        }
    }
}

/// The attack to use now from this distance, if any. `loud` says whether it may be one that is
/// announced, `bare` whether someone within a radius lacks a ward.
fn choose(
    kind: &'static FoeKind,
    mind: &Mind,
    distance: f32,
    life: f32,
    loud: bool,
    bare: impl Fn(f32) -> bool,
    dice: &mut Dice,
) -> Option<(usize, &'static FoeAttack)> {
    let weights = kind.attacks.iter().zip(&mind.ready).map(|(attack, wait)| {
        let fits = *wait <= 0.0
            && (loud || !attack.attack.tell)
            && distance >= attack.near.0
            && distance <= attack.near.1
            && life >= attack.life.0
            && life <= attack.life.1
            && match attack.attack.what {
                What::Ward { radius, .. } => bare(radius),
                _ => true,
            };
        if fits { attack.weight } else { 0.0 }
    });
    let index = dice.weighted(weights)?;
    Some((index, &kind.attacks[index]))
}

type Fighter<'a> = (
    Entity,
    &'a Foe,
    &'a Vitals,
    &'a Transform,
    &'a mut Mind,
    &'a mut Act,
    &'a mut Body,
    &'a mut Swing,
);

/// Everyone's next step.
pub fn decide(
    time: Res<Time>,
    ground: Res<Ground>,
    trail: Res<Trail>,
    rig: Res<ViewRig>,
    mut dice: ResMut<Dice>,
    hero: Query<(Entity, &Transform, &Vitals, &Body), (With<Hero>, Without<Foe>)>,
    spirits: Query<(Entity, &Spirit, &Vitals, &Body, &Transform), Without<Foe>>,
    mut foes: Query<Fighter>,
    mut announced: Local<f32>,
) {
    let Ok((hero, hero_place, hero_vitals, hero_body)) = hero.single() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    *announced -= dt;
    let hero = (hero, hero_place.translation.xz(), hero_body.radius);
    let lures = lures(spirits.iter());
    let crowd: Vec<(Entity, Vec2, f32, bool)> = foes
        .iter()
        .filter(|(_, _, vitals, ..)| !vitals.dead)
        .map(|(entity, _, vitals, place, mind, _, body, _)| {
            let bare = mind.fights() && vitals.barrier <= 0.0;
            (entity, place.translation.xz(), body.radius, bare)
        })
        .collect();
    for (entity, foe, vitals, place, mut mind, mut act, mut body, mut swing) in &mut foes {
        if vitals.dead {
            continue;
        }
        let kind = foe.kind;
        let at = place.translation.xz();
        let lure = lures
            .iter()
            .find(|(_, spot, _)| kind.role != Role::Boss && spot.distance(at) < LURE);
        let (prey, there, girth) = *lure.unwrap_or(&hero);
        // The trail leads to the hero only.
        let trail = lure.is_none().then_some(&*trail);
        let distance = at.distance(there);
        let slow = vitals.pace() * foe.haste();
        for wait in &mut mind.ready {
            *wait -= dt * slow;
        }
        if !act.busy() {
            mind.pause -= dt * slow;
        }
        if act.busy() {
            // An attack that has begun is this one's turn; it is over with it.
            mind.turn = false;
            body.wish = Vec2::ZERO;
            continue;
        }
        match mind.state {
            State::Resting => {
                body.wish = Vec2::ZERO;
                continue;
            }
            State::Startled(left) => {
                act.posture = None;
                body.wish = Vec2::ZERO;
                body.look_along(there - at);
                mind.state = if left > dt {
                    State::Startled(left - dt)
                } else {
                    State::Fighting
                };
                continue;
            }
            State::Returning => {
                if at.distance(mind.home) < 0.6 {
                    mind.state = State::Resting;
                    body.wish = Vec2::ZERO;
                } else {
                    let way = way_to(&ground, None, at, mind.home, body.radius);
                    body.wish = way * (kind.run * 0.7).max(kind.walk);
                    body.look_along(way);
                }
                continue;
            }
            State::Fighting => {}
        }

        let sees = distance < kind.sight * 1.8 && ground.sees(at, there);
        mind.lost = if sees || trail.is_some_and(|trail| hears(trail, at)) {
            0.0
        } else {
            mind.lost + dt
        };
        if hero_vitals.dead || mind.lost > PATIENCE || at.distance(mind.home) > LEASH {
            mind.state = State::Returning;
            mind.turn = false;
            continue;
        }

        let free = mind.turn || matches!(kind.role, Role::Heavy | Role::Boss);
        let gap = distance - girth;
        let shown = lure.is_some() || rig.shows(place.translation);
        if free
            && mind.pause <= 0.0
            && sees
            && shown
            && let Some((index, chosen)) = choose(
                kind,
                &mind,
                gap,
                vitals.share(),
                kind.role == Role::Boss || *announced <= 0.0,
                |radius| {
                    let near = |spot: Vec2| spot.distance(at) < radius;
                    let mut others = crowd.iter().filter(|other| other.0 != entity);
                    others.any(|(_, spot, _, bare)| *bare && near(*spot))
                },
                &mut dice,
            )
        {
            // Shooters aim at where the hero is going to be, and not always well.
            let mut aim = there;
            if let What::Shots(volley) = chosen.attack.what
                && volley.seek == 0.0
                && lure.is_none()
            {
                aim += hero_body.velocity * (distance / volley.speed) * dice.between(0.0, 0.9);
            }
            let track = matches!(
                chosen.attack.what,
                What::Strike(_) | What::Rush { .. } | What::Leap { .. }
            );
            if chosen.attack.tell && kind.role != Role::Boss {
                *announced = APART;
            }
            let mut attack = chosen.attack.clone();
            for curse in foe.curses.iter().flatten() {
                curse.mark(&mut attack);
            }
            start(
                attack,
                &mut act,
                &mut body,
                &mut swing,
                at,
                aim,
                track.then_some(prey),
                slow,
            );
            mind.ready[index] = chosen.wait * dice.between(0.85, 1.25);
            mind.pause = dice.between(kind.breath.0, kind.breath.1);
            continue;
        }

        let out = (at - there).normalize_or(Vec2::Y);
        mind.swap -= dt;
        if mind.swap <= 0.0 {
            mind.swap = dice.between(0.8, 2.0);
            let others = crowd.iter().filter(|(other, spot, ..)| {
                *other != entity && spot.distance(there) < distance.max(RING) + 2.0
            });
            let press = crowding(out, others.map(|(_, spot, ..)| *spot - there));
            mind.side = if press == 0.0 {
                -mind.side
            } else {
                -press.signum()
            };
        }
        let around = out.perp() * mind.side;
        // The farthest distance from which it can do something as hurt as it is.
        let life = vitals.share();
        let able = |attack: &FoeAttack| attack.life.0 <= life && life <= attack.life.1;
        let reach = kind
            .attacks
            .iter()
            .zip(&mind.ready)
            .filter(|(attack, wait)| **wait <= 0.4 && able(attack))
            .map(|(attack, _)| attack.near.1)
            .fold(0.0, f32::max);
        let hunt = |speed: f32| (way_to(&ground, trail, at, there, body.radius), speed);
        let (mut way, mut speed) = match kind.role {
            Role::Boss | Role::Heavy => {
                if gap > reach.max(1.2) * 0.9 || !sees || !shown {
                    hunt(if gap > 6.0 { kind.run } else { kind.walk })
                } else {
                    (Vec2::ZERO, 0.0)
                }
            }
            Role::Fighter | Role::Prowler => {
                let ring = if kind.role == Role::Prowler {
                    RING + 2.0
                } else {
                    RING
                };
                if !sees || distance > ring + 4.0 || (mind.turn && gap > reach * 0.9) {
                    hunt(kind.run)
                } else if mind.turn {
                    (around, kind.walk * 0.6)
                } else if distance > ring + 0.6 {
                    let slower = ((distance - ring) / 3.0).clamp(0.35, 1.0);
                    hunt(kind.run * slower)
                } else if distance < ring - 0.7 {
                    (out + around * 0.4, kind.walk)
                } else {
                    (around, kind.walk * 0.7)
                }
            }
            Role::Shooter => {
                let back = place.translation + Vec3::new(out.x, 0.0, out.y) * 1.2;
                if !sees || !shown || gap > reach.max(6.0) * 0.92 {
                    hunt(kind.run)
                } else if gap < 4.2 && rig.shows(back) {
                    (out + around * 0.6, kind.run * 0.8)
                } else {
                    (around, kind.walk * 0.6)
                }
            }
            Role::Thief => (out + around * 0.35, kind.run),
        };
        way = way.normalize_or_zero();
        // Backing into a wall helps nobody: slide along it.
        if speed > 0.0 && !ground.fits(at + way * (body.radius + 0.35), body.radius * 0.9) {
            let other = if way.dot(around) >= 0.0 {
                way.perp()
            } else {
                -way.perp()
            };
            if ground.fits(at + other * (body.radius + 0.35), body.radius * 0.9) {
                way = other;
            } else {
                mind.side = -mind.side;
                mind.swap = 1.5;
            }
        }
        let mut apart = Vec2::ZERO;
        for (other, spot, radius, _) in &crowd {
            let gap = at - *spot;
            let near = body.radius + radius + 0.7;
            let far = gap.length();
            if *other != entity && far < near && far > 1e-3 {
                apart += gap / far * (1.0 - far / near);
            }
        }
        if apart != Vec2::ZERO {
            speed = speed.max(kind.walk * 0.6 * apart.length().min(1.0));
            way = (way + apart * 1.6).normalize_or_zero();
        }
        body.wish = way * speed * slow;
        if distance < 9.0 && kind.role != Role::Thief && sees {
            body.look_along(there - at);
        } else {
            body.look_along(way);
        }
    }
}

/// Big ones change their way of fighting when they are hurt enough.
pub fn turn_about(mut called: MessageWriter<super::Called>, mut foes: Query<Fighter>) {
    for (entity, foe, vitals, place, mut mind, mut act, mut body, mut swing) in &mut foes {
        let Some(turn) = foe.kind.turns.get(mind.turned) else {
            continue;
        };
        if vitals.dead || vitals.share() >= turn.below || !mind.fights() {
            continue;
        }
        mind.turned += 1;
        let at = place.translation.xz();
        let aim = at + body.way();
        start(
            turn.attack.clone(),
            &mut act,
            &mut body,
            &mut swing,
            at,
            aim,
            None,
            1.0,
        );
        called.write(super::Called {
            by: entity,
            turn,
            pack: foe.pack,
            level: foe.level,
        });
    }
}
