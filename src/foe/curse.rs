//! What sets champions and elites apart from the others of their kind.

use super::{Foe, Place, Rank, Slain, spawn};
use crate::combat::{Attack, Blast, Gift, Kind, Payload, Power, Side, Source, Vitals, Zone};
use crate::dice::Dice;
use crate::lang::L;
use crate::world::{Ground, Trail};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Curse {
    /// Burns what it strikes and the ground it walks on.
    Ablaze,
    /// Chills what it strikes, and bursts in frost when it falls.
    Frostbound,
    /// Does everything faster.
    Swift,
    /// Raises a barrier again and again.
    Warded,
    /// Calls the dead when it is half dead itself.
    Raiser,
}

const ALL: [Curse; 5] = [
    Curse::Ablaze,
    Curse::Frostbound,
    Curse::Swift,
    Curse::Warded,
    Curse::Raiser,
];

impl Curse {
    /// The word before the name of who bears it.
    pub fn word(self) -> L {
        match self {
            Self::Ablaze => L("焚身", "Burning"),
            Self::Frostbound => L("霜缚", "Frostbound"),
            Self::Swift => L("疾影", "Swift"),
            Self::Warded => L("铁誓", "Oathwarded"),
            Self::Raiser => L("唤骨", "Bonecalling"),
        }
    }

    /// The colour of the ring at its feet.
    pub fn light(self) -> Vec3 {
        match self {
            Self::Ablaze => Vec3::new(1.5, 0.38, 0.05),
            Self::Frostbound => Vec3::new(0.25, 0.65, 1.30),
            Self::Swift => Vec3::new(0.85, 0.85, 0.30),
            Self::Warded => Vec3::new(0.55, 0.16, 1.25),
            Self::Raiser => Vec3::new(0.20, 1.05, 0.70),
        }
    }

    /// Different curses for one body.
    pub fn draw(dice: &mut Dice, rank: Rank) -> [Option<Self>; 2] {
        let first = ALL[dice.below(ALL.len())];
        match rank {
            Rank::Champion => [Some(first), None],
            Rank::Elite => {
                let others: Vec<Self> = ALL.into_iter().filter(|curse| *curse != first).collect();
                [Some(first), Some(others[dice.below(others.len())])]
            }
            Rank::Common | Rank::Boss => [None; 2],
        }
    }

    /// What it does to the blows of who bears it.
    pub fn mark(self, attack: &mut Attack) {
        match self {
            Self::Ablaze => {
                attack.gift.burn = attack.gift.burn.max(0.16);
                attack.kind = Kind::Ember;
            }
            Self::Frostbound => {
                attack.gift.chill = attack.gift.chill.max(1.6);
                attack.kind = Kind::Frost;
            }
            Self::Swift | Self::Warded | Self::Raiser => {}
        }
    }
}

/// What a cursed body remembers.
#[derive(Component, Default)]
pub struct Bearing {
    trail: Option<Vec2>,
    ward: f32,
    called: bool,
}

fn load(by: Entity, foe: &Foe, power: &Power, at: Vec2, damage: f32, kind: Kind) -> Payload {
    let gift = match kind {
        Kind::Frost => Gift {
            chill: 2.2,
            ..default()
        },
        _ => Gift {
            burn: 0.2,
            ..default()
        },
    };
    Payload {
        by,
        side: Side::Foe,
        from: at,
        power: *power,
        damage: damage * power.strength / foe.kind.strength.max(1.0) * 11.0,
        kind,
        push: 1.0,
        shake: 6.0,
        gift,
        look: if kind == Kind::Frost {
            "frost_death"
        } else {
            "ember_path"
        },
        source: Source::Virtue,
    }
}

type Cursed<'a> = (
    Entity,
    &'a Foe,
    &'a mut Bearing,
    &'a mut Vitals,
    &'a Power,
    &'a Transform,
);

/// The curses at work.
pub fn work(
    mut commands: Commands,
    time: Res<Time>,
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    trail: Res<Trail>,
    mut cursed: Query<Cursed>,
) {
    let dt = time.delta_secs();
    for (entity, foe, mut bearing, mut vitals, power, place) in &mut cursed {
        if vitals.dead {
            continue;
        }
        let at = place.translation.xz();
        if foe.has(Curse::Ablaze) && bearing.trail.is_none_or(|last| last.distance(at) > 1.7) {
            if bearing.trail.is_some() {
                let fire = load(entity, foe, power, at, 0.5, Kind::Ember);
                commands.spawn(Zone::lingering(fire, 0.95, 2.6, at));
            }
            bearing.trail = Some(at);
        }
        if foe.has(Curse::Warded) && vitals.life < vitals.most {
            bearing.ward -= dt;
            if bearing.ward <= 0.0 {
                bearing.ward = 7.0;
                vitals.barrier = vitals.barrier.max(vitals.most * 0.16);
            }
        }
        if foe.has(Curse::Raiser) && !bearing.called && vitals.share() < 0.5 {
            bearing.called = true;
            let begin = dice.between(0.0, std::f32::consts::TAU);
            for i in 0..3 {
                let way = Vec2::from_angle(begin + i as f32 * std::f32::consts::TAU / 3.0);
                let place = Place {
                    at: trail.free_near(&ground, at + way * 2.4, 0.4),
                    level: foe.level,
                    pack: foe.pack,
                    facing: way.x.atan2(way.y),
                    rank: Rank::Common,
                };
                let helper = foe.kind.helper.unwrap_or("skeleton");
                spawn(&mut commands, &mut dice, &ground, helper, place);
            }
        }
    }
}

/// Frost breaks out of those who were bound by it.
pub fn last_words(
    mut commands: Commands,
    mut slain: MessageReader<Slain>,
    powers: Query<(Entity, &Foe, &Power, &Transform)>,
) {
    for fallen in slain.read() {
        if !fallen.foe.has(Curse::Frostbound) {
            continue;
        }
        let Ok((entity, foe, power, place)) = powers.get(fallen.body) else {
            continue;
        };
        let at = place.translation.xz();
        let frost = load(entity, foe, power, at, 1.3, Kind::Frost);
        let blast = Blast {
            range: 0.0,
            radius: 3.4,
            delay: 1.0,
            count: 1,
            scatter: 0.0,
            every: 0.0,
            stay: 0.0,
        };
        commands.spawn(Zone::bundle(frost, blast, at, 0));
    }
}
