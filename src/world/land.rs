//! A chapter's land: the hand-made place in the middle of an endless wilderness.

use super::ground::STEP;
use super::kit::Kit;
use super::map::{Anchor, Map, Sample};
use super::road::Road;
use super::sites::{Site, site, square_of};
use super::wild::{Dice, PATCH, Wild};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use std::sync::Arc;

/// A piece of the kit where it stands.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub piece: u16,
    pub at: Vec2,
    /// Height above the ground under its middle.
    pub lift: f32,
    /// Turn about the vertical, radians.
    pub turn: f32,
    pub size: f32,
}

pub struct Land {
    pub kit: Arc<Kit>,
    pub map: &'static Map,
    seed: u32,
    wild: Wild,
    placed: HashMap<IVec2, Vec<Prop>>,
}

fn patch_of(at: Vec2) -> IVec2 {
    (at / PATCH).floor().as_ivec2()
}

fn squares(first: IVec2, last: IVec2) -> impl Iterator<Item = IVec2> {
    (first.y..=last.y).flat_map(move |y| (first.x..=last.x).map(move |x| IVec2::new(x, y)))
}

/// Metres within which a road that leads out finds a place.
const WAY: f32 = 90.0;

/// The place at the end of the road that leaves the hand-made one at an exit.
pub fn beyond(seed: u32, map: &Map, exit: Anchor) -> Option<Site> {
    let from = exit.at();
    let ahead = (exit.turn() * Vec3::Z).xz();
    let far = |site: &Site| site.at.distance(from);
    squares(square_of(from - WAY), square_of(from + WAY))
        .filter_map(|square| site(seed, square, |at| map.covers(at)))
        .filter(|site| far(site) <= WAY && (site.at - from).dot(ahead) > 0.0)
        .min_by(|a, b| far(a).total_cmp(&far(b)))
}

impl Land {
    pub fn new(kit: Arc<Kit>, map: &'static Map, seed: u32) -> Self {
        let mut placed: HashMap<IVec2, Vec<Prop>> = HashMap::default();
        for prop in &map.props {
            let at = Vec2::new(prop.1, prop.2);
            placed.entry(patch_of(at)).or_default().push(Prop {
                piece: kit.index(&prop.0),
                at,
                lift: prop.5,
                turn: prop.3.to_radians(),
                size: prop.4,
            });
        }
        Self {
            wild: Wild::new(seed, &kit),
            seed,
            kit,
            map,
            placed,
        }
    }

    fn site(&self, square: IVec2) -> Option<Site> {
        site(self.seed, square, |at| self.map.covers(at))
    }

    /// The places of the wilderness whose middle is not farther away than `reach`.
    pub fn sites_near(&self, at: Vec2, reach: f32) -> Vec<Site> {
        self.sites_in(square_of(at - reach), square_of(at + reach))
            .filter(|site| site.at.distance(at) <= reach)
            .collect()
    }

    fn sites_in(&self, first: IVec2, last: IVec2) -> impl Iterator<Item = Site> {
        squares(first, last).filter_map(|square| self.site(square))
    }

    /// The roads that lead from the hand-made place to the nearest ones outside.
    fn ways_out(&self) -> impl Iterator<Item = Road> {
        self.map.exits().filter_map(|(_, exit)| {
            let from = exit.at();
            let next = beyond(self.seed, self.map, exit)?;
            let way = (next.at - from).normalize();
            let to = next.at - way * (next.radius() - 1.0);
            Some(Road::new(self.seed, from, to, |at| self.height(at)))
        })
    }

    /// Height of the ground before any road was laid.
    fn height(&self, at: Vec2) -> f32 {
        let node = (at / STEP).round().as_ivec2();
        let wild = || self.wild.sample(at).height;
        match self.map.sample(node) {
            Some((sample, share)) => wild().lerp(sample.height, share),
            None => wild(),
        }
    }

    /// Everything that has a say in a stretch of the land.
    pub fn survey(&self, low: Vec2, high: Vec2) -> Survey<'_> {
        let sites: Vec<Site> = self
            .sites_in(square_of(low) - 1, square_of(high) + 1)
            .collect();
        let mut roads: Vec<Road> = Vec::new();
        for site in &sites {
            for next in [IVec2::X, IVec2::Y] {
                let Some(other) = sites.iter().find(|s| s.square == site.square + next) else {
                    continue;
                };
                let road = Road::between(self.seed, site, other, |at| self.height(at));
                if road.meets(low, high) && !road.way().any(|at| self.map.covers(at)) {
                    roads.push(road);
                }
            }
        }
        roads.extend(self.ways_out().filter(|road| road.meets(low, high)));
        Survey {
            land: self,
            low,
            high,
            sites,
            roads,
        }
    }

    /// The pieces of a place; each family is chosen from by chance.
    fn pieces_of(&self, site: &Site) -> impl Iterator<Item = Prop> {
        let mut dice = Dice::new(self.seed, site.square);
        let chest = site
            .plan
            .chest
            .map(|(x, z, turn)| ("chest", x, z, turn, 1.0));
        let pieces = site.plan.pieces.iter();
        pieces
            .map(|(name, x, z, turn, size)| (name.as_str(), *x, *z, *turn, *size))
            .chain(chest)
            .map(move |(name, x, z, turn, size)| {
                let family = self.kit.family(name);
                Prop {
                    piece: family[dice.below(family.len())],
                    at: site.spot(x, z),
                    lift: 0.0,
                    turn: site.turn + turn.to_radians(),
                    size,
                }
            })
    }
}

/// A stretch of the land with the places and roads that reach into it.
pub struct Survey<'a> {
    land: &'a Land,
    low: Vec2,
    high: Vec2,
    sites: Vec<Site>,
    pub roads: Vec<Road>,
}

impl Survey<'_> {
    /// The ground at a lattice point.
    pub fn sample(&self, node: IVec2) -> Sample {
        let wild = || self.out_there(node.as_vec2() * STEP);
        match self.land.map.sample(node) {
            Some((sample, share)) if share >= 1.0 => sample,
            Some((sample, share)) => wild().mix(sample, share),
            None => wild(),
        }
    }

    /// The ground of the wilderness.
    fn out_there(&self, at: Vec2) -> Sample {
        let wild = &self.land.wild;
        let mut here = wild.sample(at);
        let square = square_of(at);
        if let Some(site) = self.sites.iter().find(|site| site.square == square) {
            here = site.settle(here, at, || wild.sample(site.at).height);
        }
        if !self.roads.is_empty() {
            let kept = wild.noise(at, 13.0, 21);
            for road in &self.roads {
                here = road.settle(here, at, kept);
            }
        }
        here
    }

    /// All pieces whose middle lies in the stretch.
    pub fn props(&self) -> Vec<Prop> {
        let (land, low, high) = (self.land, self.low, self.high);
        let (first, last) = (patch_of(low), patch_of(high));
        let mut found = Vec::new();
        for site in &self.sites {
            found.extend(land.pieces_of(site));
        }
        let held = |at: Vec2, room: f32| {
            let holds = |site: &Site| site.at.distance(at) < site.radius() + room;
            land.map.covers(at) || self.sites.iter().any(holds)
        };
        for road in &self.roads {
            let family = |name: &str, chance: f32| {
                let pieces = land.kit.family(name);
                pieces[(chance * pieces.len() as f32) as usize]
            };
            let mut beside = Vec::new();
            road.wayside(family, &mut beside);
            let barred = |at: Vec2| self.roads.iter().any(|road| road.bars(at, 0.6));
            beside.retain(|prop| !held(prop.at, 1.0) && !barred(prop.at));
            found.append(&mut beside);
        }
        // Grass and chips of stone need no room: they also lie between the walls of a place.
        let free = |at: Vec2, room: f32| {
            let taken = if room > 0.0 {
                held(at, room)
            } else {
                land.map.covers(at)
            };
            !taken && !self.roads.iter().any(|road| road.bars(at, room))
        };
        for y in first.y..=last.y {
            for x in first.x..=last.x {
                let patch = IVec2::new(x, y);
                if let Some(placed) = land.placed.get(&patch) {
                    found.extend_from_slice(placed);
                }
                land.wild.scatter(patch, free, &mut found);
            }
        }
        found.retain(|prop| prop.at.cmpge(low).all() && prop.at.cmplt(high).all());
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Ground, around, chunk, chunk_of};

    #[test]
    fn roads_can_be_walked_from_place_to_place() {
        let map: &'static Map = Box::leak(Box::new(Map::load("reliquary")));
        let land = Land::new(Arc::new(Kit::load()), map, 7);
        let drawn: Vec<_> = (0..land.kit.len()).map(|_| None).collect();
        let far_off = Vec2::new(700.0, 700.0);
        let survey = land.survey(far_off, far_off + 60.0);
        assert!(survey.roads.len() >= 2, "only {} roads", survey.roads.len());
        for road in &survey.roads {
            let way: Vec<Vec2> = road.way().collect();
            let mut ground = Ground::default();
            for at in &way {
                for chunk in around(chunk_of(*at)) {
                    if !ground.there((chunk.as_vec2() + 0.5) * 32.0) {
                        ground.insert(chunk, chunk::build(&land, &drawn, chunk).ground);
                    }
                }
            }
            for pair in way.windows(2) {
                let from = ground.free_near(pair[0], 0.45);
                assert!(
                    from.distance(pair[0]) < 1.6,
                    "the road is blocked at {from}"
                );
                let to = ground.free_near(pair[1], 0.45);
                assert!(
                    ground.clear_way(from, to, 0.3),
                    "no way from {from} to {to}"
                );
            }
        }
    }

    #[test]
    fn the_place_has_roads_out_into_the_wilderness() {
        use crate::chapter::ChapterId::{AshenReliquary, HollowBastion};
        for (chapter, seed) in [(AshenReliquary, 0x0A5E), (HollowBastion, 0x4011)] {
            let land = Land::new(Arc::new(Kit::load()), crate::world::place(chapter), seed);
            assert_eq!(land.ways_out().count(), land.map.exits().count());
            assert!(land.ways_out().count() >= 2, "{}", land.map.name);
        }
    }

    /// Whoever has just left the camp meets nobody but those on the road.
    #[test]
    fn nobody_of_the_wilderness_waits_beside_the_first_camp() {
        let chapter = crate::chapter::ChapterId::AshenReliquary;
        let map = crate::world::place(chapter);
        let land = Land::new(Arc::new(Kit::load()), map, crate::world::seed_of(chapter));
        let sites = land.sites_near(map.anchor("camp").at(), 45.0);
        assert!(sites.iter().all(|site| site.pack(chapter).is_none()));
    }
}
