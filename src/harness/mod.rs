//! Scripted play without a window.
//!
//! The real app runs with a fixed time step and draws into an image. A script
//! feeds it the same key, mouse and touch messages a window would, so clicks
//! and shortcuts take the path they take for a player.
//!
//! ```text
//! capture <out dir> [--size 1280x720] (<script file> | -e 'cmd; cmd; ...')
//! ```

mod balance;
mod player;
mod script;

pub use balance::balance;

use crate::actor::{Looks, Rig};
use crate::chapter::ActiveChapter;
use crate::dice::Dice;
use crate::door::{Bound, Curtain, Needed, enter_chapter};
use crate::hero::{Growth, Hero};
use crate::input::{self, Intent};
use crate::options::Options;
use crate::quest::Journey;
use crate::world::Ground;
use crate::{GameState, Page, app, ui};
use bevy::{
    asset::uuid_handle,
    camera::RenderTarget,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
        mouse::MouseButtonInput,
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    render::{
        render_resource::{PollType, TextureFormat, TextureUsages},
        renderer::RenderDevice,
        view::screenshot::{Screenshot, save_to_disk},
    },
    time::TimeUpdateStrategy,
    ui::UiSystems,
    window::PrimaryWindow,
};
use player::{Person, Player, Taste};
use script::{Command, Safe, keep_safe, parse};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// Simulated frames per second.
const STEPS: f32 = 60.0;

/// A picture that nobody sends.
const NEVER: Handle<Image> = uuid_handle!("6d0c2d5e-8f0a-4b7e-9a53-1c2f3e4d5b6a");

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
}

/// What the simulated player wants on this frame, instead of the keys and the mouse.
#[derive(Resource)]
struct Driven(Intent);

fn drive(driven: Res<Driven>, mut intent: ResMut<Intent>) {
    *intent = driven.0.clone();
}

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
        let mut options = Options::from_env_and_args(["--no-audio"]);
        options.offscreen = true;
        let mut app = app::build(options);
        let mut target =
            Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
        target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let image = app.world_mut().resource_mut::<Assets<Image>>().add(target);
        app.insert_resource(Offscreen {
            image: image.clone(),
        });
        app.init_resource::<Cursor>()
            .add_systems(
                PreUpdate,
                (place_cursor, aim_ui_at_window)
                    .chain()
                    .before(UiSystems::Focus),
            )
            .add_systems(PreUpdate, aim_ui_at_image.after(UiSystems::Focus))
            .add_systems(PreUpdate, keep_safe.run_if(resource_exists::<Safe>))
            .add_systems(
                PreUpdate,
                drive.after(input::read).run_if(resource_exists::<Driven>),
            )
            .add_systems(PostStartup, draw_into_image);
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

    /// Lets everything arrive in real time without running the clock out.
    fn load(&mut self) {
        self.step_by(Duration::from_millis(1));
        while self.waits() {
            std::thread::sleep(Duration::from_millis(10));
            self.app.update();
        }
        self.step_by(Duration::from_secs_f32(1.0 / STEPS));
    }

    /// Shuts the door to the title or the chapter, with half of what it needs still on the
    /// way for ever, or lets everything arrive.
    fn shut_door(&mut self, before: Option<Bound>) {
        let world = self.app.world_mut();
        let mut needed = world.resource_mut::<Needed>();
        let Needed { title, chapter } = &mut *needed;
        let never = NEVER.untyped();
        for list in [title, chapter] {
            list.retain(|one| *one != never);
            if before.is_some() {
                list.extend(vec![never.clone(); list.len()]);
            }
        }
        match before {
            Some(Bound::Title) => {
                world.insert_resource(Bound::Title);
                let mut next = world.resource_mut::<NextState<GameState>>();
                next.set(GameState::Loading);
            }
            Some(Bound::Chapter) => enter_chapter(world),
            None => self.load(),
        }
        self.app.update();
    }

    /// The door is shut, the curtain is down, or somebody has no figure yet.
    fn waits(&mut self) -> bool {
        let world = self.app.world_mut();
        let mut bare = world.query_filtered::<(), (With<Looks>, Without<Rig>)>();
        *world.resource::<State<GameState>>().get() == GameState::Loading
            || world.contains_resource::<Curtain>()
            || bare.iter(world).next().is_some()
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

    /// Lets a simulated player play on, films one of `every` steps and tells how the story
    /// goes. Between two pictures nothing is drawn, so that long plays take little time; the
    /// lamps need some frames until they shine again.
    fn watch(&mut self, person: Person, name: &str, seconds: f32, every: u32) {
        const WARM: u32 = 14;
        let folder = self.out.join(name);
        std::fs::create_dir_all(&folder).expect("frame directory");
        let mut player: Option<Player> = None;
        let mut told = None;
        for step in 0..(seconds * STEPS).round() as u32 {
            if self.waits() {
                self.draw(true);
                self.load();
            }
            let world = self.app.world_mut();
            let mut heroes = world.query_filtered::<(Entity, &Growth), With<Hero>>();
            let Ok((hero, growth)) = heroes.single(world) else {
                self.app.update();
                continue;
            };
            let level = growth.level;
            let page = *world.resource::<State<Page>>().get();
            let story = world.resource::<Journey>().step;
            let now = (world.resource::<ActiveChapter>().0, story, level, page);
            if told.replace(now) != Some(now) {
                let time = step / STEPS as u32;
                println!("{:3}:{:02} {now:?}", time / 60, time % 60);
            }
            let last = page == Page::End;
            let player = player.get_or_insert_with(|| {
                let taste = Taste::by(&mut Dice::new(1));
                Player::in_place_of(world, hero, person, taste, 1)
            });
            player.act(world, hero);
            let intent = world.resource::<Intent>().clone();
            world.insert_resource(Driven(intent));
            let phase = step % every;
            self.draw(last || phase + WARM >= every || phase == 0);
            if last || phase == 0 {
                self.save_frame(folder.join(format!("{:05}.jpg", step / every)));
            }
            self.app.update();
            if last {
                break;
            }
        }
        let mut last = None;
        for snag in player.iter().flat_map(|player| &player.snags) {
            if last.replace(snag.at.as_ivec2()) != Some(snag.at.as_ivec2()) {
                println!("stuck at {:.0} s, {}: {}", snag.time, snag.at, snag.what);
            }
        }
        self.draw(true);
        self.app.world_mut().remove_resource::<Driven>();
    }

    fn draw(&mut self, active: bool) {
        let world = self.app.world_mut();
        let mut cameras = world.query::<&mut Camera>();
        for mut camera in cameras.iter_mut(world) {
            camera.is_active = active;
        }
    }

    /// Runs on until the last picture has come back from the graphics card.
    fn settle(&mut self) {
        for _ in 0..2_000 {
            self.app.update();
            let world = self.app.world_mut();
            if world.query::<&Screenshot>().iter(world).next().is_none() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the last pictures never came back");
    }

    /// Milliseconds for each frame: all of it, and the part before the graphics card has the word.
    fn measure(&mut self, seconds: f32) {
        let device = self.app.world().resource::<RenderDevice>().clone();
        let frames = (0..(seconds * STEPS).round() as u32).map(|_| {
            let begin = Instant::now();
            self.app.update();
            let own = begin.elapsed();
            device
                .poll(PollType::wait_indefinitely())
                .expect("the graphics card answers");
            [begin.elapsed(), own].map(|time| time.as_secs_f32() * 1e3)
        });
        let (mut whole, mut own): (Vec<f32>, Vec<f32>) = frames.map(|[a, b]| (a, b)).unzip();
        for (name, times) in [("frame", &mut whole), ("processor", &mut own)] {
            times.sort_by(f32::total_cmp);
            let at = |share: f32| times[(times.len() as f32 * share) as usize];
            println!(
                "{name}: middle {:.1} ms, 95 of 100 below {:.1} ms, longest {:.1} ms",
                at(0.5),
                at(0.95),
                times[times.len() - 1]
            );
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
            Command::Bench(seconds) => self.measure(seconds),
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
            Command::Watch {
                person,
                name,
                seconds,
                every,
            } => self.watch(person, &name, seconds, every),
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
            Command::Over(words) => {
                let at = ui::find(self.app.world_mut(), &words);
                let at = at.unwrap_or_else(|| panic!("nothing says {words}"));
                self.app.insert_resource(Cursor::Screen(at));
            }
            Command::Press(words) => {
                self.run(Command::Over(words));
                self.run(Command::Click(MouseButton::Left));
            }
            Command::Aim(target) => {
                let height = self.app.world().resource::<Ground>().height(target);
                self.app
                    .insert_resource(Cursor::Ground(Vec3::new(target.x, height, target.y)));
            }
            Command::Touch {
                phase,
                position,
                id,
            } => self.touch(phase, position, id),
            Command::Door(before) => self.shut_door(before),
            Command::World(change) => {
                change.apply(self.app.world_mut());
                self.app.update();
                self.load();
            }
        }
    }
}

fn place_cursor(
    cursor: Res<Cursor>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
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
    };
    window.set_cursor_position(position);
}

/// Bevy's interface focus only follows the cursor of cameras that draw to a window.
fn aim_ui_at_window(mut targets: Query<&mut RenderTarget, With<Camera3d>>) {
    for mut target in &mut targets {
        *target.bypass_change_detection() = RenderTarget::default();
    }
}

/// The game's camera fills the picture instead of a window.
fn draw_into_image(
    mut commands: Commands,
    offscreen: Res<Offscreen>,
    camera: Single<Entity, With<Camera3d>>,
) {
    commands.entity(*camera).insert((
        bevy::camera::RenderTarget::from(offscreen.image.clone()),
        bevy::camera::ShadowLodOrigin,
    ));
}

fn aim_ui_at_image(
    offscreen: Res<Offscreen>,
    mut targets: Query<&mut RenderTarget, With<Camera3d>>,
) {
    for mut target in &mut targets {
        *target.bypass_change_detection() = offscreen.image.clone().into();
    }
}
