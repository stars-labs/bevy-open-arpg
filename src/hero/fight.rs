//! How the hero fights: the chain of basic attacks, skills, the evasion, the flask.

use super::Hero;
use super::class::{Class, ClassId, Order, Rune, Skill, Slot};
use super::sheet::{Sheet, Stat, Virtue};
use super::steer::{Focus, Route};
use super::talent::Twist;
use super::virtue::Memory;
use crate::actor::{Act, Body};
use crate::combat::{
    Attack, Hurt, Kind, Performed, Power, Side, Source, Swing, Vitals, What, start,
};
use crate::dice::Dice;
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
    /// How talents change the skills, by their index.
    pub twists: Vec<(usize, Twist)>,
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
    /// What the spirit will be told when the gesture is done.
    order: Option<Ordered>,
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
            twists: Vec::new(),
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
            order: None,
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

    /// Puts a skill into the slot it is made for.
    pub fn choose(&mut self, index: usize, level: u32) -> bool {
        let may = self
            .class
            .skills
            .get(index)
            .is_some_and(|skill| skill.level <= level);
        if may {
            self.chosen[self.class.skills[index].slot as usize] = Some(index);
        }
        may
    }

    /// Works one of its two runes into a skill, or takes it out again.
    pub fn engrave(&mut self, index: usize, rune: Option<bool>, level: u32) -> bool {
        let may = self
            .class
            .skills
            .get(index)
            .is_some_and(|skill| skill.rune_level() <= level);
        if may {
            self.runes[index] = rune;
        }
        may
    }

    pub fn affords(&self, index: usize) -> bool {
        self.wait[index] <= 0.0 && self.resource >= self.class.skills[index].cost
    }

    /// An attack that belongs to a skill, with the rune and the talents worked into it.
    fn work_into(&self, index: usize, attack: &Attack) -> Attack {
        let mut attack = attack.clone();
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
        for (_, twist) in self.twists.iter().filter(|(own, _)| *own == index) {
            twist.apply(&mut attack);
        }
        attack.source = Source::Skill;
        attack
    }

    /// How many more of the dead a skill raises.
    fn more(&self, index: usize) -> u32 {
        let own = self.twists.iter().filter(|(own, _)| *own == index);
        own.map(|(_, twist)| match twist {
            Twist::More(more) => *more,
            _ => 0,
        })
        .sum()
    }

    /// Seconds a skill needs before it can be used again.
    pub fn cooldown(&self, index: usize, sheet: &Sheet) -> f32 {
        let own = self.twists.iter().filter(|(own, _)| *own == index);
        let quicker = own.fold(1.0, |k, (_, twist)| match twist {
            Twist::Quicker(share) => k * (1.0 - share),
            _ => k,
        });
        self.class.skills[index].cooldown * quicker * (1.0 - sheet.cooling())
    }

    pub fn rune(&self, index: usize) -> Option<Rune> {
        let (first, second) = self.class.skills[index].runes;
        self.runes[index].map(|other| if other { second } else { first })
    }
}

/// The Soulbinder has given an order.
#[derive(Message, Clone, Debug)]
pub struct Ordered {
    pub order: Order,
    pub aim: Vec2,
    /// The blow that belongs to it.
    pub attack: Option<Attack>,
    /// How many more of the dead rise.
    pub more: u32,
}

/// Something the hero could not do, for the interface to say why.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    NotReady(Slot),
    NoResource(Slot),
    NotKnown(Slot),
    NoFlask,
}

impl Refused {
    /// Whose key it was.
    pub fn slot(self) -> Option<Slot> {
        match self {
            Self::NotReady(slot) | Self::NoResource(slot) | Self::NotKnown(slot) => Some(slot),
            Self::NoFlask => None,
        }
    }
}

/// The last deed has had its moments; what is left of it can be cut short.
pub fn nearly_done(act: &Act) -> bool {
    act.fall.is_none()
        && act
            .deed()
            .is_none_or(|deed| deed.time - deed.last_beat() >= deed.recovery * HASTE)
}

type Itself<'a> = (
    &'a mut Arsenal,
    &'a mut Act,
    &'a mut Body,
    &'a mut Swing,
    &'a mut Vitals,
    &'a mut Route,
    &'a Transform,
    &'a Sheet,
    &'a Memory,
);

/// Turns the wishes of the player into deeds.
pub fn fight(
    time: Res<Time>,
    intent: Res<Intent>,
    focus: Res<Focus>,
    mut dice: ResMut<Dice>,
    mut hero: Query<Itself, With<Hero>>,
    mut refused: MessageWriter<Refused>,
) {
    let Ok((
        mut arsenal,
        mut act,
        mut body,
        mut swing,
        mut vitals,
        mut route,
        place,
        sheet,
        memory,
    )) = hero.single_mut()
    else {
        return;
    };
    let dt = time.delta_secs();
    let arsenal = &mut *arsenal;
    for wait in &mut arsenal.wait {
        *wait = (*wait - dt).max(0.0);
    }
    let back = EVADE_BACK / (1.0 + sheet.get(Stat::Evade));
    arsenal.evades = (arsenal.evades + dt / back).min(EVADES);
    let regen = arsenal.class.resource.regen * (1.0 + sheet.get(Stat::Flow));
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
            let gift = FLASK.0 * (1.0 + sheet.get(Stat::Flask));
            arsenal.sip = (vitals.most * gift / FLASK.1, FLASK.1);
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
                refused.write(Refused::NotKnown(slot));
            }
            Some((index, _)) if arsenal.wait[index] > PATIENCE => {
                refused.write(Refused::NotReady(slot));
            }
            Some((_, skill)) if arsenal.resource < skill.cost => {
                refused.write(Refused::NoResource(slot));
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
    {
        arsenal.wish = None;
        arsenal.order = None;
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
            stay: 0.0,
            look: "evade",
            source: Source::Basic,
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
        if skill.slot == Slot::Great {
            if sheet.has(Virtue::Overflow) {
                arsenal.wait.fill(0.0);
            }
            arsenal.wait[index] = arsenal.cooldown(index, sheet);
        } else if sheet.has(Virtue::Echo) && dice.chance(0.20) {
            arsenal.wait[index] = 0.0;
        } else {
            arsenal.resource -= skill.cost;
            arsenal.wait[index] = arsenal.cooldown(index, sheet);
        }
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
        let harder = (1.0 + sheet.get(Stat::Skill)) * memory.hunger();
        let ready = |attack: &Attack| {
            let mut attack = arsenal.work_into(index, attack);
            attack.damage *= harder;
            attack
        };
        let attack = ready(&skill.attack);
        let order = skill.order.map(|order| Ordered {
            order,
            aim,
            attack: skill.spirit.as_ref().map(ready),
            more: arsenal.more(index),
        });
        arsenal.order = order;
        body.facing = (aim - at).x.atan2((aim - at).y);
        start(attack, &mut act, &mut body, &mut swing, at, aim, None, slow);
        return;
    }
    let Some(aim) = route.strike.take() else {
        return;
    };
    arsenal.order = None;
    if arsenal.chain <= 0.0 {
        arsenal.link = 0;
    }
    let basic = &arsenal.class.basic;
    let mut attack = basic[arsenal.link % basic.len()].clone();
    attack.damage *= (1.0 + sheet.get(Stat::Basic)) * memory.hunger();
    let pace = slow * (1.0 + sheet.get(Stat::Haste));
    arsenal.link += 1;
    arsenal.chain = attack.secs() / pace + CHAIN;
    arsenal.earned = arsenal.class.resource.gain * (1.0 + sheet.get(Stat::Flow));
    arsenal.reap = 0.0;
    start(attack, &mut act, &mut body, &mut swing, at, aim, None, pace);
}

/// An order is given at the height of the gesture, not before.
pub fn give_order(
    mut performed: MessageReader<Performed>,
    mut ordered: MessageWriter<Ordered>,
    mut hero: Query<(Entity, &mut Arsenal), With<Hero>>,
) {
    let Ok((hero, mut arsenal)) = hero.single_mut() else {
        return;
    };
    for _ in performed.read().filter(|deed| deed.by == hero) {
        if let Some(order) = arsenal.bypass_change_detection().order.take() {
            ordered.write(order);
        }
    }
}

/// What the hero gets for blows that meet somebody, and what a wound costs.
pub fn reward(
    mut hurts: MessageReader<Hurt>,
    mut slain: MessageReader<Slain>,
    mut hero: Query<(Entity, &mut Arsenal, &mut Vitals, &Sheet), With<Hero>>,
) {
    let Ok((hero, mut arsenal, mut vitals, sheet)) = hero.single_mut() else {
        return;
    };
    for hurt in hurts.read() {
        if hurt.to == hero {
            arsenal.unhurt = 0.0;
        } else if hurt.by == Some(hero) && !hurt.drain && hurt.source != Source::Virtue {
            if hurt.source == Source::Basic {
                let earned = std::mem::take(&mut arsenal.earned);
                arsenal.resource = (arsenal.resource + earned).min(arsenal.most);
            }
            vitals.heal(sheet.get(Stat::LifeOnHit));
            if hurt.source == Source::Skill && arsenal.reap > 0.0 {
                vitals.heal(arsenal.reap);
            }
        }
    }
    for _ in slain.read() {
        arsenal.flasks = (arsenal.flasks + 0.08).min(FLASKS);
        vitals.heal(sheet.get(Stat::LifeOnKill));
    }
}

/// Everything a hero needs to fight. The numbers come with the first tally.
pub fn fighter(arsenal: Arsenal) -> impl Bundle {
    let class = arsenal.class;
    let mut power = Power::plain(class.strength);
    power.far = class.passive.far;
    power.desperate = class.passive.desperate;
    (
        arsenal,
        Vitals::new(Side::Hero, class.life, class.poise),
        power,
        Swing::default(),
        Sheet::default(),
        Memory::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Arena;
    use crate::hero::ClassId;
    use crate::world::Ground;
    use bevy::ecs::message::MessageCursor;

    /// What the hero could not do when both keys were pressed.
    fn refused(arena: &mut Arena) -> Vec<Refused> {
        let mut intent = arena.intent();
        intent.skills[2].new = true;
        intent.ultimate.new = true;
        arena.step();
        let all = arena.app.world().resource::<Messages<Refused>>();
        let mut reader: MessageCursor<Refused> = all.get_cursor();
        reader.read(all).copied().collect()
    }

    #[test]
    fn a_refusal_names_the_key_and_the_reason() {
        let mut arena = Arena::new(ClassId::Warden, 1, Ground::flat(1), 1);
        let hero = arena.hero;
        arena.change::<Arsenal>(hero, |arsenal| arsenal.resource = 0.0);
        assert_eq!(
            refused(&mut arena),
            [
                Refused::NoResource(Slot::Finish),
                Refused::NotKnown(Slot::Great)
            ]
        );
    }
}
