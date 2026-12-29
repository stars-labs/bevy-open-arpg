//! Cloaks: a sheet of points hangs from the shoulders, the air of the way takes it along,
//! back and legs push it out. What is drawn is a finer sheet laid through the points.

use super::figure::{Figure, TRUNK, pictures};
use super::pose::Bone;
use super::rig::{Looks, Rig};
use super::skin::{FigureMaterial, Look, Wardrobe};
use crate::door::Curtain;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages, io::Reader};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::NoAutoAabb;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use serde::Deserialize;

/// Points of the cloth across, as many as `Figure::cape` has, and down.
const ACROSS: usize = 9;
const DOWN: usize = 10;
const POINTS: usize = ACROSS * DOWN;
/// Drawn points for each one of the cloth.
const FINE: usize = 3;
const WIDE: usize = (ACROSS - 1) * FINE + 1;
const LONG: usize = (DOWN - 1) * FINE + 1;

/// How a cloak is cut: `figures/<name>.cloak`, with its pictures beside it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cut {
    /// Metres from the shoulders to the hem of a grown person.
    length: f32,
    /// Width of the hem, compared with the shoulders.
    hem: f32,
    /// How deep the hem is torn, as a share of the length.
    torn: f32,
    #[serde(default)]
    glow: (f32, f32, f32),
    /// Multiplies the colour of its picture.
    #[serde(default = "undyed")]
    dye: (f32, f32, f32),
}

fn undyed() -> (f32, f32, f32) {
    (1.0, 1.0, 1.0)
}

#[derive(Asset, TypePath)]
pub struct Cloth {
    cut: Cut,
    pictures: [Handle<Image>; 3],
}

#[derive(Default, TypePath)]
pub struct ClothLoader;

impl AssetLoader for ClothLoader {
    type Asset = Cloth;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        context: &mut LoadContext<'_>,
    ) -> Result<Cloth, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(Cloth {
            cut: ron::de::from_bytes(&bytes)?,
            pictures: pictures(context).await?,
        })
    }

    fn extensions(&self) -> &[&str] {
        &["cloak"]
    }
}

/// A cloak on somebody's shoulders.
#[derive(Component)]
pub struct Cloak {
    name: &'static str,
    pub drawn: Entity,
    mesh: Handle<Mesh>,
    /// Where it is sewn on and the way out of the back, in the axes of the chest.
    pins: [Vec3; ACROSS],
    back: Vec3,
    /// Metres from the spine to the cloak, from the chest down to the hips.
    depth: [f32; TRUNK],
    /// How thick the shoulder pieces are, and half the width of the shoulders.
    pads: [f32; 2],
    wide: f32,
    sheet: Sheet,
    /// Share of the length that is left at every drawn column.
    hem: [f32; WIDE],
    clock: f32,
    /// Where the chest was in the body's own axes.
    chest: Vec3,
}

/// A part of the body the cloth cannot enter: from a point to another, thick there and there.
struct Limb {
    from: Vec3,
    to: Vec3,
    thick: (f32, f32),
}

/// What is around the cloth.
struct Around {
    limbs: Vec<Limb>,
    /// From the chest to the hips, and how thick it is on the way.
    trunk: (Vec3, Vec3),
    thick: [f32; TRUNK],
    /// Away from the back, and half the width in which it is flat.
    back: Vec3,
    wide: f32,
    floor: f32,
    wind: Vec3,
    clock: f32,
}

/// The cloth: points in the world, in rows from the shoulders down.
struct Sheet {
    now: [Vec3; POINTS],
    before: [Vec3; POINTS],
    /// Distance of two neighbours in every row, and of two rows.
    across: [f32; DOWN],
    down: f32,
    /// Seconds of the last step; none has been made yet at 0.
    step: f32,
}

impl Around {
    /// How thick the back is at a share of the way from the chest to the hips.
    fn thick_at(&self, share: f32) -> f32 {
        let at = share * (TRUNK - 1) as f32;
        let low = (at as usize).min(TRUNK - 2);
        self.thick[low].lerp(self.thick[low + 1], at - low as f32)
    }
}

const GRAVITY: Vec3 = Vec3::new(0.0, -12.0, 0.0);
/// How soon the air stops the cloth, per second.
const DRAG: f32 = 4.0;
/// Share of its speed at which a runner draws the air along: heavy cloth streams behind them,
/// it does not stand in the air like a flag.
const DRAUGHT: f32 = 0.6;
/// Metres per second at which it rises at most: the air lies on its broad side, so a turn
/// swings it around and hardly up.
const RISE: f32 = 0.9;
/// Metres per second that a body gives it at most by pushing it out: cloth is moved aside,
/// not thrown.
const PUSH: f32 = 1.0;
/// Share of the wearer's bright outline that it gets: on so wide a sheet it would bleach the
/// colour.
const OUTLINE: f32 = 0.2;
const ROUNDS: usize = 4;
/// Metres above the shoulders, along the spine, to which it may be lifted.
const NAPE: f32 = 0.18;
/// Farther than this nobody walks between two pictures.
const LEAP: f32 = 1.2;
/// Metres per second at which a chest moves only if the body takes another pose at once.
const SNAP: f32 = 16.0;
/// Seconds after which cloth that was hung up anew has come to rest.
const REST: f32 = 1.6;
/// Metres from the middle of the cloth to the back of a fold at the hem.
const FOLD: f32 = 0.042;
/// How many folds it falls in.
const FOLDS: f32 = 4.0;

impl Sheet {
    fn new(shoulders: f32, cut: &Cut, scale: f32) -> Self {
        let last = (DOWN - 1) as f32;
        Self {
            now: [Vec3::ZERO; POINTS],
            before: [Vec3::ZERO; POINTS],
            across: std::array::from_fn(|row| {
                let wide = 1.0 + (cut.hem - 1.0) * row as f32 / last;
                shoulders * wide * scale / (ACROSS - 1) as f32
            }),
            down: cut.length * scale / last,
            step: 0.0,
        }
    }

    /// Lets it hang straight down.
    fn hang(&mut self, pins: &[Vec3; ACROSS], back: Vec3) {
        let middle = pins.iter().sum::<Vec3>() / ACROSS as f32;
        for (i, point) in self.now.iter_mut().enumerate() {
            let (row, column) = (i / ACROSS, i % ACROSS);
            let wide = self.across[row] / self.across[0];
            *point = middle + (pins[column] - middle) * wide.min(1.6)
                - Vec3::Y * self.down * row as f32
                + back * 0.02 * row as f32;
        }
        self.before = self.now;
        self.step = 1.0 / 90.0;
    }

    fn advance(&mut self, pins: &[Vec3; ACROSS], around: &Around, dt: f32) {
        if self.step == 0.0 || self.now[0].distance(pins[0]) > LEAP {
            self.hang(pins, around.back);
            for _ in 0..(REST * 60.0) as usize {
                self.go(1.0 / 60.0, around, Vec3::ZERO);
            }
        }
        let from: [Vec3; ACROSS] = std::array::from_fn(|i| self.now[i]);
        let way = pins.iter().sum::<Vec3>() - from.iter().sum::<Vec3>();
        let ahead = way / ACROSS as f32 / dt.max(1e-3);
        let steps = (dt * 90.0).ceil().clamp(1.0, 5.0);
        for k in 1..=steps as usize {
            for (i, pin) in pins.iter().enumerate() {
                self.now[i] = from[i].lerp(*pin, k as f32 / steps);
            }
            self.go(dt / steps, around, ahead);
        }
    }

    /// Goes on by a moment, while the shoulders move at that speed.
    fn go(&mut self, dt: f32, around: &Around, ahead: Vec3) {
        let slowed = 1.0 - (-DRAG * dt).exp();
        for i in ACROSS..POINTS {
            let (row, column) = ((i / ACROSS) as f32, (i % ACROSS) as f32);
            let mut speed = (self.now[i] - self.before[i]) / self.step;
            speed.y = speed.y.min(RISE);
            // The faster it goes through the air, the more it flutters.
            let beat = around.clock * 8.0 - row * 0.9;
            let flutter = (beat + column * 0.55).sin() + 0.6 * (beat * 1.7 - column * 0.8).sin();
            let gust = around.back * flutter * (0.12 + 0.07 * speed.length().min(9.0));
            let gust = gust * (0.55 + 0.9 * row / DOWN as f32);
            speed += (around.wind + ahead * DRAUGHT + gust - speed) * slowed + GRAVITY * dt;
            self.before[i] = self.now[i];
            self.now[i] += speed * dt;
        }
        self.step = dt;
        for _ in 0..ROUNDS {
            self.pull_together();
            self.keep_out(around);
        }
    }

    /// Neighbours keep their distance; nothing hangs lower than the cloth is long.
    fn pull_together(&mut self) {
        for i in ACROSS..POINTS {
            let (row, column) = (i / ACROSS, i % ACROSS);
            if column > 0 {
                self.join(i - 1, i, self.across[row], 0.5);
            }
            self.join(i - ACROSS, i, self.down, if row == 1 { 0.0 } else { 0.4 });
            if row > 1 {
                // It bends, but does not fold.
                let gap = self.now[i] - self.now[i - 2 * ACROSS];
                let least = self.down * 1.55;
                if gap.length() < least {
                    let way = (gap.normalize_or(Vec3::NEG_Y) * least - gap) * 0.35;
                    // Both ends give way, as long as the upper one is not sewn on.
                    let back = if row == 2 { 0.0 } else { 0.5 };
                    self.now[i - 2 * ACROSS] -= way * back;
                    self.now[i] += way * (1.0 - back);
                }
            }
            let pin = self.now[column];
            let most = self.down * row as f32 * 1.02;
            self.now[i] = pin + (self.now[i] - pin).clamp_length_max(most);
        }
    }

    /// Brings two points to their distance; the first one takes that share of the way.
    fn join(&mut self, a: usize, b: usize, distance: f32, share: f32) {
        let gap = self.now[b] - self.now[a];
        let long = gap.length().max(1e-5);
        let way = gap * ((long - distance) / long);
        self.now[a] += way * share;
        self.now[b] -= way * (1.0 - share);
    }

    fn keep_out(&mut self, around: &Around) {
        for i in ACROSS..POINTS {
            let mut p = self.now[i];
            let mut push = |from: Vec3, to: Vec3, thick: &dyn Fn(f32) -> f32| {
                let long = to - from;
                let t = ((p - from).dot(long) / long.length_squared()).clamp(0.0, 1.0);
                let (nearest, thick) = (from + long * t, thick(t));
                let off = p - nearest;
                if off.length_squared() < thick * thick {
                    p = nearest + off.normalize_or(around.back) * thick;
                }
            };
            for limb in &around.limbs {
                push(limb.from, limb.to, &|t| limb.thick.0.lerp(limb.thick.1, t));
            }
            let (chest, hips) = around.trunk;
            push(chest, hips, &|t| around.thick_at(t));
            if i / ACROSS < 7 {
                // It does not fall over the head of one who bows.
                let spine = (chest - hips).normalize_or(Vec3::Y);
                p -= spine * ((p - chest).dot(spine) - NAPE).max(0.0);
                // A back is no pillar: between the shoulders it is as thick as at the spine.
                let share = (chest - p).dot(spine) / chest.distance(hips);
                let depth = (p - chest).dot(around.back);
                let side = (p - chest).dot(spine.cross(around.back)) / around.wide;
                if share < 1.0 && side.abs() < 1.0 {
                    let least = around.thick_at(share.max(0.0)) * (1.0 - 0.3 * side * side);
                    p += around.back * (least - depth).max(0.0);
                }
            }
            p.y = p.y.max(around.floor + 0.03);
            let pushed = p - self.now[i];
            self.before[i] += pushed - pushed.clamp_length_max(PUSH * self.step);
            self.now[i] = p;
        }
    }

    /// The drawn sheet: places and directions of its surface.
    fn draw(&self, hem: &[f32; WIDE]) -> (Vec<Vec3>, Vec<Vec3>) {
        let mut places = vec![Vec3::ZERO; WIDE * LONG];
        for (column, left) in hem.iter().enumerate() {
            let across = taps(column as f32 / FINE as f32, ACROSS);
            let line: [Vec3; DOWN] = std::array::from_fn(|row| {
                let point = |(i, share): (usize, f32)| self.now[row * ACROSS + i] * share;
                across.map(point).iter().sum()
            });
            for row in 0..LONG {
                let down = taps(row as f32 / FINE as f32 * left, DOWN);
                places[row * WIDE + column] = down.map(|(i, share)| line[i] * share).iter().sum();
            }
        }
        let normals = directions(&places);
        (places, normals)
    }
}

/// Which way the drawn sheet looks at each of its points.
fn directions(places: &[Vec3]) -> Vec<Vec3> {
    let at = |row: usize, column: usize| places[row * WIDE + column];
    (0..WIDE * LONG)
        .map(|i| {
            let (row, column) = (i / WIDE, i % WIDE);
            let u = at(row, (column + 1).min(WIDE - 1)) - at(row, column.saturating_sub(1));
            let v = at((row + 1).min(LONG - 1), column) - at(row.saturating_sub(1), column);
            u.cross(v).normalize_or(Vec3::NEG_Z)
        })
        .collect()
}

/// Cloth falls in folds: none where it is sewn on, deep ones at the hem.
fn fold(places: &mut [Vec3], normals: &mut Vec<Vec3>, scale: f32) {
    for (i, place) in places.iter_mut().enumerate() {
        let down = (i / WIDE) as f32 / (LONG - 1) as f32;
        let across = (i % WIDE) as f32 / (WIDE - 1) as f32;
        let bent = across * FOLDS * std::f32::consts::TAU + (down * 3.1).sin() * 0.9;
        let deep = FOLD * scale * down * (0.75 + 0.25 * (across * 7.0).sin());
        *place += normals[i] * bent.cos() * deep;
    }
    *normals = directions(places);
}

/// The four points a smooth line runs between at a place, and what each counts.
fn taps(at: f32, count: usize) -> [(usize, f32); 4] {
    let first = (at as usize).min(count - 2);
    let t = at - first as f32;
    let (t2, t3) = (t * t, t * t * t);
    let near = |i: isize| (first as isize + i).clamp(0, count as isize - 1) as usize;
    [
        (near(-1), 0.5 * (-t3 + 2.0 * t2 - t)),
        (near(0), 0.5 * (3.0 * t3 - 5.0 * t2 + 2.0)),
        (near(1), 0.5 * (-3.0 * t3 + 4.0 * t2 + t)),
        (near(2), 0.5 * (t3 - t2)),
    ]
}

/// Share of the length that is left at a column: rags of different length with rifts between.
fn tatters(torn: f32) -> [f32; WIDE] {
    std::array::from_fn(|column| {
        let x = column as f32;
        let rags = 0.5 + 0.5 * (x * 0.9).sin() * (x * 0.37 + 1.0).cos();
        let rift = [5, 11, 12, 19].contains(&column) as u8 as f32;
        1.0 - torn * (rags * 0.35 + rift * 0.65)
    })
}

fn blank() -> Mesh {
    let mut layout = Vec::with_capacity(WIDE * LONG);
    let mut corners = Vec::with_capacity((WIDE - 1) * (LONG - 1) * 6);
    for row in 0..LONG {
        for column in 0..WIDE {
            layout.push([
                column as f32 / (WIDE - 1) as f32,
                row as f32 / (LONG - 1) as f32,
            ]);
            if row > 0 && column > 0 {
                let d = (row * WIDE + column) as u16;
                let (a, b, c) = (d - WIDE as u16 - 1, d - WIDE as u16, d - 1);
                corners.extend([a, b, c, b, d, c]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![Vec3::ZERO; WIDE * LONG])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; WIDE * LONG])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, layout)
    .with_inserted_indices(Indices::U16(corners))
}

/// Sews a cloak on whoever should wear one, and takes off the wrong ones.
pub fn sew(
    mut commands: Commands,
    server: Res<AssetServer>,
    cloths: Res<Assets<Cloth>>,
    figures: Res<Assets<Figure>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FigureMaterial>>,
    mut wardrobe: ResMut<Wardrobe>,
    bodies: Query<(Entity, &Looks, &Rig, Option<&Cloak>)>,
) {
    for (body, looks, rig, worn) in &bodies {
        if worn.map(|cloak| cloak.name) == looks.cloak {
            continue;
        }
        if let Some(old) = worn {
            commands.entity(old.drawn).despawn();
            commands.entity(body).remove::<Cloak>();
        }
        let Some(name) = looks.cloak else { continue };
        let cloth = wardrobe.cloth(&server, name);
        let (Some(cloth), Some(figure)) = (cloths.get(cloth), figures.get(&rig.figure)) else {
            continue;
        };
        let material = wardrobe.materials.entry(name).or_insert_with(|| {
            let own = looks.kind.look();
            let look = Look {
                tint: own.tint * Vec3::from(cloth.cut.dye).extend(OUTLINE),
                glow: Vec3::from(cloth.cut.glow).extend(0.0),
                ..own
            };
            materials.add(FigureMaterial::new(cloth.pictures.clone(), look))
        });
        let mesh = meshes.add(blank());
        let drawn = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                MeshTag(0),
                Aabb {
                    center: Vec3::Y.into(),
                    half_extents: Vec3::splat(2.2).into(),
                },
                NoAutoAabb,
                ChildOf(body),
            ))
            .id();
        let chest = figure.rest[Bone::Chest as usize];
        let shoulders: f32 = figure.cape.windows(2).map(|p| p[0].distance(p[1])).sum();
        commands.entity(body).insert(Cloak {
            name,
            drawn,
            mesh,
            pins: std::array::from_fn(|i| chest.turn.inverse() * (figure.cape[i] - chest.at)),
            back: chest.turn.inverse() * Vec3::NEG_Z,
            depth: figure.back.map(|out| (out + 0.02).clamp(0.10, 0.36)),
            pads: figure.pads.map(|out| (out + 0.02).clamp(0.08, 0.24)),
            wide: shoulders * 0.5,
            sheet: Sheet::new(shoulders, &cloth.cut, looks.scale()),
            hem: tatters(cloth.cut.torn),
            clock: 0.0,
            chest: Vec3::ZERO,
        });
    }
}

/// Moves the cloth.
pub fn blow(
    time: Res<Time>,
    page: Res<State<crate::Page>>,
    curtain: Option<Res<Curtain>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut bodies: Query<(&Transform, &Looks, &Rig, &mut Cloak)>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt <= 0.0 || *page.get() != crate::Page::None {
        return;
    }
    for (place, looks, rig, mut cloak) in &mut bodies {
        let cloak = &mut *cloak;
        cloak.clock += dt;
        let scale = looks.scale();
        let world = |at: Vec3| place.transform_point(at * scale);
        let bone = |bone: Bone| world(rig.spots[bone as usize].at);
        let chest = rig.spots[Bone::Chest as usize];
        // Before the curtain rises everybody takes their places; the cloth is hung up after
        // that, and anew whenever a body is suddenly somewhere else.
        let jump = chest.at.distance(cloak.chest) * scale / dt;
        cloak.chest = chest.at;
        if curtain.is_some() || jump > SNAP {
            cloak.sheet.step = 0.0;
        }
        if curtain.is_some() {
            continue;
        }
        let pins = cloak.pins.map(|pin| world(chest.point(pin)));
        let limb = |from, to, a: f32, b: f32| Limb {
            from: bone(from),
            to: bone(to),
            thick: (a * scale, b * scale),
        };
        let clock = cloak.clock;
        let breeze = Vec3::new(0.55, 0.0, 0.25) * (0.6 + 0.5 * (clock * 0.7).sin());
        let around = Around {
            limbs: vec![
                limb(Bone::ThighL, Bone::CalfL, 0.12, 0.09),
                limb(Bone::ThighR, Bone::CalfR, 0.12, 0.09),
                limb(Bone::CalfL, Bone::FootL, 0.09, 0.08),
                limb(Bone::CalfR, Bone::FootR, 0.09, 0.08),
                limb(Bone::ArmL, Bone::ForearmL, cloak.pads[0], 0.06),
                limb(Bone::ArmR, Bone::ForearmR, cloak.pads[1], 0.06),
            ],
            trunk: (bone(Bone::Chest), bone(Bone::Hips)),
            thick: cloak.depth.map(|thick| thick * scale),
            back: place.rotation * chest.turn * cloak.back,
            wide: cloak.wide * scale,
            floor: place.translation.y,
            wind: breeze,
            clock,
        };
        cloak.sheet.advance(&pins, &around, dt);
        let (mut places, mut normals) = cloak.sheet.draw(&cloak.hem);
        fold(&mut places, &mut normals, scale);
        let Some(mut mesh) = meshes.get_mut(&cloak.mesh) else {
            continue;
        };
        // The sheet hangs on the body: its axes are the body's.
        let home = place.rotation.inverse();
        let places: Vec<Vec3> = places
            .into_iter()
            .map(|at| home * (at - place.translation) / place.scale)
            .collect();
        let normals: Vec<Vec3> = normals.into_iter().map(|way| home * way).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, places);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pins(at: Vec3) -> [Vec3; ACROSS] {
        std::array::from_fn(|i| at + Vec3::new(i as f32 * 0.05 - 0.2, 1.45, -0.13))
    }

    fn around() -> Around {
        let limb = |from: [f32; 3], to: [f32; 3], thick| Limb {
            from: from.into(),
            to: to.into(),
            thick: (thick, thick),
        };
        Around {
            limbs: vec![limb([0.1, 0.9, 0.0], [0.1, 0.1, -0.2], 0.10)],
            trunk: (Vec3::Y * 1.3, Vec3::Y * 0.95),
            thick: [0.12, 0.12, 0.16, 0.12, 0.12],
            back: Vec3::NEG_Z,
            wide: 0.2,
            floor: 0.0,
            wind: Vec3::ZERO,
            clock: 0.0,
        }
    }

    fn sheet() -> Sheet {
        let cut = Cut {
            length: 1.1,
            hem: 1.8,
            torn: 0.2,
            glow: default(),
            dye: undyed(),
        };
        Sheet::new(0.4, &cut, 1.0)
    }

    fn walked(speed: f32, seconds: f32) -> (Sheet, Vec3) {
        let mut sheet = sheet();
        let (dt, mut at, mut now) = (1.0 / 60.0, Vec3::ZERO, 0.0);
        while now < seconds {
            let mut around = around();
            for limb in &mut around.limbs {
                limb.from += at;
                limb.to += at;
            }
            around.trunk = (around.trunk.0 + at, around.trunk.1 + at);
            around.clock = now;
            sheet.advance(&pins(at), &around, dt);
            at.z += speed * dt;
            now += dt;
        }
        (sheet, at)
    }

    #[test]
    fn a_cloak_hangs_down_and_is_as_long_as_it_was_cut() {
        let (sheet, _) = walked(0.0, 2.0);
        let hem = sheet.now[POINTS - ACROSS / 2 - 1];
        assert!((1.45 - hem.y - 1.1).abs() < 0.12, "{hem}");
        assert!(hem.z < -0.05 && hem.z > -0.6, "{hem}");
    }

    #[test]
    fn it_streams_behind_a_runner_and_does_not_stand_like_a_flag() {
        let (sheet, at) = walked(7.0, 1.5);
        let hem = sheet.now[POINTS - ACROSS / 2 - 1] - at;
        assert!(hem.z < -0.5 && hem.y > 0.45 && hem.y < 0.95, "{hem}");
    }

    #[test]
    fn a_blow_that_turns_the_shoulders_does_not_send_it_flying() {
        let mut sheet = sheet();
        let mut highest = f32::MIN;
        for step in 0..70 {
            let now = step as f32 / 60.0;
            // A third of a turn in an eighth of a second, with an arm that sweeps through it.
            let turn = Quat::from_rotation_y(1.2 - 2.4 * (now / 0.125).min(1.0));
            let mut around = around();
            around.limbs.push(Limb {
                from: turn * Vec3::new(0.2, 1.38, 0.0),
                to: turn * Vec3::new(0.46, 1.16, -0.16),
                thick: (0.2, 0.06),
            });
            around.back = turn * Vec3::NEG_Z;
            around.clock = now;
            sheet.advance(&pins(Vec3::ZERO).map(|pin| turn * pin), &around, 1.0 / 60.0);
            let hem = sheet.now[POINTS - ACROSS..]
                .iter()
                .map(|p| p.y)
                .sum::<f32>()
                / ACROSS as f32;
            highest = highest.max(hem);
            assert!(
                now < 0.9 || hem < 0.50,
                "it still hangs at {hem} after {now} s"
            );
        }
        assert!(highest < 0.85, "it rose to {highest}");
    }

    #[test]
    fn it_never_enters_the_body() {
        let (sheet, at) = walked(4.0, 1.0);
        let Around {
            limbs,
            trunk,
            thick,
            ..
        } = around();
        let mut parts: Vec<_> = limbs.iter().map(|l| (l.from, l.to, l.thick.0)).collect();
        parts.push((trunk.0, trunk.1, thick[0]));
        for (from, to, thick) in parts {
            for point in &sheet.now[ACROSS..] {
                let p = *point - at;
                let long = to - from;
                let t = ((p - from).dot(long) / long.length_squared()).clamp(0.0, 1.0);
                assert!(p.distance(from + long * t) > thick * 0.7, "{p}");
            }
        }
    }

    #[test]
    fn it_lies_over_the_shoulder_blades() {
        let (sheet, at) = walked(4.0, 1.0);
        let around = around();
        let chest = around.trunk.0;
        for point in &sheet.now[ACROSS..ACROSS * 4] {
            let p = *point - at - chest;
            if p.x.abs() < 0.15 && p.y < 0.0 && p.y > -0.3 {
                assert!(-p.z > 0.12 * 0.7, "{p}");
            }
        }
    }

    #[test]
    fn it_does_not_fall_over_the_head_of_one_who_bows() {
        let bow = Quat::from_rotation_x(1.9);
        let turned = |at: Vec3| Vec3::Y * 0.9 + bow * (at - Vec3::Y * 0.9);
        let mut around = around();
        around.limbs.clear();
        around.trunk = (turned(around.trunk.0), turned(around.trunk.1));
        around.back = bow * Vec3::NEG_Z;
        let mut sheet = sheet();
        for _ in 0..90 {
            sheet.advance(&pins(Vec3::ZERO).map(turned), &around, 1.0 / 60.0);
        }
        let chest = around.trunk.0;
        for point in &sheet.now[ACROSS..ACROSS * 7] {
            assert!((*point - chest).dot(bow * Vec3::Y) < NAPE + 0.05, "{point}");
        }
    }

    #[test]
    fn the_drawn_sheet_runs_through_the_points() {
        let (sheet, _) = walked(3.0, 0.5);
        let (places, normals) = sheet.draw(&[1.0; WIDE]);
        for row in 0..DOWN {
            for column in 0..ACROSS {
                let drawn = places[row * FINE * WIDE + column * FINE];
                assert!(drawn.distance(sheet.now[row * ACROSS + column]) < 1e-3);
            }
        }
        // It looks away from the back.
        assert!(normals[WIDE * 6 + WIDE / 2].z < -0.3);
        assert_eq!(places.len(), blank().count_vertices());
    }

    #[test]
    fn folds_grow_from_the_shoulders_to_the_hem() {
        let (sheet, _) = walked(0.0, 1.0);
        let (flat, mut normals) = sheet.draw(&[1.0; WIDE]);
        let mut folded = flat.clone();
        fold(&mut folded, &mut normals, 1.0);
        let deep = |row: usize| {
            (0..WIDE)
                .map(|i| flat[row * WIDE + i].distance(folded[row * WIDE + i]))
                .fold(0.0, f32::max)
        };
        assert!(deep(0) < 1e-4, "{}", deep(0));
        assert!(deep(LONG - 1) > FOLD * 0.7, "{}", deep(LONG - 1));
    }

    #[test]
    fn cloth_that_was_hung_up_is_at_rest_at_once() {
        let mut sheet = sheet();
        sheet.advance(&pins(Vec3::ZERO), &around(), 1.0 / 60.0);
        let before = sheet.now;
        sheet.advance(&pins(Vec3::ZERO), &around(), 1.0 / 60.0);
        for (now, before) in sheet.now.iter().zip(before) {
            let speed = now.distance(before) * 60.0;
            assert!(speed < 0.6, "{speed} m/s");
        }
    }
}
