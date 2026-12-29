//! How figures are painted.

use super::cloak::Cloth;
use super::figure::Figure;
use super::rig::Looks;
use crate::world::Mood;
use bevy::asset::UntypedAssetId;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// `Look` in `assets/shaders/figure.wgsl`.
#[derive(Clone, Copy, Debug, ShaderType)]
pub struct Look {
    /// Multiplies the picture's colour; w = strength of the rim light.
    pub tint: Vec4,
    /// Colour of what shines on the figure.
    pub glow: Vec4,
    /// Colour in which the figure falls to ashes.
    pub ember: Vec4,
}

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct FigureMaterial {
    #[uniform(0)]
    pub mood: Mood,
    #[uniform(0)]
    pub look: Look,
    #[texture(1)]
    #[sampler(4)]
    colour: Handle<Image>,
    #[texture(2)]
    shape: Handle<Image>,
    #[texture(3)]
    stuff: Handle<Image>,
}

impl FigureMaterial {
    /// Pictures: colour; shape and glow; openness, roughness and metal.
    pub fn new([colour, shape, stuff]: [Handle<Image>; 3], look: Look) -> Self {
        Self {
            mood: Mood::default(),
            look,
            colour,
            shape,
            stuff,
        }
    }
}

impl Material for FigureMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/figure.wgsl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/figure.wgsl".into()
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Hoods and robes are open: one sees into them.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// What has happened to a body, packed into the number that travels with its mesh.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Marks {
    /// Just hit: lights up.
    pub flash: f32,
    /// How much of it has fallen to ashes.
    pub ash: f32,
    /// Covered with frost.
    pub frost: f32,
    /// On fire.
    pub fire: f32,
}

/// What is carried is never without a mark, else it would be a part of the world.
pub const CARRIED: u32 = 1 << 24;

impl Marks {
    pub fn packed(self) -> u32 {
        [self.flash, self.ash, self.frost, self.fire]
            .iter()
            .enumerate()
            .map(|(i, share)| ((share.clamp(0.0, 1.0) * 255.0 + 0.5) as u32) << (8 * i))
            .sum()
    }
}

/// Figures that are there or on their way, by name.
#[derive(Resource, Default)]
pub struct Wardrobe {
    figures: HashMap<&'static str, Handle<Figure>>,
    cloths: HashMap<&'static str, Handle<Cloth>>,
    pub materials: HashMap<&'static str, Handle<FigureMaterial>>,
}

impl Wardrobe {
    pub fn figure(&mut self, server: &AssetServer, name: &'static str) -> &Handle<Figure> {
        self.figures
            .entry(name)
            .or_insert_with(|| server.load(format!("figures/{name}.fig")))
    }

    pub fn cloth(&mut self, server: &AssetServer, name: &'static str) -> &Handle<Cloth> {
        self.cloths
            .entry(name)
            .or_insert_with(|| server.load(format!("figures/{name}.cloak")))
    }

    /// Sends for these figures and their cloaks, and gives all others away.
    pub fn make_ready(&mut self, server: &AssetServer, cast: &HashSet<&'static str>) {
        let cloaks: HashSet<&str> = cast
            .iter()
            .filter_map(|name| Looks::new(name).cloak)
            .collect();
        self.figures.retain(|name, _| cast.contains(name));
        self.cloths.retain(|name, _| cloaks.contains(name));
        self.materials
            .retain(|name, _| cast.contains(name) || cloaks.contains(name));
        for name in cast {
            self.figure(server, name);
        }
        for name in cloaks {
            self.cloth(server, name);
        }
    }

    pub fn sent_for(&self) -> impl Iterator<Item = UntypedAssetId> {
        let figures = self.figures.values().map(|one| one.id().untyped());
        figures.chain(self.cloths.values().map(|one| one.id().untyped()))
    }
}

/// The light of the place falls on the figures too.
pub fn share_mood(
    mood: Res<Mood>,
    wardrobe: Res<Wardrobe>,
    mut materials: ResMut<Assets<FigureMaterial>>,
) {
    for handle in wardrobe.materials.values() {
        if let Some(mut material) = materials.get_mut(handle) {
            material.mood = *mood;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_do_not_run_into_each_other() {
        let marks = Marks {
            flash: 1.0,
            ash: 0.0,
            frost: 2.0,
            fire: 0.5,
        };
        assert_eq!(marks.packed(), 0x80ff_00ff);
    }
}
