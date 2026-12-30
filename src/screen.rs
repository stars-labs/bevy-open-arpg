//! The world is drawn into a picture of its own, with as many pixels as the quality allows.
//! The interface lies over it and is always as sharp as the screen.

use crate::settings::{Quality, Settings};
use crate::{GameState, Page, world};
use bevy::anti_alias::smaa::{Smaa, SmaaPreset};
use bevy::camera::{Hdr, ImageRenderTarget, RenderTarget, ShadowLodOrigin};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::cluster::{ClusterConfig, ClusterFarZMode, ClusterZConfig};
use bevy::light::{DirectionalLightShadowMap, PointLightShadowMap, ShadowFilteringMethod};
use bevy::post_process::{bloom::Bloom, effect_stack::Vignette};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};
use bevy::window::PrimaryWindow;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, open_eyes).add_systems(
        Update,
        (
            find_quality
                .run_if(in_state(GameState::Playing))
                .run_if(in_state(Page::None)),
            fit_quality,
            fit_picture,
        )
            .chain(),
    );
}

/// The picture of the world, behind everything of the interface.
#[derive(Component)]
struct Backdrop;

/// Metres before the eye in which nothing is drawn.
pub const NEAR: f32 = 1.0;

fn open_eyes(mut commands: Commands) {
    commands.spawn((
        Name::new("Eye"),
        Camera3d::default(),
        Camera {
            order: -1,
            ..default()
        },
        ShadowLodOrigin,
        Projection::Perspective(PerspectiveProjection {
            fov: world::lens(16.0 / 9.0),
            near: NEAR,
            far: 90.0,
            ..default()
        }),
        // Which lamps reach a pixel is sorted by depth, up to an edge that Bevy asks back from
        // the graphics card: until the answer comes, no lamp shines. The view is known here.
        ClusterConfig::FixedZ {
            total: 4096,
            z_slices: 24,
            z_config: ClusterZConfig {
                first_slice_depth: 7.0,
                far_z_mode: ClusterFarZMode::Constant(60.0),
            },
            dynamic_resizing: true,
        },
        Msaa::Off,
        Hdr,
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: 0.12,
            ..Bloom::NATURAL
        },
        ShadowFilteringMethod::Gaussian,
        Vignette {
            intensity: 0.42,
            radius: 0.86,
            smoothness: 2.4,
            color: Color::srgb(0.01, 0.01, 0.025),
            ..default()
        },
        // Deeper shadows than the film curve leaves.
        ColorGrading::with_identical_sections(
            ColorGradingGlobal {
                exposure: 0.25,
                post_saturation: 1.08,
                ..default()
            },
            ColorGradingSection {
                gamma: 0.88,
                ..default()
            },
        ),
    ));
    commands.spawn((
        Name::new("Interface"),
        Camera2d,
        IsDefaultUiCamera,
        Msaa::Off,
    ));
    commands.spawn((
        Backdrop,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        ImageNode::default(),
        GlobalZIndex(i32::MIN),
    ));
}

/// The most pixels the world is drawn with.
fn pixels(quality: Quality) -> f32 {
    match quality {
        Quality::Low => 0.6e6,
        Quality::Medium => 1.3e6,
        Quality::High => 3.7e6,
    }
}

/// The size of the world's picture on a screen of this size.
fn size_of_picture(screen: UVec2, quality: Quality) -> UVec2 {
    let screen = screen.as_vec2();
    let share = (pixels(quality) / (screen.x * screen.y)).sqrt().min(1.0);
    (screen * share).round().as_uvec2().max(UVec2::ONE)
}

/// Gives the eye a new picture when the screen or the quality is another one.
fn fit_picture(
    settings: Res<Settings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    eye: Single<(&mut RenderTarget, &mut Projection), With<Camera3d>>,
    mut backdrop: Single<&mut ImageNode, With<Backdrop>>,
    mut known: Local<Option<(UVec2, f32)>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let screen = window.physical_size();
    if screen.min_element() == 0 {
        return;
    }
    // On the eye's screen one counts as on the window: the pointer means the same on both.
    let size = size_of_picture(screen, settings.quality);
    let scale_factor = size.x as f32 / window.width();
    if known.replace((size, scale_factor)) == Some((size, scale_factor)) {
        return;
    }
    let picture = images.add(Image::new_target_texture(
        size.x,
        size.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    let (mut target, mut projection) = eye.into_inner();
    *target = RenderTarget::Image(ImageRenderTarget {
        handle: picture.clone(),
        scale_factor,
    });
    if let Projection::Perspective(view) = &mut *projection {
        view.fov = world::lens(window.width() / window.height());
    }
    backdrop.image = picture;
}

/// Whoever has not chosen a quality gets the finest one that moves smoothly.
fn find_quality(
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut settings: ResMut<Settings>,
    mut beats: Local<Vec<f32>>,
) {
    /// Seconds that are looked at, and how long a frame may take.
    const LOOK: f32 = 3.0;
    const SMOOTH: f32 = 0.030;
    let lower = match settings.quality {
        Quality::High => Quality::Medium,
        Quality::Medium => Quality::Low,
        Quality::Low => return,
    };
    if settings.by_hand || windows.iter().any(|window| !window.focused) {
        beats.clear();
        return;
    }
    beats.push(time.delta_secs());
    if beats.iter().sum::<f32>() < LOOK {
        return;
    }
    beats.sort_by(f32::total_cmp);
    if beats[beats.len() / 2] > SMOOTH {
        settings.quality = lower;
    }
    beats.clear();
}

/// Makes the picture as fine as the player wants it.
fn fit_quality(
    mut commands: Commands,
    settings: Res<Settings>,
    eye: Single<Entity, With<Camera3d>>,
    mut moon: ResMut<DirectionalLightShadowMap>,
    mut lamps: ResMut<PointLightShadowMap>,
    mut known: Local<Option<Quality>>,
) {
    let quality = settings.quality;
    if known.replace(quality) == Some(quality) {
        return;
    }
    let (moonlit, lamplit, preset) = match quality {
        Quality::Low => (1024, 256, SmaaPreset::Low),
        Quality::Medium => (2048, 512, SmaaPreset::Medium),
        Quality::High => (2048, 1024, SmaaPreset::High),
    };
    moon.size = moonlit;
    lamps.size = lamplit;
    let mut eye = commands.entity(*eye);
    eye.insert(Smaa { preset });
    // Occlusion from the depth picture needs texture formats that browsers lack.
    #[cfg(not(target_arch = "wasm32"))]
    {
        use bevy::pbr::{
            ContactShadows, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
        };
        let level = match quality {
            Quality::Low => None,
            Quality::Medium => Some(ScreenSpaceAmbientOcclusionQualityLevel::Low),
            Quality::High => Some(ScreenSpaceAmbientOcclusionQualityLevel::High),
        };
        match level {
            Some(quality_level) => eye.insert((
                ScreenSpaceAmbientOcclusion {
                    quality_level,
                    ..default()
                },
                ContactShadows::default(),
            )),
            None => eye.remove::<(ScreenSpaceAmbientOcclusion, ContactShadows)>(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_picture_of_the_world_keeps_its_shape_and_its_measure() {
        for screen in [(1280, 720), (1920, 1080), (3840, 2160), (2532, 1170)] {
            let screen = UVec2::from(screen);
            for quality in [Quality::Low, Quality::Medium, Quality::High] {
                let size = size_of_picture(screen, quality).as_vec2();
                assert!(size.x * size.y <= pixels(quality) * 1.01);
                assert!(size.x <= screen.x as f32);
                let shape = screen.x as f32 / screen.y as f32;
                assert!((size.x / size.y / shape - 1.0).abs() < 0.005);
            }
        }
        let window = UVec2::new(1920, 1080);
        assert_eq!(size_of_picture(window, Quality::High), window);
    }

    /// Plays ten seconds with frames of this length.
    fn after(frame: Duration, settings: Settings) -> Quality {
        let mut app = App::new();
        app.insert_resource(settings)
            .init_resource::<Time<Real>>()
            .add_systems(Update, find_quality);
        for _ in 0..(10.0 / frame.as_secs_f32()) as u32 {
            let mut time = app.world_mut().resource_mut::<Time<Real>>();
            time.advance_by(frame);
            app.update();
        }
        app.world().resource::<Settings>().quality
    }

    #[test]
    fn a_slow_machine_gets_a_simpler_picture_unless_the_player_has_chosen() {
        let fresh = Settings::default();
        assert_eq!(
            after(Duration::from_millis(16), fresh.clone()),
            Quality::High
        );
        assert_eq!(
            after(Duration::from_millis(45), fresh.clone()),
            Quality::Low
        );
        let chosen = Settings {
            by_hand: true,
            ..fresh
        };
        assert_eq!(after(Duration::from_millis(45), chosen), Quality::High);
    }
}
