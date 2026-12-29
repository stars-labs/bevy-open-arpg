//! The wilderness between the hand-made places: hills, soils and what grows there.

use super::kit::Kit;
use super::land::Prop;
use super::map::{ASH, DIRT, MOSS, MUD, PAINTS, RUBBLE, SOOT, STRAW, Sample, WATER};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Side of the squares in which things are scattered.
pub const PATCH: f32 = 16.0;

pub struct Wild {
    seed: u32,
    trees: Vec<u16>,
    crags: Vec<u16>,
    rocks: Vec<u16>,
    fallen: Vec<u16>,
    stones: Vec<u16>,
    bushes: Vec<u16>,
    grass: Vec<u16>,
    sedge: Vec<u16>,
    scatter: Vec<u16>,
    bones: Vec<u16>,
    graves: Vec<u16>,
    ruins: Vec<u16>,
}

/// What a stretch of the wilderness is like; the shares add up to one.
struct Kind {
    wood: f32,
    crags: f32,
    marsh: f32,
    /// Open land that people once built and buried on.
    heath: f32,
}

impl Wild {
    pub fn new(seed: u32, kit: &Kit) -> Self {
        let families = |names: &[&str]| names.iter().flat_map(|name| kit.family(name)).collect();
        Self {
            seed,
            trees: kit.family("tree"),
            crags: kit.family("crag"),
            rocks: kit.family("rock"),
            fallen: families(&["log", "stump", "roots"]),
            stones: kit.family("stones"),
            bushes: kit.family("bush"),
            grass: kit.family("grass"),
            sedge: kit.family("sedge"),
            scatter: kit.family("scatter"),
            bones: kit.family("bones"),
            graves: kit.family("grave"),
            ruins: families(&[
                "wall_low",
                "wall_block_low",
                "pier_stump",
                "pier_drum",
                "rubble",
                "blocks",
            ]),
        }
    }

    /// Soft noise in 0..1 with patches of `size` metres.
    pub fn noise(&self, at: Vec2, size: f32, salt: u32) -> f32 {
        let at = at / size;
        fractal(at, self.seed ^ salt.wrapping_mul(0x9E37_79B9))
    }

    fn kind(&self, at: Vec2) -> Kind {
        let growth = self.noise(at, 88.0, 9);
        let relief = self.noise(at, 74.0, 10);
        let wood = smooth((growth - 0.48) / 0.16);
        let crags = (1.0 - wood * 0.7) * smooth((relief - 0.52) / 0.14);
        let marsh = (1.0 - wood) * smooth((0.42 - relief) / 0.14);
        let sum = (wood + crags + marsh).max(1.0);
        let (wood, crags, marsh) = (wood / sum, crags / sum, marsh / sum);
        Kind {
            wood,
            crags,
            marsh,
            heath: 1.0 - wood - crags - marsh,
        }
    }

    pub fn sample(&self, at: Vec2) -> Sample {
        let kind = self.kind(at);
        let hills = self.noise(at, 46.0, 1);
        let ridge = 1.0 - (self.noise(at, 62.0, 2) * 2.0 - 1.0).abs();
        let bumps = self.noise(at, 9.0, 3);
        // Terraces: gentle ground with short steep steps between, highest among the crags.
        let wildness = 0.75 + kind.crags * 0.6;
        let rise = hills * 7.0 * wildness + smooth((ridge - 0.80) / 0.10) * 4.0;
        let terrace = (rise / 2.6).floor() * 2.6 + smooth((rise / 2.6).fract() * 2.6 - 0.8) * 2.6;
        let high = terrace.lerp(rise, 0.35) - 3.0;
        let height = high.lerp(-2.4, smooth(kind.marsh * 1.3)) + bumps * 0.7;

        let mut paint = [0.0; PAINTS];
        let mut left = 1.0;
        let mut cover = |kind: usize, amount: f32| {
            let amount = amount.clamp(0.0, 1.0) * left;
            paint[kind] = amount;
            left -= amount;
        };
        let damp = self.noise(at, 34.0, 4) + kind.marsh * 0.22 + kind.wood * 0.05;
        let gravel = self.noise(at, 8.0, 5) + kind.crags * 0.14 - kind.marsh * 0.1;
        cover(RUBBLE, smooth((gravel - 0.62) / 0.12) * 0.9);
        let mossy = smooth((damp - 0.55) / 0.15) * smooth((bumps - 0.35) / 0.25);
        cover(MOSS, mossy * (0.6 + kind.wood * 0.4));
        cover(MUD, smooth((damp - 0.62) / 0.10) * 0.8);
        let dry = self.noise(at, 15.0, 6) + kind.heath * 0.06;
        cover(STRAW, smooth((dry - 0.50) / 0.14) * 0.9);
        let soil = self.noise(at, 19.0, 7) + kind.wood * 0.12;
        cover(DIRT, smooth((soil - 0.45) / 0.15) * 0.9);
        paint[ASH] = left;
        paint[WATER] = smooth((damp - 0.60) / 0.14) * smooth((0.45 - bumps) / 0.2);
        paint[SOOT] = smooth((self.noise(at, 12.0, 8) - 0.64) / 0.1) * 0.7;
        Sample { height, paint }
    }

    /// Everything that lies in one patch. `free` tells where something may stand, by
    /// the room it needs; grass and chips of stone need none.
    pub fn scatter(&self, patch: IVec2, free: impl Fn(Vec2, f32) -> bool, out: &mut Vec<Prop>) {
        let corner = patch.as_vec2() * PATCH;
        let mut dice = Dice::new(self.seed, patch);
        let mut standing: Vec<(Vec2, f32)> = Vec::new();
        let Kind {
            wood,
            crags,
            marsh,
            heath,
        } = self.kind(corner + PATCH / 2.0);
        // Here and there on the heath lie the dead in rows.
        if dice.unit() < heath * 0.18 {
            let turn = dice.unit() * TAU;
            for i in 0..12 {
                let row = Vec2::new((i % 4) as f32 * 2.3 - 3.4, (i / 4) as f32 * 3.1 - 3.1);
                let slip = Vec2::new(dice.unit() - 0.5, dice.unit() - 0.5) * 0.5;
                let at = corner + PATCH / 2.0 + Vec2::from_angle(-turn).rotate(row + slip);
                if dice.unit() < 0.25 || !free(at, 0.9) {
                    continue;
                }
                standing.push((at, 0.8));
                out.push(Prop {
                    piece: self.graves[dice.below(self.graves.len())],
                    at,
                    lift: 0.0,
                    turn: turn + (dice.unit() - 0.5) * 0.3,
                    size: 0.9 + 0.2 * dice.unit(),
                });
            }
        }
        let mut strew = |pieces: &[u16], tries: f32, room: f32, sizes: (f32, f32)| {
            let count = (tries + dice.unit()) as u32;
            for _ in 0..count {
                let at = corner + Vec2::new(dice.unit(), dice.unit()) * PATCH;
                let near = |(other, reach): &(Vec2, f32)| other.distance(at) < reach + room;
                if !free(at, room) || (room > 0.0 && standing.iter().any(near)) {
                    continue;
                }
                // What needs no room lies and grows in clumps, with bare ground between.
                if room == 0.0 && self.noise(at, 5.5, 31) < 0.32 + 0.3 * dice.unit() {
                    continue;
                }
                if room > 0.0 {
                    standing.push((at, room));
                }
                out.push(Prop {
                    piece: pieces[dice.below(pieces.len())],
                    at,
                    lift: 0.0,
                    turn: dice.unit() * TAU,
                    size: sizes.0 + (sizes.1 - sizes.0) * dice.unit(),
                });
            }
        };
        strew(&self.crags, crags * 1.0, 3.6, (0.8, 1.25));
        strew(&self.ruins, heath * 0.55 + marsh * 0.25, 2.2, (0.85, 1.05));
        strew(
            &self.trees,
            0.4 + wood * 6.0 + marsh * 1.2,
            1.4,
            (0.8, 1.35),
        );
        strew(&self.rocks, 0.4 + crags * 3.5, 1.2, (0.6, 1.2));
        strew(
            &self.fallen,
            0.2 + wood * 1.4 + marsh * 0.9,
            1.6,
            (0.8, 1.15),
        );
        strew(&self.graves, heath * 0.3, 0.9, (0.9, 1.1));
        strew(&self.stones, 0.8 + crags * 1.6, 0.8, (0.7, 1.2));
        strew(
            &self.bushes,
            1.5 + wood * 4.0 + marsh * 2.0,
            0.5,
            (0.7, 1.3),
        );
        strew(&self.bones, 0.08 + heath * 0.12, 0.6, (0.8, 1.1));
        strew(
            &self.scatter,
            5.0 + crags * 11.0 + heath * 3.0,
            0.0,
            (0.7, 1.3),
        );
        strew(
            &self.grass,
            48.0 + heath * 44.0 - crags * 26.0,
            0.0,
            (0.8, 1.6),
        );
        strew(&self.sedge, marsh * 62.0 + wood * 6.0, 0.0, (0.75, 1.25));
    }
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x85EB_CA77) ^ (y as u32).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

fn value(at: Vec2, seed: u32) -> f32 {
    let cell = at.floor();
    let part = at - cell;
    let part = part * part * (3.0 - 2.0 * part);
    let (x, y) = (cell.x as i32, cell.y as i32);
    let corner = |dx: i32, dy: i32| hash(x + dx, y + dy, seed) as f32 / u32::MAX as f32;
    corner(0, 0)
        .lerp(corner(1, 0), part.x)
        .lerp(corner(0, 1).lerp(corner(1, 1), part.x), part.y)
}

/// Four octaves, stretched so that the whole range 0..1 is used.
fn fractal(at: Vec2, seed: u32) -> f32 {
    let (mut sum, mut weight, mut total, mut at) = (0.0, 1.0, 0.0, at);
    for octave in 0..4 {
        sum += value(at, seed.wrapping_add(octave * 7919)) * weight;
        total += weight;
        weight *= 0.5;
        at = Vec2::new(at.x * 1.6 + at.y * 1.2, at.y * 1.6 - at.x * 1.2) + 3.7;
    }
    ((sum / total - 0.5) * 1.5 + 0.5).clamp(0.0, 1.0)
}

/// Random numbers that depend only on the place.
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u32, place: IVec2) -> Self {
        Self((hash(place.x, place.y, seed) as u64) << 32 | hash(place.y, place.x, !seed) as u64)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn below(&mut self, count: usize) -> usize {
        (self.next() % count as u64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_uses_its_range_without_steps() {
        let mut low = 1.0f32;
        let mut high = 0.0f32;
        let mut before = fractal(Vec2::ZERO, 5);
        for i in 1..20_000 {
            let now = fractal(Vec2::new(i as f32 * 0.02, i as f32 * 0.013), 5);
            assert!((now - before).abs() < 0.12);
            (low, high, before) = (low.min(now), high.max(now), now);
        }
        assert!(low < 0.15 && high > 0.85, "{low}..{high}");
    }

    #[test]
    fn the_same_patch_is_always_filled_alike() {
        let wild = Wild::new(9, &Kit::load());
        let fill = || {
            let mut out = Vec::new();
            wild.scatter(IVec2::new(-7, 12), |_, _| true, &mut out);
            out
        };
        let (a, b) = (fill(), fill());
        assert_eq!(a.len(), b.len());
        assert!(
            a.iter()
                .zip(&b)
                .all(|(a, b)| a.at == b.at && a.piece == b.piece)
        );
        assert!(a.len() > 20);
    }
}
