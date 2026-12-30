//! The round map: what was seen of the chapter, what waits there, and where to go.
//! It is turned like the camera; the drawing comes from `tools/ui/chart.py`.

use crate::actor::Body;
use crate::chapter::{ActiveChapter, ChapterId};
use crate::data::load_ron;
use crate::foe::Alarm;
use crate::hero::Hero;
use crate::input::key;
use crate::lang::{L, Lang};
use crate::quest::{Journey, Near, Roused, Thing, Usable, goals, tale};
use crate::record::Record;
use crate::ui::hud::top::News;
use crate::ui::hud::{Hud, Shown};
use crate::ui::look::{
    BONE, DIM, EMBER, Form, GOLD, Ink, LEAF, Look, TEAL, around, column, spot, told_row,
};
use crate::ui::motion::Comes;
use crate::ui::paint::{Chart, Feed};
use crate::ui::press::key_name;
use crate::ui::tip::Tip;
use crate::world::{Map, Reached, Site, place};
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::collections::HashMap;

pub fn plugin(app: &mut App) {
    app.init_resource::<Atlas>()
        .init_resource::<Visits>()
        .add_systems(
            OnEnter(crate::GameState::Playing),
            (Atlas::forget, Visits::forget),
        )
        .add_systems(
            Update,
            (
                (open, look_around).chain().before(Shown),
                (turn, mark, name_place, tell_goal)
                    .chain()
                    .after(Shown)
                    .run_if(any_with_component::<Hud>),
            )
                .run_if(in_state(crate::GameState::Playing)),
        );
}

/// To the right and down on the screen, as directions on the ground (x, z).
const RIGHT: Vec2 = Vec2::new(0.7682, 0.6402);
const DOWN: Vec2 = Vec2::new(-0.6402, 0.7682);

/// A spot of the world on the chart, in metres.
pub fn turned(at: Vec2) -> Vec2 {
    Vec2::new(at.dot(RIGHT), at.dot(DOWN))
}

/// Side of the squares in which it is noted what was seen, and how far the hero sees.
const CELL: f32 = 4.0;
const SIGHT: f32 = 19.0;

/// The map of the running chapter, and how much of it is known.
#[derive(Resource)]
pub struct Atlas {
    of: Option<ChapterId>,
    /// Left upper corner and size of the drawing, in metres of the chart.
    pub land: Rect,
    pub chart: Handle<Chart>,
    seen: Handle<Image>,
    /// How well every square is known, on its way to nothing or all.
    cells: Vec<f32>,
    wide: usize,
    settled: bool,
    /// Places of the wilderness the hero has come to.
    pub sites: Vec<Site>,
    charts: HashMap<String, (f32, f32, f32, f32)>,
}

impl Default for Atlas {
    fn default() -> Self {
        Self {
            of: None,
            land: Rect::default(),
            chart: Handle::default(),
            seen: Handle::default(),
            cells: Vec::new(),
            wide: 1,
            settled: true,
            sites: Vec::new(),
            charts: load_ron("ui_charts.ron"),
        }
    }
}

impl Atlas {
    fn forget(mut atlas: ResMut<Self>) {
        atlas.of = None;
        atlas.sites.clear();
    }

    fn cell(&self, at: Vec2) -> Option<usize> {
        let at = (at - self.land.min) / CELL;
        let (x, y) = (at.x.floor() as i32, at.y.floor() as i32);
        let high = self.cells.len() / self.wide;
        let there = x >= 0 && y >= 0 && (x as usize) < self.wide && (y as usize) < high;
        there.then(|| y as usize * self.wide + x as usize)
    }

    /// The part of the chart that holds everything the hero has seen.
    pub fn known(&self) -> Option<Rect> {
        let seen = (0..self.cells.len()).filter(|cell| self.cells[*cell] > 0.0);
        seen.map(|cell| {
            let corner = Vec2::new((cell % self.wide) as f32, (cell / self.wide) as f32);
            let min = self.land.min + corner * CELL;
            Rect::from_corners(min, min + Vec2::splat(CELL))
        })
        .reduce(|all, square| all.union(square))
    }

    /// Whether nothing speaks against a sign there: the hero has seen the spot, or it lies
    /// beyond the chart, where only what is near is there at all.
    pub fn knows(&self, at: Vec2) -> bool {
        self.cell(at).is_none_or(|cell| self.cells[cell] > 0.0)
    }
}

/// Takes the map of the chapter out, with what the record says was seen of it.
fn open(
    chapter: Res<ActiveChapter>,
    record: Res<Record>,
    look: Res<Look>,
    mut atlas: ResMut<Atlas>,
    mut images: ResMut<Assets<Image>>,
    mut charts: ResMut<Assets<Chart>>,
) {
    if atlas.of == Some(chapter.0) {
        return;
    }
    let name = &place(chapter.0).name;
    let (x, y, wide, high) = *atlas
        .charts
        .get(name)
        .unwrap_or_else(|| panic!("no chart of {name}"));
    let grid = UVec2::new((wide / CELL).ceil() as u32, (high / CELL).ceil() as u32);
    let known = record.seen.iter().find(|(of, _)| *of == chapter.0);
    let bit = |i: usize| {
        let byte = known.and_then(|(_, bits)| bits.get(i / 8)).unwrap_or(&0);
        f32::from(byte >> (i % 8) & 1)
    };
    let cells: Vec<f32> = (0..(grid.x * grid.y) as usize).map(bit).collect();
    let size = Extent3d {
        width: grid.x,
        height: grid.y,
        depth_or_array_layers: 1,
    };
    let seen = images.add(Image::new(
        size,
        TextureDimension::D2,
        cells.iter().map(|share| (share * 255.0) as u8).collect(),
        TextureFormat::R8Unorm,
        RenderAssetUsages::default(),
    ));
    // The squares may reach a little over the edge of the drawing.
    atlas.land = Rect::from_corners(Vec2::new(x, y), Vec2::new(x + wide, y + high));
    atlas.wide = grid.x as usize;
    atlas.cells = cells;
    atlas.settled = true;
    atlas.seen = seen.clone();
    atlas.chart = charts.add(Chart {
        land: Vec4::new(x, y, wide, high),
        drawing: look.drawing(name),
        seen,
        sheet: look.sheet.clone(),
    });
    atlas.of = Some(chapter.0);
}

/// Notes what the hero sees, and lets it grow out of the dark.
fn look_around(
    time: Res<Time>,
    hero: Query<&Transform, With<Hero>>,
    chapter: Res<ActiveChapter>,
    mut reached: MessageReader<Reached>,
    mut atlas: ResMut<Atlas>,
    mut record: ResMut<Record>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Vec2>,
) {
    for Reached(site) in reached.read() {
        atlas.sites.push(*site);
    }
    let Ok(hero) = hero.single() else {
        return;
    };
    let at = turned(hero.translation.xz());
    let atlas = &mut *atlas;
    if last.distance(at) > 1.0 {
        *last = at;
        let reach = (SIGHT / CELL).ceil() as i32;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let way = Vec2::new(dx as f32, dy as f32) * CELL;
                if way.length() > SIGHT {
                    continue;
                }
                if let Some(cell) = atlas.cell(at + way)
                    && atlas.cells[cell] == 0.0
                {
                    atlas.cells[cell] = 0.01;
                    atlas.settled = false;
                    note(&mut record, chapter.0, cell, atlas.cells.len());
                }
            }
        }
    }
    if atlas.settled {
        return;
    }
    let step = time.delta_secs() / 0.7;
    atlas.settled = true;
    for cell in &mut atlas.cells {
        if *cell > 0.0 && *cell < 1.0 {
            *cell = (*cell + step).min(1.0);
            atlas.settled &= *cell >= 1.0;
        }
    }
    if let Some(mut image) = images.get_mut(&atlas.seen)
        && let Some(data) = image.data.as_mut()
    {
        for (byte, cell) in data.iter_mut().zip(&atlas.cells) {
            *byte = (cell * 255.0) as u8;
        }
    }
}

/// Writes a seen square into the record.
fn note(record: &mut Record, chapter: ChapterId, cell: usize, all: usize) {
    let place = match record.seen.iter().position(|(of, _)| *of == chapter) {
        Some(place) => place,
        None => {
            record.seen.push((chapter, vec![0; all.div_ceil(8)]));
            record.seen.len() - 1
        }
    };
    if let Some(byte) = record.seen[place].1.get_mut(cell / 8) {
        *byte |= 1 << (cell % 8);
    }
}

// ---- what it looks like

/// Metres from the middle of the round map to its rim.
const REACH: f32 = 40.0;
const REACH_TOUCH: f32 = 30.0;

#[derive(Component)]
struct Disc;

#[derive(Component)]
struct Needle;

/// Signs that are put where they are needed.
#[derive(Component)]
struct Pin(usize);

#[derive(Component)]
struct PlaceName(String);

#[derive(Component)]
struct GoalLines(Option<(usize, usize, Lang)>);

/// How many signs there are; those of the goals lie on top.
const PINS: usize = 24;

/// How large the map is drawn, and its distance from the right and the upper edge.
fn frame_of(form: &Form) -> (f32, f32, f32) {
    if form.touch {
        (0.44, 6.0, 4.0)
    } else {
        (1.0, 18.0, 12.0)
    }
}

/// Side of the piece of bronze around the map.
const SIDE: f32 = 300.0;

/// Where the round map lies on the screen: its middle and half its width.
pub fn disc(form: &Form) -> (Vec2, f32) {
    let (k, right, top) = frame_of(form);
    let half = SIDE * k / 2.0;
    (
        Vec2::new(form.size.x - right - half, top + half),
        half * 0.9,
    )
}

pub fn build(root: &mut ChildSpawnerCommands, look: &Look, form: &Form, atlas: &Atlas) {
    let piece = look.known("map");
    let glass = piece.spot("glass");
    let (k, right, top) = frame_of(form);
    let side = SIDE * k;
    let half = glass.z * k + 1.0;
    let middle = Vec2::splat(side / 2.0);
    root.spawn((
        Name::new("Map"),
        spot(form.size.x - right - side, top, side, side),
        Comes::from(40.0, 0.0).within(0.22),
    ))
    .with_children(|m| {
        m.spawn((
            Node {
                border_radius: BorderRadius::MAX,
                ..around(middle, half)
            },
            MaterialNode(atlas.chart.clone()),
            Feed::default(),
            Disc,
            crate::ui::press::Act::Page(crate::Page::Journal),
            Tip::Words(
                L("地图与日志", "Map and Journal"),
                (!form.touch).then_some(key_name(key::MAP)),
            ),
        ));
        m.spawn(look.scaled("map", middle, k));
        for i in 0..PINS {
            m.spawn((
                around(middle, 14.0),
                ImageNode::default(),
                UiTransform::default(),
                Visibility::Hidden,
                Pin(i),
            ));
        }
        m.spawn((
            around(middle, if form.touch { 7.0 } else { 11.0 }),
            look.sign_image("arrow", BONE),
            UiTransform::default(),
            Needle,
        ));
    });
    // Where the hero is and what is to be done: words on the world, without a box.
    // On a phone the thumb needs the room under the map: there it stands under the bars.
    let place = if form.touch {
        Node {
            left: Val::Px(12.0),
            top: Val::Px(54.0),
            width: Val::Px(goal_room(form)),
            ..column(1.0)
        }
    } else {
        Node {
            right: Val::Px(22.0),
            top: Val::Px(top + side + 2.0),
            width: Val::Px(goal_room(form)),
            align_items: AlignItems::FlexEnd,
            ..column(3.0)
        }
    };
    root.spawn((
        Name::new("Goal"),
        Node {
            position_type: PositionType::Absolute,
            ..place
        },
    ))
    .with_children(|c| {
        if !form.touch {
            c.spawn((Node::default(), PlaceName(String::new())));
        }
        c.spawn((Node::default(), GoalLines(None)));
    });
}

/// Slides the drawing under the glass and turns the needle.
fn turn(
    form: Res<Form>,
    hero: Query<(&Transform, &Body), With<Hero>>,
    mut discs: Query<&mut Feed, With<Disc>>,
    mut needles: Query<&mut UiTransform, With<Needle>>,
) {
    let Ok((hero, body)) = hero.single() else {
        return;
    };
    let at = turned(hero.translation.xz());
    let reach = reach(&form);
    for mut feed in &mut discs {
        feed.set_if_neq(Feed([1.0, 0.0, at.x, at.y, reach, 0.0, 0.0, 0.0]));
    }
    let way = turned(Vec2::new(body.facing.sin(), body.facing.cos()));
    for mut needle in &mut needles {
        needle.rotation = Rot2::radians(way.x.atan2(-way.y));
    }
}

fn reach(form: &Form) -> f32 {
    if form.touch { REACH_TOUCH } else { REACH }
}

struct Sign {
    at: Vec2,
    name: &'static str,
    colour: Color,
    size: f32,
    turn: f32,
}

/// The sign of something that waits, if a map shows it.
pub fn sign_of(thing: &Thing) -> Option<(&'static str, Color)> {
    Some(match thing {
        Thing::Folk(id) => {
            if crate::quest::person(id)?.trades {
                ("merchant", GOLD)
            } else {
                ("person", BONE)
            }
        }
        Thing::Well => ("well", TEAL),
        Thing::Shrine(_) => ("shrine", LEAF),
        Thing::Page(_) => return None,
        Thing::Seal { .. } => ("seal", GOLD),
        Thing::Chest { .. } => ("chest", GOLD),
        Thing::Gate { .. } => ("gate", BONE),
        Thing::Altar { .. } => ("altar", EMBER),
        Thing::Rift { .. } => ("rift", EMBER),
        Thing::Font { .. } => ("rift", TEAL),
        Thing::Way { .. } => ("way", TEAL),
    })
}

/// Puts the signs onto the glass; a goal that is far away waits at the rim.
fn mark(
    time: Res<Time<Real>>,
    look: Res<Look>,
    form: Res<Form>,
    atlas: Res<Atlas>,
    chapter: Res<ActiveChapter>,
    journey: Res<Journey>,
    hero: Query<&Transform, With<Hero>>,
    things: Query<(&Usable, &Transform)>,
    mut pins: Query<(
        &Pin,
        &mut Node,
        &mut ImageNode,
        &mut UiTransform,
        &mut Visibility,
    )>,
) {
    let Ok(hero) = hero.single() else {
        return;
    };
    let here = turned(hero.translation.xz());
    let glass = look.known("map").spot("glass").z * frame_of(&form).0;
    let dots = glass / reach(&form);
    let small = if form.touch { 0.72 } else { 1.0 };
    let mut signs = Vec::new();
    let sign = |at: Vec2, name: &'static str, colour: Color| Sign {
        at,
        name,
        colour,
        size: 19.0 * small,
        turn: 0.0,
    };
    let seen = |away: &Vec2| away.length() < glass - 9.0 * small;
    let places = atlas
        .sites
        .iter()
        .map(|site| (turned(site.at) - here) * dots);
    signs.extend(places.filter(seen).map(|away| sign(away, "gate", BONE)));
    for (thing, there) in &things {
        let at = turned(there.translation.xz());
        let away = (at - here) * dots;
        let gone = thing.used.is_some() && !matches!(thing.placing.what, Thing::Well);
        if gone || !seen(&away) || !atlas.knows(at) {
            continue;
        }
        if let Some((name, colour)) = sign_of(&thing.placing.what) {
            signs.push(sign(away, name, colour));
        }
    }
    // Goals lie on top, and one never hides another.
    let mut far = Vec::new();
    for goal in goals(&journey, chapter.0, hero.translation.xz()) {
        let away = (turned(goal) - here) * dots;
        let rim = glass - 11.0 * small;
        let breath = 1.0 + 0.10 * (time.elapsed_secs() * 3.4).sin();
        if away.length() <= rim {
            signs.push(Sign {
                at: away,
                name: "diamond",
                colour: EMBER,
                size: 21.0 * small * breath,
                turn: 0.0,
            });
        } else {
            let way = away.normalize();
            if far.iter().all(|other: &Vec2| other.distance(way) > 0.25) {
                far.push(way);
                signs.push(Sign {
                    at: way * rim,
                    name: "arrow",
                    colour: EMBER,
                    size: 20.0 * small * breath,
                    turn: way.x.atan2(-way.y),
                });
            }
        }
    }
    let skip = signs.len().saturating_sub(PINS);
    for (pin, mut node, mut image, mut transform, mut shown) in &mut pins {
        let Some(sign) = signs.get(skip + pin.0) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        shown.set_if_neq(Visibility::Inherited);
        let want = look.sign_image(sign.name, sign.colour);
        if image.rect != want.rect || image.color != want.color || image.image != want.image {
            *image = want;
        }
        // Its size is changed by the transform: that costs no layout.
        let whole = 28.0;
        if node.width != Val::Px(whole) {
            node.width = Val::Px(whole);
        }
        transform.set_if_neq(UiTransform {
            translation: Val2::px(sign.at.x, sign.at.y),
            scale: Vec2::splat(sign.size / whole),
            rotation: Rot2::radians(sign.turn),
        });
    }
}

/// Metres around a place of the wilderness that still bear its name.
const AROUND: f32 = 12.0;

/// How a place is called.
pub fn name_of(chapter: ChapterId, map: &Map, at: Vec2, sites: &[Site]) -> L {
    if let Some(site) = sites
        .iter()
        .find(|site| site.at.distance(at) < site.radius() + AROUND)
    {
        return match site.plan.name.as_str() {
            "chapel" => L("荒弃小堂", "Forsaken Chapel"),
            "graves" => L("无名墓地", "Nameless Graves"),
            "tower" => L("倾塌的哨塔", "Fallen Watchtower"),
            "colonnade" => L("断柱长廊", "Broken Colonnade"),
            "pilgrims" => L("朝圣者的宿地", "Pilgrims' Rest"),
            "circle" => L("焦土石环", "Scorched Ring"),
            "gate" => L("荒野之门", "The Lonely Gate"),
            _ => L("尸骨坑", "Charnel Pit"),
        };
    }
    if !map.covers(at) {
        return L("灰烬荒野", "The Ashen Wilds");
    }
    match map.zone(at) {
        Some(part) => name_of_part(chapter, part),
        None => L("朝圣者之路", "The Pilgrims' Road"),
    }
}

/// How a part of the land is called.
pub fn name_of_part(chapter: ChapterId, part: &str) -> L {
    match part {
        "camp" => L("守夜人营地", "Watchmen's Camp"),
        "ossuary" => L("白骨原", "The Ossuary Field"),
        "chapel" => L("封印礼拜堂", "The Vault Chapel"),
        "cloister" => L("守护者回廊", "The Keeper's Cloister"),
        "nave" => L("灰烬中殿", "The Ashen Nave"),
        "shore" => L("溺亡之岸", "The Drowned Shore"),
        "causeway" => L("断桥", "The Broken Bridge"),
        "gate" => L("堡垒大门", "The Bastion Gate"),
        "court" => L("外庭", "The Outer Court"),
        "crypt" => L("埋骨窖", "The Bone Vault"),
        "garden" => L("墓园", "The Grave Garden"),
        "rampart" => L("风蚀城垣", "The Windworn Rampart"),
        "choir" => L("唱诗厅", "The Choir Hall"),
        "bell_court" => L("钟庭", "The Bell Court"),
        "drowned" => L("沉没之桥", "The Sunken Bridge"),
        "font" => L("灵魂之泉", "The Soul Font"),
        "matron" => L("空寂王座", "The Hollow Throne"),
        _ => chapter.title(),
    }
}

/// When the hero was last at the places whose names have been told, by a clock of its own.
#[derive(Resource, Default)]
struct Visits {
    clock: f32,
    last: HashMap<String, f32>,
    /// The title of the chapter is told where a story begins, not the name of the place.
    titled: bool,
}

/// Seconds after which the name of a place is told once more to somebody who comes back.
const AWAY: f32 = 300.0;

impl Visits {
    /// Where a story begins every name is new.
    fn forget(journey: Res<Journey>, mut visits: ResMut<Self>) {
        if !journey.has_begun() {
            *visits = Self {
                titled: true,
                ..default()
            };
        }
    }

    /// The hero is there now. Says whether the name is told: not at every crossing of the
    /// border, and only when the picture is free for it; until then a new name waits.
    fn come_to(&mut self, name: &str, free: bool) -> bool {
        let last = self.last.get(name);
        let new = last.is_none_or(|last| self.clock - last > AWAY);
        if new && !free {
            return false;
        }
        self.last.insert(name.to_string(), self.clock);
        new && !std::mem::take(&mut self.titled)
    }
}

fn name_place(
    mut commands: Commands,
    look: Res<Look>,
    atlas: Res<Atlas>,
    chapter: Res<ActiveChapter>,
    hero: Query<&Transform, With<Hero>>,
    mut names: Query<(Entity, &mut PlaceName)>,
    alarm: Res<Alarm>,
    near: Res<Near>,
    roused: Query<(), With<Roused>>,
    mut news: MessageWriter<News>,
    mut stays: Local<(String, f32)>,
    mut visits: ResMut<Visits>,
    time: Res<Time>,
) {
    visits.clock += time.delta_secs();
    let Ok(hero) = hero.single() else {
        return;
    };
    let at = hero.translation.xz();
    let now = name_of(chapter.0, place(chapter.0), at, &atlas.sites);
    let now = now.get().to_string();
    // At a border the name would jump to and fro.
    if stays.0 != now {
        *stays = (now, 0.0);
        return;
    }
    stays.1 += time.delta_secs();
    if stays.1 < 0.4 {
        return;
    }
    // Nobody reads it in a fight or where the ground breaks open, and beside something to use
    // stands the label of that.
    let free = !alarm.rings() && roused.is_empty() && near.thing.is_none();
    if visits.come_to(&stays.0, free) {
        news.write(News::Place(stays.0.clone()));
    }
    for (entity, mut name) in &mut names {
        if name.0 == stays.0 {
            continue;
        }
        name.0.clone_from(&stays.0);
        commands.entity(entity).despawn_children().with_child((
            look.write(Ink::title(21.0).of(GOLD).lit().one_line(), stays.0.clone()),
            Comes::softly(),
        ));
    }
}

/// How wide the words of the goal may be.
fn goal_room(form: &Form) -> f32 {
    if form.touch { 190.0 } else { 330.0 }
}

fn tell_goal(
    mut commands: Commands,
    look: Res<Look>,
    form: Res<Form>,
    chapter: Res<ActiveChapter>,
    journey: Res<Journey>,
    mut lines: Query<(Entity, &mut GoalLines)>,
) {
    let size = if form.touch { 12.0 } else { 18.0 };
    for (entity, mut lines) in &mut lines {
        let Some(step) = tale(chapter.0).steps.get(journey.step) else {
            commands.entity(entity).despawn_children();
            continue;
        };
        let (done, all) = journey.progress(&step.want);
        let now = Some((journey.step, done, Lang::current()));
        if lines.0 == now {
            continue;
        }
        let another = lines.0.is_none_or(|(step, ..)| step != journey.step);
        lines.0 = now;
        commands
            .entity(entity)
            .despawn_children()
            .with_children(|g| {
                let words = step.goal.get();
                // What is counted stands close beside it.
                let count = if all > 1 { size * 2.2 } else { 0.0 };
                let room = goal_room(&form);
                let mut line = g.spawn(told_row(words, size, room, count, size * 0.45));
                line.with_children(|l| {
                    let mut ink = Ink::text(size).of(BONE).lit();
                    if !form.touch {
                        ink.justify = Justify::Right;
                    }
                    l.spawn(look.write(ink, words));
                    if all > 1 {
                        let count = format!("{done}/{all}");
                        let colour = if done > 0 { GOLD } else { DIM };
                        l.spawn(look.write(Ink::strong(size).of(colour).lit().one_line(), count));
                    }
                });
                if another {
                    line.insert(Comes::from(18.0, 0.0).within(0.22));
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_told_at_the_first_visit_and_after_a_long_time() {
        let mut visits = Visits {
            titled: true,
            ..default()
        };
        let mut told = Vec::new();
        // To and fro over the border, into a long fight far off, and back.
        for (place, stays, free) in [
            ("camp", 20.0, true),
            ("road", 5.0, true),
            ("camp", 5.0, true),
            ("road", 60.0, true),
            ("chapel", 400.0, false),
            ("chapel", 400.0, true),
            ("chapel", 400.0, false),
            ("chapel", 5.0, true),
            ("road", 5.0, true),
            ("chapel", 5.0, true),
        ] {
            for _ in 0..(stays * 10.0) as usize {
                visits.clock += 0.1;
                if visits.come_to(place, free) {
                    told.push((place, free));
                }
            }
        }
        assert_eq!(told, [("road", true), ("chapel", true), ("road", true)]);
    }
}
