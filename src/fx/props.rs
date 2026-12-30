//! Solid things that fly, fall and stay for a moment: rubble, arrows, a blade from the
//! sky, a burning rock. They are pieces of the kit.

use crate::actor::CARRIED;
use crate::world::{Ground, KitMaterial, KitMeshes, KitRules, WorldMaterials};
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshTag;
use bevy::prelude::*;

#[derive(Component, Clone, Debug)]
pub struct Prop {
    pub speed: Vec3,
    /// Metres per second squared, downwards.
    pub fall: f32,
    /// Radians per second about its own axis.
    pub spin: Vec3,
    /// Seconds before it appears, seconds it stays; it sinks into the ground in the last
    /// part of them.
    pub wait: f32,
    pub life: f32,
    /// What happens when it reaches the ground.
    pub landing: Landing,
    /// Seconds in which it grows to its size.
    pub grow: f32,
    pub(super) age: f32,
    pub(super) size: Vec3,
    pub(super) down: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Landing {
    /// Jumps and rolls to rest.
    Bounce,
    /// Sticks where it hits, this deep.
    Stick(f32),
    /// Is gone.
    Gone,
}

impl Default for Prop {
    fn default() -> Self {
        Self {
            speed: Vec3::ZERO,
            fall: 0.0,
            spin: Vec3::ZERO,
            wait: 0.0,
            life: 1.0,
            landing: Landing::Bounce,
            grow: 0.0,
            age: 0.0,
            size: Vec3::ONE,
            down: false,
        }
    }
}

/// The forms and the material of the kit.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Workshop<'w> {
    forms: Res<'w, KitMeshes>,
    rules: Res<'w, KitRules>,
    materials: Res<'w, WorldMaterials>,
}

impl Workshop<'_> {
    /// The looks of a piece; unlike those of the world it never gives way before the hero.
    pub fn piece(&self, name: &str) -> (Mesh3d, MeshMaterial3d<KitMaterial>, MeshTag) {
        (
            Mesh3d(self.forms.form(&self.rules, name)),
            MeshMaterial3d(self.materials.kit.clone()),
            MeshTag(CARRIED),
        )
    }

    pub fn put(&self, commands: &mut Commands, name: &str, place: Transform, prop: Prop) -> Entity {
        let hidden = prop.wait > 0.0;
        commands
            .spawn((
                self.piece(name),
                place,
                Prop {
                    size: place.scale,
                    ..prop
                },
                if hidden {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                },
                NotShadowCaster,
                DespawnOnExit(crate::GameState::Playing),
            ))
            .id()
    }
}

pub fn move_props(
    mut commands: Commands,
    time: Res<Time>,
    ground: Res<Ground>,
    mut props: Query<(Entity, &mut Prop, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut prop, mut place, mut sight) in &mut props {
        if prop.wait > 0.0 {
            prop.wait -= dt;
            if prop.wait > 0.0 {
                continue;
            }
            *sight = Visibility::Visible;
        }
        prop.age += dt;
        if prop.age >= prop.life {
            commands.entity(entity).despawn();
            continue;
        }
        if prop.grow > 0.0 {
            let t = (prop.age / prop.grow).min(1.0);
            place.scale = prop.size * (1.0 - (1.0 - t) * (1.0 - t)).max(0.02);
        }
        if !prop.down {
            prop.speed.y -= prop.fall * dt;
            place.translation += prop.speed * dt;
            let turn = Quat::from_scaled_axis(prop.spin * dt);
            place.rotation = turn * place.rotation;
            let floor = ground.height(place.translation.xz());
            let moving = prop.speed != Vec3::ZERO;
            if moving && prop.speed.y < 0.0 && place.translation.y < floor {
                match prop.landing {
                    Landing::Bounce => {
                        place.translation.y = floor;
                        if prop.speed.y < -2.2 {
                            prop.speed *= Vec3::new(0.5, -0.28, 0.5);
                            prop.spin *= 0.5;
                        } else {
                            prop.down = true;
                        }
                    }
                    Landing::Stick(deep) => {
                        place.translation.y = floor - deep;
                        prop.down = true;
                    }
                    Landing::Gone => {
                        commands.entity(entity).despawn();
                        continue;
                    }
                }
            }
        }
        let left = prop.life - prop.age;
        if left < 0.7 && (prop.down || prop.speed == Vec3::ZERO) {
            let deep = prop.size.y.max(0.3) * 1.4;
            place.translation.y -= deep / 0.7 * dt;
        }
    }
}
