//! What the hero wears, carries and is.

use super::{Open, block, figure, list, picked, room, tabs, tabs_high};
use crate::Page;
use crate::hero::{LAST_LEVEL, Sheet, Stat, Virtue, needed};
use crate::lang::{L, Lang};
use crate::loot::{Item, Place, ROOM, Rarity};
use crate::ui::hud::bar::centred;
use crate::ui::look::{BONE, DIM, EMBER, FAINT, Fill, GOLD, column, haze, row, spot};
use crate::ui::paint::Feed;
use crate::ui::parts::{Kit, gilded};
use crate::ui::press::{Act, Pick, Second};
use crate::ui::tip::{self, Tip, Use};
use crate::wish::Wish;
use bevy::prelude::*;

pub fn draw(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let Ok((arsenal, vitals, sheet, growth, gear, ..)) = open.facts.hero.single() else {
        return;
    };
    let class = arsenal.class;
    let form = &kit.form;
    let whole = room(form, 1240.0, 800.0);
    let (stage, _) = figure::stage(form);

    // What is worn stands around the hero.
    let (size, pitch) = kit.of((92.0, 120.0), (58.0, 66.0));
    let top = kit.of(whole.min.y + 104.0, tabs_high(form) + 8.0);
    let reach = kit.of(294.0, if form.tall() { 183.0 } else { 166.0 });
    let left = [Place::Helm, Place::Chest, Place::Gloves, Place::Boots];
    let right = [Place::Amulet, Place::Ring, Place::Weapon];
    for (places, x) in [
        (&left[..], stage.x - reach),
        (&right[..], stage.x + reach - size),
    ] {
        for (i, place) in places.iter().enumerate() {
            let y = top + i as f32 * pitch;
            worn(root, &kit, gear.worn(*place), *place, Vec2::new(x, y), size);
        }
    }

    // Who it is.
    let level = tip::level_words(growth.level);
    if form.touch {
        let below = if form.tall() {
            309.0
        } else {
            form.size.y - 26.0
        };
        root.spawn(centred(Vec2::new(stage.x, below), 220.0, 22.0))
            .with_child(kit.write(
                kit.strong(15.0).of(GOLD).lit().one_line(),
                format!("{} · {level}", class.name.get()),
            ));
    } else {
        root.spawn(Node {
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            ..spot(stage.x - 220.0, whole.min.y + 2.0, 440.0, 92.0)
        })
        .with_children(|names| {
            names.spawn((
                kit.write(kit.title(34.0).lit().one_line(), class.name.get()),
                gilded(),
            ));
            // A halo or a blade may be behind it.
            names.spawn(shade()).with_child(kit.write(
                kit.text(17.0).of(DIM).lit().one_line(),
                format!("{level} · {}", class.role.get()),
            ));
        });
        let wide = 300.0;
        root.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..spot(stage.x - wide / 2.0, whole.max.y - 62.0, wide, 50.0)
            },
            Tip::Learning,
        ))
        .with_children(|xp| {
            let (words, share) = if growth.level < LAST_LEVEL {
                let need = needed(growth.level);
                let left = tip::number((need - growth.xp).ceil());
                let words = match Lang::current() {
                    Lang::Chinese => format!("距下一级还需 {left} 经验"),
                    Lang::English => format!("{left} experience to the next level"),
                };
                (words, growth.xp / need)
            } else {
                (L("已达最高等级", "Highest level reached").get().into(), 1.0)
            };
            xp.spawn(Node {
                width: Val::Px(wide),
                height: Val::Px(22.0),
                ..default()
            })
            .with_children(|bar| {
                // Its channel is closed at the back: what fills it lies on it.
                bar.spawn(kit.frame("track"));
                bar.spawn((
                    spot(10.0, 7.0, wide - 20.0, 8.0),
                    kit.gauge(Fill::Learning),
                    Feed([1.0, share, share, 0.0, 0.0, 0.0, 0.0, 0.0]),
                ));
            });
            xp.spawn(shade())
                .with_child(kit.write(kit.text(15.0).of(DIM).lit().one_line(), words));
        });
    }

    // The bag, and what the hero is.
    let sheet_at = if form.tall() {
        Rect::new(whole.min.x, 326.0, whole.max.x, whole.max.y)
    } else if form.touch {
        Rect::new(352.0, whole.min.y, whole.max.x, whole.max.y)
    } else {
        Rect::new(form.size.x / 2.0, whole.min.y, whole.max.x, whole.max.y)
    };
    let both = !form.touch;
    block(root, &kit, sheet_at, kit.of(10.0, 6.0), |c, room| {
        let holds = |head: &mut ChildSpawnerCommands| {
            head.spawn(row(kit.of(18.0, 8.0))).with_children(|r| {
                purse(r, &kit, gear.gold);
                let full = gear.bag.len() >= ROOM;
                r.spawn(
                    kit.write(
                        kit.strong(17.0)
                            .of(if full { EMBER } else { DIM })
                            .one_line(),
                        format!("{} / {ROOM}", gear.bag.len()),
                    ),
                );
            });
        };
        if both {
            kit.heading_with(c, L("行囊", "Bag").get(), holds);
        } else {
            c.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                flex_shrink: 0.0,
                min_height: Val::Px(44.0),
                ..row(10.0)
            })
            .with_children(|head| {
                let side = open.desk.side;
                let of = |i| Act::Pick(Pick::Side(i));
                kit.choice(
                    head,
                    &[
                        (L("行囊", "Bag"), side == 0, of(0)),
                        (L("属性", "Stats"), side == 1, of(1)),
                    ],
                    76.0,
                );
                holds(head);
            });
        }
        if both || open.desk.side == 0 {
            bag(c, open, &kit, &gear.bag, room, Use::Wear);
        }
        if both {
            kit.rule(c);
        }
        if both || open.desk.side == 1 {
            c.spawn(list(open, "sheet", kit.of(4.0, 2.0), None))
                .with_children(|l| numbers(l, &kit, open, sheet, vitals.most));
        }
    });
    tabs(root, &kit, Page::Hero);

    // What a finger has picked.
    match open.desk.pick {
        Pick::Bag(index) if index < gear.bag.len() => {
            let item = &gear.bag[index];
            let may = item.fits(class.id) && item.level <= growth.level;
            let deeds = vec![
                (L("穿戴", "Wear"), Act::Wish(Wish::Wear(index)), may),
                (L("丢弃", "Drop"), throw(item, index), true),
            ];
            picked(root, open, &Tip::Bag(index, Use::Wear), deeds);
        }
        Pick::Worn(place) => {
            let may = place != Place::Weapon && gear.bag.len() < ROOM;
            let deeds = if gear.worn(place).is_some() {
                vec![(L("卸下", "Take off"), Act::Wish(Wish::TakeOff(place)), may)]
            } else {
                Vec::new()
            };
            picked(root, open, &Tip::Worn(place, Use::Wear), deeds);
        }
        _ => {}
    }
}

/// A dark breath behind a line that stands before the hero.
fn shade() -> impl Bundle {
    let node = Node {
        padding: UiRect::horizontal(Val::Px(10.0)),
        ..default()
    };
    (node, haze(0.66, 12.0))
}

/// Throwing a thing on the ground; a legend is asked for first.
fn throw(item: &Item, index: usize) -> Act {
    let act = Act::Wish(Wish::Discard(index));
    if item.rarity == Rarity::Legendary {
        let words = L(
            "把这件传奇装备丢在地上？",
            "Drop this legendary item on the ground?",
        );
        Act::Ask(Box::new(act), words)
    } else {
        act
    }
}

/// Gold with its sign.
pub fn purse(parent: &mut ChildSpawnerCommands, kit: &Kit, gold: u32) {
    parent
        .spawn((row(6.0), Tip::Words(L("金币", "Gold"), None)))
        .with_children(|r| {
            r.spawn(kit.sign("gold", kit.of(21.0, 18.0), GOLD));
            r.spawn(kit.write(
                kit.strong(18.0).of(GOLD).one_line(),
                tip::number(gold as f32),
            ));
        });
}

/// One of the seven places on the body.
fn worn(
    root: &mut ChildSpawnerCommands,
    kit: &Kit,
    item: Option<&Item>,
    place: Place,
    at: Vec2,
    size: f32,
) {
    let act = if kit.form.touch {
        Act::Pick(Pick::Worn(place))
    } else {
        Act::Wish(Wish::TakeOff(place))
    };
    let shows = item.map(tip::shows);
    let mut spawned = kit.place(
        root,
        shows.as_ref(),
        size,
        0.0,
        (act, Tip::Worn(place, Use::Wear)),
    );
    spawned.insert(Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..spot(at.x, at.y, size, size)
    });
    if item.is_none() {
        spawned.with_child(kit.sign(sign_of(place), size * 0.46, FAINT));
    }
}

/// The sign of a place on the body.
pub fn sign_of(place: Place) -> &'static str {
    match place {
        Place::Weapon => "sword",
        Place::Helm => "hero",
        Place::Chest => "guard",
        Place::Gloves => "gauntlets",
        Place::Boots => "boots",
        Place::Amulet => "amulet",
        Place::Ring => "ring",
    }
}

/// The bag: every place is there, whether something lies in it or not.
pub fn bag(
    parent: &mut ChildSpawnerCommands,
    open: &Open,
    kit: &Kit,
    things: &[Item],
    room: Vec2,
    use_: Use,
) {
    let form = &kit.form;
    let Ok((arsenal, _, _, growth, ..)) = open.facts.hero.single() else {
        return;
    };
    let gap = kit.of(6.0, 5.0);
    // On a phone as many side by side as leave each the size of a fingertip.
    let columns = kit.of(8.0, ((room.x + gap) / 53.0).floor());
    let size = ((room.x - gap * (columns - 1.0)) / columns).floor();
    // All of it is seen on a desk; on a phone it is moved.
    let rows = (ROOM as f32 / columns).ceil();
    let whole = Vec2::new(room.x, rows * (size + gap) - gap);
    let place = list(open, "bag", 0.0, (!form.touch).then_some(whole));
    parent.spawn(place).with_children(|l| {
        l.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(gap),
            row_gap: Val::Px(gap),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|grid| {
            for index in 0..ROOM {
                let Some(item) = things.get(index) else {
                    kit.place(grid, None, size, 0.0, ());
                    continue;
                };
                let good = item.fits(arsenal.class.id) && item.level <= growth.level;
                let act = if form.touch {
                    Act::Pick(Pick::Bag(index))
                } else {
                    match use_ {
                        Use::Wear => Act::Wish(Wish::Wear(index)),
                        Use::Trade => sell(item, index),
                    }
                };
                let dim = if good || use_ == Use::Trade { 0.0 } else { 0.6 };
                let shows = tip::shows(item);
                let mut spawned =
                    kit.place(grid, Some(&shows), size, dim, (act, Tip::Bag(index, use_)));
                if use_ == Use::Wear && !form.touch {
                    spawned.insert(Second(throw(item, index)));
                }
                if item.new {
                    spawned.with_children(|p| {
                        kit.fresh(p, Vec2::new(size - 11.0, 11.0), kit.of(15.0, 14.0));
                    });
                }
            }
        });
    });
}

/// Selling a thing; a legend is asked for first.
pub fn sell(item: &Item, index: usize) -> Act {
    let act = Act::Wish(Wish::Sell(index));
    if item.rarity == Rarity::Legendary {
        let words = L("卖掉这件传奇装备？", "Sell this legendary item?");
        Act::Ask(Box::new(act), words)
    } else {
        act
    }
}

/// How strong the hero is, in numbers, and in words what else they can do.
fn numbers(parent: &mut ChildSpawnerCommands, kit: &Kit, open: &Open, sheet: &Sheet, most: f32) {
    let Ok((arsenal, _, _, growth, ..)) = open.facts.hero.single() else {
        return;
    };
    let (class, level) = (arsenal.class, growth.level);
    parent
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            flex_shrink: 0.0,
            margin: UiRect::bottom(Val::Px(kit.of(6.0, 3.0))),
            ..row(8.0)
        })
        .with_children(|r| {
            let great = [
                (
                    "sword",
                    L("攻击", "Attack"),
                    tip::number(sheet.strength(class, level)),
                    Stat::Might,
                ),
                ("heart", L("生命", "Life"), tip::number(most), Stat::Life),
                (
                    "guard",
                    L("减伤", "Damage reduction"),
                    tip::share(sheet.armour(class, level)),
                    Stat::Guard,
                ),
            ];
            for (sign, name, value, stat) in great {
                r.spawn((row(kit.of(10.0, 7.0)), Tip::Stat(stat)))
                    .with_children(|one| {
                        one.spawn(kit.sign(sign, kit.of(32.0, 25.0), GOLD));
                        one.spawn(column(0.0)).with_children(|words| {
                            words.spawn(kit.write(kit.strong(23.0).of(BONE).one_line(), value));
                            words.spawn(kit.write(kit.text(14.0).of(DIM).one_line(), name.get()));
                        });
                    });
            }
        });
    let share = tip::share;
    let own = |stat: Stat| sheet.get(stat);
    let all = [
        (Stat::Crit, share(sheet.crit())),
        (Stat::CritSize, share(sheet.crit_size())),
        (Stat::Haste, share(own(Stat::Haste))),
        (Stat::Skill, share(own(Stat::Skill))),
        (Stat::Cooling, share(sheet.cooling())),
        (Stat::Flow, share(own(Stat::Flow))),
        (Stat::Speed, share(own(Stat::Speed))),
        (Stat::Evade, share(own(Stat::Evade))),
        (Stat::LifeOnHit, tip::number(own(Stat::LifeOnHit))),
        (Stat::LifeOnKill, tip::number(own(Stat::LifeOnKill))),
    ];
    // Upright there is room for one below the other.
    let (lines, gap) = if kit.form.tall() {
        (all.len(), 7.0)
    } else {
        (all.len() / 2, 0.0)
    };
    parent
        .spawn(Node {
            column_gap: Val::Px(kit.of(34.0, 20.0)),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|r| {
            for part in all.chunks(lines) {
                r.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    ..column(gap)
                })
                .with_children(|c| {
                    for (stat, value) in part {
                        let colour = if *stat != Stat::Crit
                            && *stat != Stat::CritSize
                            && own(*stat) == 0.0
                        {
                            FAINT
                        } else {
                            BONE
                        };
                        kit.value(c, short(*stat).get(), value, colour, Tip::Stat(*stat));
                    }
                });
            }
        });
    // Rules that gear and talents have brought along.
    for virtue in Virtue::ALL.into_iter().filter(|virtue| sheet.has(*virtue)) {
        parent
            .spawn(Node {
                align_items: AlignItems::FlexStart,
                flex_shrink: 0.0,
                margin: UiRect::top(Val::Px(4.0)),
                ..row(8.0)
            })
            .with_children(|r| {
                r.spawn((
                    kit.sign("diamond", kit.of(16.0, 13.0), EMBER),
                    UiTransform::from_xy(Val::Px(0.0), Val::Px(4.0)),
                ));
                r.spawn(kit.write(kit.text(16.0).of(BONE), virtue.text().get()));
            });
    }
}

/// The names of the numbers as they stand on the page: short enough for half a line.
fn short(stat: Stat) -> L {
    match stat {
        Stat::Crit => L("暴击率", "Crit chance"),
        Stat::CritSize => L("暴击伤害", "Crit damage"),
        Stat::Haste => L("攻击速度", "Attack speed"),
        Stat::Skill => L("技能伤害", "Skill damage"),
        Stat::Cooling => L("冷却缩减", "Cooldown reduction"),
        Stat::Flow => L("资源获取", "Resource gain"),
        Stat::Speed => L("移动速度", "Movement speed"),
        Stat::Evade => L("闪避恢复", "Dodge recovery"),
        Stat::LifeOnHit => L("命中回复", "Life per hit"),
        Stat::LifeOnKill => L("击杀回复", "Life per kill"),
        _ => stat.name(),
    }
}
