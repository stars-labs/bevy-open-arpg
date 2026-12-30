//! The way so far: the map in ink, what is to be done, wells to go to, and what was read.

use super::{Open, block, list, room, tabs};
use crate::Page;
use crate::chapter::ChapterId;
use crate::lang::L;
use crate::quest::{Journey, Thing, goals, tale};
use crate::ui::hud::bar::centred;
use crate::ui::hud::map::{name_of, name_of_part, sign_of, turned};
use crate::ui::look::{BONE, EMBER, FAINT, GOLD, Ink, LEAF, TEAL, around, column, row, told_row};
use crate::ui::paint::Feed;
use crate::ui::parts::{Kit, LIGHT};
use crate::ui::press::{Act, Glows, Pick, Stops};
use crate::ui::tip::Tip;
use crate::wish::Wish;
use crate::world::{Map, place};
use bevy::prelude::*;

const INK: Color = Color::srgb(0.16, 0.10, 0.07);

pub fn draw(root: &mut ChildSpawnerCommands, open: &Open) {
    let kit = open.kit();
    let form = &kit.form;
    let whole = room(form, 1240.0, 800.0);
    if form.tall() {
        let side = open.desk.side;
        block(root, &kit, whole, 6.0, |c, room| {
            let of = |i| Act::Pick(Pick::Side(i));
            kit.choice(
                c,
                &[
                    (L("地图", "Map"), side == 0, of(0)),
                    (L("日志", "Journal"), side == 1, of(1)),
                ],
                110.0,
            );
            let left = Vec2::new(room.x, room.y - 50.0);
            if side == 0 {
                sheet(c, open, &kit, left);
            } else {
                c.spawn(list(open, "journal", 6.0, Some(left)))
                    .with_children(|l| story(l, open, &kit, room.x));
            }
        });
    } else {
        let wide = kit.of(770.0, whole.height() * 1.18);
        let left = Rect::new(whole.min.x, whole.min.y, whole.min.x + wide, whole.max.y);
        let right = Rect::new(
            left.max.x + kit.of(14.0, 6.0),
            whole.min.y,
            whole.max.x,
            whole.max.y,
        );
        block(root, &kit, left, 0.0, |c, room| sheet(c, open, &kit, room));
        block(root, &kit, right, 8.0, |c, room| {
            c.spawn(list(open, "journal", kit.of(9.0, 5.0), Some(room)))
                .with_children(|l| story(l, open, &kit, room.x));
        });
    }
    tabs(root, &kit, Page::Journal);
    if let Pick::Leaf(index) = open.desk.pick {
        leaf(root, open, &kit, index);
    }
}

/// Where the hero stands on the map; it is drawn from the numbers of the frame.
fn here(open: &Open) -> Option<Vec2> {
    open.places
        .single()
        .ok()
        .map(|place| place.translation.xz())
}

/// Metres around the drawing in which a place outside still gets onto the sheet.
const ROADS: f32 = 90.0;

/// Where a place is marked on a sheet of that size: what lies beyond is held at the edge, and
/// the angle of an arrow says where it is.
fn mark(size: Vec2, edge: f32, at: Vec2) -> (Vec2, Option<f32>) {
    let held = at.clamp(Vec2::splat(edge), size - edge);
    let away = at - held;
    (held, (away != Vec2::ZERO).then(|| away.x.atan2(-away.y)))
}

/// The map of the chapter on its old sheet.
fn sheet(parent: &mut ChildSpawnerCommands, open: &Open, kit: &Kit, size: Vec2) {
    let chapter = open.chapter.0;
    let map: &Map = place(chapter);
    let land = open.atlas.land;
    // What was seen fills the sheet, with a margin of bare paper; at the end that is all.
    let half_of = |part: Rect| (part.width() / 2.0).max(part.height() / 2.0 * size.x / size.y);
    // The places to which the roads lead belong to it once the hero has found them.
    let sites = &open.atlas.sites;
    let near = land.inflate(ROADS);
    let outside = sites.iter().map(|site| turned(site.at));
    let outside = outside.filter(|at| near.contains(*at));
    let known = outside.fold(open.atlas.known().unwrap_or(land), |all, at| {
        all.union_point(at)
    });
    let land = land.union(known);
    let half = (half_of(known) * 1.3).clamp(44.0, half_of(land) * 1.05);
    let room = land.half_size() * 1.05 - Vec2::new(half, half * size.y / size.x);
    let centre = known.center().clamp(
        land.center() - room.max(Vec2::ZERO),
        land.center() + room.max(Vec2::ZERO),
    );
    let dots = size.x / 2.0 / half;
    let to = |at: Vec2| size / 2.0 + (turned(at) - centre) * dots;
    let seen = |at: Vec2| open.atlas.knows(turned(at));
    parent
        .spawn((
            Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                flex_shrink: 0.0,
                ..default()
            },
            MaterialNode(open.atlas.chart.clone()),
            Feed([1.0, 1.0, centre.x, centre.y, half, 0.0, 0.0, 0.0]),
        ))
        .with_children(|m| {
            let mut names: Vec<Vec2> = Vec::new();
            for site in sites {
                m.spawn((
                    around(to(site.at), kit.of(13.0, 9.0)),
                    kit.sign_image("gate", darker(BONE)),
                ));
            }
            let wild = sites
                .iter()
                .map(|site| (name_of(chapter, map, site.at, sites), site.at));
            let parts = map.parts().into_iter();
            let parts = parts.map(|(part, at)| (name_of_part(chapter, part), at));
            for (name, at) in parts.chain(wild) {
                let point = to(at);
                if !seen(at)
                    || names
                        .iter()
                        .any(|other| other.distance(point) < kit.of(46.0, 34.0))
                {
                    continue;
                }
                names.push(point);
                let wide = kit.of(190.0, 120.0);
                let x = point.x.clamp(wide / 2.0, size.x - wide / 2.0);
                // Below what stands in the middle.
                let y = point.y + (9.0 * dots).max(kit.of(36.0, 20.0));
                m.spawn(centred(Vec2::new(x, y), wide, 24.0))
                    .with_child(kit.write(
                        Ink::strong(kit.of(17.0, 12.0)).of(INK).centred().one_line(),
                        name.get(),
                    ));
            }
            let tale = tale(chapter);
            for placing in &tale.things {
                let at = placing.spot(map).0;
                let well = matches!(placing.what, Thing::Well);
                let used = open.journey.has_used(placing.at);
                if !seen(at) || (used && !well) {
                    continue;
                }
                let Some((sign, colour)) = sign_of(&placing.what) else {
                    continue;
                };
                let side = kit.of(
                    if well { 38.0 } else { 27.0 },
                    if well { 44.0 } else { 19.0 },
                );
                let mut pin = m.spawn(around(to(at), side / 2.0));
                if well {
                    let name = name_of(chapter, map, at, &open.atlas.sites);
                    if used {
                        pin.insert((go_to(placing.at), Tip::Words(name, None)));
                    } else {
                        let words = L("还没有点亮的灰井", "An ash well that is not lit yet");
                        pin.insert(Tip::Words(words, None));
                    }
                }
                pin.with_children(|p| {
                    let middle = Vec2::splat(side / 2.0);
                    if well {
                        let k = kit.of(38.0, 28.0) / 44.0;
                        let mut ring = p.spawn(kit.scaled("round_s", middle, k));
                        if used {
                            ring.insert(LIGHT);
                        }
                        let colour = if used { TEAL } else { FAINT };
                        p.spawn((around(middle, 11.0 * k), kit.sign_image(sign, colour)));
                    } else {
                        p.spawn((
                            around(middle, side / 2.0),
                            kit.sign_image(sign, darker(colour)),
                        ));
                    }
                });
            }
            let hero = here(open);
            // The paper is torn at its edges: marks keep clear of them.
            let edge = kit.of(34.0, 22.0);
            for goal in goals(&open.journey, chapter, hero.unwrap_or_default()) {
                let (at, beyond) = mark(size, edge, to(goal));
                let (sign, words) = match beyond {
                    None => ("diamond", L("你的目标", "Your goal")),
                    Some(_) => (
                        "arrow",
                        L("目标在这张图之外", "Your goal lies beyond this map"),
                    ),
                };
                m.spawn((
                    around(at, kit.of(15.0, 11.0)),
                    kit.sign_image(sign, Color::srgb(0.86, 0.27, 0.05)),
                    UiTransform::from_rotation(Rot2::radians(beyond.unwrap_or(0.0))),
                    Tip::Words(words, None),
                ));
            }
            if let Some(at) = hero {
                let (at, beyond) = mark(size, edge, to(at));
                let (sign, words) = match beyond {
                    None => ("person", L("你在这里", "You are here")),
                    Some(_) => ("arrow", L("你在这张图之外", "You are beyond this map")),
                };
                m.spawn((
                    around(at, kit.of(17.0, 13.0)),
                    kit.sign_image(sign, Color::srgb(0.55, 0.06, 0.03)),
                    UiTransform::from_rotation(Rot2::radians(beyond.unwrap_or(0.0))),
                    Tip::Words(words, None),
                ));
            }
        });
}

/// A sign in ink instead of light.
fn darker(colour: Color) -> Color {
    let c = colour.to_srgba();
    Color::srgb(c.red * 0.42, c.green * 0.34, c.blue * 0.30)
}

fn go_to(well: &str) -> Act {
    let words = L(
        "踏入灰井，前往那里？",
        "Step into the ash well and go there?",
    );
    Act::Ask(Box::new(Act::Wish(Wish::Travel(well.to_string()))), words)
}

/// The way back to the first well, if it knows the hero.
pub fn home(journey: &Journey, chapter: ChapterId) -> Option<Act> {
    let mut things = tale(chapter).things.iter();
    let well = things.find(|placing| matches!(placing.what, Thing::Well))?;
    journey.has_used(well.at).then(|| go_to(well.at))
}

/// Everything in words.
fn story(parent: &mut ChildSpawnerCommands, open: &Open, kit: &Kit, wide: f32) {
    let chapter = open.chapter.0;
    let map: &Map = place(chapter);
    let tale = tale(chapter);
    kit.heading(parent, tale.title.get());
    let steps = tale.steps.iter().enumerate().take(open.journey.step + 1);
    let (size, gap) = (kit.of(19.0, 15.0), kit.of(10.0, 7.0));
    // The newest stands first.
    for (index, step) in steps.collect::<Vec<_>>().into_iter().rev() {
        let runs = index == open.journey.step;
        let (sign, colour) = if runs {
            ("diamond", EMBER)
        } else {
            ("check", LEAF)
        };
        let ink = if runs {
            kit.strong(18.0).of(BONE)
        } else {
            kit.text(16.0).of(FAINT)
        };
        let words = step.goal.get();
        let (done, all) = open.journey.progress(&step.want);
        let counts = runs && all > 1;
        let count = if counts { kit.of(60.0, 48.0) } else { 0.0 };
        parent
            .spawn(Node {
                align_items: AlignItems::FlexStart,
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|r| {
                r.spawn(told_row(words, ink.size, wide - count, size + gap, gap))
                    .with_children(|r| {
                        r.spawn((
                            kit.sign(sign, size, colour),
                            UiTransform::from_xy(Val::Px(0.0), Val::Px(kit.of(4.0, 3.0))),
                        ));
                        r.spawn(kit.write(ink, words));
                    });
                if counts {
                    r.spawn((
                        Node {
                            margin: UiRect::left(Val::Auto),
                            ..default()
                        },
                        kit.write(
                            kit.strong(18.0).of(GOLD).one_line(),
                            format!("{done} / {all}"),
                        ),
                    ));
                }
            });
    }
    part(parent, kit, L("灰井", "Ash Wells"));
    let lit = tale
        .things
        .iter()
        .filter(|placing| matches!(placing.what, Thing::Well) && open.journey.has_used(placing.at));
    let mut any = false;
    for well in lit {
        any = true;
        let at = well.spot(map).0;
        let name = name_of(chapter, map, at, &open.atlas.sites);
        line(parent, kit, "well", TEAL, name.get(), go_to(well.at));
    }
    if !any {
        let words = L(
            "点亮的灰井可以带你往返。",
            "Lit ash wells carry you back and forth.",
        );
        parent.spawn(kit.write(kit.text(15.0).of(FAINT), words.get()));
    }
    part(parent, kit, L("残页", "Pages"));
    let read: Vec<usize> = open
        .record
        .pages
        .iter()
        .filter(|(of, _)| *of == chapter)
        .map(|(_, page)| *page)
        .collect();
    for (index, page) in tale.pages.iter().enumerate() {
        if read.contains(&index) {
            line(
                parent,
                kit,
                "read",
                GOLD,
                page.name.get(),
                Act::Pick(Pick::Leaf(index)),
            );
        }
    }
    let missing = tale.pages.len() - read.len().min(tale.pages.len());
    if missing > 0 {
        let words = match crate::lang::Lang::current() {
            crate::lang::Lang::Chinese => format!("还有 {missing} 页散落在外"),
            crate::lang::Lang::English => format!("{missing} more to find"),
        };
        parent.spawn(kit.write(kit.text(15.0).of(FAINT), words));
    }
}

/// The name of a part of the journal.
fn part(parent: &mut ChildSpawnerCommands, kit: &Kit, words: L) {
    parent
        .spawn(Node {
            margin: UiRect::top(Val::Px(kit.of(12.0, 6.0))),
            flex_shrink: 0.0,
            ..column(2.0)
        })
        .with_children(|p| {
            p.spawn(kit.write(kit.strong(18.0).of(GOLD).one_line(), words.get()));
            kit.rule(p);
        });
}

/// A line that can be pressed.
fn line(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    sign: &str,
    colour: Color,
    words: &str,
    act: Act,
) {
    parent
        .spawn((
            Node {
                min_height: Val::Px(kit.of(40.0, 44.0)),
                padding: UiRect::horizontal(Val::Px(12.0)),
                flex_shrink: 0.0,
                ..row(11.0)
            },
            act,
        ))
        .with_children(|l| {
            l.spawn((
                kit.faint("slot", 0.35, 0.4),
                Glows {
                    number: 0,
                    from: 0.35,
                    to: 1.0,
                },
            ));
            l.spawn(kit.sign(sign, kit.of(21.0, 18.0), colour));
            l.spawn(kit.write(kit.text(17.0).of(BONE).one_line(), words));
        });
}

/// A page that was found, as it was found.
fn leaf(root: &mut ChildSpawnerCommands, open: &Open, kit: &Kit, index: usize) {
    let Some(page) = tale(open.chapter.0).pages.get(index) else {
        return;
    };
    kit.over(root, 40, Act::Pick(Pick::Nothing), |kit, p| {
        let wide = kit.of(560.0, 460.0f32).min(kit.form.size.x - 24.0);
        let side = kit.of(62.0, 40.0);
        p.spawn((
            Node {
                width: Val::Px(wide),
                max_height: Val::Px(kit.form.size.y - 24.0),
                padding: UiRect::axes(Val::Px(side), Val::Px(kit.of(56.0, 32.0))),
                align_items: AlignItems::Center,
                ..column(kit.of(16.0, 9.0))
            },
            Stops,
        ))
        .with_children(|sheet| {
            sheet.spawn(kit.paper());
            sheet.spawn(kit.write(kit.title(24.0).of(INK).centred(), page.name.get()));
            sheet
                .spawn(list(open, "leaf", 0.0, None))
                .with_children(|l| {
                    let ink = kit.text(18.0).of(INK);
                    l.spawn(kit.told(ink, page.text.get(), wide - 2.0 * side));
                });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI};

    #[test]
    fn a_place_beyond_the_sheet_is_held_at_its_edge() {
        let mark = |x, y| mark(Vec2::new(400.0, 300.0), 30.0, Vec2::new(x, y));
        assert_eq!(mark(200.0, 90.0), (Vec2::new(200.0, 90.0), None));
        assert_eq!(mark(-80.0, 90.0), (Vec2::new(30.0, 90.0), Some(-FRAC_PI_2)));
        assert_eq!(mark(900.0, 90.0), (Vec2::new(370.0, 90.0), Some(FRAC_PI_2)));
        assert_eq!(mark(200.0, -9.0), (Vec2::new(200.0, 30.0), Some(0.0)));
        assert_eq!(mark(200.0, 999.0), (Vec2::new(200.0, 270.0), Some(PI)));
    }
}
