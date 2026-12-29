//! Places laid out by hand (`tools/world`): ground, pieces, and where things happen.

use crate::data::asset_bytes;
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

/// Channels of ground paint. The first nine cover each other and add up to one;
/// water and soot lie on top.
pub const PAINTS: usize = 11;
pub const ASH: usize = 0;
pub const DIRT: usize = 1;
pub const MUD: usize = 2;
pub const MOSS: usize = 3;
pub const STRAW: usize = 4;
pub const FLAGS: usize = 5;
pub const CRAZED: usize = 6;
pub const COBBLES: usize = 7;
pub const RUBBLE: usize = 8;
pub const WATER: usize = 9;
pub const SOOT: usize = 10;

/// One point of the ground lattice.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub height: f32,
    pub paint: [f32; PAINTS],
}

impl Sample {
    /// The same ground with something laid over it that hides `cover` of it.
    pub fn under(mut self, cover: f32) -> Self {
        for amount in &mut self.paint[..WATER] {
            *amount *= 1.0 - cover;
        }
        self
    }

    pub fn mix(self, other: Self, share: f32) -> Self {
        Self {
            height: self.height + (other.height - self.height) * share,
            paint: std::array::from_fn(|i| {
                self.paint[i] + (other.paint[i] - self.paint[i]) * share
            }),
        }
    }
}

/// A place where something happens, with the direction it looks.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Anchor(f32, f32, f32);

impl Anchor {
    pub fn at(self) -> Vec2 {
        Vec2::new(self.0, self.1)
    }

    pub fn turn(self) -> Quat {
        Quat::from_rotation_y(self.2.to_radians())
    }
}

#[derive(Debug, Deserialize)]
pub struct Zone(pub String, f32, f32, f32, f32);

impl Zone {
    fn middle(&self) -> Vec2 {
        Vec2::new(self.1 + self.3, self.2 + self.4) / 2.0
    }

    pub fn holds(&self, at: Vec2) -> bool {
        at.x >= self.1 && at.y >= self.2 && at.x < self.3 && at.y < self.4
    }
}

/// A group that waits here: name, place, who, how far they stand apart.
#[derive(Clone, Debug, Deserialize)]
pub struct Pack(String, f32, f32, Vec<String>, f32);

impl Pack {
    pub fn name(&self) -> &str {
        &self.0
    }

    pub fn at(&self) -> Vec2 {
        Vec2::new(self.1, self.2)
    }

    pub fn members(&self) -> &[String] {
        &self.3
    }

    pub fn spread(&self) -> f32 {
        self.4
    }
}

/// Still water: middle, size, level.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Pool(f32, f32, f32, f32, pub f32);

impl Pool {
    pub fn middle(&self) -> Vec2 {
        Vec2::new(self.0, self.1)
    }

    pub fn size(&self) -> Vec2 {
        Vec2::new(self.2, self.3)
    }

    pub fn holds(&self, at: Vec2) -> bool {
        ((at - self.middle()).abs() * 2.0).cmple(self.size()).all()
    }
}

/// A piece as the map file names it: x, z, turn in degrees, size, lift.
#[derive(Debug, Deserialize)]
pub struct Placed(pub String, pub f32, pub f32, pub f32, pub f32, pub f32);

#[derive(Debug, Deserialize)]
struct Head {
    name: String,
    x: f32,
    z: f32,
    w: usize,
    d: usize,
    low: f32,
    scale: f32,
    drop: f32,
    props: Vec<Placed>,
    anchors: HashMap<String, Anchor>,
    zones: Vec<Zone>,
    packs: Vec<Pack>,
    pools: Vec<Pool>,
}

#[derive(Debug)]
pub struct Map {
    pub name: String,
    corner: IVec2,
    width: usize,
    depth: usize,
    heights: Box<[f32]>,
    paint: Box<[u8]>,
    /// Ground below this height is a chasm.
    pub drop: f32,
    pub props: Vec<Placed>,
    pub zones: Vec<Zone>,
    pub packs: Vec<Pack>,
    pub pools: Vec<Pool>,
    anchors: HashMap<String, Anchor>,
}

impl Map {
    pub fn load(name: &str) -> Self {
        let bytes = asset_bytes(&format!("maps/{name}.map"));
        Self::read(&bytes).unwrap_or_else(|error| panic!("map {name}: {error}"))
    }

    fn read(bytes: &[u8]) -> Result<Self, String> {
        let body = bytes.strip_prefix(b"LAND").ok_or("not a map file")?;
        let (size, body) = body.split_first_chunk::<4>().ok_or("no header")?;
        let (head, body) = body
            .split_at_checked(u32::from_le_bytes(*size) as usize)
            .ok_or("short header")?;
        let head: Head = ron::de::from_bytes(head).map_err(|error| error.to_string())?;
        let count = head.w * head.d;
        let (heights, paint) = body.split_at_checked(count * 2).ok_or("no heights")?;
        if paint.len() != count * (PAINTS + 1) {
            return Err(format!("{} bytes of paint for {count} points", paint.len()));
        }
        Ok(Self {
            name: head.name,
            corner: (Vec2::new(head.x, head.z) / super::ground::STEP)
                .round()
                .as_ivec2(),
            width: head.w,
            depth: head.d,
            heights: heights
                .as_chunks()
                .0
                .iter()
                .map(|h| head.low + u16::from_le_bytes(*h) as f32 * head.scale)
                .collect(),
            paint: paint.into(),
            drop: head.drop,
            props: head.props,
            zones: head.zones,
            packs: head.packs,
            pools: head.pools,
            anchors: head.anchors,
        })
    }

    /// The ground at a lattice point and how far the map overrules the wild there.
    pub fn sample(&self, node: IVec2) -> Option<(Sample, f32)> {
        let local = node - self.corner;
        if local.min_element() < 0 || local.x >= self.width as i32 || local.y >= self.depth as i32 {
            return None;
        }
        let index = local.y as usize * self.width + local.x as usize;
        let paint = &self.paint[index * (PAINTS + 1)..][..=PAINTS];
        let share = paint[PAINTS] as f32 / 255.0;
        (share > 0.0).then(|| {
            let sample = Sample {
                height: self.heights[index],
                paint: std::array::from_fn(|i| paint[i] as f32 / 255.0),
            };
            (sample, share)
        })
    }

    /// Whether the map rules over this point.
    pub fn covers(&self, at: Vec2) -> bool {
        self.sample((at / super::ground::STEP).round().as_ivec2())
            .is_some()
    }

    pub fn anchor(&self, name: &str) -> Anchor {
        *self
            .anchors
            .get(name)
            .unwrap_or_else(|| panic!("map {} has no place called {name}", self.name))
    }

    /// Every place whose name begins like this.
    pub fn anchors(&self, begins: &str) -> impl Iterator<Item = Anchor> {
        let own = move |(name, _): &(&String, &Anchor)| name.starts_with(begins);
        self.anchors.iter().filter(own).map(|(_, anchor)| *anchor)
    }

    /// Where roads leave the place into the wilderness, by name, and which way they go.
    pub fn exits(&self) -> impl Iterator<Item = (&str, Anchor)> {
        let own = |(name, _): &(&String, &Anchor)| name.starts_with("out_");
        let exits = self.anchors.iter().filter(own);
        exits.map(|(name, anchor)| (name.as_str(), *anchor))
    }

    pub fn zone(&self, at: Vec2) -> Option<&str> {
        self.zones
            .iter()
            .find(|zone| zone.holds(at))
            .map(|zone| zone.0.as_str())
    }

    #[cfg(test)]
    pub fn has_zone(&self, name: &str) -> bool {
        self.zones.iter().any(|zone| zone.0 == name)
    }

    /// Everything on the map that has a name.
    #[cfg(test)]
    pub fn named(&self) -> impl Iterator<Item = (&str, Vec2)> {
        let anchors = self.anchors.iter().map(|(name, own)| (&**name, own.at()));
        anchors.chain(self.packs.iter().map(|pack| (pack.name(), pack.at())))
    }

    /// The parts of the land that have a name, and the middle of each.
    pub fn parts(&self) -> Vec<(&str, Vec2)> {
        let mut parts: Vec<(&str, Vec2, f32)> = Vec::new();
        for zone in &self.zones {
            match parts.iter_mut().find(|(name, ..)| *name == zone.0) {
                Some((_, sum, count)) => (*sum, *count) = (*sum + zone.middle(), *count + 1.0),
                None => parts.push((&zone.0, zone.middle(), 1.0)),
            }
        }
        let of = |(name, sum, count): (_, Vec2, f32)| (name, sum / count);
        parts.into_iter().map(of).collect()
    }
}
