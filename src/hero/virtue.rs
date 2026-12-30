//! The rules that single pieces of gear and the crowns of the talents bring along.

use super::Hero;
use super::sheet::{Sheet, Virtue};
use crate::combat::{Blast, Blow, Gift, Hurt, Kind, Payload, Power, Side, Source, Volley};
use crate::combat::{Shot, Swing, Vitals, Zone};
use crate::dice::Dice;
use crate::foe::{Foe, Rank, Slain};
use bevy::prelude::*;

/// Seconds until a barrier rises again, and until death is turned away again.
const AEGIS: f32 = 8.0;
const UNBURNT: f32 = 90.0;
/// Kills that add up, the seconds they are remembered, and what each of them adds.
const HUNGER: (u32, f32, f32) = (10, 6.0, 0.06);

/// What the virtues have to remember.
#[derive(Component, Clone, Debug, Default)]
pub struct Memory {
    clock: f32,
    /// Basic attacks that met somebody, and when the last one did.
    basics: u32,
    basic_at: f32,
    blows: u32,
    frost_at: f32,
    aegis: f32,
    unburnt: f32,
    hunger: (u32, f32),
    trail: Option<Vec2>,
}

impl Memory {
    /// How much harder the hero hits for those who have just fallen.
    pub fn hunger(&self) -> f32 {
        1.0 + HUNGER.2 * self.hunger.0 as f32
    }

    /// Kills that still count, and the seconds until they are forgotten.
    pub fn feast(&self) -> (u32, f32) {
        self.hunger
    }
}

/// Lightning has jumped along these places.
#[derive(Message, Clone, Debug)]
pub struct Arced(pub Vec<Vec3>);

/// The bell has rung.
#[derive(Message, Clone, Copy, Debug)]
pub struct Tolled(pub Vec3);

type Blessed<'a> = (
    Entity,
    &'a Sheet,
    &'a mut Memory,
    &'a mut Vitals,
    &'a Power,
    &'a Swing,
    &'a Transform,
);

pub fn answer(
    mut commands: Commands,
    time: Res<Time>,
    mut dice: ResMut<Dice>,
    mut hurts: MessageReader<Hurt>,
    mut slain: MessageReader<Slain>,
    mut blows: MessageWriter<Blow>,
    mut arced: MessageWriter<Arced>,
    mut tolled: MessageWriter<Tolled>,
    mut hero: Query<Blessed, With<Hero>>,
    foes: Query<(Entity, &Foe, &Vitals, &Transform), Without<Hero>>,
) {
    let Ok((hero, sheet, mut memory, mut vitals, power, swing, place)) = hero.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let memory = &mut *memory;
    memory.clock += dt;
    memory.aegis -= dt;
    memory.unburnt -= dt;
    memory.hunger.1 -= dt;
    if memory.hunger.1 <= 0.0 {
        memory.hunger.0 = 0;
    }
    if vitals.dead {
        return;
    }
    let has = |virtue| sheet.has(virtue);
    if has(Virtue::Unburnt) && memory.unburnt <= 0.0 && vitals.spare.is_none() {
        vitals.spare = Some(0.35);
    } else if !has(Virtue::Unburnt) {
        vitals.spare = None;
    }

    let at = place.translation.xz();
    let load = |damage: f32, kind: Kind, look: &'static str, gift: Gift| Payload {
        by: hero,
        side: Side::Hero,
        from: at,
        power: *power,
        damage: damage * power.strength,
        kind,
        push: 3.0,
        shake: 12.0,
        gift,
        look,
        source: Source::Virtue,
    };
    let burst = |radius: f32, stay: f32| Blast {
        range: 0.0,
        radius,
        delay: 0.0,
        count: 1,
        scatter: 0.0,
        every: 0.0,
        stay,
    };
    let burning = Gift {
        burn: 0.20,
        ..default()
    };
    // The living nearest to a place, without one.
    let nearest = |to: Vec2, but: &[Entity], within: f32| {
        foes.iter()
            .filter(|(foe, _, vitals, _)| !vitals.dead && !but.contains(foe))
            .map(|(foe, _, _, there)| (there.translation.xz().distance(to), foe, there.translation))
            .filter(|(gap, ..)| *gap < within)
            .min_by(|a, b| a.0.total_cmp(&b.0))
    };

    for hurt in hurts.read() {
        if hurt.to == hero {
            if hurt.spared {
                memory.unburnt = UNBURNT;
                let ring = Payload {
                    push: 12.0,
                    shake: 90.0,
                    ..load(1.6, Kind::Ember, "unburnt", burning)
                };
                commands.spawn(Zone::bundle(ring, burst(5.0, 0.0), at, 0));
            }
            if hurt.drain {
                continue;
            }
            if has(Virtue::Aegis) && memory.aegis <= 0.0 && hurt.life > vitals.most * 0.06 {
                memory.aegis = AEGIS;
                vitals.barrier = vitals.barrier.max(vitals.most * 0.25);
            }
            if has(Virtue::Thorns)
                && let Some(by) = hurt.by
                && let Ok((_, _, _, there)) = foes.get(by)
                && there.translation.xz().distance(at) < 4.5
            {
                let way = (there.translation.xz() - at).normalize_or(Vec2::Y);
                let back = Payload {
                    push: 9.0,
                    shake: 26.0,
                    ..load(1.8, Kind::Bone, "thorns", default())
                };
                blows.write(back.blow(by, there.translation.xz(), way, &mut dice));
            }
            continue;
        }
        if hurt.by != Some(hero) || hurt.drain || hurt.source == Source::Virtue {
            continue;
        }
        let there = hurt.at.xz();
        if hurt.source == Source::Basic && memory.clock - memory.basic_at > 0.12 {
            memory.basic_at = memory.clock;
            memory.basics += 1;
            if has(Virtue::ThirdStrike) && memory.basics.is_multiple_of(3) {
                let fire = load(0.9, Kind::Ember, "third_strike", burning);
                commands.spawn(Zone::bundle(fire, burst(2.6, 0.0), there, 0));
            }
        }
        memory.blows += 1;
        if has(Virtue::Bell) && memory.blows.is_multiple_of(10) {
            let ring = Payload {
                push: 6.0,
                shake: 120.0,
                ..load(1.2, Kind::Soul, "bell", default())
            };
            commands.spawn(Zone::bundle(ring, burst(5.0, 0.0), at, 0));
            tolled.write(Tolled(place.translation));
        }
        if has(Virtue::FrostCrit) && hurt.crit && memory.clock - memory.frost_at > 0.3 {
            memory.frost_at = memory.clock;
            let gift = Gift {
                chill: 2.5,
                ..default()
            };
            let ice = load(0.6, Kind::Frost, "frost_crit", gift);
            commands.spawn(Zone::bundle(ice, burst(2.8, 0.0), there, 0));
        }
        if has(Virtue::Chain) && dice.chance(0.25) {
            let mut passed = vec![hurt.to];
            let mut points = vec![hurt.at];
            for _ in 0..3 {
                let from = *points.last().expect("a begin");
                let Some((_, next, there)) = nearest(from.xz(), &passed, 6.0) else {
                    break;
                };
                let way = (there - from).xz().normalize_or(Vec2::Y);
                let bolt = load(0.65, Kind::Storm, "chain", default());
                blows.write(bolt.blow(next, there.xz(), way, &mut dice));
                passed.push(next);
                points.push(there + Vec3::Y * 1.1);
            }
            if points.len() > 1 {
                arced.write(Arced(points));
            }
        }
        if has(Virtue::Executioner)
            && !hurt.killed
            && let Ok((_, foe, left, there)) = foes.get(hurt.to)
            && foe.rank == Rank::Common
            && left.share() < 0.18
        {
            let end = Blow {
                damage: left.most * 2.0,
                crit: true,
                ..load(1.0, Kind::Soul, "execute", default()).blow(
                    hurt.to,
                    there.translation.xz(),
                    hurt.way,
                    &mut dice,
                )
            };
            blows.write(end);
        }
    }

    for fallen in slain.read() {
        if has(Virtue::Hunger) {
            memory.hunger = ((memory.hunger.0 + 1).min(HUNGER.0), HUNGER.1);
        }
        if has(Virtue::SoulHunt)
            && let Some((_, prey, there)) = nearest(fallen.at.xz(), &[], 13.0)
        {
            let way = (there - fallen.at).xz().normalize_or(Vec2::Y);
            let soul = load(0.9, Kind::Soul, "soul_bolt", default());
            let volley = Volley {
                speed: 13.0,
                range: 18.0,
                radius: 0.35,
                count: 1,
                spread: 0.0,
                pierce: false,
                burst: 0.0,
                seek: 340.0,
            };
            commands.spawn(Shot::bundle(
                soul,
                volley,
                fallen.at.xz(),
                way,
                Some(prey),
                0.0,
            ));
        }
    }

    // The evasion leaves fire behind.
    let evading = swing.active().is_some_and(|a| a.attack.look == "evade");
    if evading && has(Virtue::EmberPath) {
        if memory.trail.is_none_or(|last| last.distance(at) > 1.3) {
            memory.trail = Some(at);
            let fire = Payload {
                push: 0.0,
                ..load(1.1, Kind::Ember, "ember_path", burning)
            };
            commands.spawn(Zone::bundle(fire, burst(1.15, 2.5), at, 0));
        }
    } else {
        memory.trail = None;
    }
}
