//! The pages: they lie over the world, which stands still under them. Each is drawn from
//! what the rules say, and drawn again when that has changed.

mod end;
mod figure;
mod hero;
mod journal;
mod options;
mod skills;
mod trade;

use super::look::{Form, Look, spot};
use super::motion::{Comes, Goes};
use super::parts::{Kit, Slides};
use super::press::{Act, Choice, Front, Pick, Stops, key_name};
use super::tip::{self, Facts, Tip, draw as draw_card};
use crate::chapter::ActiveChapter;
use crate::door::Curtain;
use crate::hero::{Arsenal, ClassId, Growth, Hero, Sheet};
use crate::input::key;
use crate::lang::{L, Lang};
use crate::loot::Gear;
use crate::quest::Journey;
use crate::record::Record;
use crate::settings::{Quality, Settings};
use crate::{GameState, Page};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::collections::HashMap;

pub use figure::stage;
pub use journal::home;
pub use options::{credits, settings};

pub fn plugin(app: &mut App) {
    app.init_resource::<Desk>()
        .init_resource::<Marks>()
        .add_plugins((figure::plugin, end::plugin))
        .add_systems(
            Update,
            (
                skills::look_at.run_if(in_state(Page::Skills)),
                turn.after(crate::hero::tally),
                (remember, slide).run_if(any_with_component::<Sheeted>),
            )
                .chain()
                .in_set(Turned),
        );
}

/// The page that is open is drawn after this.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Turned;

/// What lies open besides the page itself. It belongs to the interface alone.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Desk {
    /// Of the front page and the pause: the page itself or one that lies on it.
    pub front: Front,
    pub pick: Pick,
    /// Which half is shown where there is no room for both.
    pub side: usize,
    /// What is asked before it is done.
    pub ask: Option<(Act, L)>,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            front: Front::Title,
            pick: Pick::Nothing,
            side: 0,
            ask: None,
        }
    }
}

impl Desk {
    /// The hero who is looked at in the choice.
    pub fn class(&self) -> ClassId {
        match self.pick {
            Pick::Class(class) => class,
            _ => ClassId::default(),
        }
    }

    /// Takes away what lies on top; says whether there was anything.
    pub fn back(&mut self, touch: bool) -> bool {
        if self.ask.take().is_some() {
            return true;
        }
        // On a phone what is picked lies open; a hero who is chosen does not.
        if touch && !matches!(self.pick, Pick::Nothing | Pick::Class(_)) {
            self.pick = Pick::Nothing;
            return true;
        }
        if self.front != Front::Title {
            self.front = Front::Title;
            return true;
        }
        false
    }
}

/// The root of an open page.
#[derive(Component)]
pub struct Sheeted;

/// A list that stays where it was when its page is drawn anew.
#[derive(Component, Clone, Copy)]
pub struct Keeps(pub &'static str);

#[derive(Resource, Default)]
pub struct Marks(HashMap<&'static str, f32>);

fn remember(
    mut marks: ResMut<Marks>,
    lists: Query<(&Keeps, &ScrollPosition), Changed<ScrollPosition>>,
) {
    for (keeps, place) in &lists {
        marks.0.insert(keeps.0, place.y);
    }
}

/// A list of a page, moved by wheel and finger: as large as told, or as high as there is
/// room.
pub fn list(open: &Open, name: &'static str, gap: f32, size: Option<Vec2>) -> impl Bundle {
    let (mut node, scrolls) = super::press::list();
    node.row_gap = Val::Px(gap);
    if let Some(size) = size {
        (node.width, node.height) = (Val::Px(size.x), Val::Px(size.y));
        node.flex_shrink = 0.0;
    } else {
        node.min_height = Val::Px(0.0);
    }
    let at = open.marks.0.get(name).copied().unwrap_or(0.0);
    (
        node,
        scrolls,
        ScrollPosition(Vec2::new(0.0, at)),
        Keeps(name),
        super::press::more(&open.look),
    )
}

/// Everything a page is drawn from.
#[derive(SystemParam)]
pub struct Open<'w, 's> {
    pub form: Res<'w, Form>,
    pub look: Res<'w, Look>,
    pub settings: Res<'w, Settings>,
    pub desk: Res<'w, Desk>,
    pub record: Res<'w, Record>,
    pub journey: Res<'w, Journey>,
    pub chapter: Res<'w, ActiveChapter>,
    pub atlas: Res<'w, super::hud::map::Atlas>,
    pub books: Res<'w, super::title::Books>,
    pub paintings: Res<'w, super::title::Paintings>,
    pub last: Res<'w, end::Felled>,
    pub facts: Facts<'w, 's>,
    pub places: Query<'w, 's, &'static Transform, With<Hero>>,
    pub marks: Res<'w, Marks>,
    changed: Query<
        'w,
        's,
        (),
        (
            With<Hero>,
            Or<(
                Changed<Gear>,
                Changed<Growth>,
                Changed<Arsenal>,
                Changed<Sheet>,
            )>,
        ),
    >,
}

impl Open<'_, '_> {
    pub fn kit(&self) -> Kit<'_> {
        Kit {
            look: &self.look,
            form: *self.form,
        }
    }
}

/// What a page looks like depends on this, besides what the rules say. The language is the
/// one in which its words were written.
#[derive(Clone, Debug, PartialEq)]
struct Drawn(Option<Page>, Form, Lang, Quality, bool, Desk);

/// Draws the open page, takes away the one before.
fn turn(
    mut commands: Commands,
    state: Res<State<GameState>>,
    page: Res<State<Page>>,
    curtain: Option<Res<Curtain>>,
    open: Open,
    old: Query<Entity, With<Sheeted>>,
    mut drawn: Local<Option<Drawn>>,
) {
    // Before the play stands the title, which is no page of the game.
    let page = match state.get() {
        GameState::Loading => Some(Page::None),
        GameState::Menu if curtain.is_some() => Some(Page::None),
        GameState::Menu => None,
        GameState::Playing => Some(*page.get()),
    };
    if page == Some(Page::None) {
        if drawn.take().is_some() {
            for old in &old {
                leave(&mut commands, old);
            }
        }
        return;
    }
    let settings = &open.settings;
    let now = Drawn(
        page,
        *open.form,
        Lang::current(),
        settings.quality,
        settings.numbers,
        open.desk.clone(),
    );
    let other = !open.changed.is_empty()
        || open.facts.stock.is_changed()
        || open.journey.is_changed()
        || open.record.is_changed()
        || open.books.is_changed();
    if !other && drawn.as_ref() == Some(&now) {
        return;
    }
    // The same page with other words on it does not come in again.
    let new = drawn
        .as_ref()
        .is_none_or(|was| was.0 != page || was.5.front != now.5.front);
    for old in &old {
        if new {
            leave(&mut commands, old);
        } else {
            commands.entity(old).despawn();
        }
    }
    *drawn = Some(now);
    let mut root = commands.spawn((
        Name::new("Page"),
        Sheeted,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        GlobalZIndex(20),
    ));
    if new {
        root.insert(Comes::from(0.0, 14.0).within(0.18));
    }
    root.with_children(|root| match page {
        None => super::title::draw(root, &open),
        Some(Page::None) => {}
        Some(Page::Pause) => options::pause(root, &open),
        Some(Page::Hero) => hero::draw(root, &open),
        Some(Page::Skills) => skills::draw(root, &open),
        Some(Page::Journal) => journal::draw(root, &open),
        Some(Page::Trade) => trade::draw(root, &open),
        Some(Page::Fallen) => end::fallen(root, &open),
        Some(Page::End) => end::told(root, &open),
    });
    if let Some((yes, words)) = &open.desk.ask {
        root.with_children(|root| open.kit().ask(root, words.get(), yes.clone()));
    }
}

fn leave(commands: &mut Commands, page: Entity) {
    commands
        .entity(page)
        .try_remove::<(Sheeted, Comes)>()
        .try_insert(Goes::to(0.0, 8.0).within(0.12));
}

/// The sliders follow what is set.
pub fn slide(settings: Res<Settings>, mut parts: Query<(&Slides, &mut Node)>) {
    if !settings.is_changed() {
        return;
    }
    for (Slides(choice, knob), mut node) in &mut parts {
        let share = Val::Percent(share_of(*choice, &settings) * 100.0);
        if *knob > 0.0 {
            node.left = share;
        } else {
            node.width = share;
        }
    }
}

pub fn share_of(choice: Choice, settings: &Settings) -> f32 {
    match choice {
        Choice::All => settings.all,
        Choice::Effects => settings.effects,
        Choice::Music => settings.music,
        Choice::Shaking => settings.shaking,
        Choice::Lang(_) | Choice::Quality(_) | Choice::Numbers(_) => 0.0,
    }
}

/// The pages between which the tabs lead.
const TABS: [(Page, &str, L, KeyCode); 4] = [
    (Page::Hero, "hero", L("英雄", "Hero"), key::HERO),
    (Page::Skills, "skills", L("技能", "Skills"), key::LEARN),
    (Page::Journal, "journal", L("日志", "Journal"), key::JOURNAL),
    (Page::Pause, "options", L("选项", "Options"), key::BACK),
];

/// How high the tabs over a page stand.
pub fn tabs_high(form: &Form) -> f32 {
    if form.touch { 52.0 } else { 78.0 }
}

/// The tabs over a page and the way out of it.
fn tabs(root: &mut ChildSpawnerCommands, kit: &Kit, lit: Page) {
    let (wide, gap) = if kit.form.tall() {
        (76.0, 2.0)
    } else {
        kit.of((172.0, 4.0), (122.0, 4.0))
    };
    let count = TABS.len() as f32;
    let all = count * (wide + gap) - gap;
    let left = kit.of((kit.form.size.x - all) / 2.0, 10.0);
    root.spawn(Node {
        column_gap: Val::Px(gap),
        ..spot(left, kit.of(20.0, 5.0), all, kit.of(50.0, 44.0))
    })
    .with_children(|row| {
        for (page, sign, words, _) in TABS {
            // Upright there is only room for the signs.
            let words = if kit.form.tall() { "" } else { words.get() };
            kit.tab(row, Some(sign), words, page == lit, Act::Page(page), wide);
        }
    });
    way_out(root, kit);
}

/// The way out of a page, in the upper right corner of the window.
fn way_out(root: &mut ChildSpawnerCommands, kit: &Kit) {
    let size = kit.of(54.0, 46.0);
    let at = kit.of(
        spot(kit.form.size.x - 78.0, 18.0, size, size),
        spot(kit.form.size.x - 54.0, 4.0, size, size),
    );
    kit.round(
        root,
        "close",
        at,
        size,
        Act::Back,
        L("合上", "Close"),
        Some(key_name(key::BACK)),
    );
}

/// A sheet of black glass in bronze; `inside` is told how much room there is in it.
pub fn block(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    at: Rect,
    gap: f32,
    inside: impl FnOnce(&mut ChildSpawnerCommands, Vec2),
) {
    let edge = kit.of(Vec2::new(58.0, 50.0), Vec2::new(21.0, 19.0));
    let room = at.size() - 2.0 * edge;
    parent
        .spawn((spot(at.min.x, at.min.y, at.width(), at.height()), Stops))
        .with_children(|b| {
            b.spawn(kit.glass(kit.of("panel", "card"), kit.of(0.93, 0.90)));
            b.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(gap),
                ..spot(edge.x, edge.y, room.x, room.y)
            })
            .with_children(|c| inside(c, room));
        });
}

/// The room of a page under its tabs: as wide as asked for, never wider than the window.
pub fn room(form: &Form, wide: f32, high: f32) -> Rect {
    let top = tabs_high(form);
    if form.touch {
        return Rect::new(8.0, top, form.size.x - 8.0, form.size.y - 8.0);
    }
    let size = Vec2::new(
        wide.min(form.size.x - 48.0),
        high.min(form.size.y - top - 24.0),
    );
    let corner = Vec2::new(
        (form.size.x - size.x) / 2.0,
        top + (form.size.y - top - size.y) * 0.35,
    );
    Rect::from_corners(corner, corner + size)
}

/// What was picked with a finger: its card, and what can be done with it. Nothing is
/// ever bought, sold or thrown away by touching it once.
fn picked(root: &mut ChildSpawnerCommands, open: &Open, tip: &Tip, deeds: Vec<(L, Act, bool)>) {
    let kit = open.kit();
    let cards = tip.cards(&open.facts, true);
    let Some(card) = cards.first() else {
        return;
    };
    kit.over(root, 40, Act::Pick(Pick::Nothing), |kit, p| {
        const DEED: f32 = 142.0;
        let tall = kit.form.tall();
        let room = kit.form.size - Vec2::new(24.0, 8.0);
        // One below the other in a window that stands, beside each other in one that lies: the
        // thing, what is worn now, and what can be done.
        let (way, other_way) = if tall {
            (FlexDirection::Column, FlexDirection::Row)
        } else {
            (FlexDirection::Row, FlexDirection::Column)
        };
        let beside = if tall || deeds.is_empty() {
            0.0
        } else {
            DEED + 10.0
        };
        let abreast = if tall { 1.0 } else { cards.len() as f32 };
        let most = if tall || cards.len() > 1 {
            tip::WIDE
        } else {
            card.spread()
        };
        let wide = ((room.x - beside - 8.0 - 10.0 * (abreast - 1.0)) / abreast).min(most);
        let mut sheet = p.spawn((
            Node {
                max_width: Val::Px(room.x),
                max_height: Val::Px(room.y),
                flex_direction: way,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                row_gap: Val::Px(10.0),
                ..default()
            },
            Stops,
        ));
        sheet.with_children(|sheet| {
            let (mut node, scrolls) = super::press::list();
            node.min_height = Val::Px(0.0);
            node.max_height = Val::Px(room.y);
            sheet
                .spawn((node, scrolls, super::press::more(kit.look)))
                .with_children(|list| {
                    list.spawn(Node {
                        flex_direction: way,
                        align_items: AlignItems::FlexStart,
                        column_gap: Val::Px(10.0),
                        row_gap: Val::Px(8.0),
                        padding: UiRect::all(Val::Px(4.0)),
                        flex_shrink: 0.0,
                        ..default()
                    })
                    .with_children(|both| {
                        let each = Vec2::new(wide, room.y);
                        draw_card(both, kit.look, card, each, false);
                        for other in &cards[1..] {
                            draw_card(both, kit.look, other, each, true);
                        }
                    });
                });
            if !deeds.is_empty() {
                sheet
                    .spawn(Node {
                        flex_direction: other_way,
                        flex_shrink: 0.0,
                        column_gap: Val::Px(10.0),
                        row_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|r| {
                        for (words, act, may) in deeds {
                            kit.button(r, words.get(), act, DEED, may);
                        }
                    });
            }
        });
    });
}
