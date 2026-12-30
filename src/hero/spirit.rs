//! Those who fight at the hero's side: the Soulbinder's spirit, and the dead that rise for
//! a while. They strike at what the hero fights, and at nothing that still rests.

use super::class::{ClassId, Order};
use super::fight::{Arsenal, Ordered};
use super::steer::Focus;
use super::{Hero, Sheet, Stat};
use crate::GameState;
use crate::actor::{Act, Body, Deed, Fall, Looks, Marks};
use crate::combat::{
    Attack, Gift, Hurt, Performed, Power, Side, Swing, Vitals, What, Word, landing, name, start,
};
use crate::data::load_ron;
use crate::foe::{Corpse, Mind};
use crate::world::{Ground, Trail, way_to};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use serde::Deserialize;
use std::sync::OnceLock;

/// Seconds until a spirit gathers again that was torn apart, and one that gave itself up.
const TORN: f32 = 8.0;
const SPENT: f32 = 5.0;
/// How long a spirit rages and stands guard, and how long the dead stay.
const RAGE: f32 = 7.0;
const GUARD: f32 = 5.0;
const CHOIR: f32 = 12.0;
/// How many of the dead rise before talents.
const VOICES: u32 = 4;
/// How far around the hero they look for somebody to fight.
const WATCH: f32 = 10.0;
/// How far from the hero a spirit can be sent to burst.
const THROW: f32 = 9.0;
/// Farther from the hero than this they lose their way, and come back at once.
const LOST: f32 = 17.0;
/// A guarding spirit is this much harder to hurt, and draws those who are this near.
const HARDENED: f32 = 0.45;
pub const LURE: f32 = 7.5;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kin {
    #[serde(deserialize_with = "name")]
    figure: Word,
    #[serde(default, deserialize_with = "crate::combat::held")]
    right: Option<Word>,
    life: f32,
    strength: f32,
    armour: f32,
    poise: f32,
    radius: f32,
    weight: f32,
    run: f32,
    pause: f32,
    strikes: Vec<Attack>,
}

fn kins() -> &'static HashMap<String, Kin> {
    static ALL: OnceLock<HashMap<String, Kin>> = OnceLock::new();
    ALL.get_or_init(|| load_ron("companions.ron"))
}

/// The figures of all who may fight at the hero's side.
pub fn companions() -> impl Iterator<Item = &'static str> {
    kins().values().map(|kin| kin.figure)
}

/// What ties a hero to the spirit.
#[derive(Component, Debug, Default)]
pub struct Bond {
    pub spirit: Option<Entity>,
    /// Seconds until it gathers again.
    pub gone: f32,
    order: Option<Ordered>,
}

/// Fights for the hero.
#[derive(Component, Debug)]
pub struct Spirit {
    kin: &'static Kin,
    /// Seconds it stays; the bound one stays for good.
    left: f32,
    pause: f32,
    link: usize,
    pub rage: f32,
    /// What its blows do beside the damage: those of a spirit while it rages, those of the
    /// dead as long as they stay.
    fury: Gift,
    pub guard: f32,
    /// Gives itself up with the blow that it is carrying out.
    offers: bool,
}

type Kindred<'a> = (
    Entity,
    &'a mut Spirit,
    &'a mut Vitals,
    &'a mut Power,
    &'a mut Act,
    &'a mut Body,
    &'a mut Swing,
    &'a Transform,
);

fn call(
    commands: &mut Commands,
    ground: &Ground,
    id: &str,
    at: Vec2,
    facing: f32,
    left: f32,
    fury: Gift,
) -> Entity {
    let kin = &kins()[id];
    let mut body = Body::new(kin.radius, kin.weight);
    (body.facing, body.look) = (facing, facing);
    let mut looks = Looks::new(kin.figure);
    looks.right = kin.right;
    let mut vitals = Vitals::new(Side::Hero, 1.0, kin.poise);
    vitals.elusive = 0.6;
    let mut act = Act::default();
    act.begin(Deed::new("rise", 0.0, 0.7));
    commands
        .spawn((
            Spirit {
                kin,
                left,
                pause: 0.0,
                link: 0,
                rage: 0.0,
                fury,
                guard: 0.0,
                offers: false,
            },
            Name::new(id.to_string()),
            body,
            vitals,
            Power::plain(0.0),
            Swing::default(),
            act,
            looks,
            Marks::default(),
            Transform::from_translation(ground.place(at)),
            Visibility::default(),
            DespawnOnExit(GameState::Playing),
        ))
        .id()
}

fn sign(by: Entity, look: &'static str, at: Vec2, way: Vec2) -> Performed {
    Performed {
        by,
        what: What::Nothing,
        look,
        from: at,
        aim: at,
        way,
    }
}

/// The spirit is with the Soulbinder, unless it has to gather first.
pub fn gather(
    mut commands: Commands,
    time: Res<Time>,
    ground: Res<Ground>,
    trail: Res<Trail>,
    mut shown: MessageWriter<Performed>,
    mut hero: Query<(&Arsenal, &mut Bond, &Vitals, &Body, &Transform), With<Hero>>,
    spirits: Query<(), With<Spirit>>,
) {
    let Ok((arsenal, mut bond, vitals, body, place)) = hero.single_mut() else {
        return;
    };
    if arsenal.class.id != ClassId::Soulbinder || vitals.dead {
        return;
    }
    if bond.spirit.is_some_and(|spirit| spirits.contains(spirit)) {
        return;
    }
    bond.spirit = None;
    bond.gone -= time.delta_secs();
    // An order calls it at once.
    if bond.gone > 0.0 && bond.order.is_none() {
        return;
    }
    let way = body.way();
    let beside = place.translation.xz() - way * 1.1 + way.perp() * 1.3;
    let at = trail.free_near(&ground, beside, 0.42);
    let spirit = call(
        &mut commands,
        &ground,
        "spirit",
        at,
        body.facing,
        f32::INFINITY,
        default(),
    );
    shown.write(sign(spirit, "gather", at, way));
    bond.gone = 0.0;
    bond.spirit = Some(spirit);
}

/// Carries out what the hero asks for.
pub fn obey(
    mut commands: Commands,
    mut ordered: MessageReader<Ordered>,
    mut shown: MessageWriter<Performed>,
    ground: Res<Ground>,
    trail: Res<Trail>,
    mut hero: Query<(&mut Bond, &mut Body, &mut Vitals, &Transform), (With<Hero>, Without<Spirit>)>,
    mut spirits: Query<Kindred, Without<Hero>>,
) {
    let Ok((mut bond, mut hero, mut hero_vitals, place)) = hero.single_mut() else {
        ordered.clear();
        return;
    };
    let at = place.translation.xz();
    for order in ordered.read() {
        if order.order != Order::Choir {
            bond.order = Some(order.clone());
            continue;
        }
        let count = VOICES + order.more;
        for i in 0..count {
            let turn = Vec2::from_angle(i as f32 / count as f32 * std::f32::consts::TAU);
            let spot = trail.free_near(&ground, at + turn * 2.6, 0.4);
            let facing = turn.x.atan2(turn.y);
            let fury = order.attack.gift;
            let risen = call(&mut commands, &ground, "risen", spot, facing, CHOIR, fury);
            shown.write(sign(risen, "gather", spot, turn));
        }
    }
    let Some(spirit) = bond.spirit else { return };
    let Ok((entity, mut spirit, mut vitals, _, mut act, mut body, mut swing, stand)) =
        spirits.get_mut(spirit)
    else {
        return;
    };
    let Some(order) = bond.order.take() else {
        return;
    };
    let here = stand.translation.xz();
    let way = (order.aim - at).normalize_or(hero.way());
    act.stop();
    match order.order {
        Order::Rage => {
            spirit.rage = RAGE;
            spirit.fury = order.attack.gift;
            let part = vitals.most * 0.3;
            vitals.heal(part);
            act.begin(Deed::new("roar", 0.2, 0.3));
        }
        Order::Return => {
            let spot = trail.free_near(&ground, at + way * 1.3, body.radius);
            body.jump = Some(spot);
            let part = vitals.most * 0.6;
            vitals.heal(part);
            vitals.cleanse();
            shown.write(sign(entity, "gather", spot, way));
        }
        Order::Exchange => {
            // It may be slimmer than the hero.
            hero.jump = Some(trail.free_near(&ground, here, hero.radius));
            body.jump = Some(at);
            vitals.elusive = vitals.elusive.max(0.35);
            hero_vitals.elusive = hero_vitals.elusive.max(0.35);
            shown.write(sign(entity, "gather", at, way));
            shown.write(sign(entity, "gather", here, way));
        }
        Order::Guard => {
            let spot = trail.free_near(&ground, at + way * 1.9, body.radius);
            body.jump = Some(spot);
            body.look_along(way);
            body.facing = body.look;
            spirit.guard = GUARD;
            let part = vitals.most * 0.35;
            vitals.heal(part);
            act.begin(Deed::new("roar", 0.2, 0.3));
            shown.write(sign(entity, "ward_soul", spot, way));
        }
        Order::Leap | Order::Burst => {
            spirit.offers = order.order == Order::Burst;
            let mut from = here;
            if spirit.offers {
                // It bursts where the hero points, as far as they could leap themselves:
                // they may change places with it.
                let goal = at + (order.aim - at).clamp_length_max(THROW);
                from = landing(&ground, &trail, at, goal, body.radius);
                body.jump = Some(from);
                shown.write(sign(entity, "gather", from, way));
            }
            start(
                order.attack,
                &mut act,
                &mut body,
                &mut swing,
                from,
                order.aim,
                None,
                1.0,
            );
        }
        Order::Choir => {}
    }
}

/// What the companions do by themselves.
pub fn lead(
    time: Res<Time>,
    ground: Res<Ground>,
    trail: Res<Trail>,
    focus: Res<Focus>,
    hero: Query<(&Transform, &Body, &Vitals, &Power, &Sheet), (With<Hero>, Without<Spirit>)>,
    foes: Query<(Entity, &Mind, &Vitals, &Body, &Transform), Without<Spirit>>,
    mut spirits: Query<Kindred, Without<Hero>>,
) {
    let Ok((hero, hero_body, hero_vitals, hero_power, sheet)) = hero.single() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let (home, way) = (hero.translation.xz(), hero_body.way());
    let prey: Vec<(Entity, Vec2, f32)> = foes
        .iter()
        .filter(|(_, mind, vitals, ..)| !vitals.dead && mind.fights())
        .map(|(entity, _, _, body, place)| (entity, place.translation.xz(), body.radius))
        .filter(|(_, spot, _)| spot.distance(home) < WATCH)
        .collect();
    let crowd: Vec<(Entity, Vec2)> = spirits
        .iter()
        .map(|(entity, .., place)| (entity, place.translation.xz()))
        .collect();
    for (
        number,
        (entity, mut spirit, mut vitals, mut power, mut act, mut body, mut swing, place),
    ) in spirits.iter_mut().enumerate()
    {
        let kin = spirit.kin;
        spirit.left -= dt;
        spirit.pause -= dt;
        spirit.rage = (spirit.rage - dt).max(0.0);
        spirit.guard = (spirit.guard - dt).max(0.0);
        let most = hero_vitals.most * kin.life;
        if vitals.most != most {
            // A new one is whole.
            vitals.life = most * vitals.share();
            vitals.most = most;
        }
        vitals.armour = kin.armour + if spirit.guard > 0.0 { HARDENED } else { 0.0 };
        *power = *hero_power;
        power.strength *= kin.strength * if spirit.rage > 0.0 { 1.4 } else { 1.0 };
        if vitals.dead {
            continue;
        }
        if prey.is_empty() {
            let part = vitals.most * 0.05 * dt;
            vitals.heal(part);
        }
        let at = place.translation.xz();
        if act.busy() {
            // A blow carries the body itself.
            if swing.active().is_none() {
                body.wish = Vec2::ZERO;
            }
            continue;
        }
        if at.distance(home) > LOST {
            body.jump = Some(trail.free_near(&ground, home - way * 1.5, body.radius));
            continue;
        }
        let pace = vitals.pace()
            * (1.0 + sheet.get(Stat::Haste))
            * if spirit.rage > 0.0 { 1.6 } else { 1.0 };
        let chosen = prey
            .iter()
            .find(|(foe, ..)| focus.foe == Some(*foe))
            .or_else(|| {
                let gap = |spot: Vec2| spot.distance(at) + 0.5 * spot.distance(home);
                prey.iter().min_by(|a, b| gap(a.1).total_cmp(&gap(b.1)))
            });
        let mut wish = Vec2::ZERO;
        if let Some((foe, spot, radius)) = chosen {
            let attack = &kin.strikes[spirit.link % kin.strikes.len()];
            let gap = at.distance(*spot) - radius;
            let reach = attack.what.range(attack.lunge.0) * 0.85;
            body.look_along(*spot - at);
            if gap > reach || !ground.sees(at, *spot) {
                wish = way_to(&ground, None, at, *spot, body.radius) * kin.run;
            } else if spirit.pause <= 0.0 {
                spirit.link += 1;
                spirit.pause = (attack.secs() + kin.pause) / pace;
                let mut attack = attack.clone();
                if spirit.rage > 0.0 || spirit.left.is_finite() {
                    attack.gift = attack.gift.and(spirit.fury);
                }
                start(
                    attack,
                    &mut act,
                    &mut body,
                    &mut swing,
                    at,
                    *spot,
                    Some(*foe),
                    pace,
                );
                continue;
            }
        } else {
            // Each has its own place behind the hero.
            let side = if number % 2 == 0 { 1.0 } else { -1.0 };
            let row = (number / 2) as f32;
            let post = home - way * (1.0 + row * 1.2) + way.perp() * side * (1.3 + row * 0.3);
            let far = at.distance(post);
            if far > 0.8 {
                let speed = (far * 1.6).clamp(1.2, kin.run);
                wish = way_to(&ground, None, at, post, body.radius) * speed;
                body.look_along(wish);
            } else {
                body.look_along(way);
            }
        }
        for (other, spot) in &crowd {
            let gap = at - *spot;
            let far = gap.length();
            if *other != entity && far < 1.2 && far > 1e-3 {
                wish += gap / far * (1.2 - far) * 2.5;
            }
        }
        body.wish = wish * vitals.pace();
    }
}

/// The end of a spirit: torn apart, given up, or its time is over.
pub fn part(
    mut commands: Commands,
    mut hurts: MessageReader<Hurt>,
    mut performed: ParamSet<(MessageReader<Performed>, MessageWriter<Performed>)>,
    mut bond: Query<&mut Bond>,
    mut spirits: Query<(
        Entity,
        &Spirit,
        &mut Vitals,
        &mut Act,
        &mut Body,
        &Transform,
    )>,
) {
    let killed: Vec<Entity> = hurts
        .read()
        .filter(|hurt| hurt.killed)
        .map(|hurt| hurt.to)
        .collect();
    // Its coming is a sign, not a blow.
    let struck: Vec<Entity> = performed
        .p0()
        .read()
        .filter(|deed| matches!(deed.what, What::Strike(_)))
        .map(|deed| deed.by)
        .collect();
    for (entity, spirit, mut vitals, mut act, mut body, place) in &mut spirits {
        let offered = spirit.offers && struck.contains(&entity);
        if !(offered || spirit.left <= 0.0 || killed.contains(&entity)) {
            continue;
        }
        if !vitals.dead {
            vitals.dead = true;
            act.stop();
            act.fall = Some(Fall {
                clip: "death_d",
                time: 0.0,
            });
            body.solid = false;
            body.wish = Vec2::ZERO;
        }
        let at = place.translation.xz();
        performed.p1().write(sign(entity, "part", at, body.way()));
        commands
            .entity(entity)
            .remove::<Spirit>()
            .insert(Corpse::fresh(1.6));
        for mut bond in &mut bond {
            if bond.spirit == Some(entity) {
                bond.spirit = None;
                bond.gone = if offered { SPENT } else { TORN };
            }
        }
    }
}

/// Enemies near a guarding spirit forget the hero.
pub fn lures<'a>(
    spirits: impl Iterator<Item = (Entity, &'a Spirit, &'a Vitals, &'a Body, &'a Transform)>,
) -> Vec<(Entity, Vec2, f32)> {
    spirits
        .filter(|(_, spirit, vitals, ..)| spirit.guard > 0.0 && !vitals.dead)
        .map(|(entity, _, _, body, place)| (entity, place.translation.xz(), body.radius))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::class::{Rune, Skill};
    use super::*;
    use crate::arena::Arena;
    use crate::world::LOW;

    fn field(level: u32) -> Arena {
        let mut arena = Arena::new(ClassId::Soulbinder, level, Ground::flat(3), 11);
        arena.run(0.2);
        arena
    }

    fn spirit(arena: &Arena) -> Option<Entity> {
        arena.get::<Bond>(arena.hero).spirit
    }

    fn order(arena: &mut Arena, order: Order, aim: Vec2) {
        let skills = &ClassId::Soulbinder.class().skills;
        let skill = skills.iter().find(|skill| skill.order == Some(order));
        let skill = skill.expect("a skill with that order");
        let attack = skill.spirit.as_ref().unwrap_or(&skill.attack).clone();
        arena.app.world_mut().write_message(Ordered {
            order,
            aim,
            attack,
            more: 0,
        });
    }

    #[test]
    fn the_spirit_is_there_and_slays_what_attacks() {
        let mut arena = field(3);
        assert!(spirit(&arena).is_some());
        let foe = arena.foe("skeleton", Vec2::new(0.0, 5.0), 3);
        let life = arena.get::<Vitals>(foe).life;
        arena.run(4.0);
        let now = arena.app.world().get::<Vitals>(foe).map_or(0.0, |v| v.life);
        assert!(now < life * 0.5, "{now} of {life}");
    }

    #[test]
    fn it_gives_itself_up_and_gathers_again() {
        let mut arena = field(4);
        let foe = arena.foe("skeleton", Vec2::new(0.0, 3.0), 9);
        let life = arena.get::<Vitals>(foe).life;
        order(&mut arena, Order::Burst, Vec2::new(0.0, 3.0));
        arena.run(1.2);
        assert!(spirit(&arena).is_none());
        let now = arena.app.world().get::<Vitals>(foe).map_or(0.0, |v| v.life);
        assert!(now < life);
        arena.run(SPENT);
        assert!(spirit(&arena).is_some());
    }

    #[test]
    fn it_does_not_burst_where_no_feet_lead_out() {
        let mut arena = field(4);
        let mut ground = arena.app.world_mut().resource_mut::<Ground>();
        // Low stones in a ring, and room for a body between them.
        ground.block(Vec2::new(-2.0, 3.0), Vec2::new(2.0, 7.0), LOW);
        ground.block(Vec2::new(-1.0, 4.0), Vec2::new(1.0, 6.0), 0);
        arena.run(0.4);
        order(&mut arena, Order::Burst, Vec2::new(0.0, 5.0));
        arena.run(0.1);
        let at = arena.at(spirit(&arena).expect("a spirit"));
        assert!(at.y < 3.0, "it bursts at {at}");
    }

    #[test]
    fn the_dead_strike_with_the_rune_of_the_choir() {
        let mut arena = field(8);
        // Too far away for the gesture itself.
        let foe = arena.foe("brute", Vec2::new(0.0, 9.5), 8);
        let hero = arena.hero;
        let choir = |skill: &Skill| skill.order == Some(Order::Choir);
        let index = ClassId::Soulbinder.class().skills.iter().position(choir);
        let index = index.expect("a choir");
        arena.change::<Arsenal>(hero, |arsenal| {
            let (_, second) = arsenal.class.skills[index].runes;
            assert_eq!(second, Rune::Frost);
            arsenal.engrave(index, Some(true), 99);
        });
        arena.intent().ultimate.new = true;
        let cold = (0..600).any(|_| {
            arena.step();
            arena.get::<Vitals>(foe).chill > 0.0
        });
        assert!(cold);
    }

    #[test]
    fn a_guarding_spirit_draws_the_blows() {
        let mut arena = field(6);
        for x in [-1.5, 1.5] {
            arena.foe("skeleton", Vec2::new(x, 5.0), 6);
        }
        order(&mut arena, Order::Guard, Vec2::new(0.0, 5.0));
        arena.run(GUARD - 0.5);
        let vitals = arena.get::<Vitals>(arena.hero);
        assert_eq!(vitals.life, vitals.most);
    }

    #[test]
    fn the_dead_rise_and_go_again() {
        let mut arena = field(8);
        order(&mut arena, Order::Choir, Vec2::ZERO);
        arena.run(1.0);
        let world = arena.app.world_mut();
        let mut spirits = world.query::<&Spirit>();
        assert_eq!(spirits.iter(world).count(), 1 + VOICES as usize);
        arena.run(CHOIR);
        let world = arena.app.world_mut();
        assert_eq!(spirits.iter(world).count(), 1);
    }
}
