//! Scripted play without a window.
//!
//! The real app runs with a fixed time step and draws into an image. A script
//! feeds it the same key, mouse and touch messages a window would, so clicks
//! and shortcuts take the path they take for a player.
//!
//! ```text
//! capture <out dir> [--size 1280x720] (<script file> | -e 'cmd; cmd; ...')
//! ```

mod script;

use crate::{GameState, OpenArpgRuntimeConfig, build_app};
use bevy::{
    camera::RenderTarget,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
        mouse::MouseButtonInput,
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, save_to_disk},
    },
    time::TimeUpdateStrategy,
    ui::UiSystems,
    window::PrimaryWindow,
};
use script::{Command, parse};
use std::{path::PathBuf, time::Duration};

/// Simulated frames per second.
const STEPS: f32 = 60.0;

/// The image the game camera draws into instead of a window.
#[derive(Resource, Clone)]
pub(crate) struct Offscreen {
    pub image: Handle<Image>,
}

/// Where the script wants the cursor on every frame.
#[derive(Resource, Default, Clone, Copy)]
enum Cursor {
    #[default]
    Away,
    Screen(Vec2),
    Ground(Vec3),
    NearestEnemy,
}

/// Keeps the hero alive through a scripted fight.
#[derive(Resource, Default)]
struct Undying(bool);

pub fn capture(args: impl Iterator<Item = String>) {
    let mut size = UVec2::new(1280, 720);
    let mut out = None;
    let mut source = None;
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--size" => {
                let value = args.next().expect("--size needs WIDTHxHEIGHT");
                let (w, h) = value.split_once('x').expect("--size needs WIDTHxHEIGHT");
                size = UVec2::new(w.parse().expect("width"), h.parse().expect("height"));
            }
            "-e" => source = args.next(),
            _ if out.is_none() => out = Some(PathBuf::from(arg)),
            _ => source = Some(std::fs::read_to_string(&arg).expect("script file")),
        }
    }
    let out = out.expect("capture needs an output directory");
    let commands =
        parse(&source.expect("capture needs a script")).unwrap_or_else(|e| panic!("{e}"));
    std::fs::create_dir_all(&out).expect("output directory");

    let mut stage = Stage::new(size, out);
    for command in commands {
        stage.run(command);
    }
    stage.settle();
}

struct Stage {
    app: App,
    out: PathBuf,
    window: Entity,
    image: Handle<Image>,
}

impl Stage {
    fn new(size: UVec2, out: PathBuf) -> Self {
        let mut config = OpenArpgRuntimeConfig::from_env_and_args(["--no-audio"]);
        config.offscreen = true;
        let mut app = build_app(config);
        let mut target =
            Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
        target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let image = app.world_mut().resource_mut::<Assets<Image>>().add(target);
        app.insert_resource(Offscreen {
            image: image.clone(),
        });
        app.init_resource::<Cursor>()
            .init_resource::<Undying>()
            .add_systems(
                PreUpdate,
                (place_cursor, aim_ui_at_window)
                    .chain()
                    .before(UiSystems::Focus),
            )
            .add_systems(PreUpdate, aim_ui_at_image.after(UiSystems::Focus))
            .add_systems(Last, keep_alive);
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: (size.x, size.y).into(),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        app.finish();
        app.cleanup();
        let mut stage = Self {
            app,
            out,
            window,
            image,
        };
        stage.load();
        stage
    }

    /// Lets the loading screen finish in real time without running its clock out.
    fn load(&mut self) {
        self.step_by(Duration::from_millis(1));
        while *self.app.world().resource::<State<GameState>>().get() == GameState::Loading {
            std::thread::sleep(Duration::from_millis(10));
            self.app.update();
        }
        self.step_by(Duration::from_secs_f32(1.0 / STEPS));
    }

    fn step_by(&mut self, step: Duration) {
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(step));
    }

    fn advance(&mut self, seconds: f32) {
        for _ in 0..(seconds * STEPS).round() as u32 {
            self.app.update();
        }
    }

    /// Lets pending screenshots reach the disk.
    fn settle(&mut self) {
        for _ in 0..12 {
            self.app.update();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn save_frame(&mut self, path: PathBuf) {
        self.app
            .world_mut()
            .spawn(Screenshot::image(self.image.clone()))
            .observe(save_to_disk(path));
    }

    fn key(&mut self, key_code: KeyCode, state: ButtonState) {
        let window = self.window;
        self.app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window,
        });
    }

    fn mouse(&mut self, button: MouseButton, state: ButtonState) {
        let window = self.window;
        self.app.world_mut().write_message(MouseButtonInput {
            button,
            state,
            window,
        });
    }

    fn touch(&mut self, phase: TouchPhase, position: Vec2, id: u64) {
        let window = self.window;
        self.app.world_mut().write_message(TouchInput {
            phase,
            position,
            window,
            force: None,
            id,
        });
    }

    fn run(&mut self, command: Command) {
        match command {
            Command::Wait(seconds) => self.advance(seconds),
            Command::Shot(name) => {
                let path = self.out.join(format!("{name}.jpg"));
                self.save_frame(path);
                self.app.update();
            }
            Command::Record {
                name,
                seconds,
                every,
            } => {
                let folder = self.out.join(name);
                std::fs::create_dir_all(&folder).expect("frame directory");
                let steps = (seconds * STEPS).round() as u32;
                for step in 0..steps {
                    if step % every == 0 {
                        let path = folder.join(format!("{:05}.jpg", step / every));
                        self.save_frame(path);
                    }
                    self.app.update();
                }
            }
            Command::Tap(key) => {
                self.key(key, ButtonState::Pressed);
                self.advance(2.0 / STEPS);
                self.key(key, ButtonState::Released);
                self.advance(1.0 / STEPS);
            }
            Command::KeyDown(key) => self.key(key, ButtonState::Pressed),
            Command::KeyUp(key) => self.key(key, ButtonState::Released),
            Command::Click(button) => {
                self.advance(2.0 / STEPS);
                self.mouse(button, ButtonState::Pressed);
                self.advance(2.0 / STEPS);
                self.mouse(button, ButtonState::Released);
                self.advance(1.0 / STEPS);
            }
            Command::Hold(button) => self.mouse(button, ButtonState::Pressed),
            Command::Release(button) => self.mouse(button, ButtonState::Released),
            Command::Mouse(position) => {
                self.app
                    .insert_resource(position.map_or(Cursor::Away, Cursor::Screen));
            }
            Command::Aim(target) => {
                self.app
                    .insert_resource(target.map_or(Cursor::NearestEnemy, |p| {
                        Cursor::Ground(Vec3::new(p.x, 0.0, p.y))
                    }));
            }
            Command::Touch {
                phase,
                position,
                id,
            } => self.touch(phase, position, id),
            Command::Undying(on) => {
                self.app.insert_resource(Undying(on));
            }
            Command::World(change) => {
                change.apply(self.app.world_mut());
                self.app.update();
            }
        }
    }
}

fn place_cursor(
    cursor: Res<Cursor>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    hero: Query<&Transform, With<crate::player::Player>>,
    enemies: Query<&Transform, With<crate::enemy::Enemy>>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let on_screen = |point: Vec3| {
        let (camera, transform) = cameras.single().ok()?;
        camera.world_to_viewport(transform, point).ok()
    };
    let position = match *cursor {
        Cursor::Away => None,
        Cursor::Screen(position) => Some(position),
        Cursor::Ground(point) => on_screen(point),
        Cursor::NearestEnemy => hero.single().ok().and_then(|hero| {
            enemies
                .iter()
                .map(|enemy| enemy.translation)
                .min_by(|a, b| {
                    a.distance_squared(hero.translation)
                        .total_cmp(&b.distance_squared(hero.translation))
                })
                .and_then(on_screen)
        }),
    };
    window.set_cursor_position(position);
}

/// Bevy's interface focus only follows the cursor of cameras that draw to a window.
fn aim_ui_at_window(mut targets: Query<&mut RenderTarget, With<Camera3d>>) {
    for mut target in &mut targets {
        *target.bypass_change_detection() = RenderTarget::default();
    }
}

fn aim_ui_at_image(
    offscreen: Res<Offscreen>,
    mut targets: Query<&mut RenderTarget, With<Camera3d>>,
) {
    for mut target in &mut targets {
        *target.bypass_change_detection() = offscreen.image.clone().into();
    }
}

fn keep_alive(
    undying: Res<Undying>,
    mut hero: Query<&mut crate::player::Health, With<crate::player::Player>>,
) {
    if undying.0 {
        for mut health in &mut hero {
            health.current = health.current.max(health.max * 0.5);
        }
    }
}
