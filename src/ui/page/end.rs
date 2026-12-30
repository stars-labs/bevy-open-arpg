//! The hero has fallen; the story is told.

use super::Open;
use crate::GameState;
use crate::combat::{Hurt, Vitals};
use crate::foe::{Foe, Mind, Rank};
use crate::hero::Hero;
use crate::lang::{L, Lang};
use crate::loot::Rarity;
use crate::quest::tale;
use crate::ui::look::{BONE, DIM, GOLD, Ink, Look, column, even, haze, row, spot};
use crate::ui::motion::Comes;
use crate::ui::paint::Gilt;
use crate::ui::parts::{Kit, gilded};
use crate::ui::press::Act;
use crate::ui::tip;
use crate::wish::Wish;
use bevy::prelude::*;

/// Who has felled the hero, and in the fight with which boss.
#[derive(Resource, Clone, Debug, Default)]
pub struct Felled {
    by: Option<String>,
    boss: Option<String>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Felled>().add_systems(
        Update,
        watch
            .before(super::Turned)
            .run_if(in_state(GameState::Playing)),
    );
}

/// Remembers who struck last: the one who fells the hero may be gone when it is told.
fn watch(
    mut hurts: MessageReader<Hurt>,
    hero: Query<Entity, With<Hero>>,
    foes: Query<(&Foe, &Mind, &Vitals)>,
    mut felled: ResMut<Felled>,
) {
    let Ok(hero) = hero.single() else {
        return;
    };
    for hurt in hurts.read() {
        if hurt.to != hero {
            continue;
        }
        if let Some((foe, ..)) = hurt.by.and_then(|by| foes.get(by).ok()) {
            felled.by = Some(foe.name());
        }
        let boss = foes
            .iter()
            .find(|(foe, mind, vitals)| foe.rank == Rank::Boss && !vitals.dead && mind.fights());
        felled.boss = boss.map(|(foe, ..)| foe.name());
    }
}

/// A great word in the middle of the night.
fn great(parent: &mut ChildSpawnerCommands, kit: &Kit, words: &str, gilt: Gilt) {
    let look: &Look = kit.look;
    let ink = Ink::title(kit.fitting(kit.small(68.0), words));
    parent.spawn((
        look.write(ink.lit().centred().one_line(), words),
        gilt,
        Comes::softly().within(0.5).grown(1.06),
    ));
    let piece = kit.known("flourish").size * kit.of(0.8, 0.5);
    parent
        .spawn(Node {
            width: Val::Px(piece.x),
            height: Val::Px(piece.y),
            flex_shrink: 0.0,
            ..default()
        })
        .with_child(kit.scaled("flourish", piece / 2.0, kit.of(0.8, 0.5)));
}

/// Everything in the middle of the window.
fn whole(gap: f32) -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        padding: UiRect::horizontal(Val::Px(12.0)),
        ..column(gap)
    }
}

pub fn fallen(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let blood = Gilt {
        top: Color::srgb(1.0, 0.55, 0.40).to_linear(),
        middle: Color::srgb(0.78, 0.14, 0.09).to_linear(),
        bottom: Color::srgb(0.34, 0.03, 0.03).to_linear(),
    };
    // Who has done it stands over the one who lies there, what remains and the ways out below.
    let page = Node {
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect {
            top: Val::Px(kit.of(kit.form.size.y * 0.10, 22.0)),
            bottom: Val::Px(kit.of(kit.form.size.y * 0.13, 24.0)),
            ..UiRect::horizontal(Val::Px(12.0))
        },
        ..whole(0.0)
    };
    root.spawn(page).with_children(|c| {
        c.spawn(Node {
            align_items: AlignItems::Center,
            ..column(kit.of(12.0, 6.0))
        })
        .with_children(|words| {
            great(words, &kit, L("你倒下了", "You Have Fallen").get(), blood);
            if let Some(by) = &open.last.by {
                let by = match Lang::current() {
                    Lang::Chinese => format!("{by}夺走了你最后一口气"),
                    Lang::English => format!("{by} took your last breath"),
                };
                words.spawn(kit.write(kit.text(21.0).of(BONE).lit().centred(), by));
            }
        });
        c.spawn(Node {
            align_items: AlignItems::Center,
            ..column(kit.of(14.0, 9.0))
        })
        .with_children(|ways| {
            let hope = match (&open.last.boss, Lang::current()) {
                (Some(boss), Lang::Chinese) => format!("你给{boss}留下的伤，有一半再也不会愈合。"),
                (Some(boss), Lang::English) => {
                    format!("Half of the wounds you gave {boss} will never close.")
                }
                (None, _) => L(
                    "灰烬记得每一个名字。火还没有熄灭。",
                    "The ash remembers every name. The fire has not gone out.",
                )
                .get()
                .to_string(),
            };
            let ink = kit.text(18.0).of(BONE).lit().centred();
            ways.spawn((
                Node {
                    max_width: Val::Px(even(&hope, ink.size, kit.form.size.x - 40.0)),
                    margin: UiRect::bottom(Val::Px(kit.of(8.0, 2.0))),
                    ..default()
                },
                haze(0.62, kit.of(18.0, 11.0)),
            ))
            .with_child(kit.write(ink, hope));
            for (words, wish) in [
                (L("从余烬中站起", "Rise from the Embers"), Wish::Rise),
                (L("回到标题", "Back to the Title"), Wish::Leave),
            ] {
                let wide = kit.of(320.0, 250.0);
                kit.button(ways, words.get(), Act::Wish(wish), wide, true);
            }
        });
    });
}

/// The way in numbers.
pub fn told(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let Ok((arsenal, _, _, growth, gear, ..)) = open.facts.hero.single() else {
        return;
    };
    let tale = tale(open.chapter.0);
    let upright = kit.form.tall();
    crate::ui::title::dawn(root, &open.paintings, upright);
    // Beside the open door, as on the title.
    let page = if upright {
        whole(7.0)
    } else {
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexStart,
            ..spot(
                kit.of(116.0, 34.0),
                0.0,
                kit.of(690.0, 440.0),
                kit.form.size.y,
            )
        }
    };
    let page = Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(kit.of(18.0, 7.0)),
        ..page
    };
    root.spawn(page).with_children(|c| {
        great(c, &kit, L("灰烬安息", "The Ash Rests").get(), gilded());
        let words = L(
            "钟声停了。井边的灯还亮着，有人在等你回去。",
            "The bells are still. The lamp by the well burns on, and somebody waits for you there.",
        )
        .get();
        let ink = kit.text(19.0).of(BONE).lit();
        let room = if upright {
            kit.form.size.x - 48.0
        } else {
            kit.of(690.0, 440.0)
        };
        c.spawn(Node {
            width: Val::Px(even(words, ink.size, room)),
            ..default()
        })
        .with_child(kit.write(if upright { ink.centred() } else { ink }, words));
        let minutes = (open.record.time / 60.0).round() as u64;
        let time = match Lang::current() {
            Lang::Chinese if minutes < 60 => format!("{minutes} 分钟"),
            Lang::Chinese => format!("{} 小时 {} 分", minutes / 60, minutes % 60),
            Lang::English if minutes < 60 => format!("{minutes} min"),
            Lang::English => format!("{} h {} min", minutes / 60, minutes % 60),
        };
        let legends = gear
            .all_worn()
            .chain(&gear.bag)
            .filter(|item| item.rarity == Rarity::Legendary)
            .count();
        let numbers = [
            (L("用时", "Time"), time),
            (L("金币", "Gold"), tip::number(gear.gold as f32)),
            (L("传奇装备", "Legendary gear"), legends.to_string()),
            (
                L("残页", "Pages"),
                format!("{} / {}", open.record.pages.len(), tale.pages.len()),
            ),
        ];
        c.spawn(Node {
            margin: UiRect::top(Val::Px(kit.of(22.0, 6.0))),
            ..row(kit.of(16.0, 10.0))
        })
        .with_children(|who| {
            let ink = Ink::strong(kit.of(30.0, 20.0)).lit().one_line();
            who.spawn((kit.write(ink.of(GOLD), arsenal.class.name.get()), gilded()));
            let ink = kit.text(kit.of(21.0, 16.0)).of(DIM).lit().one_line();
            who.spawn(kit.write(ink, tip::level_words(growth.level)));
        });
        c.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            justify_content: if upright {
                JustifyContent::Center
            } else {
                JustifyContent::FlexStart
            },
            row_gap: Val::Px(8.0),
            margin: UiRect::bottom(Val::Px(kit.of(22.0, 6.0))),
            ..row(kit.of(20.0, 14.0))
        })
        .with_children(|r| {
            for (name, value) in numbers {
                r.spawn(Node {
                    // Four in a row, upright two and two.
                    width: Val::Px(kit.of(157.0, if upright { 150.0 } else { 99.0 })),
                    align_items: if upright {
                        AlignItems::Center
                    } else {
                        AlignItems::FlexStart
                    },
                    ..column(2.0)
                })
                .with_children(|n| {
                    n.spawn((
                        kit.write(
                            Ink::strong(kit.of(30.0, 20.0)).lit().one_line().of(GOLD),
                            value,
                        ),
                        gilded(),
                    ));
                    n.spawn(kit.write(kit.text(16.0).of(DIM).lit().one_line(), name.get()));
                });
            }
        });
        c.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(8.0),
            ..row(kit.of(16.0, 10.0))
        })
        .with_children(|ways| {
            for (words, wish) in [
                (L("再走一次这条路", "Walk the Road Again"), Wish::Again),
                (L("回到标题", "Back to the Title"), Wish::Leave),
            ] {
                let wide = kit.of(300.0, 190.0);
                kit.button(ways, words.get(), Act::Wish(wish), wide, true);
            }
        });
        let more = L(
            "你带着一切上路，而死者也随你变强。",
            "You keep all you have, and the dead have grown with you.",
        )
        .get();
        let ink = kit.text(16.0).of(DIM).lit();
        // It stands on snow and rubble.
        let place = Node {
            max_width: Val::Px(even(more, ink.size, room)),
            ..default()
        };
        c.spawn((place, haze(0.62, kit.of(16.0, 11.0))))
            .with_child(kit.write(if upright { ink.centred() } else { ink }, more));
    });
}
