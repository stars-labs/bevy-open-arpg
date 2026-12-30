//! Figures and moves as files: `figures/<name>.fig` with its pictures beside it, and
//! `figures/moves.bin`, the library everyone shares. `tools/cast` makes both.

use super::pose::{BONES, Bone, PARENT, Pose, Spot};
use crate::pictures::{halved, shrink, texture};
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages, io::Reader};
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use serde::Deserialize;

/// Side of the largest picture of a figure that goes to the graphics card.
const SIDE: usize = if cfg!(target_arch = "wasm32") {
    512
} else {
    1024
};

#[derive(Asset, TypePath)]
pub struct Figure {
    pub mesh: Handle<Mesh>,
    pub bind: Handle<SkinnedMeshInverseBindposes>,
    pub pictures: [Handle<Image>; 3],
    /// Where each bone begins in its parent's axes.
    pub joints: [Vec3; BONES],
    /// The bones as the mesh was made.
    pub rest: [Spot; BONES],
    /// Where a cloak hangs, from the right shoulder to the left.
    pub cape: Vec<Vec3>,
    /// How far the back stands out behind the line from the chest to the hips, in equal steps.
    pub back: [f32; TRUNK],
    /// How far the left and the right shoulder piece stand out behind the joint of the arm.
    pub pads: [f32; 2],
    pub fit: Fit,
}

pub const TRUNK: usize = 5;

/// What worn things are fitted to. The mesh does not always lie around its joints.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    pub brow: Brow,
    /// The left limb and the right one.
    pub arms: [Limb; 2],
    pub forearms: [Limb; 2],
    pub shins: [Limb; 2],
}

/// The place on a head where a crown rests: its middle, how far the head is turned there, and
/// half its width and depth.
#[derive(Clone, Copy, Debug)]
pub struct Brow {
    pub at: Vec3,
    pub turn: f32,
    pub half: Vec2,
}

/// The line a limb runs along from its upper joint to its lower one, half its width and depth
/// where a thing worn on it lies close, and how far it reaches at each place out of an oval of
/// that size, with all that hangs around it.
#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub ends: [Vec3; 2],
    pub half: Vec2,
    pub out: [f32; PLACES],
}

type Triple = [f32; 3];
type Turn = [f32; 4];

#[derive(Deserialize)]
struct FigureHeader {
    vertices: usize,
    triangles: usize,
    rest: Vec<(Triple, Turn)>,
    cape: Vec<Triple>,
}

/// Splits a file into its header and what follows.
fn open<'a, T: Deserialize<'a>>(bytes: &'a [u8], magic: &[u8; 4]) -> Result<(T, &'a [u8]), String> {
    if bytes.get(..4) != Some(magic) {
        return Err("not the expected kind of file".into());
    }
    let length = bytes.get(4..8).ok_or("cut off")?;
    let length = u32::from_le_bytes(length.try_into().unwrap()) as usize;
    let text = bytes.get(8..8 + length).ok_or("cut off")?;
    let header = ron::de::from_bytes(text).map_err(|error| error.to_string())?;
    Ok((header, &bytes[8 + length..]))
}

const ROW: usize = 28;

/// What stands out behind the line from the chest to the hips. `parts` are the places of the
/// mesh, each with the bone that pulls it strongest.
fn back_of(parts: impl Iterator<Item = (Vec3, u16)>, chest: Vec3, hips: Vec3) -> [f32; TRUNK] {
    let line = hips - chest;
    let last = (TRUNK - 1) as f32;
    let mut back = [0.0f32; TRUNK];
    for (place, _) in parts.filter(|(_, bone)| *bone <= Bone::Chest as u16) {
        let share = (place - chest).dot(line) / line.length_squared();
        if (-0.3..=1.1).contains(&share) {
            let behind = chest.z + line.z * share - place.z;
            // It counts for the steps above and below it.
            let step = share.clamp(0.0, 1.0) * last;
            for near in [step.floor(), step.ceil()] {
                let thick = &mut back[near as usize];
                *thick = thick.max(behind);
            }
        }
    }
    back
}

/// What an arm wears around its joint and stands out behind it.
fn pad_of(parts: impl Iterator<Item = (Vec3, u16)>, arm: Bone, joint: Vec3) -> f32 {
    let collar = arm as u16 - 1;
    parts
        .filter(|(place, bone)| (collar..=arm as u16).contains(bone) && place.distance(joint) < PAD)
        .map(|(place, _)| joint.z - place.z)
        .fold(0.0, f32::max)
}

/// The mesh as it was made: its points, the bone that pulls each of them strongest, and its
/// triangles.
pub struct Shape {
    places: Vec<Vec3>,
    owners: Vec<u16>,
    corners: Vec<u16>,
}

/// Metres above the joint of the head at which a crown rests.
const BROW: f32 = 0.145;
/// Where a limb is measured: shares of the way from its upper joint to its lower one. A thing
/// that is worn there ends at one of the places up to `CLOSE`; from there on it lies close.
pub type Shares = [f32; PLACES];
pub const PLACES: usize = 8;
pub const CLOSE: usize = 4;
pub const SHIN: Shares = [0.52, 0.56, 0.60, 0.64, 0.68, 0.74, 0.80, 0.86];
pub const FOREARM: Shares = [0.30, 0.35, 0.40, 0.45, 0.50, 0.62, 0.74, 0.85];
const ARM: Shares = [0.25, 0.30, 0.35, 0.40, 0.45, 0.50, 0.55, 0.60];
/// What is farther than this from the middle of a limb hangs around it, such as a robe.
const LIMB: f32 = 0.10;
/// So far a limb may lean away from the line between its joints, in metres.
const LEAN: f32 = 0.08;

impl Shape {
    fn parts(&self) -> impl Iterator<Item = (Vec3, u16)> {
        self.places.iter().copied().zip(self.owners.iter().copied())
    }

    /// The triangles that hang on a bone.
    fn of(&self, bone: Bone) -> Vec<[usize; 3]> {
        let corners = self.corners.as_chunks::<3>().0.iter();
        corners
            .map(|corners| corners.map(usize::from))
            .filter(|corners| corners.iter().any(|i| self.owners[*i] == bone as u16))
            .collect()
    }

    /// Where triangles cross the plane through a point across `way`.
    fn cut(&self, triangles: &[[usize; 3]], at: Vec3, way: Vec3) -> Vec<Vec3> {
        let mut found = Vec::new();
        for corners in triangles {
            let ends = corners.map(|i| (self.places[i], (self.places[i] - at).dot(way)));
            for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                let ((p, d), (q, e)) = (ends[from], ends[to]);
                if d * e < 0.0 {
                    found.push(p.lerp(q, d / (d - e)));
                }
            }
        }
        found
    }

    /// Where what hangs on a bone crosses such a plane.
    #[cfg(test)]
    pub fn section(&self, bone: Bone, at: Vec3, way: Vec3) -> Vec<Vec3> {
        self.cut(&self.of(bone), at, way)
    }

    /// The smallest oval around the head at the height of a crown.
    fn brow(&self, joint: Vec3) -> Brow {
        let head = self.of(Bone::Head);
        let points: Vec<Vec2> = [-0.012, 0.012]
            .into_iter()
            .flat_map(|lift| self.cut(&head, joint + Vec3::Y * (BROW + lift), Vec3::Y))
            .map(|point| (point - joint).xz())
            .collect();
        let oval = |turn: f32| {
            let (front, side) = (
                Vec2::new(turn.sin(), turn.cos()),
                Vec2::new(turn.cos(), -turn.sin()),
            );
            let own = points.iter().map(|p| Vec2::new(p.dot(side), p.dot(front)));
            let (low, high) = bounds(
                own.clone(),
                (Vec2::INFINITY, Vec2::NEG_INFINITY),
                Vec2::min,
                Vec2::max,
            );
            let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
            let out = own
                .map(|p| ((p - middle) / half).length())
                .fold(1.0, f32::max);
            let at = side * middle.x + front * middle.y;
            (at, turn, half * out)
        };
        let (at, turn, half) = (-9..=9)
            .map(|step| oval(step as f32 * 5f32.to_radians()))
            .min_by(|a, b| a.2.element_product().total_cmp(&b.2.element_product()))
            .filter(|(_, _, half)| half.is_finite())
            .unwrap_or((Vec2::ZERO, 0.0, Vec2::new(0.085, 0.115)));
        Brow {
            at: joint + Vec3::new(at.x, BROW, at.y),
            turn,
            half,
        }
    }

    /// Measures a limb. `front` is where its depth is measured.
    fn limb(&self, bone: Bone, joints: [Vec3; 2], front: Vec3, shares: Shares) -> Limb {
        let way = joints[1] - joints[0];
        let along = way.normalize_or(Vec3::NEG_Y);
        let front = front.reject_from(along).normalize_or(Vec3::Z);
        let side = along.cross(front);
        let own = self.of(bone);
        let cuts = shares.map(|share| {
            let on = joints[0] + way * share;
            let across = |point: Vec3| Vec2::new((point - on).dot(side), (point - on).dot(front));
            let cut = self.cut(&own, on, way).into_iter().map(across);
            cut.collect::<Vec<_>>()
        });
        // The middle of the limb and half its size, without what hangs around it.
        let measure = |points: &[Vec2]| {
            let (mut middle, mut half) = (Vec2::ZERO, Vec2::splat(0.055));
            for wide in [0.16, 0.13, LIMB, LIMB, LIMB] {
                let near = points.iter().copied().filter(|p| p.distance(middle) < wide);
                let (low, high) = bounds(
                    near,
                    (Vec2::INFINITY, Vec2::NEG_INFINITY),
                    Vec2::min,
                    Vec2::max,
                );
                if low.x <= high.x {
                    (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
                }
            }
            (middle, half)
        };
        let [(high, upper), (low, lower)] = [CLOSE, PLACES - 1].map(|i| measure(&cuts[i]));
        let (near, far) = (shares[CLOSE], shares[PLACES - 1]);
        let lean = ((low - high) / (far - near)).clamp_length_max(LEAN);
        let begins = (low + high) / 2.0 - lean * (near + far) / 2.0;
        let half = (upper + lower) / 2.0;
        let ends = [(joints[0], begins), (joints[1], begins + lean)];
        Limb {
            ends: ends.map(|(joint, off)| joint + side * off.x + front * off.y),
            half,
            out: std::array::from_fn(|i| {
                let middle = begins + lean * shares[i];
                let out = cuts[i].iter().map(|p| ((p - middle) / half).length());
                out.fold(0.0, f32::max)
            }),
        }
    }
}

/// The lowest and the highest of some points.
fn bounds<T: Copy>(
    points: impl Iterator<Item = T>,
    none: (T, T),
    min: fn(T, T) -> T,
    max: fn(T, T) -> T,
) -> (T, T) {
    points.fold(none, |(low, high), point| {
        (min(low, point), max(high, point))
    })
}

/// No shoulder piece reaches farther than this from the joint.
const PAD: f32 = 0.26;

/// What a file holds: the figure, still without its handles, and what they will lead to.
struct Read {
    figure: Figure,
    mesh: Mesh,
    bind: Vec<Mat4>,
    #[cfg(test)]
    shape: Shape,
}

fn read_figure(bytes: &[u8]) -> Result<Read, String> {
    let (header, body): (FigureHeader, _) = open(bytes, b"FIGR")?;
    let (count, corners) = (header.vertices, header.triangles * 3);
    if body.len() != count * ROW + corners * 2 || header.rest.len() != BONES {
        return Err("sizes do not fit together".into());
    }
    let (rows, corners) = body.split_at(count * ROW);
    let mut places = Vec::with_capacity(count);
    let mut normals = Vec::with_capacity(count);
    let mut layout = Vec::with_capacity(count);
    let mut joints = Vec::with_capacity(count);
    let mut weights = Vec::with_capacity(count);
    for row in rows.as_chunks::<ROW>().0 {
        let float = |at: usize| f32::from_le_bytes(row[at..at + 4].try_into().unwrap());
        let short = |at: usize| u16::from_le_bytes([row[at], row[at + 1]]) as f32 / 65535.0;
        places.push([float(0), float(4), float(8)]);
        let normal = Vec3::new(
            f32::from(row[12] as i8),
            f32::from(row[13] as i8),
            f32::from(row[14] as i8),
        );
        normals.push(normal.normalize_or(Vec3::Y).to_array());
        layout.push([short(16), short(18)]);
        joints.push(std::array::from_fn::<u16, 4, _>(|i| u16::from(row[20 + i])));
        weights.push(std::array::from_fn::<f32, 4, _>(|i| {
            f32::from(row[24 + i]) / 255.0
        }));
    }
    let (corners, _) = corners.as_chunks();
    let shape = Shape {
        places: places.iter().map(|place| Vec3::from(*place)).collect(),
        owners: joints
            .iter()
            .zip(&weights)
            .map(|(joints, weights): (&[u16; 4], &[f32; 4])| {
                let strongest = (0..4).max_by(|a, b| weights[*a].total_cmp(&weights[*b]));
                joints[strongest.unwrap_or(0)]
            })
            .collect(),
        corners: corners.iter().map(|c| u16::from_le_bytes(*c)).collect(),
    };
    let joint = |bone: Bone| Vec3::from(header.rest[bone as usize].0);
    let back = back_of(shape.parts(), joint(Bone::Chest), joint(Bone::Hips));
    let pads = [Bone::ArmL, Bone::ArmR].map(|arm| pad_of(shape.parts(), arm, joint(arm)));
    let limbs = |sides: [(Bone, Bone); 2], front: Vec3, shares| {
        sides.map(|(near, far)| shape.limb(near, [near, far].map(joint), front, shares))
    };
    let fit = Fit {
        brow: shape.brow(joint(Bone::Head)),
        arms: limbs(
            [(Bone::ArmL, Bone::ForearmL), (Bone::ArmR, Bone::ForearmR)],
            Vec3::Y,
            ARM,
        ),
        forearms: limbs(
            [(Bone::ForearmL, Bone::HandL), (Bone::ForearmR, Bone::HandR)],
            Vec3::Y,
            FOREARM,
        ),
        shins: limbs(
            [(Bone::CalfL, Bone::FootL), (Bone::CalfR, Bone::FootR)],
            Vec3::Z,
            SHIN,
        ),
    };
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, layout)
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(joints),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
    .with_inserted_indices(Indices::U16(shape.corners.clone()));
    let bind = header
        .rest
        .iter()
        .map(|&(at, turn)| {
            Mat4::from_rotation_translation(Quat::from_array(turn), at.into()).inverse()
        })
        .collect();
    let rest: [Spot; BONES] = std::array::from_fn(|i| Spot {
        at: header.rest[i].0.into(),
        turn: Quat::from_array(header.rest[i].1),
    });
    let figure = Figure {
        mesh: default(),
        bind: default(),
        pictures: default(),
        joints: std::array::from_fn(|i| {
            let parent = rest[PARENT[i]];
            parent.turn.inverse() * (rest[i].at - parent.at)
        }),
        rest,
        cape: header.cape.iter().map(|&at| at.into()).collect(),
        back,
        pads,
        fit,
    };
    Ok(Read {
        figure,
        mesh,
        bind,
        #[cfg(test)]
        shape,
    })
}

#[cfg(test)]
impl Figure {
    /// A figure as it lies in the assets, without its pictures, and its mesh.
    pub fn read(name: &str) -> (Self, Shape) {
        let bytes = crate::data::asset_bytes(&format!("figures/{name}.fig"));
        let read = read_figure(&bytes).expect("the figure can be read");
        (read.figure, read.shape)
    }
}

#[derive(Default, TypePath)]
pub struct FigureLoader;

impl AssetLoader for FigureLoader {
    type Asset = Figure;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        context: &mut LoadContext<'_>,
    ) -> Result<Figure, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let read = read_figure(&bytes)?;
        let bind = SkinnedMeshInverseBindposes::from(read.bind);
        Ok(Figure {
            mesh: context.add_labeled_asset("mesh", read.mesh),
            bind: context.add_labeled_asset("bind", bind),
            pictures: pictures(context).await?,
            ..read.figure
        })
    }

    fn extensions(&self) -> &[&str] {
        &["fig"]
    }
}

/// The three pictures that lie beside a file: colour; shape and glow; openness,
/// roughness and metal.
pub async fn pictures(context: &mut LoadContext<'_>) -> Result<[Handle<Image>; 3], BevyError> {
    let path = context.path().path().with_extension("");
    let stem = path.to_string_lossy().into_owned();
    let mut pictures = Vec::with_capacity(3);
    for (part, srgb) in [("c", true), ("n", false), ("s", false)] {
        let file = context
            .read_asset_bytes(format!("{stem}_{part}.jpg"))
            .await?;
        let picture = Image::from_buffer(
            &file,
            ImageType::Extension("jpg"),
            CompressedImageFormats::NONE,
            srgb,
            ImageSampler::Default,
            RenderAssetUsages::MAIN_WORLD,
        )?;
        let side = halved(picture.width() as usize, SIDE);
        let mut sizes = Vec::new();
        shrink(&picture, srgb, side, &mut sizes);
        pictures.push(context.add_labeled_asset(part, texture(sizes, srgb, side, None)));
    }
    Ok(pictures.try_into().expect("three pictures"))
}

/// One move of the library.
#[derive(Clone, Debug, Deserialize)]
pub struct Clip {
    name: String,
    first: usize,
    frames: usize,
    /// Moments of contact as shares of the clip.
    pub hits: Vec<f32>,
    /// Metres per second the ground passes under the feet.
    pub stride: f32,
    /// Share of the clip at which the left foot is farthest ahead.
    pub lead: f32,
    #[serde(rename = "loop")]
    pub looped: bool,
}

#[derive(Deserialize)]
struct MovesHeader {
    fps: f32,
    bones: usize,
    clips: Vec<Clip>,
}

#[derive(Asset, TypePath)]
pub struct Moves {
    fps: f32,
    clips: Vec<Clip>,
    names: HashMap<String, usize>,
    frames: Vec<i16>,
}

const WIDTH: usize = 3 + BONES * 4;

impl Moves {
    fn read(bytes: &[u8]) -> Result<Self, String> {
        let (header, body): (MovesHeader, _) = open(bytes, b"MOVE")?;
        let total: usize = header.clips.iter().map(|clip| clip.frames).sum();
        if header.bones != BONES || body.len() != total * WIDTH * 2 {
            return Err("sizes do not fit together".into());
        }
        Ok(Self {
            fps: header.fps,
            names: header
                .clips
                .iter()
                .enumerate()
                .map(|(i, clip)| (clip.name.clone(), i))
                .collect(),
            clips: header.clips,
            frames: body
                .as_chunks()
                .0
                .iter()
                .map(|c| i16::from_le_bytes(*c))
                .collect(),
        })
    }

    /// The library as it lies in the assets.
    #[cfg(test)]
    pub fn library() -> Self {
        Self::read(&crate::data::asset_bytes("figures/moves.bin")).expect("moves.bin can be read")
    }

    #[cfg(test)]
    pub fn has(&self, name: &str) -> bool {
        self.names.contains_key(name)
    }

    /// The clip of that name. A missing one is a mistake in the data files.
    pub fn clip(&self, name: &str) -> &Clip {
        let index = self.names.get(name);
        &self.clips[*index.unwrap_or_else(|| panic!("no move is called {name}"))]
    }

    /// Seconds a clip takes at its own speed.
    pub fn length(&self, clip: &Clip) -> f32 {
        (clip.frames - 1) as f32 / self.fps
    }

    /// The pose at a share of the clip.
    pub fn pose(&self, clip: &Clip, share: f32) -> Pose {
        let last = (clip.frames - 1) as f32;
        let at = if clip.looped {
            share.rem_euclid(1.0) * last
        } else {
            share.clamp(0.0, 1.0) * last
        };
        let low = (at as usize).min(clip.frames - 1);
        let high = (low + 1).min(clip.frames - 1);
        let mut pose = self.frame(clip.first + low);
        pose.mix(&self.frame(clip.first + high), at - low as f32);
        pose
    }

    fn frame(&self, index: usize) -> Pose {
        let row = &self.frames[index * WIDTH..(index + 1) * WIDTH];
        let value = |i: usize| f32::from(row[i]);
        Pose {
            hips: Vec3::new(value(0), value(1), value(2)) / 8192.0,
            turns: std::array::from_fn(|i| {
                let i = 3 + i * 4;
                Quat::from_xyzw(value(i), value(i + 1), value(i + 2), value(i + 3)).normalize()
            }),
        }
    }
}

#[derive(Default, TypePath)]
pub struct MovesLoader;

impl AssetLoader for MovesLoader {
    type Asset = Moves;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> Result<Moves, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(Moves::read(&bytes)?)
    }

    fn extensions(&self) -> &[&str] {
        &["bin"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_back_is_as_thick_as_what_is_worn_on_it() {
        let trunk = Bone::Chest as u16;
        let parts = [
            (Vec3::new(0.0, 1.5, -0.10), trunk),
            (Vec3::new(0.1, 1.25, -0.24), trunk),
            (Vec3::new(0.0, 1.0, -0.12), trunk),
            // An arm and the breast do not count.
            (Vec3::new(0.3, 1.25, -0.60), Bone::ArmL as u16),
            (Vec3::new(0.0, 1.25, 0.30), trunk),
        ];
        let back = back_of(parts.into_iter(), Vec3::Y * 1.5, Vec3::Y);
        assert_eq!(
            back.map(|out| (out * 100.0).round()),
            [10.0, 0.0, 24.0, 0.0, 12.0]
        );
    }

    #[test]
    fn a_shoulder_piece_is_measured_behind_its_joint() {
        let joint = Vec3::new(0.2, 1.5, 0.0);
        let parts = [
            (Vec3::new(0.2, 1.55, -0.11), Bone::ArmL as u16 - 1),
            (Vec3::new(0.25, 1.5, -0.17), Bone::ArmL as u16),
            // The back, the elbow and the other arm do not count.
            (Vec3::new(0.1, 1.5, -0.20), Bone::Chest as u16),
            (Vec3::new(0.5, 1.4, -0.30), Bone::ArmL as u16),
            (Vec3::new(0.2, 1.5, -0.22), Bone::ArmR as u16),
        ];
        let pad = pad_of(parts.into_iter(), Bone::ArmL, joint);
        assert!((pad - 0.17).abs() < 1e-5, "{pad}");
    }
}
