//! The pause, the options, and whose work is in the game. The title shows the same sheets.

use super::{Open, block, list, room, share_of, tabs};
use crate::Page;
use crate::lang::{L, Lang};
use crate::settings::{Quality, Settings};
use crate::ui::keys;
use crate::ui::look::{BONE, DIM, GOLD, column, row};
use crate::ui::parts::Kit;
use crate::ui::press::{Act, Choice, Front};
use crate::wish::Wish;
use bevy::prelude::*;

/// The play stands still: everything that can be set, and the ways out.
pub fn pause(root: &mut ChildSpawnerCommands, open: &Open) {
    if open.desk.front == Front::Credits {
        return credits(root, open);
    }
    let kit = open.kit();
    tabs(root, &kit, Page::Pause);
    let at = sheet(&kit, WIDE, 814.0);
    block(root, &kit, at, kit.of(10.0, 6.0), |c, room| {
        kit.heading(c, L("暂停", "Paused").get());
        c.spawn(list(open, "options", kit.of(8.0, 4.0), None))
            .with_children(|l| choices(l, &kit, &open.settings, room.x));
        // Upright they take two lines.
        let wide = if kit.form.tall() {
            150.0
        } else {
            kit.of(204.0, 190.0)
        };
        c.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(8.0),
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..row(kit.of(14.0, 10.0))
        })
        .with_children(|b| {
            let home = L(
                "回到标题？你的旅程会被记下。",
                "Back to the title? Your way so far is written down.",
            );
            let leave = Act::Ask(Box::new(Act::Wish(Wish::Leave)), home);
            for (words, act) in [
                (L("继续", "Continue"), Act::Back),
                (L("制作名单", "Credits"), Act::Front(Front::Credits)),
                (L("回到标题", "Back to the Title"), leave),
            ] {
                kit.button(b, words.get(), act, wide, true);
            }
        });
    });
}

/// Room for what can be set and for the keys beside each other.
const WIDE: f32 = 1140.0;

/// A sheet in the middle of the window.
fn sheet(kit: &Kit, wide: f32, high: f32) -> Rect {
    room(&kit.form, wide, high)
}

/// Everything that can be set.
pub fn settings(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let at = sheet(&kit, WIDE, 740.0);
    block(root, &kit, at, kit.of(10.0, 6.0), |c, room| {
        kit.heading(c, L("选项", "Options").get());
        c.spawn(list(open, "options", kit.of(12.0, 4.0), None))
            .with_children(|l| choices(l, &kit, &open.settings, room.x));
    });
    super::way_out(root, &kit);
}

fn choices(parent: &mut ChildSpawnerCommands, kit: &Kit, settings: &Settings, wide: f32) {
    let form = &kit.form;
    let all = keys::count(form.touch);
    if form.tall() {
        slides(parent, kit, settings, 190.0);
        picks(parent, kit, settings, wide);
        controls(parent, kit);
        keys::list(parent, kit, 0..all);
        return;
    }
    let gap = kit.of(64.0, 28.0);
    let half = (wide - gap) / 2.0;
    let two = |parent: &mut ChildSpawnerCommands,
               left: &dyn Fn(&mut ChildSpawnerCommands),
               right: &dyn Fn(&mut ChildSpawnerCommands)| {
        let side = || Node {
            width: Val::Px(half),
            ..column(kit.of(8.0, 4.0))
        };
        parent
            .spawn(Node {
                align_items: AlignItems::FlexStart,
                flex_shrink: 0.0,
                ..row(gap)
            })
            .with_children(|r| {
                r.spawn(side()).with_children(left);
                r.spawn(side()).with_children(right);
            });
    };
    if form.touch {
        // On a phone that lies on its side everything stands in two columns.
        two(parent, &|c| slides(c, kit, settings, 200.0), &|c| {
            picks(c, kit, settings, half)
        });
        controls(parent, kit);
        let middle = all.div_ceil(2);
        two(parent, &|c| keys::list(c, kit, 0..middle), &|c| {
            keys::list(c, kit, middle..all)
        });
    } else {
        two(
            parent,
            &|c| {
                slides(c, kit, settings, 270.0);
                picks(c, kit, settings, half);
            },
            &|c| {
                controls(c, kit);
                keys::list(c, kit, 0..all);
            },
        );
    }
}

/// The name over the list of keys.
fn controls(parent: &mut ChildSpawnerCommands, kit: &Kit) {
    parent
        .spawn(Node {
            margin: UiRect::top(Val::Px(kit.of(4.0, 10.0))),
            flex_shrink: 0.0,
            ..default()
        })
        .with_child(kit.write(kit.strong(18.0).of(GOLD), L("操作", "Controls").get()));
}

/// What can be more or less.
fn slides(parent: &mut ChildSpawnerCommands, kit: &Kit, settings: &Settings, long: f32) {
    let slide = |parent: &mut ChildSpawnerCommands, name: L, choice: Choice| {
        line(parent, kit, name, |r| {
            kit.slider(r, choice, share_of(choice, settings), long);
        });
    };
    slide(parent, L("总音量", "Volume"), Choice::All);
    slide(parent, L("音效", "Effects"), Choice::Effects);
    slide(parent, L("音乐", "Music"), Choice::Music);
    slide(parent, L("画面震动", "Camera shake"), Choice::Shaking);
}

/// What is one or the other.
fn picks(parent: &mut ChildSpawnerCommands, kit: &Kit, settings: &Settings, wide: f32) {
    line(parent, kit, L("伤害数字", "Damage numbers"), |r| {
        let act = Act::Set(Choice::Numbers(!settings.numbers));
        kit.check(r, settings.numbers, act);
    });
    let each = kit
        .of(130.0, if kit.form.tall() { 72.0 } else { 92.0f32 })
        .min(wide / 4.0);
    line(parent, kit, L("画质", "Quality"), |r| {
        let of = |words, quality| {
            let act = Act::Set(Choice::Quality(quality));
            (words, settings.quality == quality, act)
        };
        kit.choice(
            r,
            &[
                of(L("低", "Low"), Quality::Low),
                of(L("中", "Medium"), Quality::Medium),
                of(L("高", "High"), Quality::High),
            ],
            each,
        );
    });
    line(parent, kit, L("语言", "Language"), |r| {
        // Each language is written in itself, so that everybody finds their own.
        let of = |words: &'static str, lang| {
            let act = Act::Set(Choice::Lang(lang));
            (L(words, words), settings.lang == lang, act)
        };
        kit.choice(
            r,
            &[of("中文", Lang::Chinese), of("English", Lang::English)],
            each * 1.2,
        );
    });
}

/// A name at the left, what is set at the right.
fn line(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    name: L,
    inside: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            min_height: Val::Px(kit.of(50.0, 46.0)),
            flex_shrink: 0.0,
            ..row(12.0)
        })
        .with_children(|r| {
            r.spawn(kit.write(kit.text(18.0).of(BONE).one_line(), name.get()));
            inside(r);
        });
}

/// The words the makers of the voices ask for: they stay as they are in both languages.
const CHOIR: &str = "Choir: VocalSet by Wilkins, Seetharaman, Wahl and Pardo, CC BY 4.0, changed";

/// What the work of others is called here, and theirs. Names stay as they are.
const CREDITS: [(L, &[&str]); 5] = [
    (L("音乐", "Music"), &[CHOIR]),
    (
        L("石头、泥土与树木的扫描", "Scans of stone, earth and wood"),
        &["Poly Haven, CC0"],
    ),
    (
        L("人物的骨架与动作", "Skeleton and moves of the figures"),
        &["Mesh2Motion, CC0"],
    ),
    (
        L("字体", "Typefaces"),
        &[
            "Noto Serif SC, SIL Open Font License 1.1",
            "Cinzel, SIL Open Font License 1.1",
            "Crimson Pro, SIL Open Font License 1.1",
        ],
    ),
    (L("引擎", "Engine"), &["Bevy, MIT / Apache 2.0"]),
];

pub fn credits(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let at = sheet(&kit, 820.0, 680.0);
    block(root, &kit, at, kit.of(12.0, 6.0), |c, _| {
        kit.heading(c, L("制作名单", "Credits").get());
        c.spawn(list(open, "credits", kit.of(20.0, 11.0), None))
            .with_children(|l| {
                for (name, lines) in CREDITS {
                    l.spawn(Node {
                        flex_shrink: 0.0,
                        ..column(kit.of(4.0, 2.0))
                    })
                    .with_children(|part| {
                        part.spawn(kit.write(kit.strong(18.0).of(GOLD), name.get()));
                        for words in lines {
                            part.spawn(kit.write(kit.text(17.0).of(BONE), *words));
                        }
                    });
                }
                l.spawn(kit.write(
                    kit.text(16.0).of(DIM),
                    L(
                        "其余一切：世界、人物、图画、声音与文字，皆为这部游戏而作。",
                        "Everything else, the world, its people, pictures, sounds and words, was made for this game.",
                    )
                    .get(),
                ));
            });
    });
    super::way_out(root, &kit);
}
