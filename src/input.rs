//! What the player wants, whatever device it comes from.

use crate::GameState;
use crate::hero::Hero;
use crate::world::{Ground, from_screen};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Intent>()
            .init_resource::<PointerTaken>()
            .add_systems(PreUpdate, read.after(bevy::input::InputSystems))
            .add_systems(OnExit(GameState::Playing), forget);
    }
}

/// A button: just pressed, or still down.
#[derive(Default, Debug, Clone, Copy)]
pub struct Press {
    pub new: bool,
    pub held: bool,
}

impl Press {
    fn of<T: Copy + Eq + std::hash::Hash + Send + Sync + 'static>(
        input: &ButtonInput<T>,
        key: T,
    ) -> Self {
        Self {
            new: input.just_pressed(key),
            held: input.pressed(key),
        }
    }

    fn or(self, other: Self) -> Self {
        Self {
            new: self.new || other.new,
            held: self.held || other.held,
        }
    }
}

/// The wishes of this frame.
#[derive(Resource, Default, Debug, Clone)]
pub struct Intent {
    /// Direction to walk, at most 1 long.
    pub walk: Vec2,
    /// The line from the eye through the pointer, and where it meets the ground.
    pub ray: Option<Ray3d>,
    pub aim: Option<Vec3>,
    /// The main button: strikes at enemies, walks over open ground.
    pub main: Press,
    /// Strikes on the spot, wherever the pointer is.
    pub strike: Press,
    pub skills: [Press; 3],
    pub ultimate: Press,
    /// Notches of the wheel; above zero brings the eye closer.
    pub zoom: f32,
    pub evade: bool,
    pub potion: bool,
    pub portal: bool,
    pub interact: bool,
}

/// The pointer is over the interface: it does not steer the hero.
#[derive(Resource, Default)]
pub struct PointerTaken(pub bool);

fn forget(mut intent: ResMut<Intent>) {
    *intent = Intent::default();
}

fn read(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    pads: Query<&Gamepad>,
    taken: Res<PointerTaken>,
    ground: Res<Ground>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    hero: Query<&Transform, With<Hero>>,
    mut intent: ResMut<Intent>,
) {
    let axis = |less: [KeyCode; 2], more: [KeyCode; 2]| {
        keys.any_pressed(more) as i32 as f32 - keys.any_pressed(less) as i32 as f32
    };
    let mut walk = Vec2::new(
        axis(
            [KeyCode::KeyA, KeyCode::ArrowLeft],
            [KeyCode::KeyD, KeyCode::ArrowRight],
        ),
        axis(
            [KeyCode::KeyW, KeyCode::ArrowUp],
            [KeyCode::KeyS, KeyCode::ArrowDown],
        ),
    );
    let mut pad = PadWish::default();
    for gamepad in &pads {
        pad.add(gamepad);
    }
    walk += Vec2::new(pad.stick.x, -pad.stick.y);
    let world = from_screen(Vec3::new(walk.x, 0.0, walk.y)).xz();
    let mouse = |button| {
        if taken.0 {
            Press::default()
        } else {
            Press::of(&buttons, button)
        }
    };
    let key = |key| Press::of(&keys, key);
    let notch = match wheel.unit {
        MouseScrollUnit::Line => 1.0,
        MouseScrollUnit::Pixel => MouseScrollUnit::SCROLL_UNIT_CONVERSION_FACTOR,
    };
    let ray = pointed(&windows, &cameras);
    let level = hero.single().map_or(0.0, |hero| hero.translation.y);
    *intent = Intent {
        walk: world.clamp_length_max(1.0),
        ray,
        aim: ray.and_then(|ray| on_ground(&ground, ray, level)),
        zoom: if taken.0 { 0.0 } else { wheel.delta.y / notch },
        main: mouse(MouseButton::Left),
        strike: mouse(MouseButton::Right).or(pad.strike),
        skills: [
            key(KeyCode::KeyQ).or(pad.skills[0]),
            key(KeyCode::KeyE).or(pad.skills[1]),
            key(KeyCode::KeyR).or(pad.skills[2]),
        ],
        ultimate: key(KeyCode::KeyC).or(key(KeyCode::KeyY)).or(pad.ultimate),
        evade: key(KeyCode::ShiftLeft).or(key(KeyCode::Space)).new || pad.evade,
        potion: key(KeyCode::KeyF).new || pad.potion,
        portal: key(KeyCode::KeyT).new || pad.portal,
        interact: key(KeyCode::KeyG).new || pad.interact,
    };
}

#[derive(Default)]
struct PadWish {
    stick: Vec2,
    strike: Press,
    skills: [Press; 3],
    ultimate: Press,
    evade: bool,
    potion: bool,
    portal: bool,
    interact: bool,
}

impl PadWish {
    fn add(&mut self, pad: &Gamepad) {
        let stick = pad.left_stick();
        if stick.length() > 0.22 {
            self.stick += stick;
        }
        let press = |button| Press {
            new: pad.just_pressed(button),
            held: pad.pressed(button),
        };
        self.strike = self.strike.or(press(GamepadButton::West));
        for (skill, button) in self.skills.iter_mut().zip([
            GamepadButton::North,
            GamepadButton::RightTrigger,
            GamepadButton::RightTrigger2,
        ]) {
            *skill = skill.or(press(button));
        }
        self.ultimate = self.ultimate.or(press(GamepadButton::LeftTrigger2));
        self.evade |= pad.just_pressed(GamepadButton::East);
        self.potion |= pad.just_pressed(GamepadButton::LeftTrigger);
        self.portal |= pad.just_pressed(GamepadButton::DPadUp);
        self.interact |= pad.just_pressed(GamepadButton::South);
    }
}

/// The line from the eye through the pointer.
fn pointed(
    windows: &Query<&Window, With<PrimaryWindow>>,
    cameras: &Query<(&Camera, &GlobalTransform), With<Camera3d>>,
) -> Option<Ray3d> {
    let pointer = windows.single().ok()?.cursor_position()?;
    let (camera, eye) = cameras.single().ok()?;
    camera.viewport_to_world(eye, pointer).ok()
}

/// Meets a level plane and moves the plane to the height found there, a few times.
fn on_ground(ground: &Ground, ray: Ray3d, start: f32) -> Option<Vec3> {
    let mut level = start;
    let mut point = Vec3::ZERO;
    for _ in 0..6 {
        let distance = ray.intersect_plane(Vec3::Y * level, InfinitePlane3d::new(Vec3::Y))?;
        point = ray.get_point(distance);
        level = level.lerp(ground.height(point.xz()), 0.8);
    }
    point.y = ground.height(point.xz());
    Some(point)
}
