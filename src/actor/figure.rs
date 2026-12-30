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
    /// How thick both forearms are, and both shins.
    pub wrists: [f32; 2],
    pub shins: [f32; 2],
}

pub const TRUNK: usize = 5;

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

/// How far a limb with all it wears reaches out from the line between its joints, measured
/// from one share of its length on. A fold here and there may reach farther.
fn girth_of(
    parts: impl Iterator<Item = (Vec3, u16)>,
    bone: Bone,
    ends: [Vec3; 2],
    begin: f32,
) -> f32 {
    let [from, to] = ends;
    let way = to - from;
    let mut out: Vec<f32> = parts
        .filter(|(_, own)| *own == bone as u16)
        .filter_map(|(place, _)| {
            let share = (place - from).dot(way) / way.length_squared();
            let on = (begin..0.9).contains(&share);
            on.then(|| place.distance(from + way * share))
        })
        .collect();
    out.sort_by(f32::total_cmp);
    out.get(out.len() * 4 / 5)
        .map_or(0.05, |out| out.clamp(0.04, 0.08))
}

/// No shoulder piece reaches farther than this from the joint.
const PAD: f32 = 0.26;

/// The body of a file: its mesh, the bones as it was made, and its shape from behind.
struct Read {
    mesh: Mesh,
    bind: Vec<Mat4>,
    header: FigureHeader,
    back: [f32; TRUNK],
    pads: [f32; 2],
    wrists: [f32; 2],
    shins: [f32; 2],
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
    let parts: Vec<(Vec3, u16)> = places
        .iter()
        .zip(&joints)
        .zip(&weights)
        .map(
            |((place, joints), weights): ((&Triple, &[u16; 4]), &[f32; 4])| {
                let strongest = (0..4).max_by(|a, b| weights[*a].total_cmp(&weights[*b]));
                (Vec3::from(*place), joints[strongest.unwrap_or(0)])
            },
        )
        .collect();
    let joint = |bone: Bone| Vec3::from(header.rest[bone as usize].0);
    let back = back_of(parts.iter().copied(), joint(Bone::Chest), joint(Bone::Hips));
    let pads = [Bone::ArmL, Bone::ArmR].map(|arm| pad_of(parts.iter().copied(), arm, joint(arm)));
    let girth = |near: Bone, far: Bone, begin: f32| {
        girth_of(parts.iter().copied(), near, [near, far].map(joint), begin)
    };
    let wrists = [(Bone::ForearmL, Bone::HandL), (Bone::ForearmR, Bone::HandR)]
        .map(|(near, far)| girth(near, far, 0.35));
    // Robes hang around the knee, and what is worn on the shin sits under them.
    let shins = [(Bone::CalfL, Bone::FootL), (Bone::CalfR, Bone::FootR)]
        .map(|(near, far)| girth(near, far, 0.7));
    let (corners, _) = corners.as_chunks();
    let corners = corners.iter().map(|c| u16::from_le_bytes(*c)).collect();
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
    .with_inserted_indices(Indices::U16(corners));
    let bind = header
        .rest
        .iter()
        .map(|&(at, turn)| {
            Mat4::from_rotation_translation(Quat::from_array(turn), at.into()).inverse()
        })
        .collect();
    Ok(Read {
        mesh,
        bind,
        header,
        back,
        pads,
        wrists,
        shins,
    })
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
        let Read {
            mesh,
            bind,
            header,
            back,
            pads,
            wrists,
            shins,
        } = read_figure(&bytes)?;
        let rest: [Spot; BONES] = std::array::from_fn(|i| Spot {
            at: header.rest[i].0.into(),
            turn: Quat::from_array(header.rest[i].1),
        });
        Ok(Figure {
            mesh: context.add_labeled_asset("mesh", mesh),
            bind: context.add_labeled_asset("bind", SkinnedMeshInverseBindposes::from(bind)),
            pictures: pictures(context).await?,
            joints: std::array::from_fn(|i| {
                let parent = rest[PARENT[i]];
                parent.turn.inverse() * (rest[i].at - parent.at)
            }),
            rest,
            cape: header.cape.iter().map(|&at| at.into()).collect(),
            back,
            pads,
            wrists,
            shins,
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
