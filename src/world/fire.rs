//! Braziers, bowls, lamps and candles: the flame, its sparks and its light.

use super::cover::Aflame;
use super::kit::{Kit, Piece};
use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct FireMaterial {
    #[uniform(0)]
    core: Vec4,
    #[uniform(0)]
    edge: Vec4,
}

impl Material for FireMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/fire.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/fire.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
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
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            Mesh::ATTRIBUTE_UV_1.at_shader_location(3),
        ])?];
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The light of fire, and that of the breaths in the font.
const WARM: Color = Color::linear_rgb(1.0, 0.66, 0.37);
const COLD: Color = Color::linear_rgb(0.26, 0.95, 0.86);

/// How a burning piece looks and how far it lights.
struct Burn {
    /// Height and width of the flame; none for a lamp behind glass and for candles whose
    /// flames are part of their form.
    flame: Option<Vec2>,
    lumens: f32,
    range: f32,
    /// Radius of what shines; wet stones mirror it this large.
    size: f32,
    colour: Color,
    /// Whether the things around it throw shadows.
    shadows: bool,
}

fn burn(piece: &str) -> Burn {
    let name = piece.trim_end_matches(|c: char| c == '_' || c.is_numeric());
    let (flame, lumens, range, size) = match name {
        "brazier" => (Some(Vec2::new(1.05, 0.72)), 430_000.0, 9.0, 0.25),
        "firebowl" => (Some(Vec2::new(2.3, 1.75)), 1_050_000.0, 12.5, 0.55),
        "campfire" => (Some(Vec2::new(1.35, 1.05)), 1_500_000.0, 15.0, 0.35),
        "altar" => (Some(Vec2::new(1.6, 1.15)), 850_000.0, 12.0, 0.40),
        "candle_floor" | "candle_drift" => (None, 75_000.0, 5.5, 0.20),
        "candle_bank" => (None, 190_000.0, 8.0, 0.30),
        "candle_tree" => (None, 140_000.0, 7.5, 0.20),
        "crown_fallen" => (None, 100_000.0, 6.0, 0.30),
        "font_basin" => (None, 1_900_000.0, 18.0, 0.80),
        _ => (None, 220_000.0, 8.0, 0.08),
    };
    let font = name == "font_basin";
    Burn {
        flame,
        lumens,
        range,
        size,
        colour: if font { COLD } else { WARM },
        shadows: font,
    }
}

/// The room the flame on a piece fills, in the axes of that piece.
pub fn room(part: &Piece) -> Option<Aabb> {
    let (at, flame) = (part.fire?, burn(&part.name).flame?);
    let (high, half) = (flame.x * 0.75, flame.y * 0.28);
    let low = at - Vec3::new(half, 0.0, half);
    Some(Aabb::from_min_max(low, at + Vec3::new(half, high, half)))
}

/// A flame or the light it throws.
#[derive(Component)]
pub struct Burning;

/// Light that breathes like a fire.
#[derive(Component)]
pub struct Flicker {
    lumens: f32,
    phase: f32,
}

#[derive(Resource)]
pub struct Fires {
    mesh: Handle<Mesh>,
    flames: HashMap<u16, Handle<FireMaterial>>,
}

impl Fires {
    /// A fire on top of a piece, as a child of it.
    pub fn light(&self, commands: &mut ChildSpawnerCommands, kit: &Kit, piece: u16, phase: f32) {
        let part = kit.piece(piece);
        let Some(at) = part.fire else { return };
        let burn = burn(&part.name);
        commands.spawn((
            PointLight {
                color: burn.colour,
                intensity: burn.lumens,
                range: burn.range,
                radius: burn.size,
                shadow_maps_enabled: burn.shadows,
                ..default()
            },
            Transform::from_translation(
                at + Vec3::Y * (0.45 + burn.flame.map_or(0.0, |f| f.x * 0.4)),
            ),
            Flicker {
                lumens: burn.lumens,
                phase,
            },
            Burning,
        ));
        if let Some(material) = self.flames.get(&piece) {
            commands.spawn((
                Mesh3d(self.mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(at),
                Aflame::Fire.burn(),
                Burning,
            ));
        }
    }
}

/// The squares of the flames and those of the sparks.
fn fire_mesh() -> Mesh {
    const FLAMES: usize = 3;
    const SPARKS: usize = 14;
    let (mut uvs, mut parts, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..FLAMES + SPARKS {
        let first = (i * 4) as u16;
        for corner in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]] {
            uvs.push(corner);
            parts.push([i as f32, (i as f32 * 0.618_034).fract()]);
        }
        indices.extend([0, 1, 2, 2, 1, 3].map(|k| first + k));
    }
    // The shader sets the points; these only tell how much room the fire needs.
    let positions: Vec<[f32; 3]> = uvs
        .iter()
        .map(|uv: &[f32; 2]| [uv[0] * 2.0 - 1.0, uv[1] * 3.0, uv[0] * 2.0 - 1.0])
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, parts)
    .with_inserted_indices(Indices::U16(indices))
}

pub fn set_up_fires(
    mut commands: Commands,
    rules: Res<super::KitRules>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FireMaterial>>,
) {
    let kit = &rules.0;
    let flames = (0..kit.len() as u16)
        .filter(|piece| kit.piece(*piece).fire.is_some())
        .filter_map(|piece| {
            let flame = burn(&kit.piece(piece).name).flame?;
            let material = materials.add(FireMaterial {
                core: Vec3::new(9.0, 4.2, 1.1).extend(flame.x),
                edge: Vec3::new(3.4, 0.62, 0.06).extend(flame.y),
            });
            Some((piece, material))
        })
        .collect();
    commands.insert_resource(Fires {
        mesh: meshes.add(fire_mesh()),
        flames,
    });
}

pub fn flicker(time: Res<Time>, mut lights: Query<(&Flicker, &mut PointLight)>) {
    let t = time.elapsed_secs();
    for (flicker, mut light) in &mut lights {
        let p = flicker.phase;
        let wave = (t * 7.3 + p).sin() * 0.5
            + (t * 12.7 + p * 2.3).sin() * 0.3
            + (t * 3.1 + p * 0.7).sin() * 0.5;
        light.intensity = flicker.lumens * (1.0 + wave * 0.085);
    }
}
