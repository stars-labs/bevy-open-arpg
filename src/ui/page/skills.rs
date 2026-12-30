//! Skills with their runes, and the three branches of talents.

use super::{Desk, Open, block, list, picked, room, tabs};
use crate::Page;
use crate::hero::{Arsenal, Growth, ROW, Skill, Slot, branches};
use crate::lang::{L, Lang};
use crate::ui::hud::bar::centred;
use crate::ui::look::{BONE, DIM, EMBER, FAINT, Form, GOLD, Ink, column, row, spot};
use crate::ui::parts::{Kit, LIGHT};
use crate::ui::press::{Act, Glows, Pick, Under};
use crate::ui::tip::{
    PATIENCE, Tip, fill, level_words, passive_sign, rune_name, rune_sign, rune_text, slot_key,
    slot_name,
};
use crate::wish::Wish;
use bevy::prelude::*;

const SLOTS: [Slot; 4] = [Slot::Step, Slot::Field, Slot::Finish, Slot::Great];

/// A skill of the list; the panel says about it what elsewhere a card would.
#[derive(Component)]
pub struct Listed(usize);

/// Who rests the mouse on a skill reads about it in the panel, until it rests on another.
pub fn look_at(form: Res<Form>, under: Res<Under>, skills: Query<&Listed>, mut desk: ResMut<Desk>) {
    if form.touch || under.unasked || under.since < PATIENCE.0 {
        return;
    }
    if let Some(Listed(index)) = under.node.and_then(|node| skills.get(node).ok()) {
        desk.set_if_neq(Desk {
            pick: Pick::Skill(*index),
            ..desk.clone()
        });
    }
}

pub fn draw(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let Ok((arsenal, _, _, growth, ..)) = open.facts.hero.single() else {
        return;
    };
    let form = &kit.form;
    let whole = room(form, 1240.0, 860.0);
    let looked = match open.desk.pick {
        Pick::Skill(index) => index,
        _ => arsenal.chosen[0].unwrap_or(0),
    };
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
                if side == 1 && !form.tall() {
                    points(head, &kit, growth);
                    forget(head, &kit, growth, 92.0);
                }
            });
            let mut left = Vec2::new(room.x, room.y - 50.0);
            if side == 1 && form.tall() {
                left.y -= 52.0;
                c.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    flex_shrink: 0.0,
                    ..row(10.0)
                })
                .with_children(|under| {
                    points(under, &kit, growth);
                    forget(under, &kit, growth, 104.0);
                });
            }
            if side == 1 {
                tree(c, &kit, arsenal, growth, left);
            } else if form.tall() {
                slots(c, &kit, arsenal, growth, looked, Vec2::new(left.x, 66.0));
                kit.rule(c);
                c.spawn(list(open, "skill", 8.0, None))
                    .with_children(|l| detail(l, open, &kit, arsenal, growth, looked, left.x));
            } else {
                c.spawn(Node {
                    column_gap: Val::Px(20.0),
                    height: Val::Px(left.y),
                    ..default()
                })
                .with_children(|r| {
                    let half = (left.x - 20.0) / 2.0;
                    let size = Some(Vec2::new(half, left.y));
                    // All four rows are seen, and still high enough for a finger.
                    let each = Vec2::new(half, (left.y / 4.0).clamp(50.0, 66.0));
                    r.spawn(list(open, "slots", 0.0, size))
                        .with_children(|l| slots(l, &kit, arsenal, growth, looked, each));
                    r.spawn(list(open, "skill", 8.0, size))
                        .with_children(|l| detail(l, open, &kit, arsenal, growth, looked, half));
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
            Rect::new(whole.min.x, whole.min.y, whole.min.x + 640.0, whole.max.y),
            Rect::new(whole.min.x + 654.0, whole.min.y, whole.max.x, whole.max.y),
        );
        block(root, &kit, left, 10.0, |c, room| {
            kit.heading(c, L("技能", "Skills").get());
            // In a low window the rows close up, so that all below them is seen.
            let low = ((980.0 - form.size.y) * 0.25).clamp(0.0, 8.0);
            slots(
                c,
                &kit,
                arsenal,
                growth,
                looked,
                Vec2::new(room.x, 70.0 - low),
            );
            kit.rule(c);
            c.spawn(list(open, "skill", 10.0, None))
                .with_children(|l| detail(l, open, &kit, arsenal, growth, looked, room.x));
        });
        block(root, &kit, right, 10.0, |c, room| {
            kit.heading_with(c, L("天赋", "Talents").get(), |head| {
                points(head, &kit, growth);
            });
            tree(c, &kit, arsenal, growth, Vec2::new(room.x, room.y - 138.0));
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

/// The four places with the skills that may lie in them, each row that large.
fn slots(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    arsenal: &Arsenal,
    growth: &Growth,
    looked: usize,
    each: Vec2,
) {
    let Vec2 { x: wide, y: high } = each;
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
                let each = (wide - key - kit.of(12.0, 6.0)) / 2.0;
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
                        index == looked,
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
    looked: bool,
    size: Vec2,
) {
    let act = if known && !chosen && !kit.form.touch {
        Act::Wish(Wish::Skill(index))
    } else {
        Act::Pick(Pick::Skill(index))
    };
    let mut place = parent.spawn((
        Node {
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            padding: UiRect {
                left: Val::Px(kit.of(8.0, 6.0)),
                right: Val::Px(11.0),
                ..default()
            },
            ..row(kit.of(11.0, 8.0))
        },
        act,
        Listed(index),
    ));
    if kit.form.touch {
        place.insert(Tip::Skill(index));
    }
    place.with_children(|s| {
        let solid = if looked { 1.0 } else { 0.0 };
        // A breath of light behind what is looked at.
        s.spawn((
            kit.faint("slot", solid, 0.5),
            Glows {
                number: 0,
                from: solid,
                to: 1.0,
            },
        ));
        let dim = if known { 0.0 } else { 0.75 };
        kit.medallion(
            s,
            skill.id,
            (size.y - 12.0).min(kit.of(52.0, 44.0)),
            dim,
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
                (DIM, L("可换上", "Available").get().to_string(), FAINT)
            } else {
                (FAINT, level_words(skill.level), FAINT)
            };
            // On the narrow places of a phone a long name takes two lines.
            let ink = kit.strong(kit.of(17.0, 15.0)).of(name);
            let ink = if kit.form.touch { ink } else { ink.one_line() };
            words.spawn(kit.write(ink, skill.name.get()));
            words.spawn(kit.write(kit.text(14.0).of(colour).one_line(), state));
        });
    });
}

/// The skill that is looked at with its runes, and what the class is born with.
fn detail(
    parent: &mut ChildSpawnerCommands,
    open: &Open,
    kit: &Kit,
    arsenal: &Arsenal,
    growth: &Growth,
    index: usize,
    wide: f32,
) {
    let skill = &arsenal.class.skills[index];
    let cards = Tip::Skill(index).cards(&open.facts, true);
    let Some(card) = cards.into_iter().next() else {
        return;
    };
    fill(parent, kit.look, &card.bare(), wide, false);
    if kit.form.touch
        && skill.level <= growth.level
        && arsenal.chosen[skill.slot as usize] != Some(index)
    {
        let act = Act::Wish(Wish::Skill(index));
        let words = L("装入这项技能", "Use this skill").get();
        parent.spawn(row(0.0)).with_children(|r| {
            kit.button(r, words, act, 200.0, true);
        });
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
    // One below the other where the page is narrow.
    let upright = kit.form.tall();
    let each = if upright {
        wide
    } else {
        (wide - kit.of(12.0, 8.0)) / 2.0
    };
    parent
        .spawn(Node {
            flex_shrink: 0.0,
            flex_direction: if upright {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            },
            align_items: AlignItems::Stretch,
            column_gap: Val::Px(kit.of(12.0, 8.0)),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|r| {
            let (left, right) = (12.0, kit.of(14.0, 13.0));
            let (sign_size, gap) = (kit.of(34.0, 26.0), kit.of(10.0, 7.0));
            for (second, rune) in [(false, skill.runes.0), (true, skill.runes.1)] {
                let on = arsenal.runes[index] == Some(second);
                let mut place = r.spawn(Node {
                    width: Val::Px(each),
                    padding: UiRect {
                        left: Val::Px(left),
                        right: Val::Px(right),
                        top: Val::Px(if upright { 13.0 } else { kit.of(12.0, 10.0) }),
                        bottom: Val::Px(kit.of(12.0, 13.0)),
                    },
                    align_items: AlignItems::FlexStart,
                    ..row(gap)
                });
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
                    p.spawn(kit.sign(rune_sign(rune), sign_size, sign));
                    p.spawn(Node {
                        flex_shrink: 1.0,
                        ..column(1.0)
                    })
                    .with_children(|words| {
                        words.spawn(kit.write(kit.strong(16.0).of(name), rune_name(rune).get()));
                        let room = each - left - right - sign_size - gap;
                        let ink = kit.text(14.0).of(text);
                        words.spawn(kit.told(ink, rune_text(rune).get(), room));
                    });
                });
            }
        });
    let passive = &arsenal.class.passive;
    parent
        .spawn(Node {
            flex_shrink: 0.0,
            align_items: AlignItems::FlexStart,
            margin: UiRect::top(Val::Px(kit.of(8.0, 4.0))),
            ..row(kit.of(12.0, 8.0))
        })
        .with_children(|r| {
            let sign = passive_sign(arsenal.class.id);
            kit.emblem(r, sign, kit.of(50.0, 40.0));
            r.spawn(Node {
                flex_shrink: 1.0,
                ..column(1.0)
            })
            .with_children(|words| {
                words.spawn(kit.write(kit.strong(16.0).of(GOLD), passive.name.get()));
                let room = wide - kit.of(62.0, 48.0);
                words.spawn(kit.told(kit.text(15.0).of(DIM), passive.text.get(), room));
            });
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
                    (142.0, (room.x - 142.0 - 64.0) / (ROW as f32 - 1.0))
                } else {
                    // Under the first step stand its name and the name of the branch.
                    let (low, high) = (room.y - kit.of(102.0, 74.0), kit.of(50.0, 36.0));
                    (low, (low - high) / (ROW as f32 - 1.0))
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
                    let way = if lies {
                        spot(from.x, from.y - 1.5, to.x - from.x, 3.0)
                    } else {
                        // From the name of the upper step to the ring of the lower one.
                        let top = to.y + wide_of(kit, step) / 2.0 + kit.of(24.0, 38.0);
                        let long = from.y - wide_of(kit, step - 1) / 2.0 - top;
                        spot(from.x - 1.5, top, 3.0, long.max(0.0))
                    };
                    let lit = step < taken;
                    let next = step == taken;
                    let colour = if lit {
                        Color::srgb(0.95, 0.52, 0.18)
                    } else if next {
                        Color::srgb(0.45, 0.33, 0.20)
                    } else {
                        Color::srgb(0.17, 0.15, 0.13)
                    };
                    t.spawn((way, BackgroundColor(colour)));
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

/// How wide the ring of a step is.
fn wide_of(kit: &Kit, step: usize) -> f32 {
    if step + 1 == ROW {
        kit.of(88.0, 60.0)
    } else {
        kit.of(66.0, 50.0)
    }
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
    let size = wide_of(kit, step);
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
    let colour = if have {
        BONE
    } else if may {
        DIM
    } else {
        FAINT
    };
    let ink = kit.text(15.0).of(colour).lit().centred();
    let under = at.y + size / 2.0;
    if kit.form.tall() {
        // The branches stand close: a long name takes two lines.
        parent
            .spawn(Node {
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..spot(at.x - 53.0, under - 2.0, 106.0, 38.0)
            })
            .with_child(kit.write(ink, name));
    } else {
        let middle = Vec2::new(at.x, under + kit.of(12.0, 8.0));
        parent
            .spawn(centred(middle, 176.0, 20.0))
            .with_child(kit.write(ink.one_line(), name));
    }
}
