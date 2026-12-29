//! What somebody in front of the screen sees: who stands where, whose life bar is how full,
//! which blow is on its way. Nothing here asks for dice, waits or wishes of the enemies.

use crate::actor::{Act, Body};
use crate::combat::{Shape, Shot, Side, Swing, Vitals, Wave, What, Zone};
use crate::foe::{Foe, Mind, Rank, Role};
use crate::hero::{Arsenal, Spirit};
use crate::loot::{Drop, Find};
use crate::world::from_screen;
use bevy::prelude::*;

/// An enemy in the picture.
#[derive(Clone, Debug)]
pub struct Seen {
    pub body: Entity,
    pub at: Vec2,
    pub radius: f32,
    /// Share of life that is left.
    pub life: f32,
    pub rank: Rank,
    pub role: Role,
    pub fights: bool,
}

impl Seen {
    /// Wants to come close.
    pub fn is_near_fighter(&self) -> bool {
        !matches!(self.role, Role::Shooter | Role::Thief)
    }
}

/// Something that is about to hurt.
#[derive(Clone, Debug)]
pub struct Danger {
    /// The same one in every frame.
    pub key: (Entity, u32),
    pub form: Form,
    /// Seconds until it hurts whoever is in its way.
    pub left: f32,
    /// Everybody learns to respect what is marked on the ground.
    pub marked: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Form {
    Outline {
        shape: Shape,
        from: Vec2,
        way: Vec2,
    },
    Flying {
        at: Vec2,
        way: Vec2,
        speed: f32,
        radius: f32,
    },
    /// A ring that runs outwards.
    Ring {
        at: Vec2,
        radius: f32,
        speed: f32,
        range: f32,
    },
}

impl Form {
    pub fn touches(&self, at: Vec2, radius: f32) -> bool {
        match *self {
            Self::Outline { shape, from, way } => shape.touches(from, way, at, radius),
            Self::Flying {
                at: from,
                way,
                radius: slim,
                ..
            } => {
                let lane = Shape::Lane {
                    length: 11.0,
                    width: slim * 2.0,
                };
                lane.touches(from, way, at, radius)
            }
            Self::Ring {
                at: middle,
                radius: now,
                range,
                ..
            } => {
                let far = middle.distance(at);
                far > now && far < range
            }
        }
    }

    /// Seconds until it reaches a place, if it moves there.
    pub fn arrives(&self, there: Vec2) -> Option<f32> {
        match *self {
            Self::Outline { .. } => None,
            Self::Flying { at, way, speed, .. } => {
                Some(((there - at).dot(way) / speed - 0.05).max(0.0))
            }
            Self::Ring {
                at, radius, speed, ..
            } => Some(((there.distance(at) - radius) / speed).max(0.0)),
        }
    }
}

/// Something that lies on the ground.
#[derive(Clone, Debug)]
pub struct Lying {
    pub body: Entity,
    pub at: Vec2,
    pub what: Prize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prize {
    Thing,
    Gold,
    Life,
}

/// One look at the picture.
#[derive(Clone, Debug)]
pub struct Sight {
    pub at: Vec2,
    pub life: f32,
    /// The hero is free to do something new, or soon will be.
    pub free: bool,
    pub foes: Vec<Seen>,
    pub dangers: Vec<Danger>,
    pub lying: Vec<Lying>,
    /// The own spirit and its share of life.
    pub spirit: Option<(Vec2, f32)>,
}

type FoeParts = (
    Entity,
    &'static Foe,
    &'static Mind,
    &'static Vitals,
    &'static Act,
    &'static Swing,
    &'static Body,
    &'static Transform,
);

pub struct Eyes {
    foes: QueryState<FoeParts>,
    zones: QueryState<(Entity, &'static Zone, &'static Transform)>,
    shots: QueryState<(Entity, &'static Shot, &'static Transform)>,
    waves: QueryState<(Entity, &'static Wave, &'static Transform)>,
    drops: QueryState<(Entity, &'static Drop, &'static Transform)>,
    spirits: QueryState<(&'static Spirit, &'static Vitals, &'static Transform)>,
}

/// Whether a place is in the picture while the hero stands at `here`: the eye looks down
/// from behind, so there is more to see ahead than behind.
fn in_picture(here: Vec2, at: Vec2) -> bool {
    let (up, right) = (from_screen(Vec3::NEG_Z).xz(), from_screen(Vec3::X).xz());
    let gap = at - here;
    let (ahead, aside) = (gap.dot(up), gap.dot(right).abs());
    (-5.5..13.5).contains(&ahead) && aside < 8.0 + 0.5 * ahead
}

/// Metres from which the source of blows is found even outside the picture.
const HEARD: f32 = 17.0;

impl Eyes {
    pub fn new(world: &mut World) -> Self {
        Self {
            foes: world.query(),
            zones: world.query(),
            shots: world.query(),
            waves: world.query(),
            drops: world.query(),
            spirits: world.query(),
        }
    }

    pub fn look(&mut self, world: &World, hero: Entity) -> Option<Sight> {
        let own = world.get_entity(hero).ok()?;
        let at = own.get::<Transform>()?.translation.xz();
        let vitals = own.get::<Vitals>()?;
        let act = own.get::<Act>()?;
        let arsenal = own.get::<Arsenal>()?;
        let mut foes = Vec::new();
        let mut dangers = Vec::new();
        for (body, foe, mind, life, act, swing, own, place) in self.foes.iter(world) {
            let there = place.translation.xz();
            let known = mind.fights() && there.distance(at) < HEARD;
            if life.dead || !(known || in_picture(at, there)) {
                continue;
            }
            foes.push(Seen {
                body,
                at: there,
                radius: own.radius,
                life: life.share(),
                rank: foe.rank,
                role: foe.kind.role,
                fights: mind.fights(),
            });
            if let (Some(active), Some(deed)) = (swing.active(), act.deed())
                && let Some((shape, from)) = active.outline(own.radius)
            {
                let attack = &active.attack;
                let begin = match attack.what {
                    // It cuts from the moment it runs.
                    What::Rush { .. } => deed.windup - attack.lunge.1.min(deed.windup),
                    _ => deed.windup,
                };
                let beats = (0..=deed.again.0).map(|i| deed.windup + i as f32 * deed.again.1);
                let next = beats.map(|beat| beat - deed.time).find(|left| *left > 0.0);
                if let Some(next) = next {
                    dangers.push(Danger {
                        key: (body, act.serial()),
                        form: Form::Outline {
                            shape,
                            from,
                            way: active.way,
                        },
                        left: next.min((begin - deed.time).max(0.0)),
                        marked: attack.tell,
                    });
                }
            }
        }
        for (body, zone, place) in self.zones.iter(world) {
            // A row of blasts is seen one after the other.
            let seen = zone.nearing().is_some() || zone.until() <= 0.0;
            if zone.load.side == Side::Foe && seen {
                dangers.push(Danger {
                    key: (body, 0),
                    form: Form::Outline {
                        shape: Shape::Ring {
                            radius: zone.radius,
                        },
                        from: place.translation.xz(),
                        way: Vec2::Y,
                    },
                    left: zone.until(),
                    marked: true,
                });
            }
        }
        for (body, shot, place) in self.shots.iter(world) {
            let from = place.translation.xz();
            if shot.load.side == Side::Foe && in_picture(at, from) {
                let form = Form::Flying {
                    at: from,
                    way: shot.way,
                    speed: shot.volley.speed,
                    radius: shot.volley.radius,
                };
                dangers.push(Danger {
                    key: (body, 0),
                    left: form.arrives(at).unwrap_or(0.0),
                    form,
                    marked: false,
                });
            }
        }
        for (body, wave, place) in self.waves.iter(world) {
            if wave.load.side == Side::Foe {
                let form = Form::Ring {
                    at: place.translation.xz(),
                    radius: wave.radius,
                    speed: wave.speed,
                    range: wave.range,
                };
                dangers.push(Danger {
                    key: (body, 0),
                    left: form.arrives(at).unwrap_or(0.0),
                    form,
                    marked: true,
                });
            }
        }
        let lying = self
            .drops
            .iter(world)
            .filter(|(_, drop, place)| drop.lies() && in_picture(at, place.translation.xz()))
            .map(|(body, drop, place)| Lying {
                body,
                at: place.translation.xz(),
                what: match drop.find {
                    Find::Item(_) => Prize::Thing,
                    Find::Gold(_) => Prize::Gold,
                    Find::Life => Prize::Life,
                },
            })
            .collect();
        let bound = own
            .get::<crate::hero::Bond>()
            .and_then(|bond| bond.spirit)
            .and_then(|spirit| self.spirits.get(world, spirit).ok())
            .filter(|(_, life, _)| !life.dead)
            .map(|(_, life, place)| (place.translation.xz(), life.share()));
        let spirit = bound.filter(|_| arsenal.class.id == crate::hero::ClassId::Soulbinder);
        Some(Sight {
            at,
            life: vitals.share(),
            free: crate::hero::nearly_done(act),
            foes,
            dangers,
            lying,
            spirit,
        })
    }
}
