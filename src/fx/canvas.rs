//! Two meshes written anew every frame: one for what lies on the ground, one for what
//! floats. `assets/shaders/fx.wgsl` paints each square after its kind.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError, VertexFormat,
};
use bevy::shader::ShaderRef;

const FORM: MeshVertexAttribute =
    MeshVertexAttribute::new("FxForm", 0x5EED_0001, VertexFormat::Float32x4);
const MORE: MeshVertexAttribute =
    MeshVertexAttribute::new("FxMore", 0x5EED_0002, VertexFormat::Float32x4);

/// `order` sorts the two meshes: what lies on the ground is drawn first.
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct FxMaterial {
    order: f32,
}

impl Material for FxMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/fx.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/fx.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn depth_bias(&self) -> f32 {
        self.order
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
            FORM.at_shader_location(2),
            MORE.at_shader_location(3),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(4),
        ])?];
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Squares collected for one frame.
#[derive(Default)]
pub struct Sheet {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    forms: Vec<[f32; 4]>,
    mores: Vec<[f32; 4]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// What the corners of a square have in common.
#[derive(Clone, Copy)]
pub struct Paint {
    /// Kind, seed, age and heat.
    pub form: [f32; 4],
    pub more: [f32; 4],
    /// Light, and how much of the background it covers.
    pub colour: Vec4,
}

impl Sheet {
    pub fn point(&mut self, at: Vec3, uv: Vec2, paint: &Paint) -> u32 {
        self.positions.push(at.to_array());
        self.uvs.push(uv.to_array());
        self.forms.push(paint.form);
        self.mores.push(paint.more);
        self.colours.push(paint.colour.to_array());
        self.positions.len() as u32 - 1
    }

    /// A square from two half axes.
    pub fn square(&mut self, middle: Vec3, right: Vec3, up: Vec3, paint: &Paint) {
        let first = self.point(middle - right - up, Vec2::ZERO, paint);
        self.point(middle + right - up, Vec2::X, paint);
        self.point(middle - right + up, Vec2::Y, paint);
        self.point(middle + right + up, Vec2::ONE, paint);
        self.join([first, first + 1, first + 2]);
        self.join([first + 2, first + 1, first + 3]);
    }

    pub fn join(&mut self, corners: [u32; 3]) {
        self.indices.extend(corners);
    }

    pub fn clear(&mut self) {
        self.positions.clear();
        self.uvs.clear();
        self.forms.clear();
        self.mores.clear();
        self.colours.clear();
        self.indices.clear();
    }

    fn write(&self, mesh: &mut Mesh) {
        if self.indices.is_empty() {
            // A mesh without points cannot be uploaded: one empty triangle.
            let mut nothing = Self::default();
            let paint = Paint {
                form: [0.0; 4],
                more: [0.0; 4],
                colour: Vec4::ZERO,
            };
            let first = nothing.point(Vec3::ZERO, Vec2::ZERO, &paint);
            nothing.join([first; 3]);
            nothing.write(mesh);
            return;
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs.clone());
        mesh.insert_attribute(FORM, self.forms.clone());
        mesh.insert_attribute(MORE, self.mores.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colours.clone());
        mesh.insert_indices(Indices::U32(self.indices.clone()));
    }
}

/// The two sheets of this frame and the meshes they are written to.
#[derive(Resource)]
pub struct Canvas {
    pub ground: Sheet,
    pub air: Sheet,
    meshes: [Handle<Mesh>; 2],
}

pub fn set_up(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FxMaterial>>,
) {
    let handles = [("Markings", -60.0), ("Effects", 60.0)].map(|(name, order)| {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all());
        Sheet::default().write(&mut mesh);
        let handle = meshes.add(mesh);
        commands.spawn((
            Name::new(name),
            Mesh3d(handle.clone()),
            MeshMaterial3d(materials.add(FxMaterial { order })),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
        handle
    });
    commands.insert_resource(Canvas {
        ground: Sheet::default(),
        air: Sheet::default(),
        meshes: handles,
    });
}

/// Hands both sheets over to the meshes and starts new ones.
pub fn paint(mut canvas: ResMut<Canvas>, mut meshes: ResMut<Assets<Mesh>>) {
    let canvas = &mut *canvas;
    for (handle, sheet) in canvas
        .meshes
        .iter()
        .zip([&mut canvas.ground, &mut canvas.air])
    {
        if let Some(mut mesh) = meshes.get_mut(handle) {
            sheet.write(&mut mesh);
        }
        sheet.clear();
    }
}
