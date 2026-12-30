//! How the world is painted: scanned surfaces in texture arrays, one material
//! for the ground and one for everything built, both under the same mood.

use super::chunk::{PAINT_HARD, PAINT_MORE, PAINT_SOFT};
use super::mood::Mood;
use crate::pictures::{shrink, texture};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageLoaderSettings;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// The scanned surfaces in the order of their layers (`tools/textures/surfaces.py`).
const SURFACES: [&str; 16] = [
    "ash", "dirt", "flags", "crazed", "cobbles", "rubble", "mud", "moss", "cliff", "ashlar",
    "masonry", "planks", "slates", "iron", "bark", "straw",
];
/// Side of the largest picture that goes to the graphics card.
const SIDE: usize = if cfg!(target_arch = "wasm32") {
    512
} else {
    1024
};

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct GroundMaterial {
    #[uniform(0)]
    pub mood: Mood,
    #[texture(1, dimension = "2d_array")]
    #[sampler(3)]
    colours: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    shapes: Handle<Image>,
}

impl Material for GroundMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/ground.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/ground.wgsl".into()
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Bevy's depth pass would draw the backs of things too.
        descriptor.primitive.cull_mode = Some(Face::Back);
        // Depth and shadows need no paint.
        if descriptor.label.as_deref() == Some("prepass_pipeline") {
            return Ok(());
        }
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            PAINT_SOFT.at_shader_location(2),
            PAINT_HARD.at_shader_location(3),
            PAINT_MORE.at_shader_location(4),
        ])?];
        Ok(())
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct KitMaterial {
    #[uniform(0)]
    pub mood: Mood,
    #[texture(1, dimension = "2d_array")]
    #[sampler(3)]
    colours: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    shapes: Handle<Image>,
}

impl Material for KitMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/kit.wgsl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/kit.wgsl".into()
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // One looks into a stone while its upper part sinks away before the hero.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The two materials everything in the world shares.
#[derive(Resource)]
pub struct WorldMaterials {
    pub ground: Handle<GroundMaterial>,
    pub kit: Handle<KitMaterial>,
}

/// Surfaces on their way from the files into the texture arrays.
#[derive(Resource)]
pub struct Stacking {
    layers: Vec<[Handle<Image>; 2]>,
    arrays: [Handle<Image>; 2],
    bytes: [Vec<u8>; 2],
    done: usize,
}

impl Stacking {
    pub fn share(&self) -> f32 {
        self.done as f32 / SURFACES.len() as f32
    }
}

pub fn load_surfaces(
    mut commands: Commands,
    server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut grounds: ResMut<Assets<GroundMaterial>>,
    mut kits: ResMut<Assets<KitMaterial>>,
) {
    let load = |name: &str, part: &str, colour: bool| {
        server
            .load_builder()
            .with_settings(move |settings: &mut ImageLoaderSettings| {
                settings.is_srgb = colour;
                settings.asset_usage = RenderAssetUsages::MAIN_WORLD;
            })
            .load(format!("textures/world/{name}_{part}.jpg"))
    };
    let [colours, shapes] = [images.reserve_handle(), images.reserve_handle()];
    commands.insert_resource(WorldMaterials {
        ground: grounds.add(GroundMaterial {
            mood: Mood::default(),
            colours: colours.clone(),
            shapes: shapes.clone(),
        }),
        kit: kits.add(KitMaterial {
            mood: Mood::default(),
            colours: colours.clone(),
            shapes: shapes.clone(),
        }),
    });
    commands.insert_resource(Stacking {
        layers: SURFACES
            .iter()
            .map(|name| [load(name, "a", true), load(name, "n", false)])
            .collect(),
        arrays: [colours, shapes],
        bytes: [Vec::new(), Vec::new()],
        done: 0,
    });
}

/// Puts one surface a frame onto the stack, with its smaller versions.
pub fn stack_surfaces(
    mut commands: Commands,
    mut stacking: ResMut<Stacking>,
    mut images: ResMut<Assets<Image>>,
) {
    let stacking = &mut *stacking;
    let Some(layer) = stacking.layers.get(stacking.done) else {
        for (srgb, handle) in [true, false].into_iter().zip(&stacking.arrays) {
            let bytes = std::mem::take(&mut stacking.bytes[!srgb as usize]);
            if let Err(error) = images.insert(
                handle.id(),
                texture(bytes, srgb, SIDE, Some(SURFACES.len())),
            ) {
                error!("surfaces could not be stored: {error}");
            }
        }
        commands.remove_resource::<Stacking>();
        return;
    };
    let [Some(colour), Some(shape)] = [images.get(&layer[0]), images.get(&layer[1])] else {
        return;
    };
    let [colours, shapes] = &mut stacking.bytes;
    shrink(colour, true, SIDE, colours);
    shrink(shape, false, SIDE, shapes);
    for handle in layer {
        images.remove(handle);
    }
    stacking.done += 1;
}

#[cfg(test)]
mod tests {
    /// What asks how something changes from one pixel to the next, `calm` and `lit` of
    /// `world.wgsl` among them.
    const ASKS: [&str; 5] = ["dpdx(", "dpdy(", "fwidth(", "calm(", "lit("];

    /// Browsers refuse such a shader, and nothing it draws is seen; the drivers of a desktop
    /// do not mind.
    #[test]
    fn no_shader_of_the_world_asks_for_derivatives_where_its_ways_have_parted() {
        for name in ["figure", "ground", "ice", "kit", "world"] {
            let bytes = crate::data::asset_bytes(&format!("shaders/{name}.wgsl"));
            let text = String::from_utf8(bytes).unwrap();
            let (mut depth, mut parted) = (0, false);
            for (i, line) in text.lines().enumerate() {
                let line = line.split("//").next().unwrap();
                let head = line.starts_with("fn ");
                parted &= !head;
                let asks = !head
                    && line.split_inclusive('(').any(|part| {
                        let mut words =
                            part.rsplit(|c: char| !c.is_alphanumeric() && c != '_' && c != '(');
                        words.next().is_some_and(|word| ASKS.contains(&word))
                    });
                assert!(!asks || depth == 1 && !parted, "{name}.wgsl:{}", i + 1);
                parted |= depth > 1 && line.contains("return");
                depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
            }
        }
    }
}
