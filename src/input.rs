//! What the player wants, whatever device it comes from.

use crate::GameState;
use crate::world::{Ground, from_screen};
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// What every key does. The interface takes the letters for its signs from here.
pub mod key {
    use bevy::prelude::KeyCode;

    pub const SKILLS: [KeyCode; 3] = [KeyCode::KeyQ, KeyCode::KeyE, KeyCode::KeyR];
    pub const GREAT: KeyCode = KeyCode::KeyC;
    pub const EVADE: KeyCode = KeyCode::ShiftLeft;
    pub const FLASK: KeyCode = KeyCode::KeyF;
    pub const HOME: KeyCode = KeyCode::KeyT;
    pub const USE: KeyCode = KeyCode::Space;
    pub const HERO: KeyCode = KeyCode::KeyI;
    pub const LEARN: KeyCode = KeyCode::KeyK;
    pub const JOURNAL: KeyCode = KeyCode::KeyJ;
    pub const MAP: KeyCode = KeyCode::KeyM;
    pub const BACK: KeyCode = KeyCode::Escape;
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Intent>()
            .init_resource::<PointerTaken>()
            .add_systems(PreUpdate, read.after(bevy::input::InputSystems))
            .add_systems(OnExit(GameState::Playing), forget);
    }
}

/// A button: just pressed, or still down. One that was let go again before the frame began
/// is down for this frame: where the picture is slow, a short press falls between two.
#[derive(Default, Debug, Clone, Copy)]
pub struct Press {
    pub new: bool,
    pub held: bool,
}

impl Press {
    /// Pressed and let go at once.
    pub const TAP: Self = Self {
        new: true,
        held: true,
    };

    fn new(new: bool, down: bool) -> Self {
        Self {
            new,
            held: new || down,
        }
    }

    fn of<T: Copy + Eq + std::hash::Hash + Send + Sync + 'static>(
        input: &ButtonInput<T>,
        key: T,
    ) -> Self {
        Self::new(input.just_pressed(key), input.pressed(key))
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
    /// The main button is a finger that has tapped on the world.
    pub tap: bool,
    /// Strikes on the spot, wherever the pointer is.
    pub strike: Press,
    pub skills: [Press; 3],
    pub ultimate: Press,
    /// Notches of the wheel; above zero brings the eye closer.
    pub zoom: f32,
    pub evade: bool,
    pub potion: bool,
    pub interact: bool,
}

/// The pointer is over the interface: it does not steer the hero.
#[derive(Resource, Default)]
pub struct PointerTaken(pub bool);

fn forget(mut intent: ResMut<Intent>) {
    *intent = Intent::default();
}

pub fn read(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    pads: Query<&Gamepad>,
    taken: Res<PointerTaken>,
    windows: Query<&Window, With<PrimaryWindow>>,
    sight: Sight,
    mut intent: ResMut<Intent>,
) {
    let down = |pair: [KeyCode; 2]| pair.into_iter().any(|key| Press::of(&keys, key).held);
    let axis = |less, more| down(more) as i32 as f32 - down(less) as i32 as f32;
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
    let press = |key| Press::of(&keys, key);
    let notch = match wheel.unit {
        MouseScrollUnit::Line => 1.0,
        MouseScrollUnit::Pixel => MouseScrollUnit::SCROLL_UNIT_CONVERSION_FACTOR,
    };
    let pointer = windows.single().ok().and_then(Window::cursor_position);
    let (ray, aim) = pointer.map_or((None, None), |at| sight.through(at));
    *intent = Intent {
        walk: world.clamp_length_max(1.0),
        ray,
        aim,
        zoom: if taken.0 { 0.0 } else { wheel.delta.y / notch },
        main: mouse(MouseButton::Left),
        tap: false,
        strike: mouse(MouseButton::Right).or(pad.strike),
        skills: std::array::from_fn(|i| press(key::SKILLS[i]).or(pad.skills[i])),
        ultimate: press(key::GREAT).or(pad.ultimate),
        evade: press(key::EVADE).new || pad.evade,
        potion: press(key::FLASK).new || pad.potion,
        interact: press(key::USE).new || pad.interact,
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
    interact: bool,
}

impl PadWish {
    fn add(&mut self, pad: &Gamepad) {
        let stick = pad.left_stick();
        if stick.length() > 0.22 {
            self.stick += stick;
        }
        let press = |button| Press::new(pad.just_pressed(button), pad.pressed(button));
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
        self.interact |= pad.just_pressed(GamepadButton::South);
    }
}

/// What lies behind a point of the window.
#[derive(SystemParam)]
pub struct Sight<'w, 's> {
    ground: Res<'w, Ground>,
    cameras: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Camera3d>>,
}

impl Sight<'_, '_> {
    /// The line from the eye through the point, and where it meets the ground.
    pub fn through(&self, point: Vec2) -> (Option<Ray3d>, Option<Vec3>) {
        let eye = self.cameras.single().ok();
        let ray = eye.and_then(|(camera, eye)| camera.viewport_to_world(eye, point).ok());
        (ray, ray.and_then(|ray| on_ground(&self.ground, ray)))
    }
}

/// Where a line from above first meets the ground: down it in small steps, and then the last of
/// them ever more closely. What lies behind a slope is not seen. An eye that stands in a hill
/// sees what lies beyond it.
pub fn on_ground(ground: &Ground, ray: Ray3d) -> Option<Vec3> {
    /// Metres down at every step, and how many there are.
    const DOWN: f32 = 0.2;
    const STEPS: usize = 600;
    let step = DOWN / -ray.direction.y;
    if !(0.0..DOWN * 20.0).contains(&step) {
        return None;
    }
    let above = |far: f32| {
        let point = ray.get_point(far);
        point.y > ground.height(point.xz())
    };
    let steps = (0..STEPS).map(|i| step * i as f32);
    let mut far = steps
        .skip_while(|far| !above(*far))
        .find(|far| !above(*far))?;
    let mut half = step / 2.0;
    for _ in 0..8 {
        far += if above(far) { half } else { -half };
        half /= 2.0;
    }
    let point = ray.get_point(far);
    Some(point.with_y(ground.height(point.xz())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::ButtonState::{Pressed, Released};
    use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
    use bevy::input::gamepad::{RawGamepadButtonChangedEvent, RawGamepadEvent};
    use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
    use bevy::input::mouse::MouseButtonInput;
    use bevy::state::app::StatesPlugin;

    /// What was wanted in a frame between whose beginning and end all of it happened, and in the
    /// one after it.
    fn wanted(app: &mut App) -> [Intent; 2] {
        [(); 2].map(|()| {
            app.update();
            app.world().resource::<Intent>().clone()
        })
    }

    #[test]
    fn a_press_that_is_shorter_than_a_frame_counts() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, bevy::input::InputPlugin))
            .init_state::<GameState>()
            .init_resource::<Ground>()
            .add_plugins(InputPlugin);
        let window = app.world_mut().spawn((Window::default(), PrimaryWindow));
        let window = window.id();
        type Sign = fn(&Intent) -> bool;

        let keys: [(KeyCode, Sign); 9] = [
            (key::SKILLS[0], |own| {
                own.skills[0].new && own.skills[0].held
            }),
            (key::SKILLS[1], |own| {
                own.skills[1].new && own.skills[1].held
            }),
            (key::SKILLS[2], |own| {
                own.skills[2].new && own.skills[2].held
            }),
            (key::GREAT, |own| own.ultimate.new && own.ultimate.held),
            (key::EVADE, |own| own.evade),
            (key::FLASK, |own| own.potion),
            (key::USE, |own| own.interact),
            (KeyCode::KeyW, |own| own.walk != Vec2::ZERO),
            (KeyCode::ArrowLeft, |own| own.walk != Vec2::ZERO),
        ];
        for (key_code, sign) in keys {
            for state in [Pressed, Released] {
                app.world_mut().write_message(KeyboardInput {
                    key_code,
                    logical_key: Key::Unidentified(NativeKey::Unidentified),
                    state,
                    text: None,
                    repeat: false,
                    window,
                });
            }
            assert_eq!(wanted(&mut app).each_ref().map(sign), [true, false]);
        }

        let buttons: [(MouseButton, Sign); 2] = [
            (MouseButton::Left, |own| own.main.new && own.main.held),
            (MouseButton::Right, |own| own.strike.new && own.strike.held),
        ];
        for (button, sign) in buttons {
            for state in [Pressed, Released] {
                app.world_mut().write_message(MouseButtonInput {
                    button,
                    state,
                    window,
                });
            }
            assert_eq!(wanted(&mut app).each_ref().map(sign), [true, false]);
        }

        let pad = app.world_mut().spawn_empty().id();
        let there = GamepadConnection::Connected {
            name: String::new(),
            vendor_id: None,
            product_id: None,
        };
        app.world_mut()
            .write_message(GamepadConnectionEvent::new(pad, there));
        app.update();
        let buttons: [(GamepadButton, Sign); 4] = [
            (GamepadButton::West, |own| own.strike.new && own.strike.held),
            (GamepadButton::North, |own| own.skills[0].new),
            (GamepadButton::East, |own| own.evade),
            (GamepadButton::South, |own| own.interact),
        ];
        for (button, sign) in buttons {
            for value in [1.0, 0.0] {
                let event = RawGamepadButtonChangedEvent::new(pad, button, value);
                app.world_mut()
                    .write_message(RawGamepadEvent::Button(event));
            }
            assert_eq!(wanted(&mut app).each_ref().map(sign), [true, false]);
        }
    }
}
