//! What lies on the ground: warnings, cracks, burnt and frozen earth, seals, light.
//! Every marking is laid over the ground as it is, bump by bump.

use super::canvas::{Paint, Sheet};
use crate::combat::Shape;
use crate::world::Ground;
use bevy::prelude::*;

/// What a marking shows; the numbers are those of the shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sign {
    Sweep = 16,
    Ring = 17,
    Lane = 18,
    Scorch = 19,
    Crack = 20,
    Fissure = 21,
    Frost = 22,
    Seal = 23,
    Shock = 24,
    Pool = 25,
    Stain = 26,
    Halo = 27,
    Wave = 28,
    Stand = 29,
}

#[derive(Clone, Debug)]
pub struct Mark {
    pub sign: Sign,
    pub at: Vec2,
    pub way: Vec2,
    /// Length or radius, width or arc, and where it begins.
    pub size: [f32; 3],
    pub light: Vec3,
    pub cover: f32,
    pub heat: f32,
    pub seed: f32,
    pub age: f32,
    pub life: f32,
}

impl Mark {
    pub fn round(sign: Sign, at: Vec2, radius: f32) -> Self {
        Self {
            sign,
            at,
            way: Vec2::Y,
            size: [radius, 0.0, 0.0],
            light: Vec3::ONE,
            cover: 1.0,
            heat: 0.0,
            seed: 0.0,
            age: 0.0,
            life: 1.0,
        }
    }

    pub fn lane(sign: Sign, at: Vec2, way: Vec2, length: f32, width: f32) -> Self {
        Self {
            way,
            size: [length, width, 0.0],
            ..Self::round(sign, at, length)
        }
    }

    /// The outline of a blow. `near` is how close to its moment it is, 0 to 1.
    pub fn warning(shape: Shape, at: Vec2, way: Vec2, light: Vec3, near: f32) -> Self {
        let (sign, size) = match shape {
            Shape::Sweep { reach, arc } => (Sign::Sweep, [reach, arc.to_radians(), 0.0]),
            Shape::Ring { radius } => (Sign::Ring, [radius, 0.0, 0.0]),
            Shape::Lane { length, width } => (Sign::Lane, [length, width, 0.0]),
        };
        Self {
            sign,
            way,
            size,
            light,
            age: near,
            life: 1.0,
            ..Self::round(sign, at, size[0])
        }
    }

    pub fn light(mut self, light: Vec3) -> Self {
        self.light = light;
        self
    }

    pub fn cover(mut self, cover: f32) -> Self {
        self.cover = cover;
        self
    }

    /// How far the ring of a wave has come.
    pub fn crest(mut self, metres: f32) -> Self {
        self.size[1] = metres;
        self
    }

    pub fn heat(mut self, heat: f32) -> Self {
        self.heat = heat;
        self
    }

    pub fn life(mut self, seconds: f32) -> Self {
        self.life = seconds;
        self
    }

    pub fn after(mut self, seconds: f32) -> Self {
        self.age = -seconds;
        self
    }

    /// Lays the marking over the ground.
    pub fn draw(&self, sheet: &mut Sheet, ground: &Ground) {
        if self.age < 0.0 {
            return;
        }
        let [length, width, _] = self.size;
        // The square in its own axes: x beside, y ahead.
        let (low, high) = match self.sign {
            Sign::Lane => (Vec2::new(-width * 0.5, 0.0), Vec2::new(width * 0.5, length)),
            Sign::Fissure => (Vec2::new(-width, 0.0), Vec2::new(width, length)),
            Sign::Sweep if width < 3.1 => {
                let half = length * (width * 0.5).min(1.571).sin() + 0.05;
                let back = (length * (width * 0.5).cos()).min(0.0);
                (Vec2::new(-half, back), Vec2::new(half, length))
            }
            _ => (Vec2::splat(-length), Vec2::splat(length)),
        };
        let paint = Paint {
            form: [
                self.sign as u8 as f32,
                self.seed,
                (self.age / self.life).min(1.0),
                self.heat,
            ],
            more: [self.size[0], self.size[1], self.size[2], 0.0],
            colour: self.light.extend(self.cover),
        };
        let span = high - low;
        let grid = (span / 0.45)
            .ceil()
            .clamp(Vec2::splat(2.0), Vec2::splat(40.0));
        let (columns, rows) = (grid.x as u32, grid.y as u32);
        let side = Vec2::new(self.way.y, -self.way.x);
        let mut first = None;
        for row in 0..=rows {
            for column in 0..=columns {
                let own = low + span * Vec2::new(column as f32, row as f32) / grid;
                let at = self.at + side * own.x + self.way * own.y;
                let point = Vec3::new(at.x, ground.height(at) + 0.02, at.y);
                let index = sheet.point(point, own, &paint);
                first.get_or_insert(index);
            }
        }
        let first = first.unwrap_or(0);
        let wide = columns + 1;
        for row in 0..rows {
            for column in 0..columns {
                let a = first + row * wide + column;
                sheet.join([a, a + 1, a + wide]);
                sheet.join([a + wide, a + 1, a + wide + 1]);
            }
        }
    }
}

/// Markings that stay for a while.
#[derive(Resource, Default)]
pub struct MarkList {
    all: Vec<Mark>,
    /// Those that are shown for this frame only.
    now: Vec<Mark>,
}

const MOST: usize = 70;

impl MarkList {
    pub fn add(&mut self, mark: Mark) {
        if self.all.len() >= MOST {
            self.all.remove(0);
        }
        self.all.push(mark);
    }

    /// For this frame only, half way through its life.
    pub fn show(&mut self, mut mark: Mark) {
        (mark.age, mark.life) = (0.5, 1.0);
        self.now.push(mark);
    }

    pub fn forget(&mut self) {
        self.now.clear();
    }

    pub fn clear(&mut self) {
        self.all.clear();
        self.now.clear();
    }

    pub fn pass(&mut self, dt: f32) {
        self.all.retain_mut(|mark| {
            mark.age += dt;
            mark.age < mark.life
        });
    }

    pub fn draw(&self, sheet: &mut Sheet, ground: &Ground) {
        for mark in self.all.iter().chain(&self.now) {
            mark.draw(sheet, ground);
        }
    }
}
