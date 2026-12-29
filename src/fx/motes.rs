//! Everything small that flies: sparks, smoke, flames, splinters, ash, wisps.

use super::canvas::{Paint, Sheet};
use crate::dice::Dice;
use crate::world::Ground;
use bevy::prelude::*;

/// What a mote looks like; the numbers are those of the shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Form {
    Dot = 0,
    Spark = 1,
    Smoke = 2,
    Flame = 3,
    Splinter = 4,
    Star = 5,
    Flake = 6,
    Wisp = 7,
    Shell = 9,
    Wave = 10,
    Pillar = 11,
    Bolt = 12,
    Veil = 13,
}

#[derive(Clone, Debug)]
pub struct Mote {
    form: Form,
    at: Vec3,
    speed: Vec3,
    /// Metres per second squared, upwards.
    lift: f32,
    /// Share of the speed that is lost in a second (as an exponent).
    drag: f32,
    /// Seconds to live, and lived; before that it waits.
    life: f32,
    age: f32,
    /// Half its width at the beginning and at the end; height compared with width.
    size: (f32, f32),
    tall: f32,
    turn: f32,
    spin: f32,
    light: (Vec3, Vec3),
    cover: (f32, f32),
    heat: f32,
    seed: f32,
    /// Falls on the ground and stays there.
    lands: bool,
    /// Moves along with this body.
    tie: Option<Entity>,
    /// Reaches from its place to here.
    span: Option<Vec3>,
}

impl Mote {
    pub fn new(form: Form, at: Vec3) -> Self {
        Self {
            form,
            at,
            speed: Vec3::ZERO,
            lift: 0.0,
            drag: 0.0,
            life: 0.5,
            age: 0.0,
            size: (0.1, 0.1),
            tall: 1.0,
            turn: 0.0,
            spin: 0.0,
            light: (Vec3::ONE, Vec3::ONE),
            cover: (0.0, 0.0),
            heat: 0.0,
            seed: 0.0,
            lands: false,
            tie: None,
            span: None,
        }
    }

    pub fn speed(mut self, speed: Vec3, drag: f32) -> Self {
        self.speed = speed;
        self.drag = drag;
        self
    }

    pub fn lift(mut self, lift: f32) -> Self {
        self.lift = lift;
        self
    }

    pub fn life(mut self, seconds: f32) -> Self {
        self.life = seconds;
        self
    }

    /// Begins only after some time.
    pub fn after(mut self, seconds: f32) -> Self {
        self.age = -seconds;
        self
    }

    pub fn size(mut self, from: f32, to: f32) -> Self {
        self.size = (from, to);
        self
    }

    /// Height compared with width.
    pub fn tall(mut self, tall: f32) -> Self {
        self.tall = tall;
        self
    }

    pub fn turn(mut self, turn: f32, spin: f32) -> Self {
        self.turn = turn;
        self.spin = spin;
        self
    }

    pub fn light(mut self, from: Vec3, to: Vec3) -> Self {
        self.light = (from, to);
        self
    }

    pub fn cover(mut self, from: f32, to: f32) -> Self {
        self.cover = (from, to);
        self
    }

    pub fn heat(mut self, heat: f32) -> Self {
        self.heat = heat;
        self
    }

    pub fn lands(mut self) -> Self {
        self.lands = true;
        self
    }

    pub fn span(mut self, to: Vec3) -> Self {
        self.span = Some(to);
        self
    }

    pub fn tied(mut self, to: Entity) -> Self {
        self.tie = Some(to);
        self
    }
}

/// All motes of the scene and the chance that scatters them; the rules have their own.
#[derive(Resource)]
pub struct Motes {
    all: Vec<Mote>,
    /// Those that are shown for this frame only.
    now: Vec<Mote>,
    pub dice: Dice,
}

impl Default for Motes {
    fn default() -> Self {
        Self {
            all: Vec::new(),
            now: Vec::new(),
            dice: Dice::new(0xF10A7),
        }
    }
}

/// More than this never fly at once; the oldest have to go.
const MOST: usize = if cfg!(target_arch = "wasm32") {
    1_600
} else {
    4_000
};

impl Motes {
    pub fn add(&mut self, mut mote: Mote) {
        mote.seed = self.dice.roll();
        self.all.push(mote);
    }

    /// For this frame only, half way through its life.
    pub fn show(&mut self, mut mote: Mote) {
        (mote.age, mote.life) = (0.5, 1.0);
        self.now.push(mote);
    }

    pub fn forget(&mut self) {
        self.now.clear();
    }

    pub fn burst(&mut self, count: usize, mut make: impl FnMut(&mut Dice, usize) -> Mote) {
        for i in 0..count {
            let mut mote = make(&mut self.dice, i);
            mote.seed = self.dice.roll();
            self.all.push(mote);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub fn clear(&mut self) {
        self.all.clear();
        self.now.clear();
    }

    pub fn fly(&mut self, dt: f32, ground: &Ground) {
        if self.all.len() > MOST {
            let extra = self.all.len() - MOST;
            self.all.drain(..extra);
        }
        self.all.retain_mut(|mote| {
            mote.age += dt;
            if mote.age < 0.0 {
                return true;
            }
            mote.speed.y += mote.lift * dt;
            mote.speed *= (-mote.drag * dt).exp();
            mote.at += mote.speed * dt;
            mote.turn += mote.spin * dt;
            if mote.lands {
                let floor = ground.height(mote.at.xz()) + 0.03;
                if mote.at.y < floor {
                    mote.at.y = floor;
                    if mote.speed.y.abs() > 1.2 {
                        mote.speed = Vec3::new(
                            mote.speed.x * 0.45,
                            -mote.speed.y * 0.32,
                            mote.speed.z * 0.45,
                        );
                    } else {
                        mote.speed = Vec3::ZERO;
                        mote.lift = 0.0;
                        mote.spin = 0.0;
                    }
                }
            }
            mote.age < mote.life
        });
    }

    /// Writes all motes as squares that face the camera; smoke first, from far to near.
    pub fn draw(&self, sheet: &mut Sheet, eye: &GlobalTransform, places: &Query<&GlobalTransform>) {
        let (right, up, back) = (
            eye.right().as_vec3(),
            eye.up().as_vec3(),
            eye.back().as_vec3(),
        );
        let covers = |mote: &&Mote| mote.cover.0.max(mote.cover.1) > 0.05;
        let all = || self.all.iter().chain(&self.now);
        let mut thick: Vec<&Mote> = all().filter(covers).collect();
        thick.sort_by(|a, b| a.at.dot(back).total_cmp(&b.at.dot(back)));
        let thin = all().filter(|mote| !covers(mote));
        for mote in thick.into_iter().chain(thin) {
            if mote.age < 0.0 {
                continue;
            }
            let t = mote.age / mote.life;
            let size = mote.size.0 + (mote.size.1 - mote.size.0) * (1.0 - (1.0 - t) * (1.0 - t));
            // Fades in quickly and out at its end.
            let fade = (t * 12.0).min(1.0) * ((1.0 - t) * 3.0).min(1.0);
            let light = mote.light.0.lerp(mote.light.1, t) * fade;
            let cover = (mote.cover.0 + (mote.cover.1 - mote.cover.0) * t) * fade;
            let paint = Paint {
                form: [mote.form as u8 as f32, mote.seed, t, mote.heat],
                more: [0.0; 4],
                colour: light.extend(cover),
            };
            let mut at = mote.at;
            if let Some(tie) = mote.tie {
                let Ok(place) = places.get(tie) else { continue };
                at += place.translation();
            }
            if let Some(end) = mote.span {
                let along = (end - at) * 0.5;
                let across = along.cross(back).normalize_or(right) * size;
                sheet.square(at + along, across, along, &paint);
                continue;
            }
            let (across, along) = match mote.form {
                Form::Spark => {
                    // Stretched along its way, as the camera sees it.
                    let way = mote.speed - back * mote.speed.dot(back);
                    let long = (way.length() * 0.028).max(size);
                    let along = way.try_normalize().unwrap_or(up);
                    (along.cross(back) * size, along * long)
                }
                Form::Wisp if mote.speed != Vec3::ZERO => {
                    let way = mote.speed - back * mote.speed.dot(back);
                    let along = way.try_normalize().unwrap_or(up);
                    (along.cross(back) * size, along * size * mote.tall)
                }
                // Stands upright like a door.
                Form::Veil => (right * size, Vec3::Y * size * mote.tall),
                Form::Flame | Form::Pillar => {
                    let stand = (Vec3::Y * 0.65 + up * 0.35).normalize();
                    at += stand * size * mote.tall;
                    (right * size, stand * size * mote.tall)
                }
                _ => {
                    let turn = Quat::from_axis_angle(back, mote.turn);
                    (turn * right * size, turn * up * size * mote.tall)
                }
            };
            sheet.square(at, across, along, &paint);
        }
    }
}
