//! How the player fights: whom to go for, when to strike, which skill, and how to get out of
//! the way of what is announced.

use super::eyes::{Danger, Form, Prize, Seen, Sight};
use super::{Person, Player};
use crate::arena::STEP;
use crate::combat::{Attack, Shape, What};
use crate::foe::{Rank, Role};
use crate::hero::{Arsenal, Order, Slot};
use crate::input::{Intent, Press};
use crate::world::Ground;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// Radius of the hero, with a little air around.
const BODY: f32 = 0.44;
/// Seconds of an evasion in which nothing touches the hero, and how far it goes.
const ROLL: (f32, f32) = (0.36, 4.8);
/// Metres that somebody who shoots keeps to the one they shoot at.
const RANGE: f32 = 7.5;

#[derive(Default)]
pub struct Hands {
    target: Option<Entity>,
    choose: f32,
    /// Where the pointer is, how far off it is held now, and until when.
    pointer: Option<Vec2>,
    off: (Vec2, f32),
    /// Blows on their way that have been seen.
    noticed: HashMap<(Entity, u32), Notice>,
    /// When skills are thought of again, and the one that is about to be used.
    think: f32,
    plan: Option<Plan>,
    /// When the flask is reached for.
    sip: Option<f32>,
    sipped: f32,
    /// A step to a better place, and until when.
    aside: Option<(Vec2, f32)>,
    look: f32,
}

struct Notice {
    since: f32,
    /// Seconds until it is answered, and by how much the answer comes too early or late.
    delay: f32,
    slip: f32,
    heeded: bool,
}

/// A skill the player has made up their mind to use.
struct Plan {
    slot: Slot,
    index: usize,
    aim: Aim,
    since: f32,
    pressed: f32,
}

#[derive(Clone, Copy)]
enum Aim {
    At(Vec2),
    Foe(Entity),
}

/// How the player gets out of the way.
enum Answer {
    Walk(Vec2),
    Roll(Vec2),
    /// Stops striking, to be free in time.
    Wait,
}

/// What an enemy counts when a skill is thought of.
fn weight(foe: &Seen) -> f32 {
    match foe.rank {
        Rank::Common if foe.life < 0.2 => 0.35,
        Rank::Common => 1.0,
        Rank::Champion => 1.8,
        Rank::Elite => 2.6,
        Rank::Boss => 3.0,
    }
}

/// How much an attack would meet from here, aimed there.
fn meets(attack: &Attack, from: Vec2, aim: Vec2, foes: &[&Seen]) -> f32 {
    let way = (aim - from).normalize_or(Vec2::Y);
    let far = from.distance(aim);
    let sum = |shape: Shape, from: Vec2| -> f32 {
        let met = foes
            .iter()
            .filter(|foe| shape.touches(from, way, foe.at, foe.radius));
        met.map(|foe| weight(foe)).sum()
    };
    let lane = |length: f32, width: f32| Shape::Lane { length, width };
    let ring = |radius: f32| Shape::Ring { radius };
    match attack.what {
        What::Strike(shape @ Shape::Ring { .. }) => sum(shape, from),
        What::Strike(shape) => {
            let carry = (far - shape.reach() * 0.62).clamp(0.0, attack.lunge.0.max(0.0));
            sum(shape, from + way * carry)
        }
        What::Rush { width } => sum(lane(attack.lunge.0 + 0.5, width), from),
        What::Leap { range, radius } => sum(ring(radius), from + way * far.min(range)),
        What::Blink { radius, .. } => sum(ring(radius), from),
        What::Shots(volley) if volley.count > 1 => {
            let shape = Shape::Sweep {
                reach: volley.range * 0.8,
                arc: volley.spread,
            };
            sum(shape, from)
        }
        What::Shots(volley) => {
            let shape = lane(volley.range, volley.radius * 2.0);
            if volley.pierce {
                return sum(shape, from);
            }
            let first = foes
                .iter()
                .filter(|foe| shape.touches(from, way, foe.at, foe.radius))
                .min_by(|a, b| a.at.distance(from).total_cmp(&b.at.distance(from)));
            first.map_or(0.0, |first| {
                sum(ring(volley.burst), first.at).max(weight(first))
            })
        }
        What::Blast(blast) => {
            let middle = from + way * far.min(blast.range);
            sum(ring(blast.radius + blast.scatter * 0.5), middle)
        }
        What::Wave { range, .. } => sum(ring(range * 0.7), from),
        What::Ward { .. } | What::Nothing => 0.0,
    }
}

/// Takes the hero away from where they stand.
fn is_escape(attack: &Attack, order: Option<Order>) -> bool {
    matches!(attack.what, What::Blink { .. })
        || attack.lunge.0 < 0.0
        || order == Some(Order::Exchange)
}

impl Player {
    /// One frame of fighting. `walk` is where the errand leads, `prey` whom it is about.
    pub(super) fn fight(
        &mut self,
        world: &World,
        sight: &Sight,
        walk: Vec2,
        prey: Option<Entity>,
        intent: &mut Intent,
    ) {
        let ground = world.resource::<Ground>();
        let arsenal = world.get::<Arsenal>(self.hero).expect("a fighter");
        let pace = Self::pace(world, self.hero);
        self.drink(sight, arsenal, intent);

        let heeded = self.notice(sight);
        let answer = self.avoid(sight, &heeded, ground, arsenal, pace);
        let target = self.choose(sight, prey);
        let calm = target.is_none();

        // The pointer goes to the plan, else to the target, else ahead.
        let wanted = match (&self.hands.plan, target) {
            (Some(plan), _) => self.place_of(plan.aim, sight),
            (None, Some(foe)) => Some(foe.at),
            (None, None) => None,
        };
        let there = wanted.unwrap_or(sight.at + walk * 5.0);
        let near = self.point(there);
        let pointer = self.hands.pointer.unwrap_or(there);
        let over = ground.place(pointer);
        intent.ray = Some(Ray3d::new(over + Vec3::Y * 20.0, Dir3::NEG_Y));
        intent.aim = Some(over);

        match answer {
            Some(Answer::Roll(way)) => {
                intent.evade = true;
                intent.walk = way;
                self.hands.aside = None;
                return;
            }
            Some(Answer::Walk(way)) => {
                intent.walk = way;
                self.hands.aside = None;
                return;
            }
            Some(Answer::Wait) => return,
            None => {}
        }
        if calm {
            intent.walk = self.careful(sight, &heeded, walk);
            return;
        }
        let target = target.expect("somebody to fight").clone();
        self.use_skills(sight, &target, ground, arsenal, near, intent);
        if self.hands.plan.is_some() {
            return;
        }
        self.strike(sight, &target, &heeded, ground, arsenal, intent);
    }

    fn place_of(&self, aim: Aim, sight: &Sight) -> Option<Vec2> {
        match aim {
            Aim::At(at) => Some(at),
            Aim::Foe(body) => {
                let foe = sight.foes.iter().find(|foe| foe.body == body);
                foe.map(|foe| foe.at)
            }
        }
    }

    /// Moves the pointer; says how far it still is from where it should be.
    fn point(&mut self, there: Vec2) -> f32 {
        let hands = &mut self.hands;
        if self.now >= hands.off.1 {
            hands.off = (
                self.dice.spot(self.habits.off * 1.4),
                self.now + self.dice.between(0.25, 0.6),
            );
        }
        let share = 1.0 - (-STEP / self.habits.glide).exp();
        let from = hands.pointer.unwrap_or(there);
        let goal = there + hands.off.0;
        let now = from.lerp(goal, share);
        hands.pointer = Some(now);
        now.distance(goal)
    }

    /// The flask, a moment after life has become low.
    fn drink(&mut self, sight: &Sight, arsenal: &Arsenal, intent: &mut Intent) {
        let danger = self.quiet < 1.0;
        let low = if danger {
            sight.life < self.habits.thirst
        } else {
            // On the way there is time to be thrifty.
            sight.life < 0.35 || (sight.life < 0.6 && arsenal.flasks >= 2.0)
        };
        if !low || arsenal.flasks < 1.0 || self.now < self.hands.sipped {
            self.hands.sip = None;
            return;
        }
        let late = self.habits.react * self.dice.between(0.8, 2.2);
        let when = *self.hands.sip.get_or_insert(self.now + late);
        if self.now >= when {
            intent.potion = true;
            self.hands.sip = None;
            self.hands.sipped = self.now + 1.1;
        }
    }

    /// What is on its way and has been noticed; what this player misses is not among it.
    fn notice(&mut self, sight: &Sight) -> Vec<Danger> {
        let (now, habits) = (self.now, self.habits);
        self.hands.noticed.retain(|_, own| now - own.since < 9.0);
        let mut heeded = Vec::new();
        for danger in &sight.dangers {
            let dice = &mut self.dice;
            let own = self.hands.noticed.entry(danger.key).or_insert_with(|| {
                let share = habits.heed * if danger.marked { 1.0 } else { 0.6 };
                Notice {
                    since: now,
                    delay: habits.react * dice.between(0.8, 1.35),
                    slip: habits.slip * dice.between(-1.0, 1.0),
                    heeded: dice.chance(share),
                }
            });
            // Ground that goes on hurting is noticed by everybody in the end.
            let burns = danger.left <= 0.0 && danger.marked && now - own.since > 1.6;
            if (own.heeded && now - own.since >= own.delay) || burns {
                let mut danger = danger.clone();
                danger.left += own.slip;
                heeded.push(danger);
            }
        }
        heeded
    }

    /// Finds a way out of what is about to hurt.
    fn avoid(
        &mut self,
        sight: &Sight,
        heeded: &[Danger],
        ground: &Ground,
        arsenal: &Arsenal,
        pace: f32,
    ) -> Option<Answer> {
        let skin = BODY + 0.1;
        let mine: Vec<&Danger> = heeded
            .iter()
            .filter(|danger| danger.form.touches(sight.at, skin))
            .collect();
        let first = mine.iter().min_by(|a, b| a.left.total_cmp(&b.left))?;
        let may_roll = arsenal.evades >= 1.0;
        if let Form::Ring { at, .. } = first.form {
            // Nobody outruns a ring: through it, at the right moment.
            let way = (at - sight.at).normalize_or(Vec2::Y);
            return (may_roll && first.left < 0.22).then_some(Answer::Roll(way));
        }
        let safe = |spot: Vec2| {
            let held = |danger: &&Danger| !matches!(danger.form, Form::Ring { .. });
            let mut own = heeded.iter().filter(held);
            !own.any(|danger| danger.form.touches(spot, skin))
        };
        let crowded = |spot: Vec2| -> f32 {
            let near = sight.foes.iter().filter(|foe| foe.is_near_fighter());
            near.map(|foe| (2.6 - foe.at.distance(spot)).max(0.0)).sum()
        };
        let ways = (0..16).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0));
        let exit = ways
            .clone()
            .flat_map(|way| [0.5, 1.0, 1.6, 2.4, 3.4, 4.6].map(|far| (way, far)))
            .filter(|(way, far)| safe(sight.at + *way * *far))
            .map(|(way, far)| (far + 0.25 * crowded(sight.at + way * far), way, far))
            .filter(|(_, way, far)| ground.clear_way(sight.at, sight.at + *way * *far, 0.42))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, way, far)) = exit
            && sight.free
            && far / pace < first.left + 0.03
        {
            return Some(Answer::Walk(way));
        }
        // An evasion is too dear for a plain blow, unless there is little life left.
        let dear = !first.marked && sight.life > 0.45 && arsenal.evades < 2.0;
        if may_roll && !dear {
            if first.left > ROLL.0 - 0.04 {
                return Some(Answer::Wait);
            }
            let landing = |way: Vec2| {
                let far = [1.0, 0.7, 0.4].into_iter().map(|share| ROLL.1 * share);
                let far = far
                    .into_iter()
                    .find(|far| ground.clear_way(sight.at, sight.at + way * *far, 0.42));
                sight.at + way * far.unwrap_or(0.0)
            };
            let best = ways
                .map(|way| {
                    let spot = landing(way);
                    let gone = spot.distance(sight.at);
                    let bad = if safe(spot) { 0.0 } else { 6.0 };
                    (bad + crowded(spot) - gone * 0.4, way)
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))?;
            return Some(Answer::Roll(best.1));
        }
        // Too late for more than a step in the right direction.
        let (_, way, _) = exit?;
        if sight.free && first.marked {
            Some(Answer::Walk(way))
        } else {
            None
        }
    }

    /// Does not walk into what is about to hurt.
    fn careful(&self, sight: &Sight, heeded: &[Danger], walk: Vec2) -> Vec2 {
        let next = sight.at + walk * 0.8;
        let into = heeded.iter().any(|danger| {
            !matches!(danger.form, Form::Ring { .. })
                && danger.left < 1.1
                && danger.form.touches(next, BODY)
                && !danger.form.touches(sight.at, BODY)
        });
        if into { Vec2::ZERO } else { walk }
    }

    /// Whom to go for.
    fn choose<'a>(&mut self, sight: &'a Sight, prey: Option<Entity>) -> Option<&'a Seen> {
        let of = |body: Option<Entity>| {
            let body = body?;
            sight.foes.iter().find(|foe| foe.body == body)
        };
        let fights = sight.foes.iter().any(|foe| foe.fights);
        if !fights {
            self.hands.target = prey;
            return of(prey);
        }
        if let Some(own) = of(self.hands.target).filter(|foe| foe.fights)
            && self.now < self.hands.choose
        {
            return Some(own);
        }
        let clever = self.person != Person::New;
        let cost = |foe: &Seen| {
            let far = foe.at.distance(sight.at);
            if !clever {
                return far;
            }
            // Those who are nearly gone and those who shoot first; the great ones at last.
            let soon = if foe.life < 0.35 { 2.0 } else { 0.0 };
            let shoots = if foe.role == Role::Shooter { 2.0 } else { 0.0 };
            let great = match foe.rank {
                Rank::Common => 0.0,
                Rank::Champion => 1.0,
                Rank::Elite | Rank::Boss => 3.0,
            };
            let same = if Some(foe.body) == self.hands.target {
                1.5
            } else {
                0.0
            };
            far + great - soon - shoots - same
        };
        let best = sight
            .foes
            .iter()
            .filter(|foe| foe.fights)
            .min_by(|a, b| cost(a).total_cmp(&cost(b)))?;
        self.hands.target = Some(best.body);
        self.hands.choose = self.now + 0.4 + self.habits.react;
        Some(best)
    }

    /// Thinks of skills, and presses the key of the one that was chosen.
    fn use_skills(
        &mut self,
        sight: &Sight,
        target: &Seen,
        ground: &Ground,
        arsenal: &Arsenal,
        near: f32,
        intent: &mut Intent,
    ) {
        let now = self.now;
        if let Some(plan) = &mut self.hands.plan {
            let used = arsenal.wait[plan.index] > 0.33;
            if used || now - plan.since > 0.8 || !arsenal.affords(plan.index) {
                self.hands.plan = None;
                self.hands.think = now + self.pause();
                return;
            }
            if near < 0.6 && now >= plan.pressed {
                let press = Press {
                    new: true,
                    held: true,
                };
                match plan.slot {
                    Slot::Step => intent.skills[0] = press,
                    Slot::Field => intent.skills[1] = press,
                    Slot::Finish => intent.skills[2] = press,
                    Slot::Great => intent.ultimate = press,
                }
                plan.pressed = now + 0.13;
            }
            return;
        }
        if now < self.hands.think {
            return;
        }
        self.hands.plan = self.think_of(sight, target, ground, arsenal);
        if self.hands.plan.is_none() {
            // Looks at the picture again a moment later.
            self.hands.think = now + 0.12;
        }
    }

    /// Seconds until the next skill comes to mind.
    fn pause(&mut self) -> f32 {
        let recall = self.habits.recall;
        match self.person {
            Person::New => -recall * (1.0 - self.dice.roll()).max(0.02).ln(),
            _ => recall * self.dice.between(0.5, 1.5),
        }
    }

    /// The skill that is worth its price now.
    fn think_of(
        &mut self,
        sight: &Sight,
        target: &Seen,
        ground: &Ground,
        arsenal: &Arsenal,
    ) -> Option<Plan> {
        let clever = self.person != Person::New;
        let at = sight.at;
        let seen: Vec<&Seen> = sight
            .foes
            .iter()
            .filter(|foe| ground.sees(at, foe.at))
            .collect();
        let close = |within: f32| {
            let near = seen
                .iter()
                .filter(|foe| foe.fights && foe.is_near_fighter());
            near.filter(|foe| foe.at.distance(at) - foe.radius < within)
                .count()
        };
        let pressed = close(2.6);
        let rich = arsenal.resource >= arsenal.most * 0.8;
        let mut best: Option<(f32, Plan)> = None;
        for slot in [Slot::Great, Slot::Field, Slot::Finish, Slot::Step] {
            let Some((index, skill)) = arsenal.skill(slot) else {
                continue;
            };
            if self.taste.idle[slot as usize] || !arsenal.affords(index) {
                continue;
            }
            let mut attack = skill.spirit.as_ref().unwrap_or(&skill.attack).clone();
            for (own, twist) in &arsenal.twists {
                if *own == index {
                    twist.apply(&mut attack);
                }
            }
            let plan = |aim: Aim| Plan {
                slot,
                index,
                aim,
                since: self.now,
                pressed: self.now,
            };
            // What guards the own life is used when it is needed.
            let guards = skill.barrier > 0.0 && sight.life < 0.65 && close(7.0) > 0;
            let flees = is_escape(&attack, skill.order);
            if flees || guards {
                let cornered = pressed >= 2 || (pressed == 1 && sight.life < 0.4);
                let useful = match skill.order {
                    Some(Order::Exchange) => {
                        let far = sight.spirit.map(|(spot, _)| spot.distance(at));
                        far.is_some_and(|far| far > 3.5)
                    }
                    _ => true,
                };
                if clever && useful && (guards || cornered) {
                    let aim = match attack.what {
                        What::Blink { range, .. } => {
                            Aim::At(self.refuge(sight, target, ground, range * 0.85))
                        }
                        _ => Aim::Foe(target.body),
                    };
                    return Some(plan(aim));
                }
                if clever && flees {
                    continue;
                }
            }
            let (aim, sum) = match skill.order {
                // The spirit does it; who is near enough counts.
                Some(Order::Rage | Order::Choir | Order::Guard) => {
                    let near = seen.iter().filter(|foe| foe.at.distance(at) < 9.0);
                    let sum: f32 = near.map(|foe| weight(foe)).sum();
                    let there = sight.spirit.is_some() || skill.order == Some(Order::Choir);
                    (Aim::Foe(target.body), if there { sum } else { 0.0 })
                }
                order => {
                    let from = match (order, sight.spirit) {
                        (Some(Order::Leap), Some((spot, _))) => spot,
                        // It appears where the hero points.
                        (Some(Order::Burst), _) => target.at,
                        (Some(Order::Leap), None) => continue,
                        _ => at,
                    };
                    let mut most = (Aim::Foe(target.body), 0.0);
                    for foe in seen.iter().filter(|foe| foe.at.distance(at) < 13.0) {
                        let from = if order == Some(Order::Burst) {
                            foe.at
                        } else {
                            from
                        };
                        let mut sum = meets(&attack, from, foe.at, &seen);
                        if foe.body == target.body {
                            sum += 0.1;
                        }
                        if sum > most.1 {
                            most = (Aim::Foe(foe.body), sum);
                        }
                    }
                    most
                }
            };
            let need = match slot {
                Slot::Great => self.habits.great,
                _ if rich && clever => self.habits.need * 0.55,
                _ => self.habits.need,
            };
            if sum < need {
                continue;
            }
            let hits = 1.0 + attack.again.0 as f32;
            let fond = self.taste.fond == Some(slot);
            let value = sum * (attack.damage * hits).max(1.5) * if fond { 5.0 } else { 1.0 };
            if best.as_ref().is_none_or(|(most, _)| value > *most) {
                best = Some((value, plan(aim)));
            }
        }
        best.map(|(_, plan)| plan)
    }

    /// How good a place is for somebody who shoots.
    fn comfort(&self, sight: &Sight, target: &Seen, heeded: &[Danger], spot: Vec2) -> f32 {
        let mut sum = -0.35 * (spot.distance(target.at) - RANGE).abs();
        for foe in &sight.foes {
            let gap = foe.at.distance(spot) - foe.radius;
            if foe.fights && foe.is_near_fighter() {
                sum -= (4.2 - gap).max(0.0).powi(2) * 0.6;
            } else if !foe.fights {
                // Others need not be woken.
                sum -= (11.0 - gap).max(0.0) * 0.5;
            }
        }
        let into = heeded.iter().any(|danger| {
            !matches!(danger.form, Form::Ring { .. }) && danger.form.touches(spot, BODY)
        });
        sum - if into { 20.0 } else { 0.0 }
    }

    /// The best place at some distance.
    fn refuge(&self, sight: &Sight, target: &Seen, ground: &Ground, far: f32) -> Vec2 {
        let ways = (0..16).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0));
        let spots = ways.map(|way| sight.at + way * far);
        let good = |spot: &Vec2| ground.fits(*spot, 0.5) && ground.sees(sight.at, *spot);
        let of = |spot: Vec2| self.comfort(sight, target, &[], spot);
        spots
            .filter(good)
            .max_by(|a, b| of(*a).total_cmp(&of(*b)))
            .unwrap_or(sight.at)
    }

    /// The plain attack: gets there, strikes, and steps aside in between.
    fn strike(
        &mut self,
        sight: &Sight,
        target: &Seen,
        heeded: &[Danger],
        ground: &Ground,
        arsenal: &Arsenal,
        intent: &mut Intent,
    ) {
        let basic = &arsenal.class.basic[0];
        let shoots = matches!(basic.what, What::Shots(_));
        let gap = sight.at.distance(target.at) - target.radius;
        let sees = ground.sees(sight.at, target.at);
        if let Some((way, until)) = self.hands.aside {
            if self.now < until && sight.free {
                intent.walk = self.careful(sight, heeded, way);
                return;
            }
            self.hands.aside = None;
        }
        // A drop of life that lies near is worth a few steps.
        if self.habits.nimble && sight.life < 0.55 && sight.free {
            let drop = sight.lying.iter().filter(|own| own.what == Prize::Life);
            let near = drop
                .map(|own| own.at)
                .filter(|spot| spot.distance(sight.at) < 6.0 && ground.sees(sight.at, *spot))
                .min_by(|a, b| a.distance(sight.at).total_cmp(&b.distance(sight.at)));
            if let Some(spot) = near {
                let way = self
                    .feet
                    .toward(ground, self.chapter, sight.at, spot, self.now);
                intent.walk = self.careful(sight, heeded, way);
                return;
            }
        }
        let reach = if shoots {
            basic.what.range(0.0) * 0.72
        } else {
            basic.what.range(basic.lunge.0 * 0.55)
        };
        if gap > reach || !sees {
            let way = self
                .feet
                .toward(ground, self.chapter, sight.at, target.at, self.now);
            intent.walk = self.careful(sight, heeded, way);
            return;
        }
        // Who shoots does not let them come close.
        let hunted = sight.foes.iter().any(|foe| {
            foe.fights && foe.is_near_fighter() && foe.at.distance(sight.at) - foe.radius < 3.4
        });
        if shoots && hunted && self.habits.nimble && sight.free && self.now >= self.hands.look {
            self.hands.look = self.now + 0.55;
            let here = self.comfort(sight, target, heeded, sight.at);
            let ways = (0..16).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0));
            let best = ways
                .filter(|way| ground.clear_way(sight.at, sight.at + *way * 2.4, 0.42))
                .map(|way| {
                    (
                        self.comfort(sight, target, heeded, sight.at + way * 2.4),
                        way,
                    )
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((value, way)) = best
                && value > here + 0.6
            {
                self.hands.aside = Some((way, self.now + 0.36));
                intent.walk = way;
                return;
            }
        }
        intent.strike = Press {
            new: true,
            held: true,
        };
    }
}
