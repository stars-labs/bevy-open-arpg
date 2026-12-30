//! For fingers: a stick under the left thumb, the strike and the skills around the right one,
//! life and power in the upper left corner. The middle belongs to the world.

use crate::Page;
use crate::hero::{Arsenal, Class, ClassId, Hero, Slot};
use crate::input::{Intent, Press, Sight};
use crate::settings::Lesson;
use crate::ui::hud::bar::{self, Flat, Learned, LevelNumber, Mark, Tells, Tide};
use crate::ui::hud::hint::Teaches;
use crate::ui::look::{BONE, Fill, Form, Ink, Look, around, row, spot};
use crate::ui::motion::Comes;
use crate::ui::paint::{Fade, Feed};
use crate::ui::press::{Act, Pressed};
use crate::ui::tip::Tip;
use crate::world::from_screen;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::window::PrimaryWindow;

pub fn plugin(app: &mut App) {
    app.init_resource::<Thumb>()
        .add_systems(
            PreUpdate,
            steer
                .after(crate::input::read)
                .run_if(in_state(crate::GameState::Playing)),
        )
        .add_systems(
            Update,
            (follow_thumb, sink, drink)
                .after(super::Shown)
                .run_if(any_with_component::<super::Hud>),
        );
}

/// What a finger on a button does.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    Strike,
    Skill(usize),
    Great,
    Evade,
    Flask,
}

/// The finger that walks: which one, where it went down and where it is, in pixels of the
/// design.
#[derive(Resource, Default)]
struct Thumb {
    finger: Option<u64>,
    from: Vec2,
    at: Vec2,
    /// It walks, or rests there: it is no finger that taps on somebody.
    leads: bool,
    /// Whether it has ever walked: until then the stick is shown faintly.
    known: bool,
}

/// A finger that went down on the world: how long ago, and whether it has moved.
struct Finger {
    id: u64,
    age: f32,
    moved: bool,
}

/// How far the thumb moves for a full run, and before it means anything.
const FULL: f32 = 46.0;
const STILL: f32 = 8.0;
/// Seconds until a finger that does not move rests on the stick, and until it is no tap any
/// more.
const RESTS: f32 = 0.14;
const TAP: f32 = 0.4;

#[derive(Component)]
pub struct Stick;

#[derive(Component)]
struct Knob;

/// Is pressed a little into the picture while a finger lies on it.
#[derive(Component)]
struct Sinks;

#[derive(Component)]
struct FlaskCount;

/// Where the stick rests before it is used.
fn rest(form: &Form) -> Vec2 {
    if form.tall() {
        Vec2::new(70.0, form.size.y - 148.0)
    } else {
        Vec2::new(98.0, form.size.y - 98.0)
    }
}

pub fn build(root: &mut ChildSpawnerCommands, look: &Look, form: &Form, class: &'static Class) {
    let size = form.size;
    status(root, look, form, class);
    // The stick lies under the buttons.
    let base = look.known("stick");
    let k = 0.72;
    let side = base.size.x * k;
    root.spawn((
        Name::new("Stick"),
        around(Vec2::ZERO, side / 2.0),
        UiTransform::from_translation(Val2::px(rest(form).x, rest(form).y)),
        Fade(0.0),
        Stick,
        Teaches(Lesson::Walk),
    ))
    .with_children(|s| {
        let middle = Vec2::splat(side / 2.0);
        s.spawn(look.scaled("stick", middle, k));
        let thumb = look.known("thumb").size.x * k;
        s.spawn((around(middle, thumb / 2.0), UiTransform::default(), Knob))
            .with_child(look.scaled("thumb", Vec2::splat(thumb / 2.0), k));
    });

    let strike = size - Vec2::new(74.0, if form.tall() { 92.0 } else { 74.0 });
    let arc = |angle: f32, far: f32| strike + Vec2::from_angle(angle.to_radians()) * far;
    let buttons = [
        (Grip::Strike, None, strike, 0.80, "round_l"),
        (
            Grip::Skill(0),
            Some(Slot::Step),
            arc(207.0, 106.0),
            0.76,
            "round_m",
        ),
        (
            Grip::Skill(1),
            Some(Slot::Field),
            arc(238.0, 106.0),
            0.76,
            "round_m",
        ),
        (
            Grip::Skill(2),
            Some(Slot::Finish),
            arc(269.0, 106.0),
            0.76,
            "round_m",
        ),
        (
            Grip::Great,
            Some(Slot::Great),
            arc(250.0, 165.0),
            0.84,
            "round_m",
        ),
    ];
    for (i, (grip, slot, at, k, frame)) in buttons.into_iter().enumerate() {
        let piece = look.known(frame);
        let whole = piece.size.x * k;
        let glass = piece.spot("glass").z * k + 1.0;
        let mut button = root.spawn((
            Name::new("Grip"),
            around(at, whole / 2.0),
            grip,
            Sinks,
            Comes::from(30.0, 30.0).after(i as f32 * 0.02),
        ));
        button.with_children(|b| {
            let middle = Vec2::splat(whole / 2.0);
            bar::socket(b, look, middle, glass, slot, 17.0, ());
            b.spawn(look.scaled(frame, middle, k));
        });
        if grip == Grip::Strike {
            button.insert(Teaches(Lesson::Strike));
        }
    }
    // Evasion with its two marks, and the flask with its number.
    for (grip, sign, at, lesson) in [
        (Grip::Evade, "evade", arc(176.0, 106.0), Lesson::Evade),
        (Grip::Flask, "flask", arc(183.0, 164.0), Lesson::Flask),
    ] {
        let k = 0.70;
        let whole = look.known("round_m").size.x * k;
        root.spawn((
            Name::new("Grip"),
            around(at, whole / 2.0),
            grip,
            Sinks,
            Teaches(lesson),
            Comes::from(30.0, 30.0).after(0.1),
        ))
        .with_children(|b| {
            let middle = Vec2::splat(whole / 2.0);
            b.spawn((
                Node {
                    border_radius: BorderRadius::MAX,
                    ..around(middle, whole * 0.36)
                },
                BackgroundColor(Color::srgba(0.02, 0.022, 0.03, 0.72)),
            ));
            b.spawn(look.scaled("round_m", middle, k));
            let tint = if grip == Grip::Flask {
                Color::srgb(1.0, 0.42, 0.34)
            } else {
                BONE
            };
            b.spawn((
                around(middle - Vec2::Y * 1.0, whole * 0.25),
                look.sign_image(sign, tint),
            ));
            if grip == Grip::Flask {
                b.spawn(bar::centred(
                    Vec2::new(whole * 0.86, whole * 0.86),
                    22.0,
                    18.0,
                ))
                .with_child((
                    look.write(Ink::strong(14.0).lit().one_line(), ""),
                    FlaskCount,
                ));
            } else {
                for i in 0..2 {
                    let at = middle + Vec2::new(-9.0 + 18.0 * i as f32, whole * 0.48);
                    b.spawn((look.scaled("pip_on", at, 0.52), Mark(i)));
                }
            }
        });
    }
}

/// Life, power, level and what was learned.
fn status(root: &mut ChildSpawnerCommands, look: &Look, form: &Form, class: &'static Class) {
    let (life, power) = if form.tall() {
        (140.0, 112.0)
    } else {
        (156.0, 126.0)
    };
    root.spawn((
        Name::new("Status"),
        spot(8.0, 8.0, 230.0, 60.0),
        Comes::from(-30.0, 0.0),
    ))
    .with_children(|s| {
        let gauges = [
            (
                Tells::Life,
                Fill::Life,
                Vec2::new(46.0, 5.0),
                Vec2::new(life, 12.0),
            ),
            (
                Tells::Power,
                bar::fill_of(class.id),
                Vec2::new(46.0, 23.0),
                Vec2::new(power, 9.0),
            ),
        ];
        for (tells, fill, at, size) in gauges {
            s.spawn((spot(at.x, at.y, size.x, size.y), Tip::Tells(tells)))
                .with_children(|g| {
                    g.spawn((
                        spot(0.0, 0.0, size.x, size.y),
                        look.gauge(fill),
                        Feed::default(),
                        Tide::default(),
                        Flat,
                        tells,
                    ));
                    g.spawn(look.rim("gauge", Vec2::new(7.0, 7.5)));
                });
        }
        s.spawn((
            spot(48.0, 37.0, 108.0, 4.0),
            look.gauge(Fill::Learning),
            Feed::default(),
            Tide::default(),
            Learned,
        ));
        s.spawn(look.scaled("medal", Vec2::new(24.0, 22.0), 0.78));
        s.spawn((
            bar::centred(Vec2::new(24.0, 22.0), 44.0, 30.0),
            Tip::Learning,
        ))
        .with_child((
            look.write(Ink::strong(14.0).of(BONE).one_line(), ""),
            LevelNumber,
        ));
        for (harm, top) in [(false, 92.0), (true, 124.0)] {
            s.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(8.0),
                    top: Val::Px(top),
                    ..row(0.0)
                },
                bar::Signs::new(harm),
            ));
        }
        if class.id == ClassId::Soulbinder {
            bar::bowl(s, look, Vec2::new(222.0, 20.0), 0.55);
        }
    });
}

/// So far two fingers part for what one notch of a wheel does.
const PINCH: f32 = 26.0;

/// Turns fingers into wishes, after the keys and the mouse have been read.
fn steer(
    time: Res<Time<Real>>,
    form: Res<Form>,
    page: Res<State<Page>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    touches: Res<Touches>,
    grips: Query<(&Grip, &ComputedNode, &UiGlobalTransform)>,
    under: Res<crate::ui::press::Under>,
    sight: Sight,
    mut pressed: MessageReader<Pressed>,
    mut fingers: Local<Vec<Finger>>,
    mut thumb: ResMut<Thumb>,
    mut intent: ResMut<Intent>,
) {
    if pressed.read().any(|pressed| pressed.act == Act::Use) {
        intent.interact = true;
    }
    if !form.touch || *page.get() != Page::None {
        thumb.finger = None;
        fingers.clear();
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    // Real pixels, in which the nodes know where they are.
    let real = window.scale_factor();
    let mut loose = Vec::new();
    // In a slow frame a finger comes and goes at once.
    let brief = touches
        .iter_just_released()
        .filter(|touch| touches.just_pressed(touch.id()));
    for touch in touches.iter().chain(brief) {
        let start = touch.start_position() * real;
        let new = touches.just_pressed(touch.id());
        let grip = grips.iter().find(|(_, node, place)| {
            let middle = place.translation;
            // Thumbs are not exact.
            middle.distance(start) < node.size().x * 0.5 * 1.12
        });
        if let Some((grip, ..)) = grip {
            let press = Press { new, held: true };
            match grip {
                Grip::Strike => intent.strike = press,
                Grip::Skill(i) => intent.skills[*i] = press,
                Grip::Great => intent.ultimate = press,
                Grip::Evade => intent.evade |= new,
                Grip::Flask => intent.potion |= new,
            }
            continue;
        }
        let start = touch.start_position() / form.scale;
        let left = start.x < form.size.x * 0.46 && start.y > form.size.y * 0.30;
        if new && under.node.is_none() {
            fingers.push(Finger {
                id: touch.id(),
                age: 0.0,
                moved: false,
            });
            if thumb.finger.is_none() && left {
                thumb.finger = Some(touch.id());
                thumb.leads = false;
                // Near the edge the stick makes room for itself.
                let room = 62.0;
                thumb.from = start.clamp(Vec2::splat(room), form.size - Vec2::splat(room));
            }
        }
        // The others went down on a page or a button.
        let Some(finger) = fingers.iter_mut().find(|finger| finger.id == touch.id()) else {
            continue;
        };
        if !new {
            // A slow frame does not make a tap a long one.
            finger.age += time.delta_secs().min(0.1);
        }
        finger.moved |= touch.distance().length() > STILL * form.scale;
        if thumb.finger == Some(touch.id()) {
            thumb.at = touch.position() / form.scale;
            thumb.leads |= finger.moved || finger.age > RESTS;
        } else {
            loose.push(touch);
        }
    }
    // Two fingers on the world draw it nearer or push it away.
    if let [one, two, ..] = loose[..] {
        let now = one.position().distance(two.position());
        let before = one.previous_position().distance(two.previous_position());
        intent.zoom += (now - before) / form.scale / PINCH;
    }
    // A finger that comes and goes means what lies under it, as a click does.
    for touch in touches.iter_just_released() {
        let gone = fingers.iter().position(|finger| finger.id == touch.id());
        let Some(finger) = gone.map(|i| fingers.swap_remove(i)) else {
            continue;
        };
        if !finger.moved && finger.age < TAP {
            intent.main = Press::TAP;
            intent.tap = true;
            (intent.ray, intent.aim) = sight.through(touch.position());
        }
    }
    fingers.retain(|finger| touches.get_pressed(finger.id).is_some());
    let Some(finger) = thumb.finger else {
        return;
    };
    if touches.get_pressed(finger).is_none() {
        thumb.finger = None;
        return;
    }
    let mut way = thumb.at - thumb.from;
    // A thumb that wanders far takes the stick along.
    let over = way.length() - FULL * 1.35;
    if over > 0.0 {
        let pull = way.normalize() * over;
        thumb.from += pull;
        way -= pull;
    }
    if way.length() > STILL {
        thumb.known = true;
        let strength = (way.length() / FULL).clamp(0.35, 1.0);
        let way = way.normalize() * strength;
        intent.walk = from_screen(Vec3::new(way.x, 0.0, way.y)).xz();
    }
}

/// The stick stands where the thumb went down.
fn follow_thumb(
    time: Res<Time<Real>>,
    form: Res<Form>,
    thumb: Res<Thumb>,
    mut sticks: Query<(&mut UiTransform, &mut Fade), With<Stick>>,
    mut knobs: Query<&mut UiTransform, (With<Knob>, Without<Stick>)>,
) {
    let held = thumb.finger.is_some() && thumb.leads;
    let goal = match (held, thumb.known) {
        (true, _) => 0.92,
        (false, true) => 0.0,
        (false, false) => 0.42,
    };
    for (mut place, mut fade) in &mut sticks {
        let step = time.delta_secs() / 0.14;
        fade.0 = if fade.0 < goal {
            (fade.0 + step).min(goal)
        } else {
            (fade.0 - step).max(goal)
        };
        let at = match (held, thumb.known) {
            (true, _) => thumb.from,
            (false, false) => rest(&form),
            _ => continue,
        };
        place.translation = Val2::px(at.x, at.y);
    }
    let way = if held {
        (thumb.at - thumb.from).clamp_length_max(FULL)
    } else {
        Vec2::ZERO
    };
    for mut knob in &mut knobs {
        knob.translation = Val2::px(way.x, way.y);
    }
}

/// Buttons give way under a finger.
fn sink(
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    touches: Res<Touches>,
    mut buttons: Query<
        (&ComputedNode, &UiGlobalTransform, &mut UiTransform),
        (With<Sinks>, Without<Comes>),
    >,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    for (node, place, mut transform) in &mut buttons {
        let down = touches.iter().any(|touch| {
            let at = touch.start_position() * window.scale_factor();
            place.translation.distance(at) < node.size().x * 0.56
        });
        let goal = if down { 0.90 } else { 1.0 };
        let now = transform.scale.x;
        let next = now + (goal - now) * (1.0 - (-time.delta_secs() * 26.0).exp());
        if (next - now).abs() > 0.0005 {
            transform.scale = Vec2::splat(next);
        }
    }
}

fn drink(hero: Query<&Arsenal, With<Hero>>, mut counts: Query<&mut Text, With<FlaskCount>>) {
    let Ok(arsenal) = hero.single() else {
        return;
    };
    for mut text in &mut counts {
        let say = format!("{:.0}", arsenal.flasks.floor());
        if text.0 != say {
            text.0 = say;
        }
    }
}
