//! Turns wishes into steps and blows: keys and stick walk straight, the main button
//! walks over open ground and goes for enemies.

use super::Hero;
use super::fight::Arsenal;
use super::sheet::{Sheet, Stat};
use crate::actor::{Act, Body};
use crate::combat::{Vitals, What};
use crate::foe::Foe;
use crate::input::Intent;
use crate::quest::{Bar, Journey, Usable};
use crate::world::{Ground, ViewRig};
use bevy::prelude::*;

/// Seconds after walking by keys in which the main button only strikes.
const KEYS: f32 = 2.5;

/// The enemy the player means: under the pointer, or the best one ahead.
#[derive(Resource, Default, Debug)]
pub struct Focus {
    pub foe: Option<Entity>,
    /// Something to use, if no enemy is meant.
    pub thing: Option<Entity>,
    at: Vec2,
    radius: f32,
}

impl Focus {
    /// Where an attack goes.
    pub fn aim(&self, intent: &Intent, at: Vec2, way: Vec2) -> Vec2 {
        match (self.foe, intent.aim) {
            (Some(_), _) => self.at,
            (None, Some(aim)) => aim.xz(),
            (None, None) => at + way * 6.0,
        }
    }
}

/// Finds out whom the player means.
pub fn look_out(
    intent: Res<Intent>,
    ground: Res<Ground>,
    rig: Res<ViewRig>,
    mut focus: ResMut<Focus>,
    hero: Query<(&Transform, &Body), With<Hero>>,
    foes: Query<(Entity, &Vitals, &Body, &Transform), With<Foe>>,
    journey: Res<Journey>,
    things: Query<(Entity, &Usable, &Transform)>,
) {
    let Ok((hero, own)) = hero.single() else {
        return;
    };
    let here = hero.translation.xz();
    let living = foes.iter().filter(|(_, vitals, ..)| !vitals.dead);
    let best = if let Some(ray) = intent.ray {
        // How far beside the figure the line passes, at feet, waist and head.
        let beside = |place: &Transform, height: f32| {
            let level = place.translation.y + height;
            let along = (level - ray.origin.y) / ray.direction.y;
            (ray.origin + *ray.direction * along)
                .xz()
                .distance(place.translation.xz())
        };
        living
            .map(|(entity, _, body, place)| {
                let gap = [0.1, 0.9, 1.6]
                    .into_iter()
                    .map(|height| beside(place, height))
                    .fold(f32::INFINITY, f32::min);
                (gap - body.radius, entity, body.radius, place)
            })
            .filter(|(gap, ..)| *gap < 0.45)
            .min_by(|a, b| a.0.total_cmp(&b.0))
    } else {
        // Without a pointer: near and ahead counts, among those who are seen.
        let way = if intent.walk == Vec2::ZERO {
            own.way()
        } else {
            intent.walk.normalize()
        };
        living
            .map(|(entity, _, body, place)| {
                let gap = place.translation.xz() - here;
                let cost = gap.length() * (1.5 - 0.5 * gap.normalize_or(way).dot(way));
                (cost, entity, body.radius, place)
            })
            .filter(|(cost, .., place)| {
                *cost < 17.0
                    && rig.shows(place.translation)
                    && ground.sees(here, place.translation.xz())
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    };
    if let Some((_, foe, radius, place)) = best {
        *focus = Focus {
            foe: Some(foe),
            thing: None,
            at: place.translation.xz(),
            radius,
        };
        return;
    }
    let pointed = intent.aim.map(|aim| aim.xz());
    let thing = things
        .iter()
        .filter(|(_, thing, _)| thing.bar(&journey) != Some(Bar::Spent))
        .filter_map(|(entity, _, place)| {
            let gap = place.translation.xz().distance(pointed?);
            (gap < 1.2).then_some((gap, entity, place))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    *focus = Focus {
        thing: thing.map(|(_, entity, _)| entity),
        at: thing.map_or(Vec2::ZERO, |(.., place)| place.translation.xz()),
        ..default()
    };
}

/// What the main button is held for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Hold {
    #[default]
    Nothing,
    Walk,
    Strike,
    /// Goes to this one and strikes.
    Hunt(Entity),
    /// Goes there and uses what stands there.
    Visit(Vec2),
}

/// The corners still to pass on the way to where the player pointed, and the blow
/// that waits at its end.
#[derive(Component, Default)]
pub struct Route {
    corners: Vec<Vec2>,
    goal: Vec2,
    /// Seconds until a held pointer asks for a new way.
    wait: f32,
    hold: Hold,
    /// Seconds since the hero was walked by keys.
    keys: f32,
    /// Where a basic attack should go now.
    pub strike: Option<Vec2>,
    /// The hero has come to what the player pointed at.
    arrived: bool,
}

impl Route {
    /// Whether the hero has just come to something to use.
    pub fn arrive(&mut self) -> bool {
        std::mem::take(&mut self.arrived)
    }

    pub fn forget(&mut self) {
        self.corners.clear();
        self.hold = Hold::Nothing;
    }

    fn lead(&mut self, ground: &Ground, at: Vec2, goal: Vec2, radius: f32) {
        if self.wait <= 0.0 && (self.corners.is_empty() || self.goal.distance(goal) > 0.3) {
            self.goal = goal;
            self.corners = ground.path(at, goal, radius);
            self.wait = 0.12;
        }
    }
}

pub fn steer(
    time: Res<Time>,
    intent: Res<Intent>,
    focus: Res<Focus>,
    ground: Res<Ground>,
    mut hero: Query<
        (
            &mut Body,
            &mut Route,
            &mut Act,
            &Arsenal,
            &Sheet,
            &Vitals,
            &Transform,
        ),
        With<Hero>,
    >,
    foes: Query<(&Vitals, &Body, &Transform), (With<Foe>, Without<Hero>)>,
) {
    let Ok((mut body, mut route, mut act, arsenal, sheet, vitals, place)) = hero.single_mut()
    else {
        return;
    };
    let at = place.translation.xz();
    route.wait -= time.delta_secs();
    route.keys += time.delta_secs();
    route.strike = None;
    if vitals.dead {
        body.wish = Vec2::ZERO;
        return;
    }
    let pace = arsenal.class.pace * vitals.pace() * (1.0 + sheet.get(Stat::Speed));
    if intent.walk != Vec2::ZERO {
        route.keys = 0.0;
        route.corners.clear();
        if route.hold == Hold::Walk {
            route.hold = Hold::Nothing;
        }
    }
    if intent.main.new {
        route.corners.clear();
        route.hold = match focus.foe {
            Some(foe) => Hold::Hunt(foe),
            None if focus.thing.is_some() => Hold::Visit(focus.at),
            None if route.keys < KEYS => Hold::Strike,
            None => Hold::Walk,
        };
        route.wait = 0.0;
    }

    // From how far the basic attack reaches somebody.
    let first = &arsenal.class.basic[0];
    let shoots = matches!(first.what, What::Shots(_));
    let reach = first.what.range(first.lunge.0 * 0.8) * if shoots { 0.9 } else { 1.0 };
    match route.hold {
        Hold::Hunt(foe) => match foes.get(foe).ok().filter(|(vitals, ..)| !vitals.dead) {
            Some((_, prey, there)) => {
                let there = there.translation.xz();
                let gap = at.distance(there) - prey.radius;
                if gap < reach && ground.sees(at, there) {
                    route.corners.clear();
                    route.strike = Some(there);
                    if !intent.main.held {
                        route.hold = Hold::Nothing;
                    }
                } else {
                    route.lead(&ground, at, there, body.radius);
                }
            }
            // The next one, if the button is still down.
            None => {
                route.hold = match focus.foe {
                    _ if !intent.main.held => Hold::Nothing,
                    Some(next) => Hold::Hunt(next),
                    None => Hold::Strike,
                };
            }
        },
        Hold::Visit(there) => {
            if at.distance(there) < 2.1 {
                route.forget();
                route.arrived = true;
            } else if intent.walk != Vec2::ZERO {
                route.hold = Hold::Nothing;
            } else {
                route.lead(&ground, at, there, body.radius);
            }
        }
        Hold::Strike if intent.main.held => {
            route.strike = Some(focus.aim(&intent, at, body.way()));
        }
        Hold::Walk if intent.main.held => {
            if let Some(aim) = intent.aim {
                route.lead(&ground, at, aim.xz(), body.radius);
            }
        }
        Hold::Strike | Hold::Walk => route.hold = Hold::Nothing,
        Hold::Nothing => {}
    }
    if intent.strike.held {
        let ahead = focus.aim(&intent, at, body.way());
        // Without a pointer the hero steps up to whom they mean.
        let far = at.distance(ahead) - focus.radius > reach;
        if intent.ray.is_none() && focus.foe.is_some() && far && intent.walk == Vec2::ZERO {
            route.lead(&ground, at, ahead, body.radius);
        } else {
            route.strike = Some(ahead);
        }
    }

    if act.busy() {
        // Walking on cuts the end of a deed short.
        let walks = intent.walk != Vec2::ZERO || !route.corners.is_empty();
        if walks && route.strike.is_none() && super::fight::nearly_done(&act) {
            act.stop();
        } else {
            return;
        }
    }
    if route.strike.is_some() {
        body.wish = Vec2::ZERO;
        return;
    }
    if intent.walk != Vec2::ZERO {
        let way = intent.walk.normalize();
        body.wish = ground.around(at, way, body.radius) * intent.walk.length() * pace;
    } else {
        while route
            .corners
            .first()
            .is_some_and(|corner| corner.distance(at) < 0.12)
        {
            route.corners.remove(0);
        }
        body.wish = match route.corners.first() {
            Some(corner) => {
                let way = *corner - at;
                let left = way.length();
                // The last step ends on the spot instead of beyond it.
                let pace = pace.min(left / time.delta_secs().max(1e-3));
                way / left * pace
            }
            None => Vec2::ZERO,
        };
        // Pushed off the way or stuck behind something: forget it.
        if body.wish != Vec2::ZERO && body.velocity.length() < 0.2 && route.wait < -0.6 {
            route.corners.clear();
        }
    }
    let wish = body.wish;
    body.look_along(wish);
}
