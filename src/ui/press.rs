//! The pointer and the fingers: what lies under them, what is pressed, what is held.
//! One way for both, so that nothing works with a mouse and not with a hand.

use super::look::{Form, GOLD, Look};
use super::paint::Feed;
use super::tip::Tip;
use crate::Page;
use crate::hero::ClassId;
use crate::input::PointerTaken;
use crate::lang::{L, Lang};
use crate::settings::Quality;
use crate::sound::Cue;
use crate::wish::Wish;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::{
    CalculatedClip, ComputedNode, ComputedStackIndex, IgnoreScroll, OverflowAxis,
    UiGlobalTransform, UiSystems,
};
use bevy::window::PrimaryWindow;

/// Seconds after which a finger that rests asks for words.
const REST: f32 = 0.42;
/// Pixels a finger may wander and still mean the thing it touched.
const WANDER: f32 = 14.0;
/// Seconds between two sounds of the pointer coming onto something.
const HUSH: f32 = 0.06;

pub fn plugin(app: &mut App) {
    app.init_resource::<Under>()
        .add_message::<Pressed>()
        .add_systems(
            PreUpdate,
            point
                .after(bevy::input::InputSystems)
                .before(crate::input::read),
        )
        .add_systems(Update, (respond, scroll))
        .add_systems(
            PostUpdate,
            (keep_in_reach, tell_more).chain().after(UiSystems::Layout),
        );
}

/// What pressing something does.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(Mood)]
pub enum Act {
    Wish(Wish),
    /// Opens a page, or closes the one that is open.
    Page(Page),
    /// One step back: closes what lies on top.
    Back,
    /// Looks at something on a page without changing the game.
    Pick(Pick),
    /// Asks first.
    Ask(Box<Act>, L),
    Set(Choice),
    /// The front page or one that lies on it.
    Front(Front),
    /// Uses what is near.
    Use,
    /// Goes on with what is being said.
    Skip,
    Quit,
}

impl Act {
    /// Something that is moved, not pressed.
    pub fn slides(&self) -> bool {
        matches!(
            self,
            Self::Set(Choice::All | Choice::Effects | Choice::Music | Choice::Shaking)
        )
    }
}

/// What is looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pick {
    Nothing,
    Bag(usize),
    Worn(crate::loot::Place),
    Offer(usize),
    Skill(usize),
    Talent(usize, usize),
    Leaf(usize),
    Class(ClassId),
    /// Which half of a page is shown where there is no room for both.
    Side(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    Title,
    Classes,
    Options,
    /// Whose work is in the game.
    Credits,
}

/// Something in the options.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Lang(Lang),
    Quality(Quality),
    Numbers(bool),
    /// Sliders: what is set follows from where they are pressed.
    All,
    Effects,
    Music,
    Shaking,
}

/// What the right button does to the same thing.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Second(pub Act);

/// It answers with a refusal.
#[derive(Component)]
pub struct Off;

/// Takes the pointer from the world and does nothing with it.
#[derive(Component)]
pub struct Stops;

/// How something feels the pointer.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    pub over: bool,
    pub down: bool,
    /// 0 to 1, follows `over` softly.
    pub glow: f32,
}

/// The pieces of bronze something shows, by its mood; it sits on a child of what is pressed.
#[derive(Component, Clone, Copy)]
pub struct Faces {
    pub idle: f32,
    pub over: f32,
    pub down: f32,
}

/// A child whose light follows the pointer: which number of its `Feed`, from where to where.
#[derive(Component, Clone, Copy)]
pub struct Glows {
    pub number: usize,
    pub from: f32,
    pub to: f32,
}

/// Letters whose colour follows the pointer.
#[derive(Component, Clone, Copy)]
pub struct Warms {
    pub from: Color,
    pub to: Color,
}

/// Something was pressed and let go.
#[derive(Message, Clone, Debug)]
pub struct Pressed {
    pub act: Act,
    /// Where on it, from 0 to 1.
    pub at: Vec2,
    /// It is a slider that is still held.
    pub held: bool,
}

/// What lies under the pointer now.
#[derive(Resource, Default, Debug)]
pub struct Under {
    pub node: Option<Entity>,
    /// For how long.
    pub since: f32,
    /// It came there by itself: the mouse has not moved.
    pub unasked: bool,
    /// The mouse or a finger has moved since a key was pressed (`super::cursor`): else
    /// what the mouse rests on is not meant.
    pub leads: bool,
    /// Where the mouse was last.
    mouse: Option<Vec2>,
    /// The mouse went down on it.
    pub pressed: Option<Entity>,
    /// A finger rests on something and wants to know what it is.
    pub resting: Option<Entity>,
    finger: Option<Finger>,
    /// Seconds since the pointer was last heard.
    heard: f32,
    /// The mouse went down on the world: until it is let go, it belongs to the world.
    world: bool,
}

#[derive(Debug)]
struct Finger {
    id: u64,
    from: Vec2,
    at: Vec2,
    age: f32,
    node: Option<Entity>,
    /// It wandered: it moves a list and presses nothing.
    drags: bool,
}

type Touchable = Or<(With<Act>, With<Tip>, With<Stops>, With<Scrolls>)>;
type Lying = (
    Entity,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static ComputedStackIndex,
    &'static InheritedVisibility,
    Option<&'static CalculatedClip>,
);

/// The topmost of those that hold the point.
fn topmost<'a>(
    point: Vec2,
    nodes: impl Iterator<
        Item = (
            Entity,
            &'a ComputedNode,
            &'a UiGlobalTransform,
            &'a ComputedStackIndex,
            &'a InheritedVisibility,
            Option<&'a CalculatedClip>,
        ),
    >,
) -> Option<Entity> {
    nodes
        .filter(|(_, node, place, _, visible, clip)| {
            visible.get()
                && clip.is_none_or(|clip| clip.clip.contains(point))
                && node.contains_point(**place, point)
        })
        .max_by_key(|(_, _, _, stack, _, _)| stack.0)
        .map(|(entity, ..)| entity)
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct Things<'w, 's> {
    lying: Query<'w, 's, Lying, Touchable>,
    acts: Query<'w, 's, (&'static Act, Option<&'static Second>, Has<Off>)>,
    pub moods: Query<'w, 's, &'static mut Mood>,
}

/// Something that can be pressed, and the room it takes in the window.
pub struct Spot {
    pub node: Entity,
    pub act: Act,
    pub room: Rect,
}

impl Things<'_, '_> {
    fn at(&self, point: Vec2) -> Option<Entity> {
        topmost(point, self.lying.iter())
    }

    /// Everything that can be pressed now and that nothing covers, line by line.
    pub fn spots(&self) -> Vec<Spot> {
        let mut spots: Vec<_> = self
            .lying
            .iter()
            .filter_map(|(node, size, place, ..)| {
                let (act, _, off) = self.acts.get(node).ok()?;
                let middle = place.translation;
                let free = !off && self.at(middle) == Some(node);
                free.then(|| Spot {
                    node,
                    act: act.clone(),
                    room: Rect::from_center_size(middle, size.size),
                })
            })
            .collect();
        let line = |spot: &Spot| {
            (
                spot.room.min.y.round() as i32,
                spot.room.min.x.round() as i32,
            )
        };
        spots.sort_by_key(line);
        spots
    }

    fn share(&self, node: Entity, point: Vec2) -> Vec2 {
        self.lying
            .get(node)
            .ok()
            .and_then(|(_, size, place, ..)| size.normalize_point(*place, point))
            .map_or(Vec2::splat(0.5), |at| {
                (at + 0.5).clamp(Vec2::ZERO, Vec2::ONE)
            })
    }
}

fn point(
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut things: Things,
    mut under: ResMut<Under>,
    mut taken: ResMut<PointerTaken>,
    mut pressed: MessageWriter<Pressed>,
    mut cues: MessageWriter<Cue>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let density = window.scale_factor();
    let mouse = window.cursor_position().map(|at| at * density);
    let pressing = buttons.get_just_pressed().next().is_some() || touches.any_just_pressed();
    under.leads |= pressing || under.mouse != mouse;
    let over = mouse.filter(|_| under.leads).and_then(|at| things.at(at));

    // The mouse.
    if buttons.any_just_pressed([MouseButton::Left, MouseButton::Right]) {
        under.pressed = over;
        under.world = over.is_none();
    }
    if !buttons.any_pressed([MouseButton::Left, MouseButton::Right]) {
        under.world = false;
    }
    for (button, second) in [(MouseButton::Left, false), (MouseButton::Right, true)] {
        if buttons.just_released(button)
            && let (Some(node), Some(at)) = (over, mouse)
            && under.pressed == over
        {
            send(node, at, second, &things, &mut pressed, &mut cues);
        }
    }
    if buttons.any_just_released([MouseButton::Left, MouseButton::Right]) {
        under.pressed = None;
    }

    // The first finger that comes onto something is the one that counts.
    under.resting = None;
    if under.finger.is_none()
        && let Some(touch) = touches
            .iter_just_pressed()
            .find(|touch| things.at(touch.position() * density).is_some())
    {
        under.finger = Some(Finger {
            id: touch.id(),
            from: touch.position(),
            at: touch.position(),
            // It may have come at the very end of this frame.
            age: -time.delta_secs(),
            node: things.at(touch.position() * density),
            drags: false,
        });
    }
    let mut touched = None;
    if let Some(finger) = &mut under.finger {
        // And have gone at the very beginning: a tap in slow frames is no rest.
        let rested = finger.age >= REST;
        finger.age += time.delta_secs();
        if let Some(touch) = touches.get_pressed(finger.id) {
            finger.at = touch.position();
        }
        finger.drags |= finger.at.distance(finger.from) > WANDER;
        touched = finger.node.filter(|_| !finger.drags);
        let (id, age, at) = (finger.id, finger.age, finger.from);
        if touches.just_released(id) {
            if let (Some(node), false) = (touched, rested) {
                send(node, at * density, false, &things, &mut pressed, &mut cues);
            }
            under.finger = None;
        } else if touches.get_pressed(id).is_none() {
            under.finger = None;
        } else if age >= REST {
            under.resting = touched;
        }
    }

    // What slides follows the pointer for as long as it is held.
    let finger = under
        .finger
        .as_ref()
        .and_then(|finger| Some((finger.node?, finger.at * density)));
    if let Some((node, at)) = under.pressed.zip(mouse).or(finger)
        && let Ok((act, ..)) = things.acts.get(node)
        && act.slides()
    {
        pressed.write(Pressed {
            act: act.clone(),
            at: things.share(node, at),
            held: true,
        });
    }

    let now = touched.or(over);
    if under.mouse != mouse {
        under.mouse = mouse;
        under.unasked = false;
    } else if under.node != now {
        under.unasked = true;
    }
    under.heard += time.delta_secs();
    if under.node == now {
        under.since += time.delta_secs();
    } else {
        if let Some(old) = under.node
            && let Ok(mut mood) = things.moods.get_mut(old)
        {
            mood.over = false;
            mood.down = false;
        }
        if now.is_some_and(|node| things.acts.contains(node))
            && touched.is_none()
            && under.heard >= HUSH
        {
            cues.write(Cue::say("ui_move"));
            under.heard = 0.0;
        }
        under.node = now;
        under.since = 0.0;
    }
    if let Some(node) = now
        && let Ok(mut mood) = things.moods.get_mut(node)
    {
        let down = touched.is_some() || under.pressed == Some(node);
        if !mood.over || mood.down != down {
            mood.over = true;
            mood.down = down;
        }
    }
    let ours = over.is_some() && !under.world;
    if taken.0 != ours {
        taken.0 = ours;
    }
}

fn send(
    node: Entity,
    at: Vec2,
    second: bool,
    things: &Things,
    pressed: &mut MessageWriter<Pressed>,
    cues: &mut MessageWriter<Cue>,
) {
    let Ok((act, other, off)) = things.acts.get(node) else {
        return;
    };
    let act = match (second, other) {
        (false, _) => act.clone(),
        (true, Some(other)) => other.0.clone(),
        (true, None) => return,
    };
    if off {
        cues.write(Cue::say("ui_no"));
        return;
    }
    let at = things.share(node, at);
    pressed.write(Pressed {
        act,
        at,
        held: false,
    });
}

/// Bronze and light follow the pointer.
fn respond(
    time: Res<Time<Real>>,
    mut moods: Query<(&mut Mood, Option<&Children>, Has<Off>)>,
    mut faces: Query<(&mut Feed, Option<&Faces>, Option<&Glows>)>,
    mut letters: Query<(&mut TextColor, &Warms)>,
) {
    let step = 1.0 - (-time.delta_secs() * 22.0).exp();
    for (mut mood, children, off) in &mut moods {
        let goal = if mood.over && !off { 1.0 } else { 0.0 };
        let far = (mood.glow - goal).abs();
        if far < 0.001 && !mood.is_changed() {
            continue;
        }
        // The light alone wakes nobody.
        let mood = mood.bypass_change_detection();
        mood.glow = if far < 0.01 {
            goal
        } else {
            mood.glow + (goal - mood.glow) * step
        };
        for child in children.into_iter().flatten() {
            if let Ok((mut colour, warms)) = letters.get_mut(*child) {
                colour.0 = warms.from.mix(&warms.to, mood.glow);
            }
            let Ok((mut feed, faces, glows)) = faces.get_mut(*child) else {
                continue;
            };
            if let Some(faces) = faces
                && !off
            {
                feed.0[1] = if mood.down {
                    faces.down
                } else if mood.over {
                    faces.over
                } else {
                    faces.idle
                };
            }
            if let Some(glows) = glows {
                feed.0[glows.number] = glows.from + (glows.to - glows.from) * mood.glow;
            }
        }
    }
}

/// A list longer than its place: the wheel and a finger move it.
#[derive(Component, Default)]
#[require(ScrollPosition)]
pub struct Scrolls {
    /// Pixels of the design per second it still glides.
    glide: f32,
}

pub fn list() -> (Node, Scrolls) {
    let node = Node {
        overflow: Overflow {
            x: OverflowAxis::Clip,
            y: OverflowAxis::Scroll,
        },
        flex_direction: FlexDirection::Column,
        ..default()
    };
    (node, Scrolls::default())
}

fn scroll(
    time: Res<Time<Real>>,
    form: Res<Form>,
    wheel: Res<AccumulatedMouseScroll>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    under: Res<Under>,
    mut lists: Query<(
        &mut Scrolls,
        &mut ScrollPosition,
        &ComputedNode,
        &UiGlobalTransform,
        &InheritedVisibility,
    )>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let density = window.scale_factor();
    let step = time.delta_secs();
    let notch = match wheel.unit {
        MouseScrollUnit::Line => 64.0,
        MouseScrollUnit::Pixel => 1.0 / form.scale,
    };
    let finger = under.finger.as_ref().filter(|finger| finger.drags);
    for (mut list, mut place, node, at, visible) in &mut lists {
        if !visible.get() {
            continue;
        }
        let holds = |point: Vec2| node.contains_point(*at, point * density);
        let mut by = 0.0;
        if wheel.delta.y != 0.0 && window.cursor_position().is_some_and(holds) {
            by -= wheel.delta.y * notch;
        }
        if let Some(finger) = finger
            && holds(finger.from)
            && let Some(touch) = touches.get_pressed(finger.id)
        {
            let moved = -touch.delta().y / form.scale;
            by += moved;
            if step > 0.0 {
                list.glide = list.glide * 0.5 + moved / step * 0.5;
            }
        } else if list.glide.abs() > 4.0 {
            by += list.glide * step;
            list.glide *= (-step * 5.0).exp();
        }
        if by != 0.0 {
            place.y += by;
        }
    }
}

/// A list never runs past its ends.
fn keep_in_reach(mut lists: Query<(&mut ScrollPosition, &ComputedNode), With<Scrolls>>) {
    for (mut place, node) in &mut lists {
        let room = (node.content_size - node.size).max(Vec2::ZERO) * node.inverse_scale_factor;
        let good = place.y.clamp(0.0, room.y);
        if place.y != good {
            place.y = good;
        }
    }
}

/// The end of a list where it goes on: what stands there fades into the night, and a small
/// arrow shows the way.
#[derive(Component, Clone, Copy)]
pub struct More {
    pub below: bool,
}

/// Both ends of a list, for its children.
pub fn more(look: &Look) -> impl Bundle {
    let end = |below: bool| {
        const NIGHT: Color = Color::srgba(0.006, 0.007, 0.012, 1.0);
        const HIGH: f32 = 34.0;
        let falls = vec![
            ColorStop::percent(NIGHT.with_alpha(0.0), 0.0),
            ColorStop::percent(NIGHT.with_alpha(0.9), 72.0),
        ];
        let (top, bottom, fade) = if below {
            (Val::Auto, Val::ZERO, LinearGradient::to_bottom(falls))
        } else {
            (Val::ZERO, Val::Auto, LinearGradient::to_top(falls))
        };
        (
            More { below },
            IgnoreScroll(BVec2::TRUE),
            ZIndex(1),
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: Val::ZERO,
                right: Val::ZERO,
                top,
                bottom,
                height: Val::Px(HIGH),
                align_items: if below {
                    AlignItems::End
                } else {
                    AlignItems::Start
                },
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundGradient::from(fade),
            children![(
                look.sign("arrow", 13.0, GOLD),
                UiTransform::from_rotation(if below { Rot2::PI } else { Rot2::IDENTITY }),
            )],
        )
    };
    children![end(false), end(true)]
}

/// Only what is written and drawn counts, not the light around bronze that lies outside of it.
fn tell_more(
    lists: Query<(&ComputedNode, &UiGlobalTransform, &Children), With<Scrolls>>,
    parts: Query<(&ComputedNode, &UiGlobalTransform), Without<More>>,
    mut ends: Query<(&More, &mut Visibility)>,
) {
    for (node, at, children) in &lists {
        let reach = |node: &ComputedNode, at: &UiGlobalTransform| {
            let half = node.size.y / 2.0;
            (at.translation.y - half, at.translation.y + half)
        };
        let (top, bottom) = reach(node, at);
        let parts = children.iter().filter_map(|child| parts.get(child).ok());
        let (first, last) = parts
            .map(|(node, at)| reach(node, at))
            .fold((top, bottom), |(first, last), (from, to)| {
                (first.min(from), last.max(to))
            });
        for child in children {
            let Ok((more, mut seen)) = ends.get_mut(*child) else {
                continue;
            };
            let left = if more.below {
                last - bottom
            } else {
                top - first
            };
            seen.set_if_neq(if left * node.inverse_scale_factor > 4.0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

/// Where something that can be pressed or explained lies in the window: found by the words on
/// it, the words about it, or by what it does (`Bag(3`, `Skill(1`).
#[cfg(feature = "harness")]
pub fn find(world: &mut World, words: &str) -> Option<Vec2> {
    let mut all = world.query_filtered::<(
        Entity,
        &ComputedNode,
        &UiGlobalTransform,
        &ComputedStackIndex,
        &InheritedVisibility,
        Option<&Tip>,
        Option<&Act>,
    ), Or<(With<Act>, With<Tip>)>>();
    let mut found = Vec::new();
    for (entity, node, place, stack, visible, tip, act) in all.iter(world) {
        if visible.get() && node.size.min_element() > 0.0 {
            let mut about = vec![format!("{tip:?}"), format!("{act:?}")];
            if let Some(Tip::Words(words, _)) = tip {
                about.push(words.get().to_string());
            }
            let at = place.translation * node.inverse_scale_factor;
            found.push((entity, at, stack.0, about));
        }
    }
    let mut best: Option<(bool, u32, Vec2)> = None;
    for (entity, at, stack, mut texts) in found {
        let mut open = vec![entity];
        while let Some(entity) = open.pop() {
            if let Some(text) = world.get::<Text>(entity) {
                texts.push(text.0.clone());
            }
            if let Some(children) = world.get::<Children>(entity) {
                open.extend(children.iter());
            }
        }
        if !texts.iter().any(|text| text.contains(words)) {
            continue;
        }
        let whole = texts.iter().any(|text| text == words);
        if best.is_none_or(|(was, high, _)| (whole, stack) > (was, high)) {
            best = Some((whole, stack, at));
        }
    }
    let scale = world.resource::<UiScale>().0;
    best.map(|(_, _, at)| at * scale)
}

/// What is engraved on a key.
pub const fn key_name(key: KeyCode) -> &'static str {
    match key {
        KeyCode::KeyC => "C",
        KeyCode::KeyE => "E",
        KeyCode::KeyF => "F",
        KeyCode::KeyI => "I",
        KeyCode::KeyJ => "J",
        KeyCode::KeyK => "K",
        KeyCode::KeyM => "M",
        KeyCode::KeyQ => "Q",
        KeyCode::KeyR => "R",
        KeyCode::KeyT => "T",
        KeyCode::Space => "Space",
        KeyCode::ShiftLeft => "Shift",
        KeyCode::Escape => "Esc",
        _ => panic!("a key without a name"),
    }
}
