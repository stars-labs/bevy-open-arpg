//! The light and air of a place.

use super::material::{GroundMaterial, KitMaterial, WorldMaterials};
use super::view::ViewRig;
use crate::chapter::{ActiveChapter, ChapterId};
use crate::hero::Hero;
use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

/// `Mood` in `assets/shaders/world.wgsl`; the notes on the fields are there. Every
/// material of the game carries a copy of this resource.
#[derive(Resource, Clone, Copy, Debug, ShaderType)]
pub struct Mood {
    sky: Vec4,
    horizon: Vec4,
    bounce: Vec4,
    moon: Vec4,
    mist: Vec4,
    haze: Vec4,
    air: Vec4,
    focus: Vec4,
    ledge: Vec4,
}

/// Where the moon stands: behind the scene, so that figures get a bright rim, and
/// far enough to the left that wet ground never mirrors it into the picture.
pub const MOON: Vec3 = Vec3::new(-0.26, 0.76, -0.60);

impl Mood {
    fn of(chapter: ChapterId) -> Self {
        let moon = MOON.normalize();
        match chapter {
            ChapterId::AshenReliquary => Self {
                sky: Vec4::new(0.050, 0.070, 0.125, 1.0),
                horizon: Vec4::new(0.042, 0.052, 0.088, 0.0),
                bounce: Vec4::new(0.026, 0.022, 0.024, 0.0),
                moon: moon.extend(1.6),
                mist: Vec4::new(0.040, 0.048, 0.078, 0.10),
                haze: Vec4::new(0.026, 0.040, 0.074, 0.0030),
                air: Vec4::new(-0.6, 0.9, 0.10, -0.06),
                focus: Vec4::new(19.0, 3.4, 1.0, 0.0),
                ledge: Vec4::new(0.105, 0.098, 0.092, 0.75),
            },
            ChapterId::HollowBastion => Self {
                sky: Vec4::new(0.040, 0.085, 0.105, 1.0),
                horizon: Vec4::new(0.030, 0.064, 0.076, 0.0),
                bounce: Vec4::new(0.016, 0.026, 0.024, 0.0),
                moon: moon.extend(2.0),
                mist: Vec4::new(0.032, 0.066, 0.072, 0.14),
                haze: Vec4::new(0.018, 0.048, 0.058, 0.0030),
                air: Vec4::new(-0.6, 1.1, 0.08, 0.07),
                focus: Vec4::new(19.0, 3.4, 1.0, 0.0),
                ledge: Vec4::new(0.050, 0.075, 0.034, 0.85),
            },
        }
    }
}

impl Default for Mood {
    fn default() -> Self {
        Self::of(ChapterId::AshenReliquary)
    }
}

/// Colour and strength of the moonlight.
pub fn moonlight(chapter: ChapterId) -> (Color, f32) {
    match chapter {
        ChapterId::AshenReliquary => (Color::srgb(0.52, 0.68, 1.0), 2_600.0),
        ChapterId::HollowBastion => (Color::srgb(0.50, 0.88, 1.0), 2_600.0),
    }
}

pub fn set_mood(
    chapter: Res<ActiveChapter>,
    rig: Res<ViewRig>,
    hero: Query<&Transform, With<Hero>>,
    handles: Option<Res<WorldMaterials>>,
    mut current: ResMut<Mood>,
    mut grounds: ResMut<Assets<GroundMaterial>>,
    mut kits: ResMut<Assets<KitMaterial>>,
) {
    let mut mood = Mood::of(chapter.0);
    mood.focus.x = rig.distance();
    if let Ok(hero) = hero.single() {
        mood.air.x += hero.translation.y;
        mood.focus.w = hero.translation.y;
    }
    *current = mood;
    let Some(handles) = handles else { return };
    if let Some(mut ground) = grounds.get_mut(&handles.ground) {
        ground.mood = mood;
    }
    if let Some(mut kit) = kits.get_mut(&handles.kit) {
        kit.mood = mood;
    }
}
