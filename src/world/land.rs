//! A chapter's land: the hand-made place in the middle of an endless wilderness.

use super::ground::STEP;
use super::kit::Kit;
use super::map::{Map, Sample};
use super::wild::{PATCH, Wild};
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
            kit,
            map,
            placed,
        }
    }

    /// The ground at a lattice point.
    pub fn sample(&self, node: IVec2) -> Sample {
        let wild = || self.wild.sample(node.as_vec2() * STEP);
        match self.map.sample(node) {
            Some((sample, share)) if share >= 1.0 => sample,
            Some((sample, share)) => wild().mix(sample, share),
            None => wild(),
        }
    }

    /// All pieces whose middle lies in the rectangle.
    pub fn props_in(&self, low: Vec2, high: Vec2) -> Vec<Prop> {
        let (first, last) = (patch_of(low), patch_of(high));
        let mut found = Vec::new();
        for y in first.y..=last.y {
            for x in first.x..=last.x {
                let patch = IVec2::new(x, y);
                if let Some(placed) = self.placed.get(&patch) {
                    found.extend_from_slice(placed);
                }
                self.wild
                    .scatter(patch, |at| !self.map.covers(at), &mut found);
            }
        }
        found.retain(|prop| prop.at.cmpge(low).all() && prop.at.cmplt(high).all());
        found
    }
}
