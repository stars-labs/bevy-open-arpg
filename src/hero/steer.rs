//! Turns wishes into steps and blows: keys and stick walk straight, the main button
//! walks over open ground and goes for enemies.

use super::Hero;
use super::fight::Arsenal;
use super::sheet::{Sheet, Stat};
use crate::actor::{Act, Body, Looks};
use crate::combat::{Vitals, What};
use crate::foe::{Alarm, Foe};
use crate::input::Intent;
use crate::loot::{Drop, Find};
use crate::quest::{Bar, Journey, Usable};
use crate::world::{Ground, Trail, ViewRig};
use bevy::prelude::*;

/// Seconds after walking by keys in which the main button only strikes, as long as there is
/// a fight.
const KEYS: f32 = 2.5;
/// Metres beside a foe, and beside what can be used or taken, that still mean it.
const NEARLY: (f32, f32) = (0.45, 0.35);
/// How high and how wide something is that lies on the ground.
const LYING: (f32, f32) = (0.7, 0.45);
/// Metres that a hand need not go nearer to what it can already reach.
const AT_HAND: f32 = 0.6;
/// Seconds without getting on after which the hero looks for a way round those who stand there,
/// how often before they give up, and metres within which others count.
const BLOCKED: f32 = 0.4;
const TRIES: u8 = 4;
const ABOUT: f32 = 14.0;

/// The enemy the player means: under the pointer, or the best one ahead.
#[derive(Resource, Default, Debug)]
pub struct Focus {
    pub foe: Option<Entity>,
    /// Something to use, if no enemy is meant.
    pub thing: Option<Entity>,
    /// Where something lies that can be picked up, if it is neither.
    find: Option<Vec2>,
    at: Vec2,
    radius: f32,
}

/// How well a line from the eye meets a figure that stands there, this high and this wide:
/// metres it passes beside it at any height, nothing if it goes through, and metres from the
/// eye. Whoever is seen in front of another comes first.
fn meets(ray: &Ray3d, feet: Vec3, tall: f32, wide: f32) -> (f32, f32) {
    let along = (feet.y - ray.origin.y) / ray.direction.y;
    let beside = (ray.get_point(along) - feet).xz();
    // So far the line goes to the side for every metre up.
    let lean = ray.direction.xz() / ray.direction.y;
    let height = (-beside.dot(lean) / lean.length_squared().max(1e-6)).clamp(0.0, tall);
    let gap = (beside + lean * height).length() - wide;
    (gap.max(0.0), ray.origin.distance(feet))
}

fn better(a: (f32, f32), b: (f32, f32)) -> std::cmp::Ordering {
    a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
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
    foes: Query<(Entity, &Vitals, &Body, &Looks, &Transform), With<Foe>>,
    journey: Res<Journey>,
    things: Query<(Entity, &Usable, &Transform)>,
    drops: Query<(&Drop, &Transform)>,
) {
    let Ok((hero, own)) = hero.single() else {
        return;
    };
    let here = hero.translation.xz();
    let living = foes.iter().filter(|(_, vitals, ..)| !vitals.dead);
    let best = if let Some(ray) = &intent.ray {
        living
            .map(|(entity, _, body, looks, place)| {
                // Shoulders are narrower than the room somebody needs.
                let wide = body.radius * 0.7;
                let met = meets(ray, place.translation, looks.tall(), wide);
                (met, entity, body.radius, place)
            })
            .filter(|((gap, _), ..)| *gap < NEARLY.0)
            .min_by(|a, b| better(a.0, b.0))
            .map(|(_, entity, radius, place)| (entity, radius, place))
    } else {
        // Without a pointer: near and ahead counts, among those who are seen.
        let way = if intent.walk == Vec2::ZERO {
            own.way()
        } else {
            intent.walk.normalize()
        };
        living
            .map(|(entity, _, body, _, place)| {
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
            .map(|(_, entity, radius, place)| (entity, radius, place))
    };
    *focus = Focus::default();
    if let Some((foe, radius, place)) = best {
        focus.foe = Some(foe);
        focus.at = place.translation.xz();
        focus.radius = radius;
        return;
    }
    let Some(ray) = &intent.ray else { return };
    let nearly = |met: &(f32, f32)| met.0 < NEARLY.1;
    focus.thing = things
        .iter()
        .filter(|(_, thing, _)| thing.bar(&journey) != Some(Bar::Spent))
        .map(|(entity, thing, place)| {
            let (tall, wide) = thing.placing.what.size();
            (meets(ray, place.translation, tall, wide), entity)
        })
        .filter(|(met, _)| nearly(met))
        .min_by(|a, b| better(a.0, b.0))
        .map(|(_, entity)| entity);
    if focus.thing.is_none() {
        focus.find = drops
            .iter()
            .filter(|(drop, _)| drop.lies() && matches!(drop.find, Find::Item(_)))
            .map(|(_, place)| {
                let met = meets(ray, place.translation, LYING.0, LYING.1);
                (met, place.translation.xz())
            })
            .filter(|(met, _)| nearly(met))
            .min_by(|a, b| better(a.0, b.0))
            .map(|(_, at)| at);
    }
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
    /// Goes to this thing and uses it.
    Visit(Entity),
}

/// The corners still to pass on the way to where the player pointed, and the blow
/// that waits at its end.
#[derive(Component, Default, Debug)]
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
    /// What the player pointed at and the hero has come to.
    arrived: Option<Entity>,
    /// Where the hero has last got on, the seconds since then, and how often others stood in
    /// the way.
    spot: Vec2,
    idle: f32,
    tries: u8,
}

impl Route {
    /// What the hero has just come to, to use it.
    pub fn arrive(&mut self) -> Option<Entity> {
        self.arrived.take()
    }

    pub fn forget(&mut self) {
        self.corners.clear();
        self.goal = Vec2::INFINITY;
        self.hold = Hold::Nothing;
        (self.idle, self.tries) = (0.0, 0);
    }

    fn lead(&mut self, land: &Land, at: Vec2, goal: Vec2) {
        if self.wait <= 0.0 && (self.corners.is_empty() || self.goal.distance(goal) > 0.3) {
            self.goal = goal;
            self.find_way(land, at);
            self.wait = 0.12;
        }
    }

    fn find_way(&mut self, land: &Land, at: Vec2) {
        self.corners = match self.hold {
            _ if self.tries == 0 => land.trail.lead(&land.ground, at, self.goal),
            Hold::Hunt(one) | Hold::Visit(one) => land.past_others(at, self.goal, Some(one)),
            _ => land.past_others(at, self.goal, None),
        };
    }

    /// The next corner, once those the hero stands on are passed.
    fn next(&mut self, at: Vec2) -> Option<Vec2> {
        let passed = |corner: &Vec2| corner.distance(at) < 0.12;
        while self.corners.first().is_some_and(passed) {
            self.corners.remove(0);
        }
        self.corners.first().copied()
    }

    /// Notes whether the hero gets on. If somebody stands in the way, they go round them. Who
    /// has tried that often enough strikes at those between them and a foe, and otherwise
    /// stays; as long as the button is held they go on trying.
    fn press_on(&mut self, land: &Land, at: Vec2, held: bool, dt: f32) {
        self.idle += dt;
        if self.spot.distance(at) > 0.3 {
            (self.spot, self.idle) = (at, 0.0);
        }
        if self.idle < BLOCKED {
            return;
        }
        self.idle = 0.0;
        if self.tries < TRIES {
            self.tries += 1;
        } else if matches!(self.hold, Hold::Hunt(_)) {
            self.forget();
            self.hold = Hold::Strike;
            return;
        } else if !held {
            self.forget();
            return;
        }
        self.find_way(land, at);
    }
}

/// What feet go over, the ways that lead there, and who else stands on them.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Land<'w, 's> {
    ground: Res<'w, Ground>,
    trail: Res<'w, Trail>,
    others: Query<'w, 's, (Entity, &'static Body, &'static Transform), Without<Hero>>,
}

impl Land<'_, '_> {
    /// The way to a place round everybody but the one whom the hero goes to.
    fn past_others(&self, at: Vec2, goal: Vec2, one: Option<Entity>) -> Vec<Vec2> {
        let others: Vec<(Vec2, f32)> = self
            .others
            .iter()
            .filter(|(other, body, _)| body.solid && Some(*other) != one)
            .map(|(_, body, place)| (place.translation.xz(), body.radius))
            .filter(|(spot, _)| spot.distance(at) < ABOUT)
            .collect();
        self.ground.path_past(at, goal, Trail::BODY, &others)
    }
}

pub fn steer(
    time: Res<Time>,
    intent: Res<Intent>,
    focus: Res<Focus>,
    alarm: Res<Alarm>,
    land: Land,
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
    things: Query<(&Usable, &Transform), Without<Hero>>,
) {
    let Ok((mut body, mut route, mut act, arsenal, sheet, vitals, place)) = hero.single_mut()
    else {
        return;
    };
    let at = place.translation.xz();
    let ground = &*land.ground;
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
        if matches!(route.hold, Hold::Walk | Hold::Visit(_)) {
            route.hold = Hold::Nothing;
        }
    }
    if intent.main.new {
        let fight = alarm.rings();
        route.forget();
        route.hold = match (focus.foe, focus.thing) {
            (Some(foe), _) => Hold::Hunt(foe),
            (None, Some(thing)) => Hold::Visit(thing),
            _ if fight && route.keys < KEYS => Hold::Strike,
            // In a fight a finger that lands beside everybody has only missed its button.
            _ if fight && intent.tap => Hold::Nothing,
            _ => Hold::Walk,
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
                    route.lead(&land, at, there);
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
        Hold::Visit(thing) => match things.get(thing) {
            Ok((usable, there)) => {
                let there = there.translation.xz();
                let (gap, reach) = (at.distance(there), usable.placing.reach());
                // Some things can only be reached over a table.
                let ends = route.corners.is_empty() && route.goal == there;
                if gap < reach - AT_HAND || ends && gap < reach {
                    route.forget();
                    route.arrived = Some(thing);
                } else if ends {
                    route.forget();
                } else {
                    route.lead(&land, at, there);
                }
            }
            Err(_) => route.forget(),
        },
        Hold::Strike if intent.main.held => {
            route.strike = Some(focus.aim(&intent, at, body.way()));
        }
        Hold::Walk if intent.main.held => {
            if let Some(goal) = focus.find.or(intent.aim.map(|aim| aim.xz())) {
                route.lead(&land, at, goal);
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
            route.lead(&land, at, ahead);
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
    } else if let Some(corner) = route.next(at) {
        let way = corner - at;
        let left = way.length();
        // The last step ends on the spot instead of beyond it.
        let pace = pace.min(left / time.delta_secs().max(1e-3));
        body.wish = way / left * pace;
        route.press_on(&land, at, intent.main.held, time.delta_secs());
    } else {
        body.wish = Vec2::ZERO;
    }
    let wish = body.wish;
    body.look_along(wish);
}
