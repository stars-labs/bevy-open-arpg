//! Ice is seen through: the pieces of the kit that are made of it have a material of their own.

use crate::actor::CARRIED;
use crate::world::{KitMeshes, KitRules, Mood};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{MeshTag, MeshVertexBufferLayoutRef};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Its pieces in the kit.
pub const ICE: [&str; 3] = ["ice_1", "ice_2", "ice_3"];

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct IceMaterial {
    #[uniform(0)]
    mood: Mood,
}

impl Material for IceMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/ice.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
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
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Of two shards the near one hides the far one; what is drawn inside of each comes
        // first in its mesh.
        descriptor.primitive.cull_mode = Some(Face::Back);
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.depth_write_enabled = Some(true);
        }
        Ok(())
    }
}

/// The one material of all ice.
#[derive(Resource)]
pub struct Ice(pub Handle<IceMaterial>);

pub fn mix_ice(mut commands: Commands, mut ices: ResMut<Assets<IceMaterial>>) {
    commands.insert_resource(Ice(ices.add(IceMaterial {
        mood: Mood::default(),
    })));
}

/// One piece lies where nobody sees it, so that the first ice in a fight has nothing to
/// wait for.
pub fn lay_in_store(
    mut commands: Commands,
    ice: Res<Ice>,
    forms: Res<KitMeshes>,
    rules: Res<KitRules>,
) {
    commands.spawn((
        Name::new("Ice in store"),
        Mesh3d(forms.form(&rules, ICE[0])),
        MeshMaterial3d(ice.0.clone()),
        MeshTag(CARRIED),
        Transform::from_xyz(0.0, -500.0, 0.0).with_scale(Vec3::splat(0.01)),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

/// Ice stands in the light of the place.
pub fn light_ice(
    mood: Res<Mood>,
    ice: Res<Ice>,
    shown: Query<(), With<MeshMaterial3d<IceMaterial>>>,
    mut ices: ResMut<Assets<IceMaterial>>,
) {
    if shown.iter().count() > 1
        && let Some(mut ice) = ices.get_mut(&ice.0)
    {
        ice.mood = *mood;
    }
}
