//! Before the play: the painting that lives, the loading with its bar, the title and the
//! choice of a hero.

use super::hud::bar::centred;
use super::look::{BONE, DIM, EMBER, FAINT, Fill, Form, GOLD, Ink, Look, column, row, spot};
use super::motion::{Comes, Goes, smooth};
use super::page::Open;
use super::paint::{Fade, Feed, Scene};
use super::parts::{Kit, gilded};
use super::press::{Act, Front, Glows, Pick, Stops, Warms};
use crate::GameState;
use crate::actor::Wardrobe;
use crate::chapter::{ActiveChapter, ChapterId};
use crate::door::{Arrived, Bound, Curtain, Needed, cast, open_chapter};
use crate::hero::ClassId;
use crate::lang::{L, Lang};
use crate::quest::tale;
use crate::record::Record;
use crate::ui::tip::{level_words, passive_sign};
use crate::wish::Wish;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

pub fn plugin(app: &mut App) {
    app.init_resource::<Paintings>()
        .init_resource::<Books>()
        .add_systems(Startup, send_for_pictures)
        .add_systems(
            OnEnter(GameState::Loading),
            (hang, wait_page).after(open_chapter),
        )
        .add_systems(
            OnEnter(GameState::Menu),
            ((open_books, send_ahead).chain(), hang),
        )
        .add_systems(
            Update,
            (
                tell.run_if(any_with_component::<Waiting>),
                live.run_if(any_with_component::<Scenery>),
                (
                    clear_away::<Waiting>.run_if(not(in_state(GameState::Loading))),
                    clear_away::<Gate>.run_if(in_state(GameState::Playing)),
                )
                    .run_if(not(resource_exists::<Curtain>)),
            ),
        );
}

/// The title is not shown without its own pictures, and no chapter without those of the pages.
fn send_for_pictures(look: Res<Look>, paintings: Res<Paintings>, mut needed: ResMut<Needed>) {
    let parts = |painting: &Painting| painting.parts.clone().map(Handle::untyped);
    needed.title.extend(look.for_title());
    needed.title.extend(parts(&paintings.gate));
    needed.chapter.extend(look.for_pages());
    needed.chapter.extend(parts(&paintings.bastion));
    needed.chapter.extend(parts(&paintings.dawn));
}

/// What the game calls itself: after the place where it begins.
fn name_of_game() -> &'static str {
    ChapterId::default().title().get()
}

/// The heroes that are written down, the last one first.
#[derive(Resource, Default)]
pub struct Books(pub Vec<Record>);

fn open_books(mut books: ResMut<Books>) {
    books.0 = ClassId::ALL.into_iter().filter_map(Record::of).collect();
    books
        .0
        .sort_by_key(|record| std::cmp::Reverse(record.order));
}

/// Whoever sets out next is most likely the one who did last. Their people are sent for while
/// the title stands.
fn send_ahead(books: Res<Books>, server: Res<AssetServer>, wardrobe: Option<ResMut<Wardrobe>>) {
    let last = books.0.first().map(|book| (book.chapter, book.class));
    let (chapter, class) = last.unwrap_or_default();
    if let Some(mut wardrobe) = wardrobe {
        wardrobe.make_ready(&server, &cast(chapter, class));
    }
}

impl Books {
    fn of(&self, class: ClassId) -> Option<&Record> {
        self.0.iter().find(|record| record.class == class)
    }

    /// What leads this hero into the play: the way so far, or a new one.
    pub fn next(&self, class: ClassId) -> Wish {
        if self.of(class).is_some() {
            Wish::Resume(class)
        } else {
            Wish::Begin(class)
        }
    }
}

/// A painting that lives, and the pictures it needs for that.
struct Painting {
    scene: Handle<Scene>,
    parts: [Handle<Image>; 2],
}

/// The gate before the play, what lies on the way into the second chapter, and the morning
/// after the end.
#[derive(Resource)]
pub struct Paintings {
    gate: Painting,
    bastion: Painting,
    dawn: Painting,
}

impl Painting {
    /// `about`: width over height, what must stay in the picture, sparks, fog.
    fn open(world: &mut World, path: &str, about: Vec4) -> Self {
        let server = world.resource::<AssetServer>().clone();
        let painting = server.load(format!("{path}.webp"));
        let plain = |settings: &mut bevy::image::ImageLoaderSettings| settings.is_srgb = false;
        let depth = server
            .load_builder()
            .with_settings(plain)
            .load(format!("{path}_depth.webp"));
        let parts = [painting.clone(), depth.clone()];
        let scene = world.resource_mut::<Assets<Scene>>().add(Scene {
            about,
            painting,
            depth,
        });
        Self { scene, parts }
    }

    fn is_there(&self, server: &AssetServer) -> bool {
        let mut parts = self.parts.iter();
        parts.all(|part| server.is_loaded_with_dependencies(part))
    }
}

impl FromWorld for Paintings {
    fn from_world(world: &mut World) -> Self {
        Self {
            gate: Painting::open(
                world,
                "images/ui/title",
                Vec4::new(1672.0 / 941.0, 0.755, 1.0, 1.0),
            ),
            bastion: Painting::open(
                world,
                "images/pages/bastion",
                Vec4::new(1344.0 / 768.0, 0.52, 0.15, 1.0),
            ),
            dawn: Painting::open(
                world,
                "images/pages/dawn",
                Vec4::new(1344.0 / 768.0, 0.62, 0.35, 0.8),
            ),
        }
    }
}

/// A painting on its wall, and how its light has settled.
#[derive(Component, Default)]
struct Scenery {
    age: f32,
    sway: Vec2,
    veil: f32,
    night: f32,
    /// How dark it stays; the title decides that for itself.
    dusk: Option<f32>,
}

fn wall(painting: &Painting, dusk: Option<f32>) -> impl Bundle + use<> {
    (
        Name::new("Painting"),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgb(0.004, 0.005, 0.008)),
        MaterialNode(painting.scene.clone()),
        Feed([0.0; 8]),
        Scenery {
            night: 1.0,
            dusk,
            ..default()
        },
    )
}

/// The painting before the play, over everything that belongs to it.
#[derive(Component)]
struct Gate;

fn hang(
    mut commands: Commands,
    state: Res<State<GameState>>,
    bound: Res<Bound>,
    chapter: Res<ActiveChapter>,
    server: Res<AssetServer>,
    paintings: Res<Paintings>,
    old: Query<(), (With<Gate>, Without<Goes>)>,
) {
    if !old.is_empty() {
        return;
    }
    let leads_on = *state.get() == GameState::Loading
        && *bound == Bound::Chapter
        && chapter.0 == ChapterId::HollowBastion
        && paintings.bastion.is_there(&server);
    let painting = if leads_on {
        &paintings.bastion
    } else {
        &paintings.gate
    };
    commands.spawn((Gate, wall(painting, None), GlobalZIndex(15)));
}

/// Behind the last words of the story.
pub fn dawn(parent: &mut ChildSpawnerCommands, paintings: &Paintings, upright: bool) {
    // In an upright window the words stand before the bright door.
    let dusk = if upright { 0.5 } else { 0.16 };
    parent.spawn(wall(&paintings.dawn, Some(dusk)));
}

fn clear_away<T: Component>(mut commands: Commands, old: Query<Entity, (With<T>, Without<Goes>)>) {
    for old in &old {
        commands
            .entity(old)
            .try_remove::<Stops>()
            .try_insert(Goes::to(0.0, 0.0).within(0.7));
    }
}

/// The painting follows the pointer a little and breathes by itself.
fn live(
    time: Res<Time<Real>>,
    state: Res<State<GameState>>,
    form: Res<Form>,
    server: Res<AssetServer>,
    paintings: Res<Paintings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut scenes: ResMut<Assets<Scene>>,
    mut there: Local<Vec<AssetId<Scene>>>,
    mut all: Query<(&mut Scenery, &mut Feed, &MaterialNode<Scene>)>,
) {
    for painting in [&paintings.gate, &paintings.bastion, &paintings.dawn] {
        let id = painting.scene.id();
        if !there.contains(&id) && painting.is_there(&server) {
            // What was bound before the pictures came is bound again.
            scenes.iter_mut().for_each(drop);
            there.push(id);
        }
    }
    let dt = time.delta_secs().min(0.1);
    let menu = *state.get() == GameState::Menu;
    let point = windows
        .single()
        .ok()
        .and_then(|window| {
            let size = Vec2::new(window.width(), window.height());
            Some(window.cursor_position()? / size * 2.0 - 1.0)
        })
        .unwrap_or_default();
    for (mut scenery, mut feed, painting) in &mut all {
        if !there.contains(&painting.0.id()) {
            continue;
        }
        scenery.age += dt;
        let t = scenery.age;
        let drift = Vec2::new((t * 0.13).sin() * 0.7, (t * 0.17 + 1.0).sin() * 0.5);
        let goal = drift + point;
        let glide =
            |from: f32, to: f32, speed: f32| from + (to - from) * (1.0 - (-dt * speed).exp());
        scenery.sway = Vec2::new(
            glide(scenery.sway.x, goal.x, 2.2),
            glide(scenery.sway.y, goal.y, 2.2),
        );
        // Words stand at the left on wide windows, below on tall ones.
        let words = (menu || scenery.dusk.is_some()) && !form.tall();
        scenery.veil = glide(scenery.veil, words as u8 as f32, 2.6);
        let dusk = scenery.dusk.unwrap_or(if menu { 0.0 } else { 0.46 });
        scenery.night = glide(scenery.night, dusk, 2.0);
        let zoom = 1.035 + 0.05 * (1.0 - smooth(t / 14.0));
        *feed = Feed([
            1.0,
            -0.0052 * scenery.sway.x,
            -0.0040 * scenery.sway.y,
            zoom,
            1.0,
            scenery.veil,
            scenery.night,
            0.0,
        ]);
    }
}

// ---- loading

/// The page that is seen while something arrives. It shows itself once it can be read.
#[derive(Component, Default)]
struct Waiting(f32);

/// The light in the bar, and how far it has come.
#[derive(Component, Default)]
struct Bar(f32);

/// The words under it.
#[derive(Component)]
struct Percent;

fn wait_page(
    mut commands: Commands,
    look: Res<Look>,
    form: Res<Form>,
    bound: Res<Bound>,
    chapter: Res<ActiveChapter>,
) {
    let kit = Kit {
        look: &look,
        form: *form,
    };
    let wide = kit.of(560.0, 300.0);
    // The name of a chapter is told when it opens.
    let (number, name) = match *bound {
        Bound::Title => (None, Some(name_of_game())),
        Bound::Chapter => (Some(chapter.0.number().get()), None),
    };
    commands
        .spawn((
            Name::new("Loading"),
            Waiting::default(),
            Fade(0.0),
            Stops,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                padding: UiRect::axes(Val::Px(16.0), Val::Px(kit.of(76.0, 30.0))),
                ..column(kit.of(16.0, 9.0))
            },
            GlobalZIndex(16),
        ))
        .with_children(|p| {
            if let Some(number) = number {
                p.spawn(kit.write(kit.text(21.0).of(DIM).lit().one_line(), number));
            }
            if let Some(name) = name {
                let ink = Ink::title(kit.fitting(kit.small(58.0), name));
                p.spawn((kit.write(ink.lit().centred().one_line(), name), gilded()));
            }
            p.spawn(Node {
                max_width: Val::Px(kit.of(720.0, 340.0)),
                ..default()
            })
            .with_child(kit.write(
                kit.text(19.0).of(BONE).lit().centred(),
                tale(chapter.0).tale.get(),
            ));
            p.spawn(Node {
                width: Val::Px(wide),
                height: Val::Px(30.0),
                margin: UiRect::top(Val::Px(kit.of(14.0, 4.0))),
                ..default()
            })
            .with_children(|bar| {
                bar.spawn((
                    spot(13.0, 10.0, wide - 26.0, 10.0),
                    kit.gauge(Fill::Learning),
                    Feed([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]),
                    Bar::default(),
                ));
                bar.spawn(kit.frame("gauge"));
            });
            p.spawn((
                kit.write(kit.text(16.0).of(DIM).lit().one_line(), ""),
                Percent,
            ));
            // The title is drawn with frames, which the bar has, and with icons: one as small as
            // a dot brings their shader in time.
            let first = &ClassId::default().class().skills[0];
            kit.medallion(p, first.id, 1.0, 0.0, false);
        });
}

/// How much has arrived.
fn tell(
    time: Res<Time<Real>>,
    server: Res<AssetServer>,
    look: Res<Look>,
    arrived: Res<Arrived>,
    mut pages: Query<(&mut Waiting, &mut Fade), Without<Goes>>,
    mut bars: Query<(&mut Bar, &mut Feed)>,
    mut words: Query<&mut Text, With<Percent>>,
) {
    let dt = time.delta_secs().min(0.1);
    if look.can_write(&server) {
        for (mut page, mut fade) in &mut pages {
            page.0 += dt;
            fade.0 = smooth(page.0 / 0.4);
        }
    }
    let mut percent = 0.0;
    for (mut bar, mut feed) in &mut bars {
        // It never goes back, and never jumps.
        bar.0 = bar
            .0
            .max(bar.0 + (arrived.share - bar.0) * (1.0 - (-dt * 9.0).exp()));
        [feed.0[1], feed.0[2]] = [bar.0; 2];
        percent = (bar.0 * 100.0).round();
    }
    let now = match Lang::current() {
        Lang::Chinese => format!("正在点燃灯火  {percent:.0}%"),
        Lang::English => format!("Lighting the lamps  {percent:.0}%"),
    };
    for mut words in &mut words {
        if words.0 != now {
            words.0.clone_from(&now);
        }
    }
}

// ---- the title and the choice of a hero

pub fn draw(root: &mut ChildSpawnerCommands, open: &Open) {
    match open.desk.front {
        Front::Title => title(root, open),
        Front::Classes => classes(root, open),
        Front::Options => super::page::settings(root, open),
        Front::Credits => super::page::credits(root, open),
    }
}

fn title(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let form = &kit.form;
    let tall = form.tall();
    let size = form.size;
    let left = kit.of(116.0, 34.0);
    let wide = kit.of(560.0, 330.0);
    let node = if tall {
        Node {
            align_items: AlignItems::Center,
            ..column(4.0)
        }
    } else {
        column(kit.of(6.0, 0.0))
    };
    // The name of the game.
    let top = if tall {
        74.0
    } else {
        kit.of(size.y * 0.17, 16.0)
    };
    let name = if tall { 54.0 } else { kit.of(104.0, 50.0) };
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(if tall { 0.0 } else { left }),
            top: Val::Px(top),
            width: if tall { Val::Percent(100.0) } else { Val::Auto },
            ..node.clone()
        },
        Comes::from(0.0, -10.0).within(0.6),
    ))
    .with_children(|n| {
        // In English there are more of them.
        let size = match Lang::current() {
            Lang::Chinese => name,
            Lang::English => name * 0.62,
        };
        let ink = Ink::title(kit.fitting(size, name_of_game()));
        n.spawn((kit.write(ink.lit().one_line(), name_of_game()), gilded()));
        let k = kit.of(0.86, 0.46);
        let piece = kit.known("flourish").size * k;
        n.spawn(Node {
            width: Val::Px(piece.x),
            height: Val::Px(piece.y),
            ..default()
        })
        .with_child(kit.scaled("flourish", piece / 2.0, k));
    });
    // What can be done.
    let mut lines: Vec<(String, Option<String>, Act)> = Vec::new();
    if let Some(last) = open.books.0.first() {
        let goal = tale(last.chapter)
            .steps
            .get(last.journey.step)
            .map(|step| step.goal.get())
            .unwrap_or_default();
        let who = format!(
            "{} · {} · {goal}",
            last.class.class().name.get(),
            level_words(last.growth.level)
        );
        lines.push((
            L("继续", "Continue").get().into(),
            Some(who),
            Act::Wish(Wish::Resume(last.class)),
        ));
    }
    let new = L("新的英雄", "New Hero").get().to_string();
    lines.push((new, None, Act::Front(Front::Classes)));
    let options = L("选项", "Options").get().to_string();
    lines.push((options, None, Act::Front(Front::Options)));
    let credits = L("制作名单", "Credits").get().to_string();
    lines.push((credits, None, Act::Front(Front::Credits)));
    if !cfg!(target_arch = "wasm32") {
        lines.push((L("离开", "Leave").get().into(), None, Act::Quit));
    }
    let below = kit.of(size.y * 0.13, if tall { 56.0 } else { 14.0 });
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: Val::Px(if tall { 0.0 } else { left - 14.0 }),
        bottom: Val::Px(below),
        width: if tall {
            Val::Percent(100.0)
        } else {
            Val::Px(wide)
        },
        row_gap: Val::Px(kit.of(6.0, 2.0)),
        ..node
    })
    .with_children(|menu| {
        for (i, (words, more, act)) in lines.into_iter().enumerate() {
            let high = kit.of(58.0, 46.0)
                + if more.is_some() {
                    kit.of(26.0, 12.0)
                } else {
                    0.0
                };
            menu.spawn((
                Node {
                    height: Val::Px(high),
                    padding: UiRect::horizontal(Val::Px(14.0)),
                    justify_content: JustifyContent::Center,
                    align_items: if tall {
                        AlignItems::Center
                    } else {
                        AlignItems::FlexStart
                    },
                    max_width: Val::Px(wide),
                    ..column(0.0)
                },
                act,
                Comes::from(-14.0, 0.0)
                    .within(0.3)
                    .after(0.12 + i as f32 * 0.05),
            ))
            .with_children(|line| {
                let (mut under, material, feed) = kit.faint("rule", 0.0, 0.0);
                // The line of bronze that lights up under the words.
                under.top = Val::Auto;
                under.height = Val::Px(24.0);
                under.bottom = Val::Px(-8.0);
                line.spawn((
                    under,
                    material,
                    feed,
                    Glows {
                        number: 0,
                        from: 0.0,
                        to: 1.0,
                    },
                ));
                let from = Color::srgb(0.82, 0.77, 0.68);
                line.spawn((
                    kit.write(
                        Ink::strong(kit.of(31.0, 23.0)).of(from).lit().one_line(),
                        words,
                    ),
                    Warms {
                        from,
                        to: Color::srgb(1.0, 0.80, 0.50),
                    },
                ));
                if let Some(more) = more {
                    line.spawn(kit.write(kit.text(16.0).of(DIM).lit().one_line(), more));
                }
            });
        }
    });
}

/// How a hero of this class fights, in one picture each; the chosen one says more.
fn classes(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let form = &kit.form;
    let (tall, touch) = (form.tall(), form.touch);
    let size = form.size;
    let picked = open.desk.class();
    // Night over the painting: the four stand in front of it.
    root.spawn((
        spot(0.0, 0.0, size.x, size.y),
        BackgroundColor(Color::srgba(0.004, 0.005, 0.009, 0.66)),
    ));
    let (card, gap) = if tall {
        (Vec2::new((size.x - 36.0) / 2.0, 206.0), 12.0)
    } else if touch {
        (Vec2::new(116.0, 250.0), 8.0)
    } else {
        (Vec2::new(272.0, (size.y - 470.0).min(500.0)), 20.0)
    };
    let columns = if tall { 2 } else { 4 };
    let all = columns as f32 * (card.x + gap) - gap;
    let left = if touch && !tall {
        14.0
    } else {
        (size.x - all) / 2.0
    };
    let top = kit.of(134.0, 56.0);
    root.spawn(centred(
        Vec2::new(
            if touch && !tall {
                left + all / 2.0
            } else {
                size.x / 2.0
            },
            kit.of(78.0, 28.0),
        ),
        kit.of(700.0, 260.0),
        kit.of(60.0, 34.0),
    ))
    .with_child((
        kit.write(
            Ink::title(kit.of(42.0, 23.0)).lit().one_line(),
            L("选择你的英雄", "Choose Your Hero").get(),
        ),
        gilded(),
    ));
    for (i, id) in ClassId::ALL.into_iter().enumerate() {
        let at = Vec2::new(
            left + (i % columns) as f32 * (card.x + gap),
            top + (i / columns) as f32 * (card.y + gap),
        );
        portrait(root, &kit, id, at, card, id == picked, open.books.of(id));
    }
    // What the chosen one is.
    let class = picked.class();
    let book = open.books.of(picked);
    let at = if tall {
        let from = top + 2.0 * (card.y + gap);
        Rect::new(14.0, from, size.x - 14.0, size.y - 66.0)
    } else if touch {
        Rect::new(left + all + 18.0, 54.0, size.x - 14.0, size.y - 66.0)
    } else {
        let from = top + card.y + 20.0;
        let sheet = Rect::new(left, from, left + all, (from + 196.0).min(size.y - 96.0));
        root.spawn(spot(
            sheet.min.x,
            sheet.min.y,
            sheet.width(),
            sheet.height(),
        ))
        .with_child(kit.glass("card", 0.86));
        Rect::from_corners(
            sheet.min + Vec2::new(36.0, 28.0),
            sheet.max - Vec2::new(36.0, 20.0),
        )
    };
    let words = |c: &mut ChildSpawnerCommands| {
        let first = class
            .skills
            .iter()
            .min_by_key(|skill| skill.level)
            .expect("every class has skills");
        let part = |c: &mut ChildSpawnerCommands, skill: Option<&str>, name: &str, text: &str| {
            c.spawn(Node {
                align_items: AlignItems::FlexStart,
                flex_basis: Val::Px(0.0),
                flex_grow: 1.0,
                ..row(kit.of(16.0, 9.0))
            })
            .with_children(|r| {
                let wide = kit.of(62.0, 38.0);
                let room = kit.of(at.width() / 2.0 - 93.0, at.width() - 47.0);
                match skill {
                    Some(id) => kit.medallion(r, id, wide, 0.0, true),
                    None => kit.emblem(r, passive_sign(picked), wide),
                }
                r.spawn(Node {
                    flex_shrink: 1.0,
                    ..column(1.0)
                })
                .with_children(|w| {
                    w.spawn(kit.write(kit.strong(20.0).of(GOLD).lit(), name));
                    let ink = kit.text(kit.of(18.0, 16.0)).of(BONE).lit();
                    w.spawn(kit.told(ink, text, room));
                });
            });
        };
        if touch {
            c.spawn(kit.write(kit.strong(17.0).of(GOLD).lit(), class.role.get()));
        }
        let ink = kit.text(kit.of(20.0, 18.0)).of(BONE).lit();
        c.spawn(kit.told(ink, class.story.get(), at.width()));
        let both = if touch {
            column(7.0)
        } else {
            Node {
                align_items: AlignItems::FlexStart,
                ..row(30.0)
            }
        };
        c.spawn(both).with_children(|r| {
            part(r, Some(first.id), first.name.get(), first.text.get());
            let own = &class.passive;
            part(r, None, own.name.get(), own.text.get());
        });
    };
    let (mut list, scrolls) = super::press::list();
    list.row_gap = Val::Px(kit.of(16.0, 8.0));
    // On a desk everything fits, and stands in the middle of its sheet.
    list.justify_content = kit.of(JustifyContent::Center, JustifyContent::FlexStart);
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(at.min.x),
            top: Val::Px(at.min.y),
            width: Val::Px(at.width()),
            height: Val::Px(at.height()),
            ..list
        },
        scrolls,
        super::press::more(kit.look),
    ))
    .with_children(words);
    // On, anew, back.
    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: Val::Px(if touch && !tall { at.min.x } else { 0.0 }),
        right: Val::Px(if touch && !tall { 14.0 } else { 0.0 }),
        bottom: Val::Px(kit.of(28.0, 12.0)),
        justify_content: JustifyContent::Center,
        ..row(kit.of(18.0, 8.0))
    })
    .with_children(|r| {
        let wide = kit.of(230.0, 104.0);
        kit.button(
            r,
            L("返回", "Back").get(),
            Act::Back,
            kit.of(170.0, 78.0),
            true,
        );
        let mut on = L("启程", "Set Out");
        if book.is_some() {
            let sure = L(
                "这位英雄的旅程将被新的取代。",
                "This hero's journey will be replaced by a new one.",
            );
            let anew = Act::Ask(Box::new(Act::Wish(Wish::Begin(picked))), sure);
            kit.button(r, L("重新启程", "Start Anew").get(), anew, wide, true);
            on = L("继续", "Continue");
        }
        let next = Act::Wish(open.books.next(picked));
        kit.button(r, on.get(), next, wide, true);
    });
}

fn portrait(
    root: &mut ChildSpawnerCommands,
    kit: &Kit,
    id: ClassId,
    at: Vec2,
    size: Vec2,
    lit: bool,
    book: Option<&Record>,
) {
    let class = id.class();
    // The chosen one steps forward into the light, the others stand in the dark.
    let ahead = if lit { kit.of(12.0, 3.0) } else { 0.0 };
    let (at, size) = (at - ahead, size + 2.0 * ahead);
    let mut place = root.spawn((spot(at.x, at.y, size.x, size.y), Act::Pick(Pick::Class(id))));
    if lit {
        // A fine rim of light, and a breath of it around.
        let light = [
            (Color::srgba(1.0, 0.72, 0.38, 0.50), kit.of(5.0, 3.0)),
            (Color::srgba(1.0, 0.44, 0.12, 0.17), kit.of(26.0, 11.0)),
        ];
        let light = light.map(|(color, soft)| ShadowStyle {
            color,
            blur_radius: Val::Px(soft),
            x_offset: Val::ZERO,
            y_offset: Val::ZERO,
            spread_radius: Val::ZERO,
        });
        place.insert((ZIndex(1), BoxShadow(light.to_vec())));
    }
    place.with_children(|c| {
        // The picture fills the frame, its middle in the middle.
        let inner = size - kit.of(16.0, 8.0);
        c.spawn(Node {
            overflow: Overflow::clip(),
            ..spot(
                (size.x - inner.x) / 2.0,
                (size.y - inner.y) / 2.0,
                inner.x,
                inner.y,
            )
        })
        .with_children(|p| {
            let high = (inner.x * 1.5).max(inner.y);
            let wide = high / 1.5;
            let light = if lit { 1.0 } else { 0.62 };
            p.spawn((
                spot((inner.x - wide) / 2.0, 0.0, wide, high),
                ImageNode {
                    image: kit.hero(id),
                    color: Color::srgb(light, light, light),
                    ..default()
                },
            ));
            // The words stand on night.
            p.spawn((
                spot(0.0, inner.y * 0.55, inner.x, inner.y * 0.45),
                BackgroundGradient::from(LinearGradient::to_bottom(vec![
                    ColorStop::percent(Color::srgba(0.004, 0.005, 0.009, 0.0), 0.0),
                    ColorStop::percent(Color::srgba(0.004, 0.005, 0.009, 0.94), 78.0),
                ])),
            ));
        });
        let (node, material, mut feed) = kit.frame("card");
        if lit {
            [feed.0[3], feed.0[4], feed.0[5], feed.0[6]] = [1.5, 2.3, 1.6, 0.95];
        }
        c.spawn((
            node,
            material,
            feed,
            Glows {
                number: 3,
                from: if lit { 1.5 } else { 0.6 },
                to: 1.6,
            },
        ));
        c.spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(kit.of(18.0, 6.0)),
            right: Val::Px(kit.of(18.0, 6.0)),
            bottom: Val::Px(kit.of(20.0, 11.0)),
            align_items: AlignItems::Center,
            ..column(kit.of(3.0, 1.0))
        })
        .with_children(|words| {
            let large = kit.of(25.0, if kit.form.tall() { 15.0 } else { 13.0 });
            let name = Ink::strong(large).of(if lit { BONE } else { DIM });
            // A long name takes two lines on the narrow cards of a phone.
            let name = name.lit().centred();
            let name = if kit.form.touch {
                name
            } else {
                name.one_line()
            };
            words.spawn(kit.write(name, class.name.get()));
            // The cards of a phone are too narrow for it.
            if !kit.form.touch {
                let ink = kit.text(15.0).of(if lit { GOLD } else { FAINT });
                words.spawn(kit.write(ink.lit().centred(), class.role.get()));
            }
            if let Some(book) = book {
                words.spawn(kit.write(
                    kit.strong(15.0).of(EMBER).lit().one_line(),
                    level_words(book.growth.level),
                ));
            }
        });
    });
}
