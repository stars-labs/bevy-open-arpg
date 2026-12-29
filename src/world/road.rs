//! Old roads between the places of the wilderness: who follows one finds the next.

use super::land::Prop;
use super::map::{COBBLES, DIRT, MUD, Sample, WATER};
use super::sites::Site;
use super::wild::{Dice, smooth};
use bevy::prelude::*;

/// Half the width of what feet have trodden.
const HALF: f32 = 1.35;
/// Metres over which the ground beside it rises or falls to the wild.
const PASS: f32 = 3.0;
/// Metres between the points it leads through.
const STRIDE: f32 = 2.5;
/// How far it may swing out of the straight line.
const SWAY: f32 = 13.0;
/// Rise over run that the road keeps to.
const SLOPE: f32 = 0.42;

pub struct Road {
    /// The way, each point at the height of the road there.
    points: Vec<Vec3>,
    low: Vec2,
    high: Vec2,
    seed: u32,
}

/// What stands at the wayside, and how often.
const WAYSIDE: [(&str, f32); 6] = [
    ("lamp_post", 0.34),
    ("grave", 0.14),
    ("stones", 0.14),
    ("wall_block_low", 0.08),
    ("fence_post", 0.10),
    ("roots", 0.06),
];
/// Metres between two of them.
const APART: f32 = 8.5;

impl Road {
    /// A winding way between two points, evened along its length.
    pub fn new(seed: u32, from: Vec2, to: Vec2, height: impl Fn(Vec2) -> f32) -> Self {
        let mut dice = Dice::new(seed, (from + to).as_ivec2());
        let bend = (from + to) / 2.0
            + (to - from).perp().normalize_or_zero() * SWAY * (dice.unit() * 2.0 - 1.0);
        let count = ((to - from).length() / STRIDE).ceil().max(2.0) as usize;
        let mut points: Vec<Vec3> = (0..=count)
            .map(|i| {
                let t = i as f32 / count as f32;
                let at = from.lerp(bend, t).lerp(bend.lerp(to, t), t);
                Vec3::new(at.x, height(at), at.y)
            })
            .collect();
        // Cut into the hills and banked over the hollows until it is fit to walk.
        for _ in 0..200 {
            let steep = points.windows(2).any(|pair| {
                let way = pair[1] - pair[0];
                way.y.abs() > SLOPE * way.xz().length()
            });
            if !steep {
                break;
            }
            let before: Vec<f32> = points.iter().map(|point| point.y).collect();
            for (i, around) in before.windows(3).enumerate() {
                points[i + 1].y = (around[0] + around[1] * 2.0 + around[2]) / 4.0;
            }
        }
        let flat = || points.iter().map(|point| point.xz());
        let reach = HALF + PASS;
        Self {
            low: flat().reduce(Vec2::min).unwrap_or_default() - reach,
            high: flat().reduce(Vec2::max).unwrap_or_default() + reach,
            points,
            seed,
        }
    }

    /// From the rim of one place to the rim of another.
    pub fn between(seed: u32, a: &Site, b: &Site, height: impl Fn(Vec2) -> f32) -> Self {
        let way = (b.at - a.at).normalize_or(Vec2::X);
        Self::new(
            seed,
            a.at + way * (a.radius() - 1.0),
            b.at - way * (b.radius() - 1.0),
            height,
        )
    }

    pub fn meets(&self, low: Vec2, high: Vec2) -> bool {
        self.low.cmple(high).all() && self.high.cmpge(low).all()
    }

    pub fn way(&self) -> impl Iterator<Item = Vec2> {
        self.points.iter().map(|point| point.xz())
    }

    /// How far a point lies from the middle of the road, and how high the road is there.
    pub fn near(&self, at: Vec2) -> Option<(f32, f32)> {
        if at.cmplt(self.low).any() || at.cmpgt(self.high).any() {
            return None;
        }
        let on = |pair: &[Vec3]| {
            let (from, way) = (pair[0].xz(), (pair[1] - pair[0]).xz());
            let share = ((at - from).dot(way) / way.length_squared()).clamp(0.0, 1.0);
            let point = pair[0].lerp(pair[1], share);
            (point.xz().distance(at), point.y)
        };
        self.points
            .windows(2)
            .map(on)
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Whether something that needs this much room would stand in the way.
    pub fn bars(&self, at: Vec2, room: f32) -> bool {
        self.near(at)
            .is_some_and(|(away, _)| away < HALF * 0.75 + room)
    }

    /// Lays the road over the wild. Where `kept` is high its old paving is still there.
    pub fn settle(&self, wild: Sample, at: Vec2, kept: f32) -> Sample {
        let Some((away, height)) = self.near(at) else {
            return wild;
        };
        let share = smooth(1.0 - (away - HALF) / PASS);
        let trodden = smooth(1.0 - (away - HALF * 0.75) / 1.1);
        let paved = trodden * smooth((kept - 0.42) / 0.16);
        // Wheels have cut two ruts into the earth, and rain stands in them.
        let rut = smooth(1.0 - (away - 0.62).abs() / 0.42) * (trodden - paved);
        let mut here = wild.under(trodden);
        here.height += (height - wild.height) * share - rut * 0.06;
        here.paint[COBBLES] += paved;
        here.paint[MUD] += rut * 0.85;
        here.paint[DIRT] += trodden - paved - rut * 0.85;
        here.paint[WATER] = here.paint[WATER].max(rut * smooth((kept - 0.30) / 0.1) * 0.75);
        here
    }

    /// Lanterns, stones and graves beside the way. `family` picks a piece by name and chance.
    pub fn wayside(&self, family: impl Fn(&str, f32) -> u16, out: &mut Vec<Prop>) {
        let mut dice = Dice::new(self.seed, self.points[0].xz().as_ivec2());
        let mut gone = APART * 0.5;
        let mut side = if dice.unit() < 0.5 { 1.0 } else { -1.0 };
        for pair in self.points.windows(2) {
            let way = (pair[1] - pair[0]).xz();
            gone += way.length();
            if gone < APART {
                continue;
            }
            gone -= APART * (0.75 + 0.5 * dice.unit());
            side = -side;
            let mut luck = dice.unit();
            let found = WAYSIDE.iter().find(|(_, share)| {
                luck -= share;
                luck < 0.0
            });
            let Some((name, _)) = found else { continue };
            let out_there = way.perp().normalize_or(Vec2::Y) * side;
            // The arm of a lantern points along +x, a grave looks along +z: both to the road.
            let turn = match *name {
                "lamp_post" => out_there.y.atan2(-out_there.x),
                _ => (-out_there.x).atan2(-out_there.y),
            };
            out.push(Prop {
                piece: family(name, dice.unit()),
                at: pair[1].xz() + out_there * (HALF + 0.75 + 0.5 * dice.unit()),
                lift: 0.0,
                turn: turn + (dice.unit() - 0.5) * 0.35,
                size: 0.95 + 0.15 * dice.unit(),
            });
        }
    }
}
