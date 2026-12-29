//! How the hero fights: the chain of basic attacks, skills, the evasion, the flask.

use super::Hero;
use super::class::{Class, ClassId, Order, Rune, Skill, Slot};
use super::steer::{Focus, Route};
use crate::actor::{Act, Body};
use crate::combat::{Attack, Hurt, Kind, Power, Side, Swing, Vitals, What, start};
use crate::foe::Slain;
use crate::input::Intent;
use bevy::prelude::*;

/// Seconds a wish waits for the hero to be free.
const PATIENCE: f32 = 0.32;
/// The next blow of a chain must follow within this time.
const CHAIN: f32 = 0.55;
/// Share of the recovery that must have passed before the next deed cuts it short.
const HASTE: f32 = 0.42;
const EVADE_SECS: f32 = 0.40;
const EVADE_REACH: f32 = 4.8;
const EVADES: f32 = 2.0;
const EVADE_BACK: f32 = 3.2;
pub const FLASKS: f32 = 4.0;
/// Share of life a flask gives back, and the seconds that takes.
const FLASK: (f32, f32) = (0.42, 0.9);

/// The hero as a fighter: what they can do and when they can do it again.
#[derive(Component, Debug)]
pub struct Arsenal {
    pub class: &'static Class,
    /// The chosen skill of each slot, as an index into the skills of the class.
    pub chosen: [Option<usize>; 4],
    /// The chosen rune of each skill: none, the first, the second.
    pub runes: Vec<Option<bool>>,
    /// Seconds until each skill can be used again.
    pub wait: Vec<f32>,
    pub resource: f32,
    pub most: f32,
    /// Evasions and flasks that are left; the parts of one grow back.
    pub evades: f32,
    pub flasks: f32,
    /// Life that still flows from the last flask, for each second, and for how long.
    sip: (f32, f32),
    link: usize,
    chain: f32,
    wish: Option<(Wish, f32)>,
    /// Resource for the basic attack once it has met somebody.
    earned: f32,
    /// Life for each enemy a skill meets.
    reap: f32,
    /// Seconds since the last wound.
    unhurt: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Wish {
    Skill(usize),
    Evade,
}

impl Arsenal {
    pub fn new(id: ClassId, level: u32) -> Self {
        let class = id.class();
        let mut arsenal = Self {
            class,
            chosen: [None; 4],
            runes: vec![None; class.skills.len()],
            wait: vec![0.0; class.skills.len()],
            resource: class.resource.start,
            most: class.resource.most,
            evades: EVADES,
            flasks: FLASKS,
            sip: (0.0, 0.0),
            link: 0,
            chain: 0.0,
            wish: None,
            earned: 0.0,
            reap: 0.0,
            unhurt: 100.0,
        };
        arsenal.learn(level);
        arsenal
    }

    /// Puts newly opened skills into slots that are still empty.
    pub fn learn(&mut self, level: u32) {
        for (index, skill) in self.class.skills.iter().enumerate() {
            let slot = &mut self.chosen[skill.slot as usize];
            if skill.level <= level && slot.is_none() {
                *slot = Some(index);
            }
        }
    }

    pub fn skill(&self, slot: Slot) -> Option<(usize, &'static Skill)> {
        self.chosen[slot as usize].map(|index| (index, &self.class.skills[index]))
    }

    pub fn affords(&self, index: usize) -> bool {
        self.wait[index] <= 0.0 && self.resource >= self.class.skills[index].cost
    }

    /// A skill's attack with the rune worked into it.
    fn attack_of(&self, index: usize) -> Attack {
        let skill = &self.class.skills[index];
        let mut attack = skill.attack.clone();
        match self.rune(index) {
            Some(Rune::Expose) => attack.gift.expose = attack.gift.expose.max(4.0),
            Some(Rune::Hemorrhage) => attack.gift.bleed += 0.14,
            Some(Rune::Ember) => {
                attack.gift.burn += 0.14;
                if attack.kind == Kind::Steel {
                    attack.kind = Kind::Ember;
                }
            }
            Some(Rune::Frost) => {
                attack.gift.chill = attack.gift.chill.max(2.5) + 0.5;
                if attack.kind == Kind::Steel {
                    attack.kind = Kind::Frost;
                }
            }
            Some(Rune::Cleanse | Rune::Reap) | None => {}
        }
        attack
    }

    pub fn rune(&self, index: usize) -> Option<Rune> {
        let (first, second) = self.class.skills[index].runes;
        self.runes[index].map(|other| if other { second } else { first })
    }
}

/// The Soulbinder has given an order.
#[derive(Message, Clone, Copy, Debug)]
pub struct Ordered {
    pub order: Order,
    pub aim: Vec2,
}

/// Something the hero could not do, for the interface to say why.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    NotReady,
    NoResource,
    NoFlask,
    NotKnown,
}

/// The last deed has had its moments; what is left of it can be cut short.
pub fn nearly_done(act: &Act) -> bool {
    act.fall.is_none()
        && act.dazed <= 0.0
        && act.deed().is_none_or(|deed| {
            let beats = deed.again.0 as f32 * deed.again.1;
            deed.time - deed.windup - beats >= (deed.recovery - beats) * HASTE
        })
}

type Itself<'a> = (
    &'a mut Arsenal,
    &'a mut Act,
    &'a mut Body,
    &'a mut Swing,
    &'a mut Vitals,
    &'a mut Route,
    &'a Transform,
);

/// Turns the wishes of the player into deeds.
pub fn fight(
    time: Res<Time>,
    intent: Res<Intent>,
    focus: Res<Focus>,
    mut hero: Query<Itself, With<Hero>>,
    mut ordered: MessageWriter<Ordered>,
    mut refused: MessageWriter<Refused>,
) {
    let Ok((mut arsenal, mut act, mut body, mut swing, mut vitals, mut route, place)) =
        hero.single_mut()
    else {
        return;
    };
    let dt = time.delta_secs();
    let arsenal = &mut *arsenal;
    for wait in &mut arsenal.wait {
        *wait = (*wait - dt).max(0.0);
    }
    arsenal.evades = (arsenal.evades + dt / EVADE_BACK).min(EVADES);
    let regen = arsenal.class.resource.regen;
    arsenal.resource = (arsenal.resource + regen * dt).min(arsenal.most);
    arsenal.chain -= dt;
    arsenal.unhurt += dt;
    if vitals.dead {
        return;
    }
    if arsenal.sip.1 > 0.0 {
        let share = arsenal.sip.1.min(dt);
        arsenal.sip.1 -= share;
        vitals.heal(arsenal.sip.0 * share);
    }
    if let Some((after, each, most)) = arsenal.class.passive.ward
        && arsenal.unhurt > after
    {
        let most = vitals.most * most;
        if vitals.barrier < most {
            vitals.barrier = (vitals.barrier + vitals.most * each * dt).min(most);
        }
    }

    if intent.potion {
        if arsenal.flasks < 1.0 {
            refused.write(Refused::NoFlask);
        } else if vitals.life < vitals.most && arsenal.sip.1 <= 0.0 {
            arsenal.flasks -= 1.0;
            arsenal.sip = (vitals.most * FLASK.0 / FLASK.1, FLASK.1);
        }
    }

    // The latest wish counts and waits a moment for its chance.
    if intent.evade {
        arsenal.wish = Some((Wish::Evade, PATIENCE));
    }
    let slots = [
        (intent.skills[0], Slot::Step),
        (intent.skills[1], Slot::Field),
        (intent.skills[2], Slot::Finish),
        (intent.ultimate, Slot::Great),
    ];
    for (wanted, slot) in slots {
        if !wanted.new {
            continue;
        }
        match arsenal.skill(slot) {
            None => {
                refused.write(Refused::NotKnown);
            }
            Some((index, _)) if arsenal.wait[index] > PATIENCE => {
                refused.write(Refused::NotReady);
            }
            Some((_, skill)) if arsenal.resource < skill.cost => {
                refused.write(Refused::NoResource);
            }
            Some((index, _)) => arsenal.wish = Some((Wish::Skill(index), PATIENCE)),
        }
    }
    if let Some((_, left)) = &mut arsenal.wish {
        *left -= dt;
        if *left <= 0.0 {
            arsenal.wish = None;
        }
    }

    let at = place.translation.xz();
    let aim = focus.aim(&intent, at, body.way());
    let slow = vitals.pace();

    if let Some((Wish::Evade, _)) = arsenal.wish
        && arsenal.evades >= 1.0
        && act.fall.is_none()
        && act.dazed <= 0.0
    {
        arsenal.wish = None;
        arsenal.evades -= 1.0;
        let way = if intent.walk != Vec2::ZERO {
            intent.walk.normalize()
        } else {
            (aim - at).normalize_or(body.way())
        };
        route.forget();
        vitals.elusive = EVADE_SECS;
        body.facing = way.x.atan2(way.y);
        let evade = Attack {
            clip: "roll",
            windup: EVADE_SECS,
            recovery: 0.14,
            damage: 0.0,
            kind: Kind::Steel,
            what: What::Nothing,
            push: 0.0,
            shake: 0.0,
            gift: default(),
            lunge: (EVADE_REACH, EVADE_SECS),
            tell: false,
            again: (0, 0.0),
            look: "evade",
        };
        start(
            evade,
            &mut act,
            &mut body,
            &mut swing,
            at,
            at + way,
            None,
            1.0,
        );
        return;
    }
    if !nearly_done(&act) {
        return;
    }
    if let Some((Wish::Skill(index), _)) = arsenal.wish
        && arsenal.affords(index)
    {
        arsenal.wish = None;
        let skill = &arsenal.class.skills[index];
        arsenal.resource -= skill.cost;
        arsenal.wait[index] = skill.cooldown;
        arsenal.link = 0;
        arsenal.reap = 0.0;
        match arsenal.rune(index) {
            Some(Rune::Cleanse) => {
                vitals.cleanse();
                vitals.barrier += vitals.most * 0.06;
            }
            Some(Rune::Reap) => arsenal.reap = vitals.most * 0.03,
            _ => {}
        }
        if skill.barrier > 0.0 {
            vitals.barrier = vitals.barrier.max(vitals.most * skill.barrier);
        }
        vitals.elusive = vitals.elusive.max(skill.elusive);
        route.forget();
        let attack = arsenal.attack_of(index);
        body.facing = (aim - at).x.atan2((aim - at).y);
        start(attack, &mut act, &mut body, &mut swing, at, aim, None, slow);
        if let Some(order) = skill.order {
            ordered.write(Ordered { order, aim });
        }
        return;
    }
    let Some(aim) = route.strike.take() else {
        return;
    };
    if arsenal.chain <= 0.0 {
        arsenal.link = 0;
    }
    let basic = &arsenal.class.basic;
    let attack = basic[arsenal.link % basic.len()].clone();
    arsenal.link += 1;
    arsenal.chain = (attack.windup + attack.recovery) / slow + CHAIN;
    arsenal.earned = arsenal.class.resource.gain;
    arsenal.reap = 0.0;
    start(attack, &mut act, &mut body, &mut swing, at, aim, None, slow);
}

/// What the hero gets for blows that meet somebody, and what a wound costs.
pub fn reward(
    mut hurts: MessageReader<Hurt>,
    mut slain: MessageReader<Slain>,
    mut hero: Query<(Entity, &mut Arsenal, &mut Vitals), With<Hero>>,
) {
    let Ok((hero, mut arsenal, mut vitals)) = hero.single_mut() else {
        return;
    };
    for hurt in hurts.read() {
        if hurt.to == hero {
            arsenal.unhurt = 0.0;
        } else if hurt.by == Some(hero) && !hurt.drain {
            let earned = std::mem::take(&mut arsenal.earned);
            arsenal.resource = (arsenal.resource + earned).min(arsenal.most);
            if arsenal.reap > 0.0 {
                let reap = arsenal.reap;
                vitals.heal(reap);
            }
        }
    }
    for _ in slain.read() {
        arsenal.flasks = (arsenal.flasks + 0.08).min(FLASKS);
    }
}

/// Everything a hero needs to fight.
pub fn fighter(id: ClassId, level: u32) -> impl Bundle {
    let class = id.class();
    let mut vitals = Vitals::new(Side::Hero, class.life, class.poise);
    vitals.armour = class.armour;
    let mut power = Power::plain(class.strength);
    power.crit = 0.06;
    power.crit_size = 1.75;
    power.far = class.passive.far;
    power.desperate = class.passive.desperate;
    (Arsenal::new(id, level), vitals, power, Swing::default())
}
