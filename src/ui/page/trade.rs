//! The quartermaster: goods, what the hero sells, and tempering what is worn.

use super::hero::{bag, purse, sell, sign_of};
use super::{Open, block, list, picked, room, way_out};
use crate::lang::{L, Lang};
use crate::loot::{Item, Place, ROOM, Rarity, Stock};
use crate::quest::{Thing, person, tale};
use crate::ui::look::{BLOOD, DIM, FAINT, GOLD, LEAF, column, row, spot};
use crate::ui::parts::{Kit, gilded};
use crate::ui::press::{Act, Glows, Off, Pick};
use crate::ui::tip::{self, Tip, Use};
use crate::wish::Wish;
use bevy::prelude::*;

pub fn draw(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let Ok((arsenal, _, sheet, growth, gear, ..)) = open.facts.hero.single() else {
        return;
    };
    let form = &kit.form;
    let whole = room(form, 1240.0, 800.0);
    let goods = |c: &mut ChildSpawnerCommands| {
        for (index, offer) in open.facts.stock.offers.iter().enumerate() {
            let weigh = offer
                .as_ref()
                .map(|item| gear.compare(item, arsenal.class, growth.level, sheet));
            good(c, &kit, offer.as_ref(), index, gear.gold, weigh);
        }
    };
    if form.touch {
        let side = open.desk.side;
        block(root, &kit, whole, 7.0, |c, room| {
            // Upright there is room for the one who trades here.
            if form.tall() && room.y > 600.0 {
                keeper(c, open, &kit, room.x);
                kit.rule(c);
            }
            c.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                flex_shrink: 0.0,
                ..row(8.0)
            })
            .with_children(|head| {
                let of = |i| Act::Pick(Pick::Side(i));
                kit.choice(
                    head,
                    &[
                        (L("买", "Buy"), side == 0, of(0)),
                        (L("卖", "Sell"), side == 1, of(1)),
                        (L("淬炼", "Temper"), side == 2, of(2)),
                    ],
                    if form.tall() { 64.0 } else { 100.0 },
                );
                purse(head, &kit, gear.gold);
            });
            match side {
                0 => {
                    c.spawn(list(open, "goods", 5.0, None)).with_children(goods);
                }
                1 => {
                    let left = Vec2::new(room.x, room.y - 104.0);
                    bag(c, open, &kit, &gear.bag, left, Use::Trade);
                    clear_out(c, &kit, &gear.bag, room.x);
                }
                _ => {
                    c.spawn(kit.write(kit.text(15.0).of(DIM), temper_words(growth.level)));
                    temper(c, open, &kit, room.x);
                }
            }
        });
    } else {
        let left = Rect::new(whole.min.x, whole.min.y, whole.min.x + 560.0, whole.max.y);
        let right = Rect::new(left.max.x + 14.0, whole.min.y, whole.max.x, whole.max.y);
        block(root, &kit, left, 7.0, |c, room| {
            keeper(c, open, &kit, room.x);
            kit.rule(c);
            c.spawn(list(open, "goods", 6.0, None)).with_children(goods);
        });
        block(root, &kit, right, 9.0, |c, room| {
            kit.heading_with(c, L("行囊", "Bag").get(), |head| {
                purse(head, &kit, gear.gold);
            });
            bag(c, open, &kit, &gear.bag, room, Use::Trade);
            clear_out(c, &kit, &gear.bag, room.x);
            kit.rule(c);
            c.spawn(kit.write(kit.text(16.0).of(DIM), temper_words(growth.level)));
            temper(c, open, &kit, room.x);
        });
    }
    way_out(root, &kit);

    match open.desk.pick {
        Pick::Bag(index) if index < gear.bag.len() => {
            let item = &gear.bag[index];
            let deeds = vec![(L("卖出", "Sell"), sell(item, index), true)];
            picked(root, open, &Tip::Bag(index, Use::Trade), deeds);
        }
        Pick::Offer(index) => {
            if let Some(Some(item)) = open.facts.stock.offers.get(index) {
                let may = gear.gold >= Stock::price(item) && gear.bag.len() < ROOM;
                let deeds = vec![(L("买下", "Buy"), Act::Wish(Wish::Buy(index)), may)];
                picked(root, open, &Tip::Offer(index), deeds);
            }
        }
        Pick::Worn(place) => {
            let price = gear
                .worn(place)
                .and_then(|item| item.temper_price(growth.level));
            let may = price.is_some_and(|price| price <= gear.gold);
            let deeds = vec![(L("淬炼", "Temper"), Act::Wish(Wish::Temper(place)), may)];
            picked(root, open, &Tip::Worn(place, Use::Trade), deeds);
        }
        _ => {}
    }
}

/// Who trades here, with their first words to whoever comes.
fn keeper(parent: &mut ChildSpawnerCommands, open: &Open, kit: &Kit, wide: f32) {
    let trades = |id: &str| person(id).is_some_and(|own| own.trades);
    let who = tale(open.chapter.0)
        .things
        .iter()
        .find_map(|own| match &own.what {
            Thing::Folk(id) if trades(id) => Some(id.as_str()),
            _ => None,
        });
    let who = who.unwrap_or_default();
    let size = kit.of(Vec2::new(92.0, 112.0), Vec2::new(62.0, 76.0));
    let gap = kit.of(16.0, 11.0);
    parent
        .spawn(Node {
            flex_shrink: 0.0,
            ..row(gap)
        })
        .with_children(|head| {
            if let Some(face) = kit.face(who) {
                let edge = kit.of(8.0, 5.0);
                let inner = size - 2.0 * edge;
                head.spawn(Node {
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|f| {
                    f.spawn((spot(edge, edge, inner.x, inner.y), ImageNode::new(face)));
                    f.spawn(kit.frame("card"));
                });
            }
            head.spawn(Node {
                flex_shrink: 1.0,
                ..column(kit.of(4.0, 2.0))
            })
            .with_children(|words| {
                if let Some(person) = person(who) {
                    words.spawn((
                        kit.write(kit.title(24.0).of(GOLD).one_line(), person.name.get()),
                        gilded(),
                    ));
                    if let Some(greet) = person.greets.first() {
                        let room = wide - size.x - gap;
                        words.spawn(kit.told(kit.text(16.0).of(DIM), greet.get(), room));
                    }
                }
            });
        });
}

/// One of the goods, or the gap a sold one has left.
fn good(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    offer: Option<&Item>,
    index: usize,
    gold: u32,
    weigh: Option<(f32, f32)>,
) {
    let high = kit.of(74.0, 56.0);
    let mut place = parent.spawn(Node {
        height: Val::Px(high),
        padding: UiRect::new(
            Val::Px(kit.of(9.0, 6.0)),
            Val::Px(kit.of(22.0, 14.0)),
            Val::ZERO,
            Val::ZERO,
        ),
        flex_shrink: 0.0,
        ..row(kit.of(13.0, 9.0))
    });
    let Some(item) = offer else {
        place.with_children(|g| {
            g.spawn(kit.faint("slot", 0.3, 0.3));
            g.spawn(kit.write(
                kit.text(16.0).of(FAINT).one_line(),
                L("已售出", "Sold").get(),
            ));
        });
        return;
    };
    let price = Stock::price(item);
    let act = if kit.form.touch {
        Act::Pick(Pick::Offer(index))
    } else {
        Act::Wish(Wish::Buy(index))
    };
    place.insert((act, Tip::Offer(index)));
    if gold < price && !kit.form.touch {
        place.insert(Off);
    }
    place.with_children(|g| {
        g.spawn((
            kit.faint("slot", 0.45, 0.45),
            Glows {
                number: 0,
                from: 0.45,
                to: 1.0,
            },
        ));
        let shows = tip::shows(item);
        kit.place(g, Some(&shows), high - kit.of(12.0, 10.0), 0.0, ());
        g.spawn(Node {
            flex_shrink: 1.0,
            flex_grow: 1.0,
            overflow: Overflow::clip_x(),
            ..column(0.0)
        })
        .with_children(|words| {
            words.spawn(kit.write(
                kit.strong(17.0).of(tip::colour_of(item.rarity)).one_line(),
                item.name(),
            ));
            words.spawn(row(10.0)).with_children(|r| {
                // What it changes needs the room of what it is, upright all of it.
                let (attack, tough) = weigh.unwrap_or_default();
                let plain = item.place().name().to_string();
                let what = match (weigh.is_some(), kit.form.tall()) {
                    (true, true) => None,
                    (false, false) => {
                        let level = tip::level_words(item.level);
                        Some(format!("{plain} · {level}"))
                    }
                    _ => Some(plain),
                };
                if let Some(what) = what {
                    r.spawn(kit.write(kit.text(15.0).of(DIM).one_line(), what));
                }
                for (name, by) in [
                    (L("攻击", "Attack"), attack),
                    (L("坚韧", "Toughness"), tough),
                ] {
                    let by = (by * 100.0).round();
                    if by == 0.0 {
                        continue;
                    }
                    let colour = if by > 0.0 { LEAF } else { BLOOD };
                    r.spawn(row(4.0)).with_children(|v| {
                        v.spawn(kit.write(kit.text(14.0).of(DIM).one_line(), name.get()));
                        let words = format!("{by:+.0}%");
                        v.spawn(kit.write(kit.strong(15.0).of(colour).one_line(), words));
                    });
                }
            });
        });
        let colour = if gold < price { BLOOD } else { GOLD };
        g.spawn(Node {
            flex_shrink: 0.0,
            ..row(5.0)
        })
        .with_children(|p| {
            p.spawn(kit.sign("gold", kit.of(18.0, 15.0), colour));
            p.spawn(kit.write(
                kit.strong(18.0).of(colour).one_line(),
                tip::number(price as f32),
            ));
        });
    });
}

/// Sells everything that is not rarer than something, with what it brings.
fn clear_out(parent: &mut ChildSpawnerCommands, kit: &Kit, things: &[Item], wide: f32) {
    let gap = kit.of(10.0, 4.0);
    let first = kit.of(82.0, 70.0);
    let ink = kit.text(16.0).of(DIM);
    // Upright the words stand above the buttons, and each button takes only what it needs.
    let upright = kit.form.tall();
    let each = if upright {
        let words = L("全部卖出，品质不高于：", "Sell everything up to:");
        parent.spawn((
            Node {
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            },
            kit.write(ink, words.get()),
        ));
        0.0
    } else {
        (wide - first - 3.0 * gap) / 3.0
    };
    parent
        .spawn(Node {
            flex_shrink: 0.0,
            justify_content: JustifyContent::SpaceBetween,
            ..row(gap)
        })
        .with_children(|r| {
            if !upright {
                r.spawn(Node {
                    width: Val::Px(first),
                    ..default()
                })
                .with_child(kit.write(ink, L("卖出至", "Sell up to").get()));
            }
            for (rarity, words, ask) in [
                (
                    Rarity::Common,
                    L("普通", "Common"),
                    L(
                        "卖掉行囊里所有普通物品？",
                        "Sell all common items in the bag?",
                    ),
                ),
                (
                    Rarity::Magic,
                    L("魔法", "Magic"),
                    L(
                        "卖掉所有魔法和普通物品？",
                        "Sell all magic and common items?",
                    ),
                ),
                (
                    Rarity::Rare,
                    L("稀有", "Rare"),
                    L(
                        "卖掉所有稀有、魔法和普通物品？",
                        "Sell all rare, magic and common items?",
                    ),
                ),
            ] {
                let some = things.iter().filter(|item| item.rarity <= rarity);
                let brings: u32 = some.clone().map(Item::price).sum();
                let any = some.count() > 0;
                let act = Act::Ask(Box::new(Act::Wish(Wish::SellUpTo(rarity))), ask);
                let mut button = kit.button(r, words.get(), act, each, any);
                if any {
                    button.with_children(|b| {
                        b.spawn(Node {
                            position_type: PositionType::Absolute,
                            bottom: Val::Px(kit.of(-20.0, -16.0)),
                            ..row(4.0)
                        })
                        .with_children(|p| {
                            p.spawn(kit.sign("gold", kit.of(14.0, 12.0), DIM));
                            p.spawn(kit.write(
                                kit.text(14.0).of(DIM).one_line(),
                                tip::number(brings as f32),
                            ));
                        });
                    });
                }
            }
        });
    parent.spawn(Node {
        height: Val::Px(kit.of(12.0, 8.0)),
        flex_shrink: 0.0,
        ..default()
    });
}

fn temper_words(level: u32) -> String {
    match Lang::current() {
        Lang::Chinese => format!("淬炼：把穿戴之物提升到 {level} 级"),
        Lang::English => format!("Temper what you wear to level {level}"),
    }
}

/// What is worn, with the price of lifting it to the hero's level.
fn temper(parent: &mut ChildSpawnerCommands, open: &Open, kit: &Kit, wide: f32) {
    let Ok((_, _, _, growth, gear, ..)) = open.facts.hero.single() else {
        return;
    };
    let gap = 7.0;
    let count = if kit.form.tall() { 4 } else { Place::ALL.len() };
    let gaps = count as f32 - 1.0;
    let size = ((wide - gap * gaps) / count as f32).min(kit.of(70.0, 74.0));
    parent
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(((wide - size * count as f32) / gaps).floor()),
            row_gap: Val::Px(8.0),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|r| {
            for place in Place::ALL {
                let item = gear.worn(place);
                let price = item.and_then(|item| item.temper_price(growth.level));
                r.spawn(Node {
                    width: Val::Px(size),
                    align_items: AlignItems::Center,
                    ..column(3.0)
                })
                .with_children(|one| {
                    let shows = item.map(tip::shows);
                    let act = if kit.form.touch {
                        Act::Pick(Pick::Worn(place))
                    } else {
                        Act::Wish(Wish::Temper(place))
                    };
                    let dim = if price.is_some() { 0.0 } else { 0.55 };
                    let mut spawned =
                        kit.place(one, shows.as_ref(), size, dim, Tip::Worn(place, Use::Trade));
                    if price.is_some() {
                        spawned.insert(act);
                    }
                    if item.is_none() {
                        spawned.with_child(kit.sign(sign_of(place), size * 0.46, FAINT));
                    }
                    // What it costs, or how far it has come.
                    let (words, colour) = match (price, item) {
                        (Some(price), _) => {
                            let colour = if price > gear.gold { BLOOD } else { GOLD };
                            (tip::number(price as f32), colour)
                        }
                        (None, Some(item)) => (tip::level_words(item.level), FAINT),
                        (None, None) => ("–".to_string(), FAINT),
                    };
                    one.spawn(row(3.0)).with_children(|p| {
                        if price.is_some() {
                            p.spawn(kit.sign("gold", kit.of(14.0, 12.0), colour));
                        }
                        p.spawn(kit.write(kit.strong(15.0).of(colour).one_line(), words));
                    });
                });
            }
        });
}
