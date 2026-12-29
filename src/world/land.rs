//! A chapter's land: the hand-made place in the middle of an endless wilderness.

use super::ground::STEP;
use super::kit::Kit;
use super::map::{Map, Sample};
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

    /// The ground at a lattice point.
    pub fn sample(&self, node: IVec2) -> Sample {
        let wild = || self.out_there(node.as_vec2() * STEP);
        match self.map.sample(node) {
            Some((sample, share)) if share >= 1.0 => sample,
            Some((sample, share)) => wild().mix(sample, share),
            None => wild(),
        }
    }

    /// The ground of the wilderness.
    fn out_there(&self, at: Vec2) -> Sample {
        let wild = self.wild.sample(at);
        match self.site(square_of(at)) {
            Some(site) => site.settle(wild, at, || self.wild.sample(site.at).height),
            None => wild,
        }
    }

    fn site(&self, square: IVec2) -> Option<Site> {
        site(self.seed, square, |at| self.map.covers(at))
    }

    /// The places of the wilderness whose middle is not farther away than `reach`.
    pub fn sites_near(&self, at: Vec2, reach: f32) -> Vec<Site> {
        let (first, last) = (square_of(at - reach), square_of(at + reach));
        (first.y..=last.y)
            .flat_map(|y| (first.x..=last.x).map(move |x| IVec2::new(x, y)))
            .filter_map(|square| self.site(square))
            .filter(|site| site.at.distance(at) <= reach)
            .collect()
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

    /// All pieces whose middle lies in the rectangle.
    pub fn props_in(&self, low: Vec2, high: Vec2) -> Vec<Prop> {
        let (first, last) = (patch_of(low), patch_of(high));
        let mut found = Vec::new();
        let middle = (low + high) / 2.0;
        let sites = self.sites_near(middle, middle.distance(high) + 14.0);
        for site in &sites {
            found.extend(self.pieces_of(site));
        }
        let free = |at: Vec2, room: f32| {
            let holds = |site: &Site| room > 0.0 && site.at.distance(at) < site.radius() + room;
            !self.map.covers(at) && !sites.iter().any(holds)
        };
        for y in first.y..=last.y {
            for x in first.x..=last.x {
                let patch = IVec2::new(x, y);
                if let Some(placed) = self.placed.get(&patch) {
                    found.extend_from_slice(placed);
                }
                self.wild.scatter(patch, free, &mut found);
            }
        }
        found.retain(|prop| prop.at.cmpge(low).all() && prop.at.cmplt(high).all());
        found
    }
}
