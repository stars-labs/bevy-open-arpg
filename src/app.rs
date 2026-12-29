//! Puts the program together and runs it.

use crate::chapter::{ActiveChapter, ChapterId};
#[cfg(not(target_arch = "wasm32"))]
use crate::options::RenderProfile;
use crate::options::{Options, Smoke};
use crate::settings::{Quality, Settings};
use crate::{
    GameState, Page, actor, combat, door, foe, fx, hero, input, loot, quest, record, settings,
    sound, ui, wish, world,
};
use bevy::anti_alias::AntiAliasPlugin;
use bevy::anti_alias::smaa::{Smaa, SmaaPreset};
use bevy::app::AppExit;
use bevy::asset::AssetMode;
use bevy::audio::AudioPlugin;
use bevy::camera::Hdr;
use bevy::core_pipeline::{CorePipelinePlugin, tonemapping::Tonemapping};
use bevy::gilrs::GilrsPlugin;
use bevy::gizmos_render::GizmoRenderPlugin;
use bevy::image::{CompressedImageFormatSupport, CompressedImageFormats, ImageLoader};
use bevy::light::cluster::{ClusterConfig, ClusterFarZMode, ClusterZConfig};
use bevy::light::{DirectionalLightShadowMap, PointLightShadowMap, ShadowFilteringMethod};
use bevy::pbr::PbrPlugin;
use bevy::post_process::{PostProcessPlugin, bloom::Bloom, effect_stack::Vignette};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};
#[cfg(not(target_arch = "wasm32"))]
use bevy::render::{
    pipelined_rendering::PipelinedRenderingPlugin,
    settings::{Backends, InstanceFlags, RenderCreation, WgpuSettings, WgpuSettingsPriority},
};
use bevy::sprite_render::SpriteRenderPlugin;
use bevy::ui_render::UiRenderPlugin;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;

const TITLE: &str = "Bevy Open ARPG";

/// Starts the game with the options of the command line.
pub fn run() -> AppExit {
    let options = Options::from_env_and_args(std::env::args().skip(1));
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(backend) = options.window_backend {
        // No other thread runs yet.
        unsafe { std::env::set_var("WINIT_UNIX_BACKEND", backend) };
    }
    let smoke = options.smoke;
    let mut app = build(options);
    match smoke {
        Some(smoke) => run_smoke(app, smoke),
        None => app.run(),
    }
}

pub(crate) fn build(options: Options) -> App {
    let mut app = App::new();
    #[cfg(target_arch = "wasm32")]
    crate::web::serve_assets(&mut app);
    app.add_plugins(engine(&options));
    if options.smoke.is_some() {
        // What the switched-off graphics plugins would have brought along.
        app.insert_resource(CompressedImageFormatSupport(CompressedImageFormats::NONE))
            .init_asset::<Shader>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE));
    }
    #[cfg(not(target_arch = "wasm32"))]
    if options.remote {
        app.add_plugins((
            bevy::remote::RemotePlugin::default(),
            bevy::remote::http::RemoteHttpPlugin::default(),
        ));
    }
    #[cfg(feature = "dev_tools")]
    if options.diagnostics {
        app.add_plugins((
            bevy::diagnostic::LogDiagnosticsPlugin::default(),
            bevy::diagnostic::FrameTimeDiagnosticsPlugin::default(),
        ));
    }
    app.insert_resource(GlobalAmbientLight::NONE)
        .init_resource::<ActiveChapter>()
        .init_state::<GameState>()
        .init_state::<Page>()
        // Only who plays leaves traces: no trial and no capture does.
        .insert_resource(record::Keeping(options.opens_window()))
        .add_message::<sound::Cue>()
        .add_plugins((
            world::WorldPlugin,
            input::InputPlugin,
            actor::ActorPlugin,
            combat::CombatPlugin,
            foe::FoePlugin,
            loot::LootPlugin,
            quest::QuestPlugin,
            record::plugin,
            settings::plugin,
            wish::plugin,
            door::plugin,
            hero::HeroPlugin,
        ));
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(crate::web::WebPlugin);
    if options.smoke.is_none() {
        app.add_plugins((
            world::WorldRenderPlugin,
            actor::ActorRenderPlugin,
            fx::FxPlugin,
            quest::QuestRenderPlugin,
            door::CurtainPlugin,
            ui::InterfacePlugin {
                touch: options.touch,
            },
        ))
        .add_systems(Startup, camera)
        .add_systems(Update, fit_quality.run_if(resource_changed::<Settings>));
        if options.audio {
            app.add_plugins(sound::SoundPlugin);
        }
    }
    app
}

/// Bevy's own plugins, cut down for runs without a window or without graphics.
fn engine(options: &Options) -> bevy::app::PluginGroupBuilder {
    let mut plugins = DefaultPlugins
        .build()
        .set(AssetPlugin {
            // The web page serves the folder beside itself.
            #[cfg(not(target_arch = "wasm32"))]
            file_path: format!("{}/assets", crate::data::home()),
            #[cfg(not(target_arch = "wasm32"))]
            processed_file_path: format!("{}/imported_assets/Default", crate::data::home()),
            #[cfg(target_arch = "wasm32")]
            meta_check: bevy::asset::AssetMetaCheck::Never,
            watch_for_changes_override: cfg!(feature = "dev_tools").then_some(true),
            mode: if options.processed_assets {
                AssetMode::Processed
            } else {
                AssetMode::Unprocessed
            },
            ..default()
        })
        .set(WindowPlugin {
            primary_window: options.opens_window().then(|| Window {
                title: TITLE.to_string(),
                resolution: (1600, 900).into(),
                #[cfg(target_arch = "wasm32")]
                canvas: Some("#bevy-canvas".to_string()),
                #[cfg(target_arch = "wasm32")]
                fit_canvas_to_parent: true,
                ..default()
            }),
            exit_condition: if options.opens_window() {
                ExitCondition::OnAllClosed
            } else {
                ExitCondition::DontExit
            },
            ..default()
        });
    #[cfg(not(target_arch = "wasm32"))]
    {
        plugins = plugins.set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(graphics(options.render_profile))),
            // A captured frame must never miss a shader that is still compiling.
            #[cfg(feature = "harness")]
            synchronous_pipeline_compilation: options.offscreen,
            ..default()
        });
    }
    if !options.audio || options.smoke.is_some() {
        plugins = plugins.disable::<AudioPlugin>();
    }
    if !options.opens_window() {
        plugins = plugins.disable::<WinitPlugin>().disable::<GilrsPlugin>();
    }
    if options.smoke.is_some() {
        #[cfg(not(target_arch = "wasm32"))]
        {
            plugins = plugins.disable::<PipelinedRenderingPlugin>();
        }
        plugins = plugins
            .disable::<RenderPlugin>()
            .disable::<CorePipelinePlugin>()
            .disable::<SpriteRenderPlugin>()
            .disable::<UiRenderPlugin>()
            .disable::<GizmoRenderPlugin>()
            .disable::<PbrPlugin>()
            .disable::<PostProcessPlugin>()
            .disable::<AntiAliasPlugin>();
        #[cfg(feature = "dev_tools")]
        {
            plugins = plugins.disable::<bevy::dev_tools::render_debug::RenderDebugOverlayPlugin>();
        }
    }
    plugins
}

#[cfg(not(target_arch = "wasm32"))]
fn graphics(profile: Option<RenderProfile>) -> WgpuSettings {
    let mut settings = WgpuSettings {
        instance_flags: InstanceFlags::empty(),
        ..default()
    };
    match profile {
        Some(RenderProfile::Compatibility) => settings.priority = WgpuSettingsPriority::WebGPU,
        Some(RenderProfile::Functionality) => {
            settings.priority = WgpuSettingsPriority::Functionality;
        }
        Some(RenderProfile::WebGl2) => settings.priority = WgpuSettingsPriority::WebGL2,
        Some(RenderProfile::Gl) => {
            settings.priority = WgpuSettingsPriority::WebGL2;
            settings.backends = Some(Backends::GL);
        }
        None => {}
    }
    settings
}

fn camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Camera"),
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: world::LENS.to_radians(),
            near: 1.0,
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
        IsDefaultUiCamera,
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
}

/// Makes the picture as fine as the player wants it.
fn fit_quality(
    mut commands: Commands,
    settings: Res<Settings>,
    camera: Single<Entity, With<Camera3d>>,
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
    let mut camera = commands.entity(*camera);
    camera.insert(Smaa { preset });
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
            Some(quality_level) => camera.insert((
                ScreenSpaceAmbientOcclusion {
                    quality_level,
                    ..default()
                },
                ContactShadows::default(),
            )),
            None => camera.remove::<(ScreenSpaceAmbientOcclusion, ContactShadows)>(),
        };
    }
}

/// Plays a chapter without graphics and checks that it stands.
fn run_smoke(mut app: App, smoke: Smoke) -> AppExit {
    app.finish();
    app.cleanup();
    while *app.world().resource::<State<GameState>>().get() == GameState::Loading {
        app.update();
    }
    let chapter = smoke.chapter.unwrap_or(ChapterId::AshenReliquary);
    app.world_mut().resource_mut::<record::Record>().chapter = chapter;
    door::enter_chapter(app.world_mut());
    for _ in 0..smoke.frames {
        app.update();
        if let Some(exit) = app.should_exit() {
            return exit;
        }
    }
    let world = app.world_mut();
    let chunks = world
        .query_filtered::<(), With<world::Chunk>>()
        .iter(world)
        .count();
    let heroes = world
        .query_filtered::<&Transform, With<hero::Hero>>()
        .iter(world)
        .filter(|place| place.translation.is_finite())
        .count();
    let good = chunks >= 9 && heroes == 1;
    let title = chapter.title();
    if good {
        info!("smoke run of {title}: {chunks} chunks, {heroes} hero");
        AppExit::Success
    } else {
        error!("smoke run of {title} failed: {chunks} chunks, {heroes} heroes");
        AppExit::error()
    }
}
