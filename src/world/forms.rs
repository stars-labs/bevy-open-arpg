//! The drawn forms of the kit. Their file holds them as the graphics card takes them
//! (`tools/blender/kit/forms.py`): they are only copied, so that the land is there soon.

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages};
use bevy::mesh::{Indices, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy::render::render_resource::VertexFormat;
use bytemuck::{AnyBitPattern, pod_collect_to_vec};
use half::f16;

/// What the shaders know under Bevy's names, in fewer bytes.
const NORMAL: MeshVertexAttribute = slim(Mesh::ATTRIBUTE_NORMAL, VertexFormat::Snorm8x4);
const TEXTURE: MeshVertexAttribute = slim(Mesh::ATTRIBUTE_UV_0, VertexFormat::Float16x2);
const SURFACE: MeshVertexAttribute = slim(Mesh::ATTRIBUTE_UV_1, VertexFormat::Float16x2);
const COLOUR: MeshVertexAttribute = slim(Mesh::ATTRIBUTE_COLOR, VertexFormat::Unorm8x4);

const fn slim(own: MeshVertexAttribute, format: VertexFormat) -> MeshVertexAttribute {
    MeshVertexAttribute { format, ..own }
}

/// The corners and triangles of a piece, or of many small ones that are drawn together.
#[derive(Clone)]
pub struct Form {
    pub places: Vec<[f32; 3]>,
    pub normals: Vec<[i8; 4]>,
    pub texture: Vec<[f16; 2]>,
    pub surfaces: Vec<[f16; 2]>,
    pub colours: Vec<[u8; 4]>,
    pub indices: Indices,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            places: Vec::new(),
            normals: Vec::new(),
            texture: Vec::new(),
            surfaces: Vec::new(),
            colours: Vec::new(),
            indices: Indices::U16(Vec::new()),
        }
    }
}

impl Form {
    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.places)
        .with_inserted_attribute(NORMAL, VertexAttributeValues::Snorm8x4(self.normals))
        .with_inserted_attribute(TEXTURE, VertexAttributeValues::Float16x2(self.texture))
        .with_inserted_attribute(SURFACE, VertexAttributeValues::Float16x2(self.surfaces))
        .with_inserted_attribute(COLOUR, VertexAttributeValues::Unorm8x4(self.colours))
        .with_inserted_indices(self.indices)
    }
}

/// The file with the forms of all pieces, in the order of the kit.
#[derive(Asset, TypePath)]
pub struct Forms {
    bytes: Vec<u8>,
    parts: Vec<Part>,
}

/// Where a form begins in the file, and how many corners and indices it has.
struct Part {
    from: usize,
    corners: usize,
    indices: usize,
}

/// Bytes of a corner.
const CORNER: usize = 28;

impl Part {
    fn size(&self) -> usize {
        (self.corners * CORNER + self.indices * 2).next_multiple_of(4)
    }
}

impl Forms {
    fn open(bytes: Vec<u8>) -> Result<Self, BevyError> {
        let number = |at: usize| -> Result<usize, BevyError> {
            let four = bytes.get(at * 4..at * 4 + 4).ok_or("it ends too soon")?;
            Ok(u32::from_le_bytes(four.try_into()?) as usize)
        };
        let count = number(0)?;
        let mut from = (1 + 2 * count) * 4;
        let mut parts = Vec::new();
        for i in 0..count {
            let part = Part {
                from,
                corners: number(1 + 2 * i)?,
                indices: number(2 + 2 * i)?,
            };
            from += part.size();
            parts.push(part);
        }
        if from != bytes.len() {
            return Err(format!("{} bytes instead of {from}", bytes.len()).into());
        }
        Ok(Self { bytes, parts })
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.parts.len()
    }

    /// Bytes of a form.
    pub fn size(&self, piece: usize) -> usize {
        self.parts[piece].size()
    }

    pub fn read(&self, piece: usize) -> Form {
        let part = &self.parts[piece];
        let mut rest = &self.bytes[part.from..];
        fn take<T: AnyBitPattern + bytemuck::NoUninit>(rest: &mut &[u8], count: usize) -> Vec<T> {
            let (own, others) = rest.split_at(count * size_of::<T>());
            *rest = others;
            pod_collect_to_vec(own)
        }
        Form {
            places: take(&mut rest, part.corners),
            normals: take(&mut rest, part.corners),
            texture: take(&mut rest, part.corners),
            surfaces: take(&mut rest, part.corners),
            colours: take(&mut rest, part.corners),
            indices: Indices::U16(take(&mut rest, part.indices)),
        }
    }
}

#[derive(Default, TypePath)]
pub struct FormsLoader;

impl AssetLoader for FormsLoader {
    type Asset = Forms;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> Result<Forms, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Forms::open(bytes)
    }

    fn extensions(&self) -> &[&str] {
        &["forms"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::asset_bytes;
    use crate::world::kit;

    /// The kit's rows and its forms are written together: a piece is as high and as wide in
    /// the one as in the other.
    #[test]
    fn every_piece_has_the_form_that_its_row_describes() {
        let forms = Forms::open(asset_bytes("models/kit.forms")).unwrap();
        assert_eq!(forms.len(), kit().len());
        for i in 0..forms.len() {
            let (form, piece) = (forms.read(i), kit().piece(i as u16));
            let places = || form.places.iter().map(|at| Vec3::from(*at));
            let high = places().map(|at| at.y).fold(f32::MIN, f32::max);
            let wide = places().map(|at| at.xz().length()).fold(0.0, f32::max);
            let name = &piece.name;
            assert!((high - piece.height).abs() < 0.01, "{name} is {high} high");
            assert!((wide - piece.reach).abs() < 0.01, "{name} is {wide} wide");
            let corners = form.places.len();
            assert!(form.indices.iter().all(|i| i < corners), "{name}");
            let normal = form.normals[corners / 2].map(|v| f32::from(v) / 127.0);
            let long = Vec3::new(normal[0], normal[1], normal[2]).length();
            assert!((long - 1.0).abs() < 0.03, "{name}: a direction of {long}");
        }
    }

    #[test]
    fn a_file_that_was_cut_off_is_refused() {
        let mut bytes = asset_bytes("models/kit.forms");
        bytes.truncate(bytes.len() / 2);
        assert!(Forms::open(bytes).is_err());
    }
}
