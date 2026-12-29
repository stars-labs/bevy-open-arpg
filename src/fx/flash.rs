//! Light that comes and goes: a few lamps, given to whatever shines brightest now.

use bevy::prelude::*;

const LAMPS: usize = if cfg!(target_arch = "wasm32") { 5 } else { 9 };

#[derive(Clone, Copy, Debug)]
struct Flash {
    at: Vec3,
    light: Vec3,
    lumens: f32,
    range: f32,
    age: f32,
    life: f32,
}

#[derive(Resource, Default)]
pub struct Flashes(Vec<Flash>);

impl Flashes {
    /// Bright at once, then dying away.
    pub fn add(&mut self, at: Vec3, light: Vec3, lumens: f32, range: f32, seconds: f32) {
        self.0.push(Flash {
            at,
            light,
            lumens,
            range,
            age: 0.0,
            life: seconds,
        });
    }

    /// Shines for this frame only: something that carries its own light.
    pub fn glow(&mut self, at: Vec3, light: Vec3, lumens: f32, range: f32) {
        self.add(at, light, lumens, range, 0.0);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[derive(Component)]
pub struct Lamp;

pub fn hang_lamps(mut commands: Commands) {
    for _ in 0..LAMPS {
        commands.spawn((
            Lamp,
            PointLight {
                intensity: 0.0,
                radius: 0.12,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::default(),
            Visibility::Hidden,
        ));
    }
}

pub fn shine(
    time: Res<Time>,
    page: Res<State<crate::Page>>,
    mut flashes: ResMut<Flashes>,
    mut lamps: Query<(&mut PointLight, &mut Transform, &mut Visibility), With<Lamp>>,
) {
    let strength = |flash: &Flash| {
        let left = if flash.life > 0.0 {
            1.0 - flash.age / flash.life
        } else {
            1.0
        };
        flash.lumens * left * left
    };
    flashes
        .0
        .sort_by(|a, b| strength(b).total_cmp(&strength(a)));
    let mut wanted = flashes.0.iter();
    for (mut light, mut place, mut sight) in &mut lamps {
        match wanted.next() {
            Some(flash) => {
                let most = flash.light.max_element().max(1e-3);
                let hue = flash.light / most;
                light.color = Color::linear_rgb(hue.x, hue.y, hue.z);
                light.intensity = strength(flash);
                light.range = flash.range;
                place.translation = flash.at;
                sight.set_if_neq(Visibility::Visible);
            }
            None => {
                sight.set_if_neq(Visibility::Hidden);
            }
        }
    }
    if *page.get() != crate::Page::None {
        return;
    }
    let dt = time.delta_secs();
    flashes.0.retain_mut(|flash| {
        flash.age += dt;
        flash.age < flash.life
    });
}
