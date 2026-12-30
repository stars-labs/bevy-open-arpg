//! The interface on every window and in both languages: nothing leaves the picture, nothing
//! lies on something else, nothing is too small to read, everything explains itself, and
//! every letter is in the fonts.

use super::InterfacePlugin;
use super::hud::Hud;
use super::hud::map::name_of_part;
use super::hud::say::Said;
use super::hud::top::{Banner, News};
use super::hud::touch::{Grip, Stick};
use super::hud::world::Prompt;
use super::look::{FACES, Look};
use super::page::Desk;
use super::paint::Fade;
use super::press::{Act, Choice, Front, Mood, Pick, Pressed, Second};
use super::tip::{Facts, Tip};
use super::title::Books;
use crate::chapter::ChapterId;
use crate::combat::Vitals;
use crate::data::load_ron;
use crate::dice::Dice;
use crate::foe::{self, Mind, Rank, Role, kinds};
use crate::hero::{ClassId, Hero, branches};
use crate::input::Intent;
use crate::lang::{Both, Lang};
use crate::loot::{Gear, Place};
use crate::options::Options;
use crate::quest::{Journey, Near, Speech, Thing, Torn, Usable, Voice, tale};
use crate::record::Record;
use crate::settings::Settings;
use crate::wish::Wish;
use crate::world::{Ground, ViewRig, find_site, lens, on_foot, place};
use crate::{GameState, Page, app};
use bevy::camera::RenderTargetInfo;
use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::system::{RunSystemOnce, SystemState};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::{CalculatedClip, ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const WINDOWS: [(f32, f32); 5] = [
    (1920.0, 1080.0),
    (1280.0, 720.0),
    (2560.0, 1080.0),
    (844.0, 390.0),
    (390.0, 844.0),
];
const PAGES: [Page; 7] = [
    Page::Hero,
    Page::Skills,
    Page::Journal,
    Page::Trade,
    Page::Pause,
    Page::Fallen,
    Page::End,
];

/// The language is one for the whole program: one room at a time.
static DOOR: Mutex<()> = Mutex::new(());

/// The whole game without its graphics: everything is laid out, nothing is drawn.
struct Room {
    app: App,
    size: Vec2,
    class: ClassId,
    _alone: MutexGuard<'static, ()>,
}

impl Room {
    fn new(class: ClassId) -> Self {
        let alone = DOOR.lock().unwrap_or_else(PoisonError::into_inner);
        let mut app = app::build(Options::from_env_and_args(["--headless-smoke"]));
        let step = Duration::from_millis(50);
        app.add_plugins(InterfacePlugin { touch: false })
            .init_resource::<ViewRig>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(step));
        app.finish();
        app.cleanup();
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app.world_mut()
            .spawn((Camera3d::default(), IsDefaultUiCamera));
        let mut room = Self {
            app,
            size: Vec2::ZERO,
            class,
            _alone: alone,
        };
        // Letters are measured with their fonts.
        let start = Instant::now();
        while room.state() == GameState::Loading {
            assert!(
                start.elapsed().as_secs() < 120,
                "it does not finish loading"
            );
            room.app.update();
            std::thread::sleep(Duration::from_millis(1));
        }
        room.window(WINDOWS[0], Lang::Chinese);
        room.play();
        room
    }

    fn state(&self) -> GameState {
        *self.app.world().resource::<State<GameState>>().get()
    }

    fn window(&mut self, size: (f32, f32), lang: Lang) {
        self.size = Vec2::from(size);
        let world = self.app.world_mut();
        world.resource_mut::<Settings>().lang = lang;
        let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
        let mut window = windows.single_mut(world).expect("a window");
        window.resolution.set(size.0, size.1);
        for mut camera in world.query::<&mut Camera>().iter_mut(world) {
            camera.computed.target_info = Some(RenderTargetInfo {
                physical_size: Vec2::from(size).as_uvec2(),
                scale_factor: 1.0,
            });
        }
        self.rest();
    }

    /// Until everything has come in and gone out.
    fn rest(&mut self) {
        for _ in 0..18 {
            self.app.update();
        }
    }

    fn finger(&mut self, phase: TouchPhase, position: Vec2) {
        let world = self.app.world_mut();
        let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
        let window = windows.single(world).expect("a window");
        world.write_message(TouchInput {
            phase,
            position,
            window,
            force: None,
            id: 7,
        });
    }

    /// Taps a key; says what that has pressed.
    fn key(&mut self, key_code: KeyCode) -> Option<Act> {
        let world = self.app.world_mut();
        let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
        let window = windows.single(world).expect("a window");
        let mut heard = world.resource::<Messages<Pressed>>().get_cursor_current();
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Unidentified(NativeKey::Unidentified),
                state,
                text: None,
                repeat: false,
                window,
            });
            self.app.update();
        }
        let messages = self.app.world().resource::<Messages<Pressed>>();
        let pressed = heard
            .read(messages)
            .last()
            .map(|pressed| pressed.act.clone());
        self.rest();
        pressed
    }

    /// What glows although no pointer is there.
    fn lit(&mut self) -> Vec<Act> {
        let world = self.app.world_mut();
        let mut all = world.query::<(&Act, &Mood)>();
        let lit = all.iter(world).filter(|(_, mood)| mood.over);
        lit.map(|(act, _)| act.clone()).collect()
    }

    fn open(&mut self, page: Page, desk: Desk) {
        let world = self.app.world_mut();
        world.resource_mut::<NextState<Page>>().set(page);
        *world.resource_mut::<Desk>() = desk;
        self.rest();
    }

    /// The title is no page of the play.
    fn title(&mut self) {
        self.go(GameState::Menu);
    }

    /// A hero in the first chapter who has a full bag and has used the first well.
    fn play(&mut self) {
        self.app.insert_resource(Record::new(self.class, 12));
        self.go(GameState::Playing);
        let world = self.app.world_mut();
        for mut gear in world.query::<&mut Gear>().iter_mut(world) {
            gear.fill(self.class, 12, 23);
        }
        let mut journey = Journey::default();
        journey.step = 1;
        journey.note_use("well");
        world.insert_resource(journey);
        world.resource_mut::<ViewRig>().jump();
        self.rest();
    }

    /// How often a sign is seen.
    fn signs(&mut self, name: &str) -> usize {
        let world = self.app.world_mut();
        let rect = world.resource::<Look>().sign_image(name, Color::WHITE).rect;
        let mut all = world.query::<(&ImageNode, &InheritedVisibility)>();
        let seen =
            |(image, shown): &(&ImageNode, &InheritedVisibility)| image.rect == rect && shown.get();
        all.iter(world).filter(seen).count()
    }

    fn go(&mut self, state: GameState) {
        let world = self.app.world_mut();
        world.resource_mut::<NextState<Page>>().set(Page::None);
        world.resource_mut::<NextState<GameState>>().set(state);
        self.rest();
    }

    /// Everything that is wrong with what is seen now.
    fn faults(&mut self, what: &str) -> Vec<String> {
        let size = self.size;
        let least = if size.min_element() < 500.0 {
            11.0
        } else {
            14.0 * size.y / 1080.0 - 0.05
        };
        let world = self.app.world_mut();
        let scale = world.resource::<UiScale>().0;
        let mut all = world.query::<(
            Entity,
            &ComputedNode,
            &UiGlobalTransform,
            &InheritedVisibility,
            Option<&CalculatedClip>,
            Option<(&Text, &TextFont)>,
            Has<Act>,
        )>();
        let mut faults = Vec::new();
        let mut texts = Vec::new();
        let mut acts = Vec::new();
        let picture = Rect::from_corners(Vec2::ZERO, size);
        for (entity, node, place, visible, clip, text, act) in all.iter(world) {
            if !visible.get() || node.size.min_element() < 0.5 {
                continue;
            }
            let whole = Rect::from_center_size(place.translation, node.size);
            let rect = clip.map_or(whole, |clip| whole.intersect(clip.clip));
            if rect.is_empty() {
                continue;
            }
            let name = text.map_or_else(|| "something to press".to_string(), |(t, _)| t.0.clone());
            if let Some((words, font)) = text {
                if words.0.trim().is_empty() {
                    continue;
                }
                if whole.width() - rect.width() > 2.0 {
                    faults.push(format!("{what}: cut at the side: {name}"));
                }
                if let bevy::text::FontSize::Px(px) = font.font_size
                    && px * scale < least
                {
                    faults.push(format!("{what}: {:.1} px is too small: {name}", px * scale));
                }
                texts.push((entity, rect.inflate(-2.0), name.clone()));
            } else if act {
                acts.push((entity, rect.inflate(-1.0), name.clone()));
            } else {
                continue;
            }
            let out = rect.min.min(picture.max - rect.max).min_element();
            if out < -1.0 {
                faults.push(format!("{what}: {:.0} px outside: {name}", -out));
            }
        }
        let above = |mut entity: Entity| {
            let mut line = vec![entity];
            while let Some(parent) = world.get::<ChildOf>(entity) {
                entity = parent.parent();
                line.push(entity);
            }
            line
        };
        // What lies on a sheet of its own hides what is under it.
        let layer = |line: &[Entity]| {
            line.iter()
                .copied()
                .find(|entity| world.get::<GlobalZIndex>(*entity).is_some())
                .or(line.last().copied())
        };
        // What moves with the world may lie where it wants.
        let free = |line: &[Entity]| {
            let mut names = line.iter().filter_map(|entity| world.get::<Name>(*entity));
            names.any(|name| name.as_str() == "World")
        };
        for list in [&texts, &acts] {
            let lines: Vec<_> = list.iter().map(|(entity, ..)| above(*entity)).collect();
            for i in 0..list.len() {
                for j in i + 1..list.len() {
                    if list[i].1.intersect(list[j].1).is_empty()
                        || lines[i].contains(&list[j].0)
                        || lines[j].contains(&list[i].0)
                        || layer(&lines[i]) != layer(&lines[j])
                        || free(&lines[i])
                        || free(&lines[j])
                    {
                        continue;
                    }
                    faults.push(format!("{what}: {} lies on {}", list[i].2, list[j].2));
                }
            }
        }
        faults
    }

    /// What stands still on the screen while playing, each part with the room it is drawn on.
    fn parts(&mut self) -> Vec<(String, Rect)> {
        let world = self.app.world_mut();
        let mut huds = world.query_filtered::<&Children, With<Hud>>();
        let all = huds.single(world).expect("a hud").to_vec();
        let mut parts = Vec::new();
        for part in all {
            // What moves with the world may lie where it wants.
            let name = world.get::<Name>(part).map(|name| name.to_string());
            let Some(name) = name.filter(|name| name != "World") else {
                continue;
            };
            let mut room: Option<Rect> = None;
            let mut open = vec![part];
            while let Some(entity) = open.pop() {
                if let Some(children) = world.get::<Children>(entity) {
                    open.extend(children.iter());
                    continue;
                }
                let (Some(node), Some(place), Some(visible)) = (
                    world.get::<ComputedNode>(entity),
                    world.get::<UiGlobalTransform>(entity),
                    world.get::<InheritedVisibility>(entity),
                ) else {
                    continue;
                };
                if visible.get() && node.size.min_element() > 1.0 {
                    let rect = Rect::from_center_size(place.translation, node.size);
                    room = Some(room.map_or(rect, |room| room.union(rect)));
                }
            }
            parts.extend(room.map(|room| (name, room)));
        }
        parts
    }

    /// Everything that is written now.
    fn words(&mut self) -> Vec<String> {
        let world = self.app.world_mut();
        let mut all = world.query::<(&Text, &InheritedVisibility)>();
        let seen = all.iter(world).filter(|(_, visible)| visible.get());
        seen.map(|(text, _)| text.0.clone()).collect()
    }
}

fn is_chinese(c: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&c)
}

/// Whether words stand in the other language than the one of the game.
fn is_foreign(words: &str, lang: Lang) -> bool {
    /// They bear these names in both.
    const NAMES: [&str; 6] = ["中文", "English", "Space", "Shift", "Esc", "Escape"];
    if NAMES.contains(&words) {
        return false;
    }
    match lang {
        Lang::English => words.chars().any(is_chinese),
        Lang::Chinese => words
            .split(|c: char| !c.is_ascii_alphabetic())
            .any(|word| word.len() > 2 && !NAMES.contains(&word)),
    }
}

#[test]
fn everything_has_its_place_on_every_window_in_both_languages() {
    let mut room = Room::new(ClassId::Embercaller);
    let mut faults = Vec::new();
    for size in WINDOWS {
        for lang in [Lang::Chinese, Lang::English] {
            room.window(size, lang);
            let mut look = |room: &mut Room, page: Page, desk: Desk, more: &str| {
                let what = format!("{}x{} {lang:?} {page:?}{more}", size.0, size.1);
                room.open(page, desk.clone());
                assert!(!room.words().is_empty(), "{what}: nothing is written");
                faults.extend(room.faults(&what));
                // The makers and their works keep their names.
                let names = desk.front == Front::Credits;
                for words in room.words() {
                    if is_foreign(&words, lang) && !(names && lang == Lang::Chinese) {
                        faults.push(format!("{what}: not in this language: {words}"));
                    }
                }
            };
            look(&mut room, Page::None, Desk::default(), "");
            for page in PAGES {
                for side in 0..if room.size.min_element() < 500.0 {
                    3
                } else {
                    1
                } {
                    let desk = Desk { side, ..default() };
                    look(&mut room, page, desk, &format!(" side {side}"));
                }
            }
            let desk = Desk {
                front: Front::Credits,
                ..default()
            };
            look(&mut room, Page::Pause, desk, " credits");
            for (page, pick) in [
                (Page::Skills, Pick::Skill(3)),
                (Page::Skills, Pick::Talent(1, 4)),
                (Page::Hero, Pick::Bag(3)),
                (Page::Trade, Pick::Offer(0)),
                (Page::Journal, Pick::Leaf(0)),
            ] {
                let desk = Desk { pick, ..default() };
                look(&mut room, page, desk, &format!(" {pick:?}"));
            }
        }
    }
    room.title();
    for size in WINDOWS {
        for lang in [Lang::Chinese, Lang::English] {
            room.window(size, lang);
            for front in [Front::Title, Front::Classes, Front::Options, Front::Credits] {
                room.open(Page::None, Desk { front, ..default() });
                let what = format!("{}x{} {lang:?} title {front:?}", size.0, size.1);
                faults.extend(room.faults(&what));
            }
        }
    }
    Lang::Chinese.make_current();
    assert!(faults.is_empty(), "{}\n{}", faults.len(), faults.join("\n"));
}

/// Whether two parts lie on each other. What is round is measured as a disc.
fn covers((one, a): &(String, Rect), (other, b): &(String, Rect)) -> bool {
    let round = |name: &str| ["Map", "Stick", "Grip"].contains(&name);
    let from = |disc: &Rect, to: Vec2| disc.center().distance(to) - disc.half_size().x;
    match (round(one), round(other)) {
        (true, true) => from(a, b.center()) < b.half_size().x,
        (true, false) => from(a, a.center().clamp(b.min, b.max)) < 0.0,
        (false, true) => from(b, b.center().clamp(a.min, a.max)) < 0.0,
        (false, false) => !a.intersect(*b).is_empty(),
    }
}

#[test]
fn nothing_covers_anything_while_playing() {
    let mut room = Room::new(ClassId::Embercaller);
    let mut faults = Vec::new();
    for size in WINDOWS {
        for lang in [Lang::Chinese, Lang::English] {
            room.window(size, lang);
            room.open(Page::None, Desk::default());
            // Somebody says a long sentence.
            let words = Both(
                "灰烬记得每一个名字，".repeat(5),
                "The ash remembers. ".repeat(6),
            );
            let mut speech = room.app.world_mut().resource_mut::<Speech>();
            speech.say("edda", &words);
            room.rest();
            // Bronze has a soft edge.
            let edge = if size.0.min(size.1) < 500.0 {
                7.0
            } else {
                10.0 * size.1 / 1080.0
            };
            let parts: Vec<_> = room
                .parts()
                .into_iter()
                .map(|(name, room)| (name, room.inflate(-edge)))
                .collect();
            assert!(
                parts.iter().any(|(name, _)| name == "Speech"),
                "nobody speaks"
            );
            for (i, one) in parts.iter().enumerate() {
                for other in &parts[i + 1..] {
                    if one.0 != other.0 && covers(one, other) {
                        let what = format!("{}x{} {lang:?}", size.0, size.1);
                        faults.push(format!("{what}: {one:?} lies on {other:?}"));
                    }
                }
            }
            room.app.world_mut().resource_mut::<Speech>().skip();
            room.rest();
        }
    }
    Lang::Chinese.make_current();
    assert!(faults.is_empty(), "{}\n{}", faults.len(), faults.join("\n"));
}

/// Puts a foe before the hero, who cannot be hurt. It only stands there, unless it is a boss.
fn face(room: &mut Room, id: &'static str, rank: Rank) -> Entity {
    let world = room.app.world_mut();
    let mut hero = world.query_filtered::<(&Transform, &mut Vitals), With<Hero>>();
    let (hero, mut vitals) = hero.single_mut(world).expect("a hero");
    vitals.elusive = f32::INFINITY;
    let near = hero.translation.xz() + Vec2::Y * 3.0;
    let put = move |mut commands: Commands, mut dice: ResMut<Dice>, ground: Res<Ground>| {
        let place = foe::Place {
            at: ground.free_near(near, 1.0),
            level: 12,
            pack: 1,
            facing: std::f32::consts::PI,
            rank,
        };
        foe::spawn(&mut commands, &mut dice, &ground, id, place)
    };
    let foe = world.run_system_once(put).expect("a foe");
    if rank != Rank::Boss {
        world.entity_mut(foe).remove::<Mind>();
    }
    foe
}

#[test]
fn what_stands_above_the_middle_has_that_place_for_itself() {
    const TABLETS: [(f32, f32); 2] = [(1024.0, 768.0), (768.0, 1024.0)];
    let mut room = Room::new(ClassId::Warden);
    let mut faults = Vec::new();
    let longest = |boss: bool| {
        let all = kinds()
            .iter()
            .filter(|(_, kind)| (kind.role == Role::Boss) == boss);
        let (id, _) = all.max_by_key(|(_, kind)| kind.name.1.len()).expect("foes");
        id.as_str()
    };
    // A rift that hurries, a font that does not, and a boss.
    let trials = [
        (Some(true), longest(false), Rank::Elite, ["Rift", "Aimed"]),
        (Some(false), longest(false), Rank::Elite, ["Rift", "Aimed"]),
        (None, longest(true), Rank::Boss, ["Boss", "Boss"]),
    ];
    for windows in [&WINDOWS[..], &TABLETS[..]] {
        if windows == TABLETS {
            // They are as large as a desk: the finger tells.
            room.finger(TouchPhase::Started, Vec2::new(500.0, 40.0));
            room.app.update();
            room.finger(TouchPhase::Ended, Vec2::new(500.0, 40.0));
        }
        for (rift, foe, rank, expected) in trials {
            let foe = face(&mut room, foe, rank);
            let world = room.app.world_mut();
            let rift = rift.map(|hurries| world.spawn(Torn::new(&[], 12, hurries)).id());
            for (size, lang) in windows
                .iter()
                .flat_map(|size| [(*size, Lang::Chinese), (*size, Lang::English)])
            {
                room.window(size, lang);
                room.app.world_mut().write_message(News::Wave(2));
                room.rest();
                let parts = room.parts();
                let what = format!("{size:?} {lang:?}");
                let above = |name: &str| ["Rift", "Aimed", "Boss", "Banner"].contains(&name);
                for name in expected.into_iter().chain(["Banner"]) {
                    let there = parts.iter().any(|(part, _)| part == name);
                    assert!(there, "{what}: no {name}");
                }
                for (i, one) in parts.iter().enumerate() {
                    for other in &parts[i + 1..] {
                        if (above(&one.0) || above(&other.0)) && covers(one, other) {
                            faults.push(format!("{what}: {one:?} lies on {other:?}"));
                        }
                    }
                }
            }
            for entity in [Some(foe), rift].into_iter().flatten() {
                room.app.world_mut().despawn(entity);
            }
        }
    }
    Lang::Chinese.make_current();
    assert!(faults.is_empty(), "{}\n{}", faults.len(), faults.join("\n"));
}

/// On a phone the way back closes what lies open first, but leaves the choice of a hero at once.
#[test]
fn the_way_back_leaves_the_choice_of_a_hero() {
    let front = Front::Classes;
    let pick = Pick::Class(ClassId::Soulbinder);
    let mut desk = Desk {
        front,
        pick,
        ..default()
    };
    assert!(desk.back(true));
    assert_eq!(desk.front, Front::Title);
}

fn name_of(wish: &Wish) -> &'static str {
    match wish {
        Wish::Wear(_) => "wear",
        Wish::TakeOff(_) => "take off",
        Wish::Discard(_) => "throw away",
        // It is enough to rest on the thing.
        Wish::Seen(_) => "look at",
        Wish::Sell(_) => "sell",
        Wish::SellUpTo(_) => "sell many",
        Wish::Buy(_) => "buy",
        Wish::Temper(_) => "temper",
        Wish::Learn(_) => "learn",
        Wish::Unlearn => "unlearn",
        Wish::Skill(_) => "choose a skill",
        Wish::Rune(..) => "choose a rune",
        Wish::Rise => "rise",
        Wish::Travel(_) => "travel",
        Wish::Begin(_) => "begin",
        Wish::Resume(_) => "resume",
        Wish::Leave => "leave",
        Wish::Again => "again",
    }
}

const WISHES: [&str; 17] = [
    "again",
    "wear",
    "take off",
    "throw away",
    "sell",
    "sell many",
    "buy",
    "temper",
    "learn",
    "unlearn",
    "choose a skill",
    "choose a rune",
    "rise",
    "travel",
    "begin",
    "resume",
    "leave",
];

#[test]
fn every_wish_can_be_made_with_a_mouse_and_with_a_finger() {
    let mut room = Room::new(ClassId::Warden);
    for size in [WINDOWS[0], WINDOWS[3], WINDOWS[4]] {
        room.window(size, Lang::Chinese);
        let mut found = HashSet::new();
        let mut look = |room: &mut Room| {
            let world = room.app.world_mut();
            let mut all = world.query::<(&InheritedVisibility, &Act, Option<&Second>)>();
            for (visible, act, second) in all.iter(world) {
                let mut acts = vec![act.clone()];
                acts.extend(second.map(|second| second.0.clone()));
                while let Some(act) = acts.pop().filter(|_| visible.get()) {
                    match act {
                        Act::Wish(wish) => {
                            found.insert(name_of(&wish));
                        }
                        Act::Ask(act, _) => acts.push(*act),
                        _ => {}
                    }
                }
            }
        };
        let picks = [
            (Page::Hero, Pick::Bag(3)),
            (Page::Hero, Pick::Worn(Place::Helm)),
            (Page::Skills, Pick::Skill(1)),
            (Page::Skills, Pick::Skill(5)),
            (Page::Skills, Pick::Talent(0, 0)),
            (Page::Trade, Pick::Offer(0)),
            (Page::Trade, Pick::Bag(3)),
            (Page::Trade, Pick::Worn(Place::Helm)),
        ];
        let bare = PAGES.into_iter().map(|page| (page, Pick::Nothing));
        for (page, pick) in bare.chain(picks) {
            for side in 0..3 {
                let desk = Desk {
                    side,
                    pick,
                    ..default()
                };
                room.open(page, desk);
                look(&mut room);
            }
        }
        room.title();
        let old = Record::new(ClassId::Stalker, 4);
        room.app.insert_resource(Books(vec![old]));
        for class in ClassId::ALL {
            let desk = Desk {
                front: Front::Classes,
                pick: Pick::Class(class),
                ..default()
            };
            room.open(Page::None, desk);
            look(&mut room);
        }
        room.play();
        let missing: Vec<_> = WISHES
            .iter()
            .filter(|wish| !found.contains(*wish))
            .collect();
        assert!(missing.is_empty(), "{size:?}: {missing:?}");
    }
}

#[test]
fn the_keys_lead_from_the_title_into_the_play() {
    use KeyCode::{ArrowDown, ArrowLeft, ArrowRight, Enter};
    let card = |class| [Act::Pick(Pick::Class(class))];
    let old = Act::Wish(Wish::Resume(ClassId::Stalker));
    let anew = Act::Wish(Wish::Begin(ClassId::Stalker));
    let mut room = Room::new(ClassId::Warden);
    room.window(WINDOWS[1], Lang::Chinese);
    room.title();
    let book = Record::new(ClassId::Stalker, 4);
    room.app.insert_resource(Books(vec![book]));
    // The title is drawn again when something else has been open.
    let front = Front::Credits;
    room.open(Page::None, Desk { front, ..default() });
    room.key(KeyCode::Escape);

    // The first thing glows from the start, and Enter takes what glows.
    assert_eq!(room.lit(), std::slice::from_ref(&old));
    room.key(ArrowDown);
    assert_eq!(room.lit(), [Act::Front(Front::Classes)]);
    room.key(Enter);
    assert_eq!(room.lit(), card(ClassId::Warden));
    // Who is stood on is chosen.
    room.key(ArrowRight);
    assert_eq!(room.lit(), card(ClassId::Stalker));
    let desk = room.app.world().resource::<Desk>();
    assert_eq!(desk.pick, Pick::Class(ClassId::Stalker));

    // Before a way is lost there is a question, and its harmless answer comes first.
    room.key(ArrowDown);
    room.key(ArrowRight);
    assert!(matches!(room.lit()[..], [Act::Ask(..)]));
    room.key(Enter);
    assert_eq!(room.lit(), [Act::Back]);
    room.key(ArrowRight);
    assert_eq!(room.lit(), [anew]);
    room.key(ArrowLeft);
    room.key(Enter);
    assert!(room.app.world().resource::<Desk>().ask.is_none());
    // And Enter sets out with the chosen one.
    assert_eq!(room.lit(), card(ClassId::Stalker));
    assert_eq!(room.key(Enter), Some(old));
}

#[test]
fn the_keys_move_what_slides_and_give_way_to_the_mouse() {
    let mut room = Room::new(ClassId::Warden);
    room.window(WINDOWS[1], Lang::Chinese);
    room.title();
    let front = Front::Options;
    room.open(Page::None, Desk { front, ..default() });
    let slider = [Act::Set(Choice::All)];
    room.app.world_mut().resource_mut::<Settings>().all = 0.5;
    assert_eq!(room.lit(), slider);
    room.key(KeyCode::ArrowRight);
    // It is moved, not pressed.
    assert_eq!(room.key(KeyCode::Enter), None);
    let loud = room.app.world().resource::<Settings>().all;
    assert!((loud - 0.6).abs() < 1e-3, "{loud}");

    let world = room.app.world_mut();
    let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
    let mut window = windows.single_mut(world).expect("a window");
    window.set_cursor_position(Some(Vec2::splat(3.0)));
    room.rest();
    assert!(room.lit().is_empty());
}

/// A finger is down for a tenth of a second, on a slow machine for a frame or two.
#[test]
fn a_tap_opens_a_page_in_slow_frames_too() {
    let mut room = Room::new(ClassId::Warden);
    room.window(WINDOWS[3], Lang::Chinese);
    let slow = TimeUpdateStrategy::ManualDuration(Duration::from_millis(400));
    room.app.insert_resource(slow);
    for (frames, opens) in [(0, true), (1, true), (2, true), (3, false)] {
        room.open(Page::None, Desk::default());
        let world = room.app.world_mut();
        let mut signs = world.query::<(&Act, &UiGlobalTransform, &InheritedVisibility)>();
        let hero = signs
            .iter(world)
            .find(|(act, _, seen)| **act == Act::Page(Page::Hero) && seen.get());
        let at = hero.expect("the sign of the hero").1.translation;
        room.finger(TouchPhase::Started, at);
        for _ in 0..frames {
            room.app.update();
        }
        room.finger(TouchPhase::Ended, at);
        room.rest();
        let page = *room.app.world().resource::<State<Page>>().get();
        assert_eq!(page == Page::Hero, opens, "down for {frames} frames");
    }
}

#[test]
fn a_thumb_strikes_in_slow_frames_too() {
    let mut room = Room::new(ClassId::Warden);
    room.window(WINDOWS[3], Lang::Chinese);
    let world = room.app.world_mut();
    let mut grips = world.query::<(&Grip, &UiGlobalTransform)>();
    let strike = grips.iter(world).find(|(grip, _)| **grip == Grip::Strike);
    let at = strike.expect("the button of the strike").1.translation;
    room.finger(TouchPhase::Started, at);
    room.finger(TouchPhase::Ended, at);
    room.app.update();
    assert!(room.app.world().resource::<Intent>().strike.new);
}

#[test]
fn a_tap_on_the_world_is_a_click_there_and_no_step_of_the_stick() {
    fn stick(room: &mut Room) -> f32 {
        let world = room.app.world_mut();
        let mut sticks = world.query_filtered::<&Fade, With<Stick>>();
        sticks.single(world).expect("a stick").0
    }
    let mut room = Room::new(ClassId::Warden);
    room.window(WINDOWS[3], Lang::English);
    let shown = stick(&mut room);
    assert!(shown > 0.3, "the stick is shown until it has been used");
    // Where the left thumb walks, and in the middle; quickly, slowly, and on a slow phone.
    for at in [Vec2::new(240.0, 260.0), Vec2::new(430.0, 160.0)] {
        for (frames, clicks) in [(0, true), (1, true), (4, true), (12, false)] {
            room.finger(TouchPhase::Started, at);
            for _ in 0..frames {
                room.app.update();
                let intent = room.app.world().resource::<Intent>();
                assert!(!intent.main.new && intent.walk == Vec2::ZERO);
            }
            room.finger(TouchPhase::Ended, at);
            room.app.update();
            let intent = room.app.world().resource::<Intent>();
            let clicked = intent.main.new && intent.tap && intent.ray.is_some();
            assert_eq!(clicked, clicks, "at {at} down for {frames} frames");
            room.app.update();
            assert!(!room.app.world().resource::<Intent>().main.new);
        }
        room.rest();
        assert_eq!(stick(&mut room), shown, "a tap does not use up the stick");
    }
    let at = Vec2::new(240.0, 260.0);
    room.finger(TouchPhase::Started, at);
    room.app.update();
    room.finger(TouchPhase::Moved, at + Vec2::X * 40.0);
    room.app.update();
    assert!(room.app.world().resource::<Intent>().walk.length() > 0.5);
    room.finger(TouchPhase::Ended, at + Vec2::X * 40.0);
    room.app.update();
    assert!(!room.app.world().resource::<Intent>().main.new);
    room.rest();
    assert_eq!(stick(&mut room), 0.0, "who knows it needs no picture of it");
}

#[test]
fn escape_puts_an_open_page_away_before_it_stops_the_game() {
    let mut room = Room::new(ClassId::Warden);
    let old = &tale(ChapterId::AshenReliquary).pages[0];
    room.app.world_mut().resource_mut::<Speech>().read(old);
    room.rest();
    room.key(KeyCode::Escape);
    let world = room.app.world();
    let voice = world.resource::<Speech>().current();
    assert!(!matches!(voice, Some((Voice::Page(_), _))));
    assert_eq!(*world.resource::<State<Page>>().get(), Page::None);
    room.key(KeyCode::Escape);
    let page = room.app.world().resource::<State<Page>>();
    assert_eq!(*page.get(), Page::Pause);
}

#[test]
fn a_line_appears_when_the_one_before_it_is_gone() {
    let mut room = Room::new(ClassId::Warden);
    let mut speech = room.app.world_mut().resource_mut::<Speech>();
    speech.hush();
    for n in 0..4 {
        let words = Both(format!("第 {n} 行。"), format!("Line {n}."));
        speech.say("edda", &words);
    }
    room.rest();
    for _ in 0..3 {
        room.app.world_mut().resource_mut::<Speech>().skip();
        let mut lines = Vec::new();
        for _ in 0..12 {
            room.app.update();
            let world = room.app.world_mut();
            lines.push(world.query::<&Said>().iter(world).count());
        }
        assert!(lines.iter().all(|count| *count <= 1), "{lines:?}");
        assert_eq!(lines.last(), Some(&1));
    }
}

#[test]
fn what_the_hero_can_use_is_not_written_over_what_is_told_in_large_letters() {
    let mut room = Room::new(ClassId::Warden);
    let well = find_site_of_well(&mut room);
    for (size, lang) in [
        (WINDOWS[0], Lang::Chinese),
        (WINDOWS[1], Lang::English),
        (WINDOWS[3], Lang::English),
        (WINDOWS[4], Lang::Chinese),
    ] {
        room.window(size, lang);
        let shape = size.0 / size.1;
        let world = room.app.world_mut();
        for mut camera in world.query::<&mut Camera>().iter_mut(world) {
            camera.computed.clip_from_view =
                Mat4::perspective_infinite_reverse_rh(lens(shape), shape, 0.1);
        }
        // The label hangs highest where the hero stands on this side of the well.
        for side in [Vec2::Y, Vec2::X] {
            let at = on_foot(ChapterId::AshenReliquary, well + side * 1.7);
            let world = room.app.world_mut();
            let mut hero = world.query_filtered::<&mut Transform, With<Hero>>();
            let mut hero = hero.single_mut(world).expect("a hero");
            (hero.translation.x, hero.translation.z) = (at.x, at.y);
            world.resource_mut::<ViewRig>().jump();
            room.rest();
            assert!(room.app.world().resource::<Near>().thing.is_some());
            for news in [
                News::Place("The Ashen Road".into()),
                News::Step("Break the three seals of the reliquary".into()),
                News::Lit("Pilgrims' Camp".into()),
            ] {
                room.app.world_mut().write_message(news.clone());
                // Until it has been read and has gone.
                let mut read = false;
                for frame in 0..600 {
                    room.app.update();
                    let world = room.app.world_mut();
                    let mut banners =
                        world.query::<(&Banner, &Fade, &ComputedNode, &UiGlobalTransform)>();
                    let banners: Vec<Rect> = banners
                        .iter(world)
                        .filter(|(_, fade, ..)| fade.0 > 0.2)
                        .map(|(.., node, at)| Rect::from_center_size(at.translation, node.size))
                        .collect();
                    read |= !banners.is_empty();
                    let mut labels = world.query_filtered::<(&InheritedVisibility, &ComputedNode, &UiGlobalTransform), With<Prompt>>();
                    for (shown, node, at) in labels.iter(world) {
                        let label = Rect::from_center_size(at.translation, node.size);
                        let over = banners.iter().any(|news| !news.intersect(label).is_empty());
                        assert!(!shown.get() || !over, "{size:?} {side}: over {news:?}");
                    }
                    if banners.is_empty() && (read || frame > 60) {
                        break;
                    }
                }
                room.rest();
                let told = !matches!(news, News::Place(_));
                assert_eq!(read, told, "{size:?} {side}: {news:?}");
                let world = room.app.world_mut();
                let mut labels = world.query_filtered::<&InheritedVisibility, With<Prompt>>();
                assert!(
                    labels.iter(world).any(|shown| shown.get()),
                    "{size:?} {side}: no label after {news:?}"
                );
            }
        }
    }
    Lang::Chinese.make_current();
}

fn find_site_of_well(room: &mut Room) -> Vec2 {
    let world = room.app.world_mut();
    let mut things = world.query::<(&Usable, &Transform)>();
    let well = things
        .iter(world)
        .find(|(usable, _)| matches!(usable.placing.what, Thing::Well));
    well.expect("a well").1.translation.xz()
}

#[test]
fn whatever_can_be_pressed_says_what_it_does() {
    let mut room = Room::new(ClassId::Soulbinder);
    let mut silent = BTreeSet::new();
    for size in [WINDOWS[0], WINDOWS[3]] {
        room.window(size, Lang::Chinese);
        for page in [Page::None].into_iter().chain(PAGES) {
            room.open(page, Desk::default());
            let world = room.app.world_mut();
            let mut all =
                world.query_filtered::<(Entity, &InheritedVisibility, &Act), Without<Tip>>();
            let bare: Vec<_> = all
                .iter(world)
                .filter(|(_, visible, _)| visible.get())
                .map(|(entity, _, act)| (entity, format!("{act:?}")))
                .collect();
            for (entity, act) in bare {
                // Words on it are as good as words about it.
                let mut open = vec![entity];
                let mut speaks = act.starts_with("Set") || act.starts_with("Skip");
                while let Some(entity) = open.pop() {
                    speaks |= world.get::<Text>(entity).is_some();
                    open.extend(world.get::<Children>(entity).into_iter().flatten());
                }
                if !speaks {
                    silent.insert(format!("{page:?}: {act}"));
                }
            }
        }
    }
    assert!(silent.is_empty(), "{silent:#?}");
}

#[test]
fn what_explains_itself_speaks_the_language_of_the_game() {
    for class in ClassId::ALL {
        let mut room = Room::new(class);
        for lang in [Lang::Chinese, Lang::English] {
            room.window(WINDOWS[0], lang);
            let mut wrong = BTreeSet::new();
            let mut said = 0;
            for page in [Page::None].into_iter().chain(PAGES) {
                room.open(page, Desk::default());
                let world = room.app.world_mut();
                let tips: Vec<Tip> = world.query::<&Tip>().iter(world).cloned().collect();
                let mut facts = SystemState::<Facts>::new(world);
                let facts = facts.get(world).expect("the facts about the hero");
                for card in tips.iter().flat_map(|tip| tip.cards(&facts, false)) {
                    let words = card.words();
                    said += words.len();
                    wrong.extend(words.into_iter().filter(|words| is_foreign(words, lang)));
                }
            }
            assert!(said > 100, "{class:?} {lang:?}: only {said} explanations");
            assert!(wrong.is_empty(), "{class:?} {lang:?}: {wrong:#?}");
        }
        Lang::Chinese.make_current();
    }
}

#[test]
fn every_skill_talent_and_thing_has_its_picture() {
    let room = Room::new(ClassId::Warden);
    let look = room.app.world().resource::<Look>();
    let mut missing = Vec::new();
    for id in ClassId::ALL {
        for branch in branches(id) {
            for talent in &branch.talents {
                if !look.has_sign(talent.id) {
                    missing.push(talent.id.to_string());
                }
            }
        }
        // These say themselves what they miss.
        for skill in &id.class().skills {
            look.skill_index(skill.id);
        }
        look.skill_index(&super::hud::bar::basic_of(id.class()));
    }
    for item in crate::loot::Item::every_kind() {
        look.thing_index(super::tip::shows(&item).id);
    }
    assert!(missing.is_empty(), "{missing:?}");
}

/// Empty places and lists are drawn by other lines than full ones.
#[test]
fn a_hero_who_owns_nothing_can_open_every_page() {
    let mut room = Room::new(ClassId::Warden);
    let mut faults = Vec::new();
    for class in ClassId::ALL {
        room.title();
        room.app.insert_resource(Record::new(class, 1));
        room.go(GameState::Playing);
        for size in [WINDOWS[0], (390.0, 844.0)] {
            room.window(size, Lang::Chinese);
            for page in PAGES {
                room.open(page, Desk::default());
                let what = format!("{class:?} {}x{} {page:?}", size.0, size.1);
                assert!(!room.words().is_empty(), "{what}: nothing is written");
                faults.extend(room.faults(&what));
            }
        }
        room.window(WINDOWS[0], Lang::Chinese);
    }
    assert!(faults.is_empty(), "{}\n{}", faults.len(), faults.join("\n"));
}

/// What is found out in the wilderness stands at no named place of the map.
#[test]
fn a_chest_of_the_wilderness_is_marked_on_the_round_map() {
    let mut room = Room::new(ClassId::Warden);
    let world = room.app.world_mut();
    let site = find_site(world, "chapel", Vec2::ZERO).expect("a chapel");
    let (chest, _) = site.chest().expect("its chest");
    let mut heroes = world.query_filtered::<&mut Transform, With<Hero>>();
    let mut hero = heroes.single_mut(world).expect("the hero");
    hero.translation = Vec3::new(chest.x + 2.0, hero.translation.y, chest.y);
    // The land around is built first.
    let start = Instant::now();
    let mut things = world.query_filtered::<&Transform, With<Usable>>();
    let there = |at: &Transform| at.translation.xz().distance(chest) < 0.1;
    while !things.iter(room.app.world()).any(there) {
        assert!(start.elapsed().as_secs() < 60, "no chest stands there");
        room.app.update();
        std::thread::sleep(Duration::from_millis(1));
    }
    room.rest();
    assert_eq!(room.signs("chest"), 1);
}

/// The characters a font file has a sign for.
fn letters_of(file: &str) -> HashSet<char> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/fonts")
        .join(file);
    let data = std::fs::read(path).expect("a font");
    let two = |at: usize| usize::from(u16::from_be_bytes([data[at], data[at + 1]]));
    let four = |at: usize| two(at) << 16 | two(at + 2);
    let table = (0..two(4))
        .map(|i| 12 + i * 16)
        .find(|at| &data[*at..*at + 4] == b"cmap")
        .map(|at| four(at + 8))
        .expect("a table of characters");
    let mut found = HashSet::new();
    for i in 0..two(table + 2) {
        let part = table + four(table + 4 + i * 8 + 4);
        match two(part) {
            4 => {
                let count = two(part + 6) / 2;
                for k in 0..count {
                    let last = two(part + 14 + k * 2);
                    let first = two(part + 16 + (count + k) * 2);
                    let codes = (first..=last).filter(|code| *code != 0xffff);
                    found.extend(codes.filter_map(|code| char::from_u32(code as u32)));
                }
            }
            12 => {
                for k in 0..four(part + 12) {
                    let (first, last) = (four(part + 16 + k * 12), four(part + 20 + k * 12));
                    found.extend((first..=last).filter_map(|code| char::from_u32(code as u32)));
                }
            }
            _ => {}
        }
    }
    found
}

#[test]
fn every_part_of_the_land_has_a_name() {
    for chapter in ChapterId::ALL {
        for (part, _) in place(chapter).parts() {
            let name = name_of_part(chapter, part).get();
            assert_ne!(name, chapter.title().get(), "{part} has none");
        }
    }
}

/// A new person needs a portrait (`tools/ui/paint.py`, `tools/ui/pictures.py`).
#[test]
fn everybody_who_speaks_has_a_face() {
    for chapter in ChapterId::ALL {
        let tale = tale(chapter);
        let folk = tale.things.iter().filter_map(|own| match &own.what {
            Thing::Folk(who) => Some(who),
            _ => None,
        });
        let lines = tale
            .steps
            .iter()
            .flat_map(|step| step.after.iter().chain(&step.every));
        for who in folk.chain(lines.map(|(who, _)| who)) {
            assert!(FACES.contains(&who.as_str()), "{who} has no face");
        }
    }
}

/// A new land needs a drawing (`tools/ui/chart.py`) and a line in `ui_charts.ron`.
#[test]
fn every_land_has_its_chart() {
    let charts: HashMap<String, (f32, f32, f32, f32)> = load_ron("ui_charts.ron");
    for chapter in ChapterId::ALL {
        let name = &place(chapter).name;
        let file = format!("assets/images/pages/chart_{name}.webp");
        assert!(charts.contains_key(name), "{name} is not in ui_charts.ron");
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(&file);
        assert!(path.exists(), "there is no {file}");
    }
}

#[test]
fn every_letter_of_every_text_is_in_the_fonts() {
    fn read(folder: &Path, ending: &str, all: &mut String) {
        for entry in std::fs::read_dir(folder).expect("a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                read(&path, ending, all);
            } else if path.to_string_lossy().ends_with(ending) {
                all.push_str(&std::fs::read_to_string(&path).expect("a text"));
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = String::new();
    read(&root.join("src"), ".rs", &mut all);
    read(&root.join("assets/data"), ".ron", &mut all);
    let used: BTreeSet<char> = all
        .chars()
        .filter(|c| {
            is_chinese(*c)
                || ('\u{3000}'..='\u{30ff}').contains(c)
                || ('\u{ff00}'..='\u{ffef}').contains(c)
        })
        .collect();
    assert!(used.len() > 500);
    for file in ["text.ttf", "strong.ttf", "title.ttf"] {
        let have = letters_of(file);
        let missing: String = used.iter().filter(|c| !have.contains(c)).collect();
        assert!(
            missing.is_empty(),
            "{file} lacks {missing}: run tools/ui/fonts.py"
        );
    }
}
