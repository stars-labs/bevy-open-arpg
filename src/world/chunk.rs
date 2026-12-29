//! Turns a square of the land into what is drawn and what the rules see.

use super::ground::{
    CELL, CELLS, CHUNK, DROP, GroundChunk, LOW, SAMPLES, STEEP, STEP, TALL, WATER,
};
use super::land::{Land, Prop, Survey};
use super::map::{PAINTS, Sample};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy::render::render_resource::VertexFormat;

pub const PAINT_SOFT: MeshVertexAttribute =
    MeshVertexAttribute::new("Paint_Soft", 0x7A11_0001, VertexFormat::Unorm8x4);
pub const PAINT_HARD: MeshVertexAttribute =
    MeshVertexAttribute::new("Paint_Hard", 0x7A11_0002, VertexFormat::Unorm8x4);
pub const PAINT_MORE: MeshVertexAttribute =
    MeshVertexAttribute::new("Paint_More", 0x7A11_0003, VertexFormat::Unorm8x4);

/// Steeper than this (rise over run) nobody climbs.
const CLIMB: f32 = 1.15;
/// Water deeper than this stops feet.
const WADE: f32 = 0.45;
/// Cells around the chunk that still shade its ground.
const MARGIN: usize = 10;
/// Sides of the grid on which small things are drawn together.
const TUFTS: usize = 2;

/// Geometry of the small things that stop nobody: grass, bones, chips of stone.
/// They are too many to be drawn one by one.
pub struct SmallMesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<[f32; 2]>,
    pub kinds: Vec<[f32; 2]>,
    pub colours: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

/// A piece that is drawn on its own.
pub struct Standing {
    pub piece: u16,
    pub place: Transform,
}

pub struct Built {
    pub ground: GroundChunk,
    pub surface: Mesh,
    pub standing: Vec<Standing>,
    /// Small things of each quarter of the chunk.
    pub small: Vec<Mesh>,
}

/// What stands around, one entry per cell, with a margin on every side.
struct Plans {
    side: usize,
    cells: Vec<u8>,
}

impl Plans {
    fn new(land: &Land, corner: Vec2, props: &[Prop]) -> Self {
        let side = CELLS + 2 * MARGIN;
        let corner = corner - MARGIN as f32 * CELL;
        let mut cells = vec![0u8; side * side];
        for prop in props {
            let piece = land.kit.piece(prop.piece);
            let Some(plan) = &piece.plan else { continue };
            let reach = piece.reach * prop.size + CELL;
            let low = ((prop.at - reach - corner) / CELL).floor().max(Vec2::ZERO);
            let high = ((prop.at + reach - corner) / CELL)
                .ceil()
                .min(Vec2::splat(side as f32));
            let (sin, cos) = prop.turn.sin_cos();
            for z in low.y as usize..high.y.max(0.0) as usize {
                for x in low.x as usize..high.x.max(0.0) as usize {
                    let mut hits = [0u8; 2];
                    for (dx, dz) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                        let at = corner + Vec2::new(x as f32 + dx, z as f32 + dz) * CELL - prop.at;
                        let local =
                            Vec2::new(cos * at.x - sin * at.y, sin * at.x + cos * at.y) / prop.size;
                        let flags = plan.at(local);
                        hits[0] += (flags & LOW != 0) as u8;
                        hits[1] += (flags & TALL != 0) as u8;
                    }
                    let cell = &mut cells[z * side + x];
                    if hits[0] >= 2 {
                        *cell |= LOW;
                    }
                    if hits[1] >= 2 {
                        *cell |= TALL;
                    }
                }
            }
        }
        Self { side, cells }
    }

    /// How much of the sky the things around hide, for every cell.
    fn shade(&self) -> Vec<f32> {
        let layer = |flag: u8| -> Vec<f32> {
            self.cells
                .iter()
                .map(|cell| (cell & flag != 0) as u8 as f32)
                .collect()
        };
        let near = blur(&layer(LOW), self.side, 2);
        let far = blur(&layer(TALL), self.side, 7);
        near.iter()
            .zip(&far)
            .map(|(near, far)| (1.0 - near * 0.75) * (1.0 - far * 0.65))
            .collect()
    }
}

/// Two passes of a box filter in both directions.
fn blur(source: &[f32], side: usize, reach: usize) -> Vec<f32> {
    let mut from = source.to_vec();
    let mut to = vec![0.0; from.len()];
    let width = (2 * reach + 1) as f32;
    for _ in 0..2 {
        for (step, stride) in [(1, side), (side, 1)] {
            for line in 0..side {
                let at = |i: isize| line * stride + i.clamp(0, side as isize - 1) as usize * step;
                let mut sum: f32 = (-(reach as isize)..=reach as isize)
                    .map(|i| from[at(i)])
                    .sum();
                for i in 0..side as isize {
                    to[at(i)] = sum / width;
                    sum += from[at(i + reach as isize + 1)] - from[at(i - reach as isize)];
                }
            }
            std::mem::swap(&mut from, &mut to);
        }
    }
    from
}

/// The lattice of a chunk with one more row on every side for the slopes.
struct Lattice {
    samples: Vec<Sample>,
}

impl Lattice {
    const SIDE: usize = SAMPLES + 2;

    fn new(survey: &Survey, chunk: IVec2) -> Self {
        let first = chunk * (SAMPLES as i32 - 1) - 1;
        let samples = (0..Self::SIDE * Self::SIDE)
            .map(|i| {
                let (x, z) = ((i % Self::SIDE) as i32, (i / Self::SIDE) as i32);
                survey.sample(first + IVec2::new(x, z))
            })
            .collect();
        Self { samples }
    }

    fn at(&self, x: usize, z: usize) -> &Sample {
        &self.samples[(z + 1) * Self::SIDE + x + 1]
    }

    fn slope(&self, x: usize, z: usize) -> Vec2 {
        let h = |x: usize, z: usize| self.samples[z * Self::SIDE + x].height;
        Vec2::new(h(x + 2, z + 1) - h(x, z + 1), h(x + 1, z + 2) - h(x + 1, z)) / (2.0 * STEP)
    }
}

pub fn build(land: &Land, small: &[Option<SmallMesh>], chunk: IVec2) -> Built {
    let corner = chunk.as_vec2() * CHUNK;
    let around = 9.0;
    let survey = land.survey(corner - around, corner + CHUNK + around);
    let lattice = Lattice::new(&survey, chunk);
    let props = survey.props();
    let plans = Plans::new(land, corner, &props);
    let shade = plans.shade();

    let heights: Box<[f32]> = (0..SAMPLES * SAMPLES)
        .map(|i| lattice.at(i % SAMPLES, i / SAMPLES).height)
        .collect();
    let mut ground = GroundChunk {
        heights,
        cells: vec![0; CELLS * CELLS].into(),
    };
    for z in 0..CELLS {
        for x in 0..CELLS {
            let mut flags = plans.cells[(z + MARGIN) * plans.side + x + MARGIN];
            // Two cells to a lattice square.
            let (i, j) = (x / 2, z / 2);
            let corners = [(0, 0), (1, 0), (0, 1), (1, 1)]
                .map(|(a, b)| ground.heights[(j + b) * SAMPLES + i + a]);
            let slope = Vec2::new(
                (corners[1] - corners[0] + corners[3] - corners[2]) / 2.0,
                (corners[2] - corners[0] + corners[3] - corners[1]) / 2.0,
            )
            .length()
                / STEP;
            let height = corners.iter().sum::<f32>() / 4.0;
            let at = corner + (Vec2::new(x as f32, z as f32) + 0.5) * CELL;
            if slope > CLIMB {
                flags |= STEEP;
            }
            if height < land.map.drop {
                flags |= DROP;
            }
            if land
                .map
                .pools
                .iter()
                .any(|pool| pool.holds(at) && pool.4 - height > WADE)
            {
                flags |= WATER;
            }
            ground.cells[z * CELLS + x] = flags;
        }
    }

    let mut standing = Vec::new();
    let mut tufts: Vec<SmallMesh> = (0..TUFTS * TUFTS).map(|_| SmallMesh::empty()).collect();
    for prop in &props {
        let local = prop.at - corner;
        if local.min_element() < 0.0 || local.max_element() >= CHUNK {
            continue;
        }
        let height = height_in(&ground, local);
        let place = Transform::from_xyz(local.x, height + prop.lift, local.y)
            .with_rotation(Quat::from_rotation_y(prop.turn))
            .with_scale(Vec3::splat(prop.size));
        match &small[prop.piece as usize] {
            Some(mesh) => {
                let part = (local / CHUNK * TUFTS as f32).as_uvec2();
                tufts[(part.y as usize) * TUFTS + part.x as usize].add(mesh, &place, &ground);
            }
            None => standing.push(Standing {
                piece: prop.piece,
                place,
            }),
        }
    }

    Built {
        surface: surface(&lattice, &plans, &shade),
        ground,
        standing,
        small: tufts
            .into_iter()
            .filter(|mesh| !mesh.indices.is_empty())
            .map(SmallMesh::finish)
            .collect(),
    }
}

/// Height at a point of the chunk, as `Ground::height` gives it.
fn height_in(ground: &GroundChunk, local: Vec2) -> f32 {
    let at = local / STEP;
    let corner = at
        .floor()
        .clamp(Vec2::ZERO, Vec2::splat((SAMPLES - 2) as f32));
    let part = at - corner;
    let h = |x: usize, z: usize| {
        ground.heights[(corner.y as usize + z) * SAMPLES + corner.x as usize + x]
    };
    if part.x + part.y <= 1.0 {
        h(0, 0) + (h(1, 0) - h(0, 0)) * part.x + (h(0, 1) - h(0, 0)) * part.y
    } else {
        h(1, 1) + (h(0, 1) - h(1, 1)) * (1.0 - part.x) + (h(1, 0) - h(1, 1)) * (1.0 - part.y)
    }
}

fn surface(lattice: &Lattice, plans: &Plans, shade: &[f32]) -> Mesh {
    let count = SAMPLES * SAMPLES;
    let mut positions = Vec::with_capacity(count);
    let mut normals = Vec::with_capacity(count);
    let (mut soft, mut hard, mut more) = (
        Vec::with_capacity(count),
        Vec::with_capacity(count),
        Vec::with_capacity(count),
    );
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    for z in 0..SAMPLES {
        for x in 0..SAMPLES {
            let sample = lattice.at(x, z);
            let slope = lattice.slope(x, z);
            positions.push([x as f32 * STEP, sample.height, z as f32 * STEP]);
            normals.push(Vec3::new(-slope.x, 1.0, -slope.y).normalize().to_array());
            // A lattice point is the corner of four cells.
            let (i, j) = (x * 2 + MARGIN, z * 2 + MARGIN);
            let open = [(0, 0), (1, 0), (0, 1), (1, 1)]
                .map(|(a, b)| shade[(j - b) * plans.side + i - a])
                .iter()
                .sum::<f32>()
                / 4.0;
            let p: [u8; PAINTS] = sample.paint.map(byte);
            soft.push([p[0], p[1], p[2], p[3]]);
            hard.push([p[4], p[5], p[6], p[7]]);
            more.push([p[8], p[9], p[10], byte(open)]);
        }
    }
    let mut indices = Vec::with_capacity((SAMPLES - 1) * (SAMPLES - 1) * 6);
    for z in 0..SAMPLES - 1 {
        for x in 0..SAMPLES - 1 {
            let a = (z * SAMPLES + x) as u16;
            let (b, c) = (a + 1, a + SAMPLES as u16);
            let d = c + 1;
            indices.extend([a, c, b, b, c, d]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(PAINT_SOFT, VertexAttributeValues::Unorm8x4(soft))
    .with_inserted_attribute(PAINT_HARD, VertexAttributeValues::Unorm8x4(hard))
    .with_inserted_attribute(PAINT_MORE, VertexAttributeValues::Unorm8x4(more))
    .with_inserted_indices(Indices::U16(indices))
}

impl SmallMesh {
    fn empty() -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            kinds: Vec::new(),
            colours: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// Reads a mesh of the kit back.
    pub fn read(mesh: &Mesh) -> Option<Self> {
        let floats = |attribute| mesh.attribute(attribute)?.as_float3();
        let pairs = |attribute| match mesh.attribute(attribute)? {
            VertexAttributeValues::Float32x2(values) => Some(values.clone()),
            _ => None,
        };
        let colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR)? {
            VertexAttributeValues::Float32x4(values) => values.clone(),
            VertexAttributeValues::Unorm8x4(values) => {
                values.iter().map(|c| c.map(|v| v as f32 / 255.0)).collect()
            }
            _ => return None,
        };
        Some(Self {
            positions: floats(Mesh::ATTRIBUTE_POSITION)?
                .iter()
                .map(|p| Vec3::from(*p))
                .collect(),
            normals: floats(Mesh::ATTRIBUTE_NORMAL)?
                .iter()
                .map(|n| Vec3::from(*n))
                .collect(),
            uvs: pairs(Mesh::ATTRIBUTE_UV_0)?,
            kinds: pairs(Mesh::ATTRIBUTE_UV_1)?,
            colours,
            indices: mesh.indices()?.iter().map(|i| i as u32).collect(),
        })
    }

    /// Lays a copy onto the ground, every point at its own height.
    fn add(&mut self, mesh: &SmallMesh, place: &Transform, ground: &GroundChunk) {
        let first = self.positions.len() as u32;
        for (position, normal) in mesh.positions.iter().zip(&mesh.normals) {
            let mut at = place.transform_point(*position);
            let foot = at.xz().clamp(Vec2::ZERO, Vec2::splat(CHUNK));
            at.y += height_in(ground, foot) - place.translation.y;
            self.positions.push(at);
            self.normals.push(place.rotation * *normal);
        }
        self.uvs.extend_from_slice(&mesh.uvs);
        self.kinds.extend_from_slice(&mesh.kinds);
        self.colours.extend_from_slice(&mesh.colours);
        self.indices.extend(mesh.indices.iter().map(|i| first + i));
    }

    fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.kinds)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// The spot closest to a point of a chapter's map that feet get to from where the hero
/// arrives, tried in steps of half a metre.
#[cfg(test)]
pub fn on_foot(chapter: crate::chapter::ChapterId, to: Vec2) -> Vec2 {
    use crate::chapter::ChapterId;
    use crate::world::ground::{Ground, chunk_of};
    use crate::world::{kit, place};
    use bevy::platform::collections::HashSet;
    use std::sync::OnceLock;

    const PACE: f32 = 0.5;
    const BODY: f32 = 0.42;
    fn walk(chapter: ChapterId) -> HashSet<IVec2> {
        let small: Vec<Option<SmallMesh>> = (0..kit().len()).map(|_| None).collect();
        let map = place(chapter);
        let land = Land::new(kit().clone(), map, 1);
        let mut ground = Ground::default();
        let spawn = (map.anchor("spawn").at() / PACE).round().as_ivec2();
        let mut open = vec![(spawn, spawn)];
        let mut reached = HashSet::new();
        while let Some((from, here)) = open.pop() {
            let at = here.as_vec2() * PACE;
            for corner in [
                Vec2::ONE,
                Vec2::NEG_ONE,
                Vec2::new(1.0, -1.0),
                Vec2::new(-1.0, 1.0),
            ] {
                let chunk = chunk_of(at + corner * BODY);
                if !ground.there(at + corner * BODY) {
                    ground.insert(chunk, build(&land, &small, chunk).ground);
                }
            }
            // There can be a gap that is too narrow between two spots with room.
            let middle = (from + here).as_vec2() * 0.5 * PACE;
            let room = ground.fits(at, BODY) && ground.fits(middle, BODY);
            if map.covers(at) && room && reached.insert(here) {
                let steps = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
                open.extend(steps.map(|step| (here, here + step)));
            }
        }
        reached
    }
    static WALKED: OnceLock<[HashSet<IVec2>; ChapterId::ALL.len()]> = OnceLock::new();
    let reached = &WALKED.get_or_init(|| ChapterId::ALL.map(walk))[chapter as usize];
    reached
        .iter()
        .map(|spot| spot.as_vec2() * PACE)
        .min_by(|a, b| a.distance(to).total_cmp(&b.distance(to)))
        .expect("the hero stands somewhere")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chapter::ChapterId;
    use crate::world::place;

    #[test]
    fn feet_reach_every_place_of_a_chapter() {
        for chapter in ChapterId::ALL {
            let map = place(chapter);
            // What is only looked at is called `sight_…`. The font is wide.
            let places = map.named().filter(|(name, _)| !name.starts_with("sight_"));
            let mut lost: Vec<_> = places
                .filter(|(_, at)| on_foot(chapter, *at).distance(*at) > 4.0)
                .collect();
            lost.sort_by_key(|(name, _)| *name);
            assert!(lost.is_empty(), "nobody gets to {lost:?} of {}", map.name);
        }
    }
}
