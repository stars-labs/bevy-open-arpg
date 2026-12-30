//! The light and air of a place. Every zone of a map may have its own; the picture
//! glides from one to the next as the hero walks.

use super::iris::Iris;
use super::material::{GroundMaterial, KitMaterial, WorldMaterials};
use super::view::ViewRig;
use crate::chapter::{ActiveChapter, ChapterId};
use crate::data::load_ron;
use crate::hero::Hero;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;
use serde::Deserialize;

/// `Mood` in `assets/shaders/world.wgsl`; the notes on the fields are there. Every
/// material of the game carries a copy of this resource.
#[derive(Resource, Clone, Copy, Debug, Default, ShaderType)]
pub struct Mood {
    sky: Vec4,
    horizon: Vec4,
    bounce: Vec4,
    moon: Vec4,
    moonlight: Vec4,
    mist: Vec4,
    haze: Vec4,
    air: Vec4,
    focus: Vec4,
    ledge: Vec4,
    depths: Vec4,
    boss: Vec4,
}

/// Where the moon stands: behind the scene, so that figures get a bright rim and wet
/// stone a sheen, and far enough to the left that no puddle mirrors it into the picture.
pub const MOON: Vec3 = Vec3::new(-0.02, 0.72, -0.69);
/// Share of the way to the next mood that is walked in a second.
const GLIDE: f32 = 1.1;
/// How wide everything opens before the hero on their page: wider than the picture.
const WHOLE: f32 = 9.0;

type Rgb = [f32; 3];

/// One place in `assets/data/moods.ron`.
#[derive(Clone, Copy, Debug, Deserialize)]
struct Place {
    /// Light of the night from above, from the side and from below.
    sky: Rgb,
    horizon: Rgb,
    bounce: Rgb,
    /// Share of the moonlight that lies on what faces the viewer.
    front: f32,
    /// How clearly smooth things mirror the sky.
    mirror: f32,
    /// What a white wall looks like that faces the moon; how much of it passing clouds
    /// take away; how brightly it is mirrored.
    moonlight: Rgb,
    clouds: f32,
    glint: f32,
    /// Mist on the ground: colour, thickness, height of its floor above the hero's feet,
    /// metres in which it thins out.
    mist: Rgb,
    mist_thick: f32,
    mist_floor: f32,
    mist_fall: f32,
    /// How much of the depths below the way the sea of fog hides.
    #[serde(default = "all")]
    sea: f32,
    /// What the distance fades into, and how soon.
    haze: Rgb,
    haze_thick: f32,
    /// How much of a lamp's light hangs in the air around it.
    halo: f32,
    /// Share of the puddles that are full.
    wet: f32,
    /// Dust or moss on ledges.
    ledge: Rgb,
    ledges: f32,
    /// The light the hero carries.
    lantern: Rgb,
    lumens: f32,
}

fn all() -> f32 {
    1.0
}

/// The mood of a moment and the hero's own light.
#[derive(Clone, Copy)]
struct Light {
    mood: Mood,
    lantern: Vec4,
}

impl Light {
    fn of(place: &Place) -> Self {
        let with = |colour: Rgb, w: f32| Vec3::from(colour).extend(w);
        Self {
            mood: Mood {
                sky: with(place.sky, place.mirror),
                horizon: with(place.horizon, place.halo),
                bounce: with(place.bounce, place.front),
                moon: MOON.normalize().extend(place.glint),
                moonlight: with(place.moonlight, place.clouds),
                mist: with(place.mist, place.mist_thick),
                haze: with(place.haze, place.haze_thick),
                air: Vec4::new(place.mist_floor, place.mist_fall, 0.10, -0.06),
                focus: Vec4::new(0.0, 0.0, place.wet, 0.0),
                ledge: with(place.ledge, place.ledges),
                depths: Vec4::new(place.sea, 0.0, 0.0, 0.0),
                ..default()
            },
            lantern: with(place.lantern, place.lumens),
        }
    }

    fn towards(self, to: Self, share: f32) -> Self {
        let (a, b) = (self.mood, to.mood);
        Self {
            mood: Mood {
                sky: a.sky.lerp(b.sky, share),
                horizon: a.horizon.lerp(b.horizon, share),
                bounce: a.bounce.lerp(b.bounce, share),
                moon: a.moon.lerp(b.moon, share),
                moonlight: a.moonlight.lerp(b.moonlight, share),
                mist: a.mist.lerp(b.mist, share),
                haze: a.haze.lerp(b.haze, share),
                air: a.air.lerp(b.air, share),
                focus: a.focus.lerp(b.focus, share),
                ledge: a.ledge.lerp(b.ledge, share),
                depths: a.depths.lerp(b.depths, share),
                ..default()
            },
            lantern: self.lantern.lerp(to.lantern, share),
        }
    }
}

#[derive(Resource)]
pub struct Moods {
    places: HashMap<String, Place>,
    now: Option<Light>,
}

impl Default for Moods {
    fn default() -> Self {
        Self {
            places: load_ron("moods.ron"),
            now: None,
        }
    }
}

impl Moods {
    /// The next picture starts with the mood of its place instead of gliding there.
    pub fn jump(&mut self) {
        self.now = None;
    }

    fn at(&self, chapter: ChapterId, at: Vec2) -> Light {
        let open = match chapter {
            ChapterId::AshenReliquary => "reliquary",
            ChapterId::HollowBastion => "bastion",
        };
        let zone = super::place(chapter).zone(at);
        let place = zone.and_then(|zone| self.places.get(zone));
        Light::of(place.unwrap_or_else(|| &self.places[open]))
    }
}

/// The light the hero carries, so that nobody has to be searched for in the dark.
#[derive(Component)]
pub struct Lantern;

pub fn hang_lantern(mut commands: Commands) {
    commands.spawn((
        Lantern,
        PointLight {
            range: 11.0,
            // Without size it leaves no glow in the air and no mirror image.
            radius: 0.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Name::new("Lantern"),
    ));
}

pub fn set_mood(
    time: Res<Time>,
    chapter: Res<ActiveChapter>,
    rig: Res<ViewRig>,
    iris: Res<Iris>,
    hero: Query<&Transform, With<Hero>>,
    mut lantern: Single<(&mut PointLight, &mut Transform), (With<Lantern>, Without<Hero>)>,
    handles: Res<WorldMaterials>,
    mut moods: ResMut<Moods>,
    mut current: ResMut<Mood>,
    mut background: ResMut<ClearColor>,
    mut grounds: ResMut<Assets<GroundMaterial>>,
    mut kits: ResMut<Assets<KitMaterial>>,
) {
    let stand = hero.single().map_or(Vec3::ZERO, |hero| hero.translation);
    let goal = moods.at(chapter.0, stand.xz());
    let light = moods.now.map_or(goal, |now| {
        now.towards(goal, 1.0 - (-GLIDE * time.delta_secs()).exp())
    });
    moods.now = Some(light);

    let mut mood = light.mood;
    mood.focus.x = rig.distance();
    mood.focus.y = iris.hero.open.max(rig.nearness() * WHOLE);
    mood.boss = iris.boss.feet.extend(iris.boss.open);
    mood.focus.w = stand.y;
    mood.depths = rig.hero().extend(mood.depths.x).wxyz();
    mood.air.x += stand.y;
    *current = mood;
    background.0 = Color::linear_rgb(mood.haze.x, mood.haze.y, mood.haze.z);
    if let Some(mut ground) = grounds.get_mut(&handles.ground) {
        ground.mood = mood;
    }
    if let Some(mut kit) = kits.get_mut(&handles.kit) {
        kit.mood = mood;
    }

    // It hangs on the side of the eye, where it shows what the eye sees.
    let (lamp, place) = &mut *lantern;
    let colour = light.lantern;
    lamp.color = Color::linear_rgb(colour.x, colour.y, colour.z);
    lamp.intensity = if hero.is_empty() { 0.0 } else { colour.w };
    place.translation = stand + rig.back() * 1.6 + Vec3::Y * 3.2;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_chapter_has_a_mood_and_gliding_ends_at_the_goal() {
        let moods = Moods::default();
        let far = Vec2::splat(4_000.0);
        let [a, b] = ChapterId::ALL.map(|chapter| moods.at(chapter, far));
        assert_ne!(a.mood.sky, b.mood.sky);
        assert_eq!(a.towards(b, 1.0).mood.sky, b.mood.sky);
        assert_eq!(a.towards(b, 0.0).mood.sky, a.mood.sky);
    }
}
