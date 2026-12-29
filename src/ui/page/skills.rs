//! Skills with their runes, and the three branches of talents.

use super::{Open, block, list, picked, room, tabs};
use crate::Page;
use crate::hero::{Arsenal, Growth, ROW, Skill, Slot, branches};
use crate::lang::{L, Lang};
use crate::ui::hud::bar::centred;
use crate::ui::look::{BONE, DIM, EMBER, FAINT, GOLD, Ink, column, row, spot};
use crate::ui::paint::Feed;
use crate::ui::parts::{Kit, LIGHT, gilded};
use crate::ui::press::{Act, Glows, Pick};
use crate::ui::tip::{
    Tip, fill, level_words, rune_name, rune_sign, rune_text, slot_key, slot_name,
};
use crate::wish::Wish;
use bevy::prelude::*;

const SLOTS: [Slot; 4] = [Slot::Step, Slot::Field, Slot::Finish, Slot::Great];

pub fn draw(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let Ok((arsenal, _, _, growth, ..)) = open.facts.hero.single() else {
        return;
    };
    let form = &kit.form;
    let whole = room(form, 1240.0, 800.0);
    if form.touch {
        let side = open.desk.side;
        block(root, &kit, whole, 6.0, |c, room| {
            c.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                flex_shrink: 0.0,
                ..row(10.0)
            })
            .with_children(|head| {
                let of = |i| Act::Pick(Pick::Side(i));
                kit.choice(
                    head,
                    &[
                        (L("技能", "Skills"), side == 0, of(0)),
                        (L("天赋", "Talents"), side == 1, of(1)),
                    ],
                    96.0,
                );
                if side == 1 {
                    points(head, &kit, growth);
                    forget(head, &kit, growth, 92.0);
                }
            });
            let left = Vec2::new(room.x, room.y - 50.0);
            if side == 1 {
                tree(c, &kit, arsenal, growth, left);
            } else if form.tall() {
                slots(c, &kit, arsenal, growth, open.desk.pick, left.x);
                kit.rule(c);
                c.spawn(list(open, "skill", 8.0, None))
                    .with_children(|l| detail(l, open, &kit, arsenal, growth, left.x));
            } else {
                c.spawn(Node {
                    column_gap: Val::Px(20.0),
                    height: Val::Px(left.y),
                    ..default()
                })
                .with_children(|r| {
                    let half = (left.x - 20.0) / 2.0;
                    let size = Some(Vec2::new(half, left.y));
                    r.spawn(list(open, "slots", 0.0, size))
                        .with_children(|l| slots(l, &kit, arsenal, growth, open.desk.pick, half));
                    r.spawn(list(open, "skill", 8.0, size))
                        .with_children(|l| detail(l, open, &kit, arsenal, growth, half));
                });
            }
        });
        if let Pick::Talent(branch, step) = open.desk.pick {
            let next = step == growth.taken(branch);
            let deeds = if next {
                vec![(
                    L("领悟", "Learn"),
                    Act::Wish(Wish::Learn(branch)),
                    growth.may_take(branch),
                )]
            } else {
                Vec::new()
            };
            picked(root, open, &Tip::Talent(branch, step), deeds);
        }
    } else {
        let (left, right) = (
            Rect::new(whole.min.x, whole.min.y, whole.min.x + 590.0, whole.max.y),
            Rect::new(whole.min.x + 604.0, whole.min.y, whole.max.x, whole.max.y),
        );
        block(root, &kit, left, 10.0, |c, room| {
            kit.heading(c, L("技能", "Skills").get());
            slots(c, &kit, arsenal, growth, open.desk.pick, room.x);
            kit.rule(c);
            c.spawn(list(open, "skill", 10.0, None))
                .with_children(|l| detail(l, open, &kit, arsenal, growth, room.x));
        });
        block(root, &kit, right, 10.0, |c, room| {
            c.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                flex_shrink: 0.0,
                ..row(10.0)
            })
            .with_children(|head| {
                head.spawn((
                    kit.write(
                        kit.title(24.0).of(GOLD).one_line(),
                        L("天赋", "Talents").get(),
                    ),
                    gilded(),
                ));
                points(head, &kit, growth);
            });
            kit.rule(c);
            tree(c, &kit, arsenal, growth, Vec2::new(room.x, room.y - 142.0));
            c.spawn(Node {
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|foot| forget(foot, &kit, growth, 210.0));
        });
    }
    tabs(root, &kit, Page::Skills);
}

/// The picture of a skill in its ring.
fn medallion(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    id: &str,
    size: f32,
    dim: f32,
    lit: bool,
) {
    parent
        .spawn(Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|m| {
            let ring = kit.known("round_m");
            let k = size / ring.size.x;
            let half = ring.spot("glass").z * k + 1.0;
            m.spawn((
                Node {
                    border_radius: BorderRadius::MAX,
                    ..spot(size / 2.0 - half, size / 2.0 - half, half * 2.0, half * 2.0)
                },
                MaterialNode(kit.skills.clone()),
                Feed([1.0, kit.skill_index(id), 0.0, 1.0, 0.0, 0.0, 0.0, dim]),
            ));
            let (node, material, mut feed) = kit.scaled("round_m", Vec2::splat(size / 2.0), k);
            if lit {
                [feed.0[4], feed.0[5], feed.0[6]] = [1.9, 1.35, 0.85];
            } else if dim > 0.0 {
                feed.0[3] = 0.6;
            }
            m.spawn((node, material, feed));
        });
}

/// The four places with the skills that may lie in them.
fn slots(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    arsenal: &Arsenal,
    growth: &Growth,
    pick: Pick,
    wide: f32,
) {
    let high = kit.of(82.0, 60.0);
    let key = kit.of(48.0, 0.0);
    for (at, slot) in SLOTS.into_iter().enumerate() {
        parent
            .spawn(Node {
                height: Val::Px(high),
                flex_shrink: 0.0,
                ..row(kit.of(8.0, 6.0))
            })
            .with_children(|r| {
                if !kit.form.touch {
                    r.spawn((
                        Node {
                            width: Val::Px(key - 8.0),
                            height: Val::Px(36.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Tip::Words(slot_name(slot), Some(slot_key(slot))),
                    ))
                    .with_children(|k| {
                        k.spawn(kit.frame("key"));
                        k.spawn(kit.write(Ink::strong(17.0).of(GOLD).one_line(), slot_key(slot)));
                    });
                }
                let skills = arsenal.class.skills.iter().enumerate();
                let own: Vec<_> = skills.filter(|(_, skill)| skill.slot == slot).collect();
                let each = (wide - key - 12.0) / 2.0;
                for (index, skill) in own {
                    let chosen = arsenal.chosen[at] == Some(index);
                    let known = skill.level <= growth.level;
                    one(
                        r,
                        kit,
                        skill,
                        index,
                        chosen,
                        known,
                        pick,
                        Vec2::new(each, high - 6.0),
                    );
                }
            });
    }
}

fn one(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    skill: &'static Skill,
    index: usize,
    chosen: bool,
    known: bool,
    pick: Pick,
    size: Vec2,
) {
    let act = if known && !chosen && !kit.form.touch {
        Act::Wish(Wish::Skill(index))
    } else {
        Act::Pick(Pick::Skill(index))
    };
    parent
        .spawn((
            Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                padding: UiRect::left(Val::Px(kit.of(8.0, 6.0))),
                ..row(kit.of(11.0, 8.0))
            },
            act,
            Tip::Skill(index),
        ))
        .with_children(|s| {
            let solid = if pick == Pick::Skill(index) { 1.0 } else { 0.0 };
            // A breath of light behind what is looked at.
            s.spawn((
                kit.frame("slot"),
                Glows {
                    number: 0,
                    from: solid,
                    to: 1.0,
                },
            ))
            .insert(Feed([
                solid,
                kit.index("slot"),
                0.0,
                1.0,
                1.0,
                1.0,
                1.0,
                0.5,
            ]));
            medallion(
                s,
                kit,
                skill.id,
                size.y - kit.of(12.0, 10.0),
                if known { 0.0 } else { 0.75 },
                chosen,
            );
            s.spawn(Node {
                flex_shrink: 1.0,
                ..column(0.0)
            })
            .with_children(|words| {
                let (name, state, colour) = if chosen {
                    (BONE, L("已装入", "In use").get().to_string(), EMBER)
                } else if known {
                    (DIM, L("可换上", "Known").get().to_string(), FAINT)
                } else {
                    (FAINT, level_words(skill.level), FAINT)
                };
                words.spawn(kit.write(kit.strong(17.0).of(name).one_line(), skill.name.get()));
                words.spawn(kit.write(kit.text(14.0).of(colour).one_line(), state));
            });
        });
}

/// What is looked at: a skill with its runes, or what the class is born with.
fn detail(
    parent: &mut ChildSpawnerCommands,
    open: &Open,
    kit: &Kit,
    arsenal: &Arsenal,
    growth: &Growth,
    wide: f32,
) {
    let Pick::Skill(index) = open.desk.pick else {
        let passive = &arsenal.class.passive;
        parent.spawn(kit.write(kit.strong(20.0).of(GOLD), passive.name.get()));
        parent.spawn(kit.write(kit.text(16.0).of(BONE), passive.text.get()));
        return;
    };
    let skill = &arsenal.class.skills[index];
    let cards = Tip::Skill(index).cards(&open.facts, true);
    let Some(card) = cards.into_iter().next() else {
        return;
    };
    fill(parent, kit.look, &card.bare(), false);
    if kit.form.touch
        && skill.level <= growth.level
        && arsenal.chosen[skill.slot as usize] != Some(index)
    {
        let act = Act::Wish(Wish::Skill(index));
        kit.button(
            parent,
            L("装入这项技能", "Use this skill").get(),
            act,
            200.0,
            true,
        );
    }
    let open_ = growth.level >= skill.rune_level();
    let words = if open_ {
        L("符文", "Rune").get().to_string()
    } else {
        match Lang::current() {
            Lang::Chinese => format!("符文 · {}后开启", level_words(skill.rune_level())),
            Lang::English => format!("Rune · from level {}", skill.rune_level()),
        }
    };
    parent.spawn(kit.write(kit.strong(16.0).of(if open_ { GOLD } else { FAINT }), words));
    parent
        .spawn(Node {
            flex_shrink: 0.0,
            align_items: AlignItems::Stretch,
            ..row(kit.of(12.0, 8.0))
        })
        .with_children(|r| {
            for (second, rune) in [(false, skill.runes.0), (true, skill.runes.1)] {
                let on = arsenal.runes[index] == Some(second);
                let mut place = r.spawn((
                    Node {
                        width: Val::Px((wide - kit.of(12.0, 8.0)) / 2.0),
                        padding: UiRect::all(Val::Px(kit.of(12.0, 9.0))),
                        align_items: AlignItems::FlexStart,
                        ..row(kit.of(10.0, 7.0))
                    },
                    Tip::Rune(index, second),
                ));
                if open_ {
                    place.insert(Act::Wish(Wish::Rune(index, (!on).then_some(second))));
                }
                place.with_children(|p| {
                    let (node, material, mut feed) = kit.glass("slot", 0.6);
                    if on {
                        [feed.0[4], feed.0[5], feed.0[6]] = [2.1, 1.3, 0.75];
                    } else if !open_ {
                        feed.0[3] = 0.55;
                    }
                    let mut frame = p.spawn((node, material, feed));
                    if open_ {
                        frame.insert(LIGHT);
                    }
                    let (sign, name, text) = match (open_, on) {
                        (false, _) => (FAINT, FAINT, FAINT),
                        (true, false) => (DIM, DIM, DIM),
                        (true, true) => (EMBER, BONE, BONE),
                    };
                    p.spawn(kit.sign(rune_sign(rune), kit.of(34.0, 26.0), sign));
                    p.spawn(Node {
                        flex_shrink: 1.0,
                        ..column(1.0)
                    })
                    .with_children(|words| {
                        words.spawn(kit.write(kit.strong(16.0).of(name), rune_name(rune).get()));
                        words.spawn(kit.write(kit.text(14.0).of(text), rune_text(rune).get()));
                    });
                });
            }
        });
}

/// How many talents can still be learned.
fn points(parent: &mut ChildSpawnerCommands, kit: &Kit, growth: &Growth) {
    let open = growth.open();
    let words = match (Lang::current(), open) {
        (Lang::Chinese, 0) => "没有可用的天赋点".to_string(),
        (Lang::Chinese, _) => format!("可领悟 {open} 点"),
        (Lang::English, 0) => "No points left".to_string(),
        (Lang::English, 1) => "1 point to spend".to_string(),
        (Lang::English, _) => format!("{open} points to spend"),
    };
    parent.spawn(row(8.0)).with_children(|r| {
        if open > 0 {
            r.spawn(kit.sign("diamond", kit.of(17.0, 14.0), EMBER));
        }
        let colour = if open > 0 { EMBER } else { FAINT };
        r.spawn(kit.write(kit.strong(17.0).of(colour).one_line(), words));
    });
}

fn forget(parent: &mut ChildSpawnerCommands, kit: &Kit, growth: &Growth, wide: f32) {
    let any = (0..3).any(|branch| growth.taken(branch) > 0);
    let words = L(
        "忘却所有天赋，收回全部天赋点？",
        "Forget every talent and get all points back?",
    );
    let act = Act::Ask(Box::new(Act::Wish(Wish::Unlearn)), words);
    kit.button(parent, L("全部忘却", "Forget all").get(), act, wide, any);
}

/// Three branches of five steps; the fifth is a crown, and only one hero's head carries one.
/// Upright they grow from the ground, on a lying phone from left to right.
fn tree(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    arsenal: &Arsenal,
    growth: &Growth,
    room: Vec2,
) {
    let class = arsenal.class.id;
    let lies = kit.form.touch && !kit.form.tall();
    let all = branches(class);
    parent
        .spawn(Node {
            width: Val::Px(room.x),
            height: Val::Px(room.y),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|t| {
            for (b, branch) in all.iter().enumerate() {
                // Where the steps stand, and where the name of the branch.
                let lane = if lies { room.y / 3.0 } else { room.x / 3.0 };
                let across = lane * (b as f32 + 0.5);
                let (start, pitch) = if lies {
                    (150.0, (room.x - 150.0 - 44.0) / (ROW as f32 - 1.0))
                } else {
                    let high = room.y - kit.of(76.0, 70.0);
                    (
                        room.y - kit.of(76.0, 66.0),
                        (high - kit.of(62.0, 40.0)) / (ROW as f32 - 1.0),
                    )
                };
                let at = |step: usize| {
                    if lies {
                        Vec2::new(start + step as f32 * pitch, across - 6.0)
                    } else {
                        Vec2::new(across, start - step as f32 * pitch)
                    }
                };
                let taken = growth.taken(b);
                for step in 1..ROW {
                    let (from, to) = (at(step - 1), at(step));
                    let (low, high) = (from.min(to), from.max(to));
                    let lit = step < taken;
                    let next = step == taken;
                    let colour = if lit {
                        Color::srgb(0.95, 0.52, 0.18)
                    } else if next {
                        Color::srgb(0.45, 0.33, 0.20)
                    } else {
                        Color::srgb(0.17, 0.15, 0.13)
                    };
                    t.spawn((
                        spot(
                            low.x - 1.5,
                            low.y - 1.5,
                            high.x - low.x + 3.0,
                            high.y - low.y + 3.0,
                        ),
                        BackgroundColor(colour),
                    ));
                }
                for (step, talent) in branch.talents.iter().enumerate() {
                    node(
                        t,
                        kit,
                        growth,
                        b,
                        step,
                        talent.id,
                        at(step),
                        talent.name.get(),
                    );
                }
                let name = kit.write(
                    kit.strong(18.0)
                        .of(if taken > 0 { GOLD } else { DIM })
                        .centred(),
                    branch.name.get(),
                );
                if lies {
                    t.spawn(centred(Vec2::new(54.0, across - 6.0), 108.0, 40.0))
                        .with_child(name);
                } else {
                    t.spawn(centred(Vec2::new(across, room.y - 13.0), lane - 6.0, 26.0))
                        .with_child(name);
                }
            }
        });
}

fn node(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    growth: &Growth,
    branch: usize,
    step: usize,
    id: &str,
    at: Vec2,
    name: &str,
) {
    let taken = growth.taken(branch);
    let crown = step + 1 == ROW;
    let have = step < taken;
    let may = step == taken && growth.may_take(branch);
    let size: f32 = kit.of(
        if crown { 98.0 } else { 74.0 },
        if crown { 60.0 } else { 50.0 },
    );
    let mut place = parent.spawn((
        spot(at.x - size / 2.0, at.y - size / 2.0, size, size),
        Tip::Talent(branch, step),
    ));
    if kit.form.touch {
        place.insert(Act::Pick(Pick::Talent(branch, step)));
    } else if may {
        place.insert(Act::Wish(Wish::Learn(branch)));
    }
    place.with_children(|n| {
        let name = if crown { "crown" } else { "round_m" };
        let ring = kit.known(name);
        let k = size / ring.size.x;
        let middle = Vec2::splat(size / 2.0);
        let glass = ring.spot("glass").z * k;
        n.spawn((
            Node {
                border_radius: BorderRadius::MAX,
                ..spot(
                    size / 2.0 - glass,
                    size / 2.0 - glass,
                    glass * 2.0,
                    glass * 2.0,
                )
            },
            BackgroundColor(if have {
                Color::srgb(0.17, 0.065, 0.022)
            } else {
                Color::srgb(0.022, 0.024, 0.031)
            }),
        ));
        let colour = if have {
            Color::srgb(1.0, 0.74, 0.40)
        } else if may {
            BONE
        } else {
            FAINT
        };
        let half = glass * 0.72;
        n.spawn((
            spot(size / 2.0 - half, size / 2.0 - half, half * 2.0, half * 2.0),
            kit.sign_image(id, colour),
        ));
        let (node, material, mut feed) = kit.scaled(name, middle, k);
        if have {
            [feed.0[4], feed.0[5], feed.0[6]] = [1.8, 1.25, 0.8];
        } else if !may {
            feed.0[3] = 0.62;
        }
        let mut frame = n.spawn((node, material, feed));
        if may {
            frame.insert(LIGHT);
        }
        if may {
            kit.fresh(n, Vec2::new(size * 0.86, size * 0.14), kit.of(19.0, 15.0));
        }
    });
    let wide = kit.of(176.0, 104.0);
    let colour = if have {
        BONE
    } else if may {
        DIM
    } else {
        FAINT
    };
    parent
        .spawn(centred(
            Vec2::new(at.x, at.y + size / 2.0 + kit.of(12.0, 8.0)),
            wide,
            20.0,
        ))
        .with_child(kit.write(kit.text(15.0).of(colour).lit().centred().one_line(), name));
}
