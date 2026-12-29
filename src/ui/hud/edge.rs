//! The edges of the picture: blood when life runs out, where a wound came from, the night
//! under a page, and the small signs that open the pages.

use crate::combat::{Hurt, Vitals};
use crate::hero::{Growth, Hero};
use crate::input::key;
use crate::lang::L;
use crate::loot::Gear;
use crate::ui::hud::map::turned;
use crate::ui::hud::{Hud, Shown};
use crate::ui::look::{BONE, EMBER, Form, Look, around, spot};
use crate::ui::motion::Comes;
use crate::ui::page::stage;
use crate::ui::paint::Feed;
use crate::ui::press::{Act, Glows, key_name};
use crate::ui::tip::Tip;
use crate::{GameState, Page};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Playing), hang)
        .add_systems(
            Update,
            (veil, fresh.run_if(any_with_component::<Hud>))
                .after(Shown)
                .run_if(in_state(GameState::Playing)),
        );
}

/// Lies over the world and under everything else.
#[derive(Component, Default)]
struct Edge {
    low: f32,
    dark: f32,
    /// Direction on the screen, and how fresh it is.
    wounds: [(f32, f32); 2],
}

fn hang(mut commands: Commands, look: Res<Look>) {
    commands.spawn((
        Name::new("Veil"),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        GlobalZIndex(-10),
        MaterialNode(look.veil.clone()),
        Feed::default(),
        Edge::default(),
        DespawnOnExit(GameState::Playing),
    ));
}

fn veil(
    time: Res<Time<Real>>,
    form: Res<Form>,
    page: Res<State<Page>>,
    hero: Query<(Entity, &Vitals), With<Hero>>,
    mut hurts: MessageReader<Hurt>,
    mut edges: Query<(&mut Edge, &mut Feed, &mut Visibility)>,
) {
    let Ok((hero, vitals)) = hero.single() else {
        return;
    };
    let dt = time.delta_secs();
    let glide = |from: f32, to: f32, speed: f32| from + (to - from) * (1.0 - (-dt * speed).exp());
    for (mut edge, mut feed, mut shown) in &mut edges {
        for wound in &mut edge.wounds {
            wound.1 = (wound.1 - dt / 0.75).max(0.0);
        }
        for hurt in hurts.read() {
            if hurt.to != hero || hurt.drain || hurt.life < 0.5 || hurt.way == Vec2::ZERO {
                continue;
            }
            let from = turned(-hurt.way);
            let way = from.y.atan2(from.x);
            let much = (0.45 + hurt.life / vitals.most * 3.0).min(1.0);
            let slot = usize::from(edge.wounds[0].1 > edge.wounds[1].1);
            edge.wounds[slot] = (way, much);
        }
        let share = if vitals.dead { 0.0 } else { vitals.share() };
        let low = ((0.36 - share) / 0.24).clamp(0.0, 1.0);
        let dark = match page.get() {
            Page::None => 0.0,
            Page::Fallen | Page::End => 1.0,
            _ => 0.86,
        };
        edge.low = glide(edge.low, low, 5.0);
        edge.dark = glide(edge.dark, dark, 14.0);
        if (edge.dark - dark).abs() < 0.004 {
            edge.dark = dark;
        }
        let [(way, much), (other, more)] = edge.wounds;
        // Where the hero stands on their page: hundredths of the width before the point,
        // share of the height behind it.
        let open = if *page.get() == Page::Hero {
            let (at, _) = stage(&form);
            (at.x / form.size.x * 100.0).floor() + (at.y / form.size.y).clamp(0.01, 0.99)
        } else {
            0.0
        };
        let now = [1.0, edge.low, way, much, other, more, edge.dark, open];
        feed.set_if_neq(Feed(now));
        let any = edge.low > 0.004 || edge.dark > 0.0 || much > 0.0 || more > 0.0;
        shown.set_if_neq(if any {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The page a small mark belongs to: there is something new on it.
#[derive(Component)]
struct Fresh(Page);

/// The signs that open the pages.
pub fn build(root: &mut ChildSpawnerCommands, look: &Look, form: &Form) {
    let all = [
        (
            Page::Hero,
            "hero",
            L("英雄与行囊", "Hero and Bag"),
            key::HERO,
        ),
        (
            Page::Skills,
            "skills",
            L("技能与天赋", "Skills and Talents"),
            key::LEARN,
        ),
        (
            Page::Journal,
            "journal",
            L("地图与日志", "Map and Journal"),
            key::JOURNAL,
        ),
        (
            Page::Pause,
            "options",
            L("暂停与选项", "Pause and Options"),
            key::BACK,
        ),
    ];
    // On a phone the round map opens the journal.
    let all: Vec<_> = all
        .into_iter()
        .filter(|(page, ..)| !form.touch || *page != Page::Journal)
        .collect();
    let (side, gap) = if form.touch { (44.0, 3.0) } else { (54.0, 4.0) };
    let wide = all.len() as f32 * (side + gap) - gap;
    // In an upright window they stand below each other, between the bars and the map.
    let upright = form.touch && form.tall();
    let room = if upright {
        Vec2::new(side, wide)
    } else {
        Vec2::new(wide, side)
    };
    let (left, top) = if upright {
        (form.size.x - 186.0, 7.0)
    } else if form.touch {
        (form.size.x - 140.0 - wide, 7.0)
    } else {
        (form.size.x - 20.0 - wide, form.size.y - side - 16.0)
    };
    root.spawn((
        Name::new("Pages"),
        spot(left, top, room.x, room.y),
        Comes::from(0.0, if form.touch { -30.0 } else { 40.0 }).within(0.22),
    ))
    .with_children(|b| {
        for (i, (page, sign, words, key)) in all.into_iter().enumerate() {
            let key = (!form.touch).then_some(key_name(key));
            let along = i as f32 * (side + gap);
            let (x, y) = if upright { (0.0, along) } else { (along, 0.0) };
            b.spawn((
                spot(x, y, side, side),
                Act::Page(page),
                Tip::Words(words, key),
            ))
            .with_children(|b| {
                let middle = Vec2::splat(side / 2.0);
                let size = look.known("round_m").size.x;
                b.spawn((
                    look.scaled("round_m", middle, side / size),
                    Glows {
                        number: 3,
                        from: 1.0,
                        to: 1.7,
                    },
                ));
                b.spawn((around(middle, side * 0.265), look.sign_image(sign, BONE)));
                b.spawn((
                    around(Vec2::new(side * 0.84, side * 0.16), side * 0.15),
                    look.sign_image("diamond", EMBER),
                    UiTransform::default(),
                    Visibility::Hidden,
                    Fresh(page),
                ));
            });
        }
    });
}

/// Shows the marks while something waits to be looked at.
fn fresh(
    time: Res<Time<Real>>,
    hero: Query<(&Gear, &Growth), With<Hero>>,
    mut marks: Query<(&Fresh, &mut Visibility, &mut UiTransform)>,
) {
    let Ok((gear, growth)) = hero.single() else {
        return;
    };
    for (fresh, mut shown, mut place) in &mut marks {
        let on = match fresh.0 {
            Page::Hero => gear.bag.iter().any(|item| item.new),
            Page::Skills => growth.open() > 0,
            _ => false,
        };
        shown.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if on {
            let breath = 1.0 + 0.12 * (time.elapsed_secs() * 3.0).sin();
            place.scale = Vec2::splat(breath);
        }
    }
}
