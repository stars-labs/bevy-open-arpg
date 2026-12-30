//! What the fallen leave behind: it flies out of the body, lies on the ground, and comes
//! to the hero.

use super::gear::{Gear, ROOM};
use super::item::{Item, Rarity};
use crate::GameState;
use crate::combat::Vitals;
use crate::dice::Dice;
use crate::foe::{Rank, Role, Slain};
use crate::hero::{Arsenal, Growth, Hero};
use crate::world::{Ground, STEP, Trail};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// Something worth having.
#[derive(Clone, Debug, PartialEq)]
pub enum Find {
    Gold(u32),
    /// A drop of life.
    Life,
    Item(Item),
}

/// It lies in the world.
#[derive(Component, Clone, Debug)]
pub struct Drop {
    pub find: Find,
    from: Vec3,
    to: Vec3,
    /// Seconds since it left the body.
    pub age: f32,
    /// How fast it comes to the hero, once it does.
    pull: f32,
    /// The hero had no room for it: it waits until they have been away.
    refused: bool,
}

/// Seconds it flies.
const FLIGHT: f32 = 0.55;
/// Metres from which gold and life come by themselves, and from which things are taken.
const MAGNET: f32 = 3.4;
const TAKE: f32 = 1.25;
/// Metres from which everything comes that lies where nobody can go: behind the parapet over
/// which an enemy fell.
const BEYOND: f32 = 9.0;
/// Share of life that a drop of it gives back.
const SIP: f32 = 0.12;

impl Drop {
    /// Share of the flight that is left; nothing once it lies.
    pub fn flight_left(&self) -> f32 {
        (1.0 - self.age.max(0.0) / FLIGHT).max(0.0)
    }

    pub fn lies(&self) -> bool {
        self.age >= FLIGHT
    }
}

/// Something has landed on the ground, or has been taken; for sound and signs.
#[derive(Message, Clone, Debug)]
pub enum Looted {
    Fell { find: Find, at: Vec3 },
    Taken { find: Find, at: Vec3 },
    NoRoom,
}

/// What lies on the ground has room around it for whoever comes to take it.
const FEET: f32 = 0.45;

/// Lets something fly out of a place.
pub fn toss(
    commands: &mut Commands,
    dice: &mut Dice,
    ground: &Ground,
    find: Find,
    from: Vec3,
    reach: f32,
) -> Entity {
    let way = Vec2::from_angle(dice.between(0.0, TAU));
    let spot = from.xz() + way * reach * dice.between(0.55, 1.0);
    let spot = if ground.sees(from.xz(), spot) {
        spot
    } else {
        from.xz()
    };
    let spot = ground.free_near(spot, FEET);
    let from = from + Vec3::Y * 0.8;
    commands
        .spawn((
            Drop {
                find,
                from,
                to: ground.place(spot),
                age: -dice.between(0.0, 0.12),
                pull: 0.0,
                refused: false,
            },
            Transform::from_translation(from)
                .with_rotation(Quat::from_rotation_y(dice.between(0.0, TAU))),
            Visibility::default(),
            DespawnOnExit(GameState::Playing),
        ))
        .id()
}

/// Puts something down beside the hero, who will not pick it up again at once.
pub fn drop_beside(
    commands: &mut Commands,
    dice: &mut Dice,
    ground: &Ground,
    find: Find,
    at: Vec3,
) {
    let way = Vec2::from_angle(dice.between(0.0, TAU));
    let spot = ground.free_near(at.xz() + way * 1.6, FEET);
    commands.spawn((
        Drop {
            find,
            from: at + Vec3::Y,
            to: ground.place(spot),
            age: 0.0,
            pull: 0.0,
            refused: true,
        },
        Transform::from_translation(at + Vec3::Y),
        Visibility::default(),
        DespawnOnExit(GameState::Playing),
    ));
}

/// Remembers how long nothing good has come, so that bad luck ends.
#[derive(Resource, Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Luck {
    dry: u32,
    drier: u32,
}

impl Luck {
    /// How rare the next thing is.
    pub fn rarity(&mut self, dice: &mut Dice, level: u32, rank: Rank) -> Rarity {
        let mut weights: [f32; 4] = match rank {
            Rank::Common => [58.0, 33.0, 8.4, 0.6],
            Rank::Champion => [16.0, 54.0, 27.0, 3.0],
            Rank::Elite => [0.0, 42.0, 49.0, 9.0],
            Rank::Boss => [0.0, 0.0, 78.0, 22.0],
        };
        // Plain things soon become a nuisance.
        weights[0] *= (1.0 - (level as f32 - 3.0) / 5.0).clamp(0.0, 1.0);
        weights[2] *= 1.0 + self.dry as f32 * 0.12;
        weights[3] *= 1.0 + self.drier as f32 * 0.10;
        if level < 4 && rank != Rank::Boss {
            weights[3] = 0.0;
        }
        let kinds = [
            Rarity::Common,
            Rarity::Magic,
            Rarity::Rare,
            Rarity::Legendary,
        ];
        let rarity = kinds[dice.weighted(weights.into_iter()).unwrap_or(1)];
        self.dry = if rarity >= Rarity::Rare {
            0
        } else {
            self.dry + 1
        };
        self.drier = if rarity == Rarity::Legendary {
            0
        } else {
            self.drier + 1
        };
        rarity
    }
}

/// What falls from an enemy.
pub fn haul(
    dice: &mut Dice,
    luck: &mut Luck,
    slain: &Slain,
    class: crate::hero::ClassId,
    hurt: bool,
) -> Vec<Find> {
    let foe = slain.foe;
    let mut finds = Vec::new();
    let rich = 1.13f32.powf(foe.level as f32 - 1.0);
    let (piles, times) = match foe.rank {
        Rank::Common if foe.kind.role == Role::Thief => (9, 1.0),
        Rank::Common => (dice.chance(0.30) as u32, 1.0),
        Rank::Champion => (2, 1.6),
        Rank::Elite => (4, 2.0),
        Rank::Boss => (9, 1.2),
    };
    let (low, high) = foe.kind.gold;
    for _ in 0..piles {
        let share = if piles > 4 { 0.25 } else { 1.0 };
        let gold = dice.between(low as f32, high as f32 + 1.0) * rich * times * share;
        finds.push(Find::Gold((gold as u32).max(1)));
    }
    // Life falls when it is needed.
    let drops = match foe.rank {
        Rank::Common => dice.chance(if hurt { 0.11 } else { 0.03 }) as u32,
        Rank::Champion => 1,
        Rank::Elite => 2,
        Rank::Boss => 4,
    };
    finds.extend((0..drops).map(|_| Find::Life));
    let things = match foe.rank {
        Rank::Common if foe.kind.role == Role::Thief => 3,
        Rank::Common => dice.chance(0.035) as u32,
        Rank::Champion => dice.chance(0.45) as u32,
        Rank::Elite => 1,
        Rank::Boss => 2,
    };
    for i in 0..things {
        let rank = match foe.rank {
            Rank::Common if foe.kind.role == Role::Thief => Rank::Champion,
            // The first thing of a big one is the best of them.
            Rank::Boss if i > 0 => Rank::Elite,
            rank => rank,
        };
        let rarity = luck.rarity(dice, foe.level, rank);
        let level = foe.level + dice.chance(0.3) as u32;
        finds.push(Find::Item(Item::make(dice, class, level, rarity)));
    }
    finds
}

pub fn spill(
    mut commands: Commands,
    mut slain: MessageReader<Slain>,
    mut dice: ResMut<Dice>,
    mut luck: ResMut<Luck>,
    ground: Res<Ground>,
    hero: Query<(&Arsenal, &Vitals), With<Hero>>,
) {
    let Ok((arsenal, vitals)) = hero.single() else {
        return;
    };
    for fallen in slain.read() {
        let hurt = vitals.share() < 0.7;
        let class = arsenal.class.id;
        for find in haul(&mut dice, &mut luck, fallen, class, hurt) {
            let reach = if fallen.foe.rank == Rank::Boss {
                3.2
            } else {
                1.7
            };
            toss(&mut commands, &mut dice, &ground, find, fallen.at, reach);
        }
    }
}

/// Whether the hero can walk up to a spot closely enough to take what lies there.
fn can_be_taken(trail: &Trail, spot: Vec2) -> bool {
    (-2..=2).any(|x| {
        (-2..=2).any(|y| {
            let side = Vec2::new(x as f32, y as f32) * STEP;
            side.length() < 0.9 && trail.distance(spot + side).is_some()
        })
    })
}

/// Lets things fly, lie, and come to the hero.
pub fn gather(
    mut commands: Commands,
    time: Res<Time>,
    trail: Res<Trail>,
    mut looted: MessageWriter<Looted>,
    mut drops: Query<(Entity, &mut Drop, &mut Transform), Without<Hero>>,
    mut hero: Query<(&Transform, &mut Gear, &mut Vitals, &Growth), With<Hero>>,
) {
    let Ok((hero, mut gear, mut vitals, _)) = hero.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let stand = hero.translation;
    for (entity, mut drop, mut place) in &mut drops {
        let drop = &mut *drop;
        let before = drop.age;
        drop.age += dt;
        if drop.age < FLIGHT {
            let t = (drop.age / FLIGHT).clamp(0.0, 1.0);
            let high = 4.0 * t * (1.0 - t) * 1.9;
            place.translation = drop.from.lerp(drop.to, t) + Vec3::Y * high;
            continue;
        }
        if before < FLIGHT {
            place.translation = drop.to;
            looted.write(Looted::Fell {
                find: drop.find.clone(),
                at: drop.to,
            });
        }
        if vitals.dead {
            continue;
        }
        let gap = place.translation.xz().distance(stand.xz());
        // Enemies fall where no hero can follow: what they leave comes by itself.
        let beyond = !can_be_taken(&trail, drop.to.xz());
        let comes = match &drop.find {
            Find::Gold(_) => true,
            Find::Life => vitals.life < vitals.most,
            Find::Item(_) => beyond && gear.bag.len() < ROOM,
        };
        let magnet = if beyond { BEYOND } else { MAGNET };
        if (gap < magnet && comes) || drop.pull > 0.0 {
            // Slowly at first, then in a rush.
            drop.pull += dt * 34.0;
            let way = stand + Vec3::Y * 0.9 - place.translation;
            let step = (drop.pull * dt).min(way.length());
            place.translation += way.normalize_or_zero() * step;
        }
        let taken = match &drop.find {
            Find::Item(item) => {
                if gap > TAKE * 2.0 {
                    drop.refused = false;
                }
                if gap > TAKE || drop.refused {
                    false
                } else if gear.receive(item.clone()).is_ok() {
                    true
                } else {
                    drop.refused = true;
                    looted.write(Looted::NoRoom);
                    false
                }
            }
            _ => place.translation.distance(stand + Vec3::Y * 0.9) < 0.35,
        };
        if !taken {
            continue;
        }
        match &drop.find {
            Find::Gold(gold) => gear.gold += gold,
            Find::Life => {
                let sip = vitals.most * SIP;
                vitals.heal(sip);
            }
            Find::Item(_) => {}
        }
        looted.write(Looted::Taken {
            find: drop.find.clone(),
            at: place.translation,
        });
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Arena;
    use crate::foe::{Foe, foe_kind};
    use crate::hero::ClassId;
    use crate::world::TALL;

    fn slain(id: &str, level: u32, rank: Rank) -> Slain {
        let (id, kind) = foe_kind(id);
        Slain {
            body: Entity::PLACEHOLDER,
            foe: Foe {
                id,
                kind,
                level,
                rank,
                curses: [None; 2],
                pack: 0,
            },
            at: Vec3::ZERO,
        }
    }

    fn things(finds: &[Find]) -> Vec<Rarity> {
        let item = |find: &Find| match find {
            Find::Item(item) => Some(item.rarity),
            _ => None,
        };
        finds.iter().filter_map(item).collect()
    }

    #[test]
    fn what_lies_where_nobody_can_go_comes_to_the_hero() {
        for closed in [false, true] {
            let mut ground = Ground::flat(2);
            if closed {
                ground.block(Vec2::new(4.4, -1.6), Vec2::new(7.6, 1.6), TALL);
            }
            let mut arena = Arena::new(ClassId::Warden, 1, ground, 1);
            arena.get_up();
            let spot = Vec3::new(6.0, 0.0, 0.0);
            let item = Item::make(&mut Dice::new(1), ClassId::Warden, 1, Rarity::Rare);
            let thing = Drop {
                find: Find::Item(item),
                age: 0.0,
                from: spot,
                to: spot,
                pull: 0.0,
                refused: false,
            };
            let world = arena.app.world_mut();
            let thing = world.spawn((thing, Transform::from_translation(spot))).id();
            arena.run(2.5);
            let taken = arena.app.world().get::<Drop>(thing).is_none();
            assert_eq!(taken, closed, "walled in: {closed}");
        }
    }

    #[test]
    fn a_boss_always_leaves_something_rare() {
        let (mut dice, mut luck) = (Dice::new(1), Luck::default());
        for _ in 0..200 {
            let boss = slain("vhal", 5, Rank::Boss);
            let finds = haul(&mut dice, &mut luck, &boss, ClassId::Stalker, false);
            let things = things(&finds);
            assert_eq!(things.len(), 2);
            assert!(things[0] >= Rarity::Rare);
        }
    }

    #[test]
    fn a_long_walk_without_a_legend_does_not_happen() {
        let (mut dice, mut luck) = (Dice::new(2), Luck::default());
        let (mut since, mut longest, mut legends) = (0, 0, 0);
        for _ in 0..40_000 {
            let one = slain("skeleton", 9, Rank::Common);
            for rarity in things(&haul(&mut dice, &mut luck, &one, ClassId::Warden, false)) {
                since += 1;
                if rarity == Rarity::Legendary {
                    longest = longest.max(since);
                    legends += 1;
                    since = 0;
                }
            }
        }
        assert!(longest < 110, "{longest} things without a legend");
        assert!((40..140).contains(&legends), "{legends} legends");
    }

    #[test]
    fn plain_things_stop_falling() {
        let (mut dice, mut luck) = (Dice::new(3), Luck::default());
        let plain = |level, dice: &mut Dice, luck: &mut Luck| {
            (0..500)
                .filter(|_| luck.rarity(dice, level, Rank::Common) == Rarity::Common)
                .count()
        };
        assert!(plain(1, &mut dice, &mut luck) > 150);
        assert_eq!(plain(8, &mut dice, &mut luck), 0);
    }
}
