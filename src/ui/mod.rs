//! The interface: what is seen over the world, and what can be pressed. It reads the rules
//! and asks them for something with a `Wish`; it never changes them itself.

mod cursor;
mod hud;
mod keys;
mod look;
mod motion;
mod night;
mod page;
mod paint;
mod parts;
mod press;
#[cfg(test)]
mod tests;
mod tip;
mod title;

#[cfg(feature = "harness")]
pub use press::find;

use crate::chapter::ActiveChapter;
use crate::door::Curtain;
use crate::input::key;
use crate::lang::L;
use crate::quest::{Journey, Speech, Voice};
use crate::settings::Settings;
use crate::sound::Cue;
use crate::wish::Wish;
use crate::{GameState, Page};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use hud::say::Whisper;
use look::{Form, Look};
use night::Night;
use page::Desk;
use press::{Act, Choice, Front, Pick, Pressed};

pub struct InterfacePlugin {
    /// Played with fingers from the start; else the first touch decides.
    pub touch: bool,
}

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(paint::plugin)
            .insert_resource(Hands {
                always: self.touch,
                touched: false,
            })
            .init_resource::<Form>()
            .init_resource::<cursor::Cursor>()
            .init_resource::<Look>()
            .add_plugins((
                press::plugin,
                motion::plugin,
                night::plugin,
                tip::plugin,
                hud::plugin,
                page::plugin,
                title::plugin,
            ))
            .add_systems(PreUpdate, fit.after(bevy::input::InputSystems))
            .add_systems(
                Update,
                (
                    look::refine,
                    keys.run_if(not(in_state(GameState::Loading)))
                        .run_if(not(resource_exists::<Curtain>)),
                    cursor::steer
                        .run_if(in_state(GameState::Menu))
                        .run_if(not(resource_exists::<Curtain>)),
                    carry_out.before(crate::wish::own),
                )
                    .chain()
                    .before(page::Turned),
            );
    }
}

/// Whether fingers play.
#[derive(Resource)]
struct Hands {
    always: bool,
    touched: bool,
}

/// Side of a window below which it is a phone, whatever it is touched with.
const PHONE: f32 = 500.0;

/// Finds out how large everything is drawn, and for what kind of hand.
fn fit(
    windows: Query<&Window, With<PrimaryWindow>>,
    touches: Res<Touches>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut hands: ResMut<Hands>,
    mut form: ResMut<Form>,
    mut scale: ResMut<UiScale>,
    mut look: ResMut<Look>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if touches.any_just_pressed() {
        hands.touched = true;
    } else if buttons.get_just_pressed().next().is_some() {
        hands.touched = false;
    }
    let size = Vec2::new(window.width(), window.height());
    let touch = hands.always || hands.touched || size.min_element() < PHONE;
    let now = Form::of(size, window.scale_factor(), touch);
    if *form != now {
        *form = now;
        scale.0 = now.scale;
        look.resize(now.dots);
    }
}

/// The keys that open pages and close them.
fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    form: Res<Form>,
    page: Res<State<Page>>,
    mut next: ResMut<NextState<Page>>,
    mut desk: ResMut<Desk>,
    journey: Res<Journey>,
    chapter: Res<ActiveChapter>,
    mut speech: ResMut<Speech>,
    mut whispers: MessageWriter<Whisper>,
    mut cues: MessageWriter<Cue>,
) {
    let now = *page.get();
    if keys.just_pressed(key::BACK) {
        let reads = matches!(speech.current(), Some((Voice::Page(_), _)));
        if desk.bypass_change_detection().back(form.touch) {
            desk.set_changed();
            cues.write(Cue::say("ui_close"));
        } else if reads && now == Page::None {
            // What lies open over the world is put away first.
            speech.skip();
            cues.write(Cue::say("ui_close"));
        } else if *state.get() == GameState::Playing && !matches!(now, Page::Fallen | Page::End) {
            let to = if now == Page::None {
                Page::Pause
            } else {
                Page::None
            };
            turn_to(now, to, &mut next, &mut desk, &mut cues);
        }
        return;
    }
    if *state.get() != GameState::Playing || matches!(now, Page::Fallen | Page::End) {
        return;
    }
    let asked = [
        (key::HERO, Page::Hero),
        (key::LEARN, Page::Skills),
        (key::JOURNAL, Page::Journal),
        (key::MAP, Page::Journal),
    ];
    if let Some((_, page)) = asked.into_iter().find(|(key, _)| keys.just_pressed(*key)) {
        let to = if page == now { Page::None } else { page };
        turn_to(now, to, &mut next, &mut desk, &mut cues);
    } else if keys.just_pressed(key::HOME) && now == Page::None {
        if let Some(Act::Ask(act, words)) = page::home(&journey, chapter.0) {
            turn_to(now, Page::Journal, &mut next, &mut desk, &mut cues);
            desk.ask = Some((*act, words));
        } else {
            let words = L("还没有点亮灰井。", "You have not lit an ash well yet.");
            whispers.write(Whisper(words.get().to_string(), look::BLOOD));
            cues.write(Cue::say("ui_no"));
        }
    }
}

/// Opens a page with nothing else on the desk.
fn turn_to(
    now: Page,
    to: Page,
    next: &mut NextState<Page>,
    desk: &mut Desk,
    cues: &mut MessageWriter<Cue>,
) {
    cues.write(Cue::say(match (now, to) {
        (_, Page::None) => "ui_close",
        (Page::None, _) => "ui_open",
        _ => "page",
    }));
    *desk = Desk::default();
    next.set(to);
}

/// Does what was pressed.
fn carry_out(
    mut pressed: MessageReader<Pressed>,
    form: Res<Form>,
    page: Res<State<Page>>,
    mut next: ResMut<NextState<Page>>,
    mut desk: ResMut<Desk>,
    mut settings: ResMut<Settings>,
    mut speech: ResMut<crate::quest::Speech>,
    mut night: ResMut<Night>,
    mut wishes: MessageWriter<Wish>,
    mut cues: MessageWriter<Cue>,
    mut exit: MessageWriter<AppExit>,
) {
    for Pressed { act, at, held } in pressed.read() {
        match act {
            Act::Wish(wish) => {
                if Night::hides(wish) {
                    night.fall(wish.clone());
                } else {
                    wishes.write(wish.clone());
                }
                desk.ask = None;
                match wish {
                    // Who chooses a skill looks at it.
                    Wish::Skill(index) | Wish::Rune(index, _) => {
                        desk.pick = Pick::Skill(*index);
                    }
                    // The heroes of the title are not those of the play.
                    Wish::Begin(_) | Wish::Resume(_) | Wish::Leave | Wish::Rise | Wish::Again => {
                        *desk = Desk::default();
                    }
                    _ => desk.pick = Pick::Nothing,
                }
            }
            Act::Page(to) => {
                let now = *page.get();
                let to = if now == *to { Page::None } else { *to };
                turn_to(now, to, &mut next, &mut desk, &mut cues);
            }
            Act::Back => {
                if desk.back(form.touch) {
                    cues.write(Cue::say("ui_close"));
                } else if *page.get() != Page::None {
                    turn_to(*page.get(), Page::None, &mut next, &mut desk, &mut cues);
                }
            }
            Act::Set(choice) => {
                set(&mut settings, *choice, at.x);
                if !held {
                    cues.write(Cue::say("ui_press"));
                }
            }
            Act::Skip => {
                speech.skip();
                cues.write(Cue::say("ui_press"));
            }
            Act::Quit => {
                exit.write(AppExit::Success);
            }
            Act::Pick(Pick::Side(side)) => {
                desk.side = *side;
                desk.pick = Pick::Nothing;
                cues.write(Cue::say("ui_press"));
            }
            Act::Pick(pick) => {
                desk.pick = *pick;
                if let Pick::Bag(index) = pick {
                    wishes.write(Wish::Seen(*index));
                }
                cues.write(Cue::say(match pick {
                    Pick::Nothing => "ui_close",
                    Pick::Leaf(_) => "page",
                    _ => "ui_press",
                }));
            }
            Act::Ask(act, words) => {
                desk.ask = Some(((**act).clone(), *words));
                cues.write(Cue::say("ui_press"));
            }
            Act::Front(front) => {
                *desk = Desk {
                    front: *front,
                    ..default()
                };
                cues.write(Cue::say(match front {
                    Front::Title => "ui_close",
                    _ => "ui_open",
                }));
            }
            Act::Use => {
                cues.write(Cue::say("ui_press"));
            }
        }
    }
}

fn set(settings: &mut Settings, choice: Choice, at: f32) {
    match choice {
        Choice::Lang(lang) => settings.lang = lang,
        Choice::Quality(quality) => {
            settings.quality = quality;
            settings.by_hand = true;
        }
        Choice::Numbers(on) => settings.numbers = on,
        Choice::All => settings.all = at,
        Choice::Effects => settings.effects = at,
        Choice::Music => settings.music = at,
        Choice::Shaking => settings.shaking = at,
    }
}
