//! Places out in the wilderness: `assets/data/sites.ron`, set down by chance.

use super::map::{
    ASH, COBBLES, CRAZED, DIRT, FLAGS, MOSS, MUD, RUBBLE, SOOT, STRAW, Sample, WATER,
};
use super::wild::{Dice, smooth};
use crate::chapter::ChapterId;
use crate::data::load_ron;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use serde::Deserialize;
use std::sync::OnceLock;

/// Side of the squares of which each may hold one place.
const SQUARE: f32 = 46.0;
/// How far a place may stand from the middle of its square.
const STRAY: f32 = 5.5;
/// Metres over which its ground passes into the wild.
const PASS: f32 = 5.0;
/// Share of the squares that hold one.
const SHARE: f32 = 0.75;

/// Paving and soils, by their channel in the ground's paint.
#[derive(Clone, Copy, Debug, Deserialize)]
enum Floor {
    Ash = ASH as isize,
    Dirt = DIRT as isize,
    Mud = MUD as isize,
    Flags = FLAGS as isize,
    Crazed = CRAZED as isize,
    Cobbles = COBBLES as isize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub name: String,
    radius: f32,
    turn: (f32, f32),
    floor: (Floor, f32),
    #[serde(default)]
    soot: f32,
    pub pieces: Vec<(String, f32, f32, f32, f32)>,
    /// Who waits there and how far apart.
    packs: HashMap<ChapterId, (Vec<String>, f32)>,
    /// Where a chest stands, and how it is turned.
    pub chest: Option<(f32, f32, f32)>,
}

impl Plan {
    /// Who waits there in a chapter, and how far they stand apart.
    pub fn pack(&self, chapter: ChapterId) -> Option<(&[String], f32)> {
        let (members, spread) = self.packs.get(&chapter)?;
        Some((members, *spread))
    }
}

pub fn plans() -> &'static [Plan] {
    static PLANS: OnceLock<Vec<Plan>> = OnceLock::new();
    PLANS.get_or_init(|| load_ron("sites.ron"))
}

/// One of the places where it stands.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub square: IVec2,
    pub at: Vec2,
    /// Radians.
    pub turn: f32,
    pub plan: &'static Plan,
}

pub fn square_of(at: Vec2) -> IVec2 {
    (at / SQUARE).floor().as_ivec2()
}

/// The place in a square, if it holds one there is room for.
pub fn site(seed: u32, square: IVec2, taken: impl Fn(Vec2) -> bool) -> Option<Site> {
    let mut dice = Dice::new(seed ^ 0x51_7E, square);
    if dice.unit() > SHARE {
        return None;
    }
    let plan = &plans()[dice.below(plans().len())];
    let stray = Vec2::new(dice.unit() * 2.0 - 1.0, dice.unit() * 2.0 - 1.0) * STRAY;
    let at = (square.as_vec2() + 0.5) * SQUARE + stray;
    let (least, most) = plan.turn;
    let turn = (least + (most - least) * dice.unit()).to_radians();
    let round = plan.radius + PASS;
    let free = (0..12).all(|i| {
        let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.0);
        !taken(at + way * round) && !taken(at + way * round * 0.5)
    });
    free.then_some(Site {
        square,
        at,
        turn,
        plan,
    })
}

impl Site {
    /// A spot of the plan on the ground.
    pub fn spot(&self, x: f32, z: f32) -> Vec2 {
        let (sin, cos) = self.turn.sin_cos();
        self.at + Vec2::new(cos * x + sin * z, cos * z - sin * x)
    }

    pub fn radius(&self) -> f32 {
        self.plan.radius
    }

    /// Evens the ground around it and paves it, with holes in the paving.
    pub fn settle(&self, wild: Sample, at: Vec2, middle: impl Fn() -> f32) -> Sample {
        let gap = self.at.distance(at) - self.plan.radius;
        let share = smooth(-gap / PASS + 1.0);
        if share <= 0.0 {
            return wild;
        }
        let mut here = wild;
        // Some of the old unevenness stays.
        here.height = wild.height + (middle() - wild.height) * share * 0.9;
        let (floor, cover) = self.plan.floor;
        let worn = smooth((wild.paint[RUBBLE] + wild.paint[MOSS] + wild.paint[STRAW]) * 1.4);
        let paved = smooth(-gap / 4.0) * cover * (1.0 - worn * 0.75);
        here = here.under(paved);
        here.paint[floor as usize] += paved;
        here.paint[WATER] *= 1.0 - share * 0.6;
        here.paint[SOOT] = here.paint[SOOT].max(smooth(-gap / 6.0) * self.plan.soot);
        here
    }

    /// Who waits here in a chapter, and how far they stand apart.
    pub fn pack(&self, chapter: ChapterId) -> Option<(&'static [String], f32)> {
        self.plan.pack(chapter)
    }

    /// Where its chest stands, and how it is turned.
    pub fn chest(&self) -> Option<(Vec2, Quat)> {
        let (x, z, turn) = self.plan.chest?;
        let turn = Quat::from_rotation_y(self.turn + turn.to_radians());
        Some((self.spot(x, z), turn))
    }
}

#[cfg(test)]
mod tests {
    use super::super::map::PAINTS;
    use super::*;

    fn some() -> Vec<Site> {
        let square = |i: i32| IVec2::new(i % 40 - 20, i / 40 - 20);
        let made = (0..1600).filter_map(|i| site(7, square(i), |_| false));
        made.collect()
    }

    #[test]
    fn a_place_stays_within_its_square() {
        for site in some() {
            let low = site.at - site.radius() - PASS;
            let high = site.at + site.radius() + PASS;
            assert_eq!(square_of(low), site.square, "{}", site.plan.name);
            assert_eq!(square_of(high), site.square, "{}", site.plan.name);
        }
    }

    #[test]
    fn every_place_comes_up() {
        let sites = some();
        for plan in plans() {
            let count = sites.iter().filter(|s| s.plan.name == plan.name).count();
            assert!(count > 40, "{} stands only {count} times", plan.name);
        }
    }

    #[test]
    fn those_who_wait_there_have_room() {
        use crate::world::{Ground, Map, around, chunk, chunk_of, kit::Kit, land::Land};
        // Far from the hand-made place, so that only the wilderness is tried.
        let map: &'static Map = Box::leak(Box::new(Map::load("reliquary")));
        let land = Land::new(std::sync::Arc::new(Kit::load()), map, 7);
        let drawn: Vec<_> = (0..land.kit.len()).map(|_| None).collect();
        let mut tried: Vec<&str> = Vec::new();
        for site in land.sites_near(Vec2::new(900.0, 900.0), 160.0) {
            if tried.contains(&site.plan.name.as_str()) {
                continue;
            }
            tried.push(&site.plan.name);
            let mut ground = Ground::default();
            for chunk in around(chunk_of(site.at)) {
                ground.insert(chunk, chunk::build(&land, &drawn, chunk).ground);
            }
            for chapter in ChapterId::ALL {
                let (members, spread) = site.pack(chapter).expect("somebody waits there");
                assert!(!members.is_empty());
                let spot = ground.free_near(site.at, 0.6);
                let far = spot.distance(site.at);
                assert!(far < spread, "{}: no room in the middle", site.plan.name);
            }
        }
        assert!(tried.len() >= 5, "only {tried:?}");
    }

    #[test]
    fn a_hand_reaches_every_chest_of_the_wilderness() {
        use crate::world::{Ground, Trail, around, chunk, chunk_of, kit, land::Land, place};
        let drawn: Vec<_> = (0..kit().len()).map(|_| None).collect();
        let mut lost = Vec::new();
        for chapter in ChapterId::ALL {
            let land = Land::new(
                kit().clone(),
                place(chapter),
                super::super::seed_of(chapter),
            );
            for site in land.sites_near(Vec2::ZERO, 260.0) {
                let Some((chest, _)) = site.chest() else {
                    continue;
                };
                let mut ground = Ground::default();
                for chunk in around(chunk_of(site.at)) {
                    ground.insert(chunk, chunk::build(&land, &drawn, chunk).ground);
                }
                let middle = ground.free_near(site.at, 0.6);
                let mut trail = Trail::default();
                trail.refresh(&ground, middle);
                let mut around = (0..12).map(|i| {
                    let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.0);
                    ground.free_near(site.at + way * (site.radius() + 3.0), 0.5)
                });
                let way_in = around.any(|spot| trail.leads_to(&ground, spot));
                let way = ground.path(middle, chest, 0.42);
                let far = way.last().map(|end| end.distance(chest));
                if !way_in || far.is_none_or(|far| far > 2.4) {
                    lost.push((chapter, site.plan.name.as_str(), site.at, way_in, far));
                }
            }
        }
        assert!(lost.is_empty(), "{lost:#?}");
    }

    #[test]
    fn its_middle_is_even_and_its_rim_is_wild() {
        let site = some()[0];
        let wild = Sample {
            height: 5.0,
            paint: [0.0; PAINTS],
        };
        let there = site.settle(wild, site.at, || 1.0);
        assert!((there.height - 1.4).abs() < 0.01);
        let rim = site.at + Vec2::X * (site.radius() + PASS);
        assert_eq!(site.settle(wild, rim, || 1.0).height, 5.0);
    }
}
