//! What hangs in the world itself: numbers over the wounded, bars over their heads, names of
//! things that lie about, signs over what can be used, and the word for the key.

use crate::actor::Looks;
use crate::combat::{Hurt, Kind, Side, Vitals};
use crate::foe::{Foe, Rank};
use crate::hero::{Focus, Hero};
use crate::input::key;
use crate::lang::{L, Lang};
use crate::loot::{Drop, Find};
use crate::quest::{Bar, Near, Speech, Thing, Usable, Voice};
use crate::settings::Settings;
use crate::ui::hud::Hud;
use crate::ui::hud::bar::Tide;
use crate::ui::hud::map::sign_of;
use crate::ui::hud::top::Banner;
use crate::ui::look::{
    BLOOD, BONE, DIM, Fill, Form, GOLD, Ink, Look, around, column, haze, middle, row, spot,
};
use crate::ui::motion::{Comes, settle, smooth};
use crate::ui::paint::{Fade, Feed, Halo};
use crate::ui::press::{Act, key_name};
use crate::ui::tip::colour_of;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui::UiGlobalTransform;

pub fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (count, numbers, strips, plates, signs, prompt)
            .chain()
            .after(crate::world::follow_hero)
            .before(bevy::ui::UiSystems::Prepare)
            .run_if(in_state(crate::GameState::Playing))
            .run_if(any_with_component::<Hud>),
    );
}

/// Finds the place of a point of the world on the screen, in pixels of the design.
#[derive(SystemParam)]
struct Eye<'w, 's> {
    cameras: Query<'w, 's, (&'static Camera, &'static Transform), With<Camera3d>>,
    form: Res<'w, Form>,
}

impl Eye<'_, '_> {
    fn sees(&self, at: Vec3) -> Option<Vec2> {
        let (camera, eye) = self.cameras.single().ok()?;
        let place = camera
            .world_to_viewport(&GlobalTransform::from(*eye), at)
            .ok()?;
        Some(place / self.form.scale)
    }

    /// The same, if it lies on the screen with some room around it and not under the map.
    fn shows(&self, at: Vec3, room: f32) -> Option<Vec2> {
        let place = self.sees(at)?;
        let inside = place.cmpge(Vec2::splat(-room)).all()
            && place.cmple(self.form.size + Vec2::splat(room)).all();
        let (middle, half) = super::map::disc(&self.form);
        (inside && place.distance(middle) > half + 24.0).then_some(place)
    }
}

fn put(place: &mut UiTransform, at: Vec2) {
    let to = Val2::px(at.x, at.y);
    if place.translation != to {
        place.translation = to;
    }
}

/// Everything that hangs in the world lies under the rest of the interface.
pub fn build(root: &mut ChildSpawnerCommands, look: &Look, form: &Form) {
    let k = if form.touch { 0.66 } else { 1.0 };
    root.spawn((
        Name::new("World"),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            overflow: Overflow::clip(),
            ..default()
        },
    ))
    .with_children(|w| {
        for _ in 0..STRIPS {
            w.spawn((
                spot(-40.0 * k, -3.0, 80.0 * k, 6.0),
                look.gauge(Fill::Life),
                Feed::default(),
                Tide::default(),
                UiTransform::default(),
                Visibility::Hidden,
                Strip::default(),
            ));
        }
        for _ in 0..SIGNS {
            let side = 44.0 * k;
            w.spawn((
                around(Vec2::ZERO, side / 2.0),
                UiTransform::default(),
                Visibility::Hidden,
                Fade(0.0),
                Hung::default(),
            ))
            .with_children(|s| {
                s.spawn(look.scaled("round_s", Vec2::splat(side / 2.0), k));
                s.spawn((
                    around(Vec2::splat(side / 2.0), 11.5 * k),
                    ImageNode::default(),
                ));
            });
        }
        for _ in 0..PLATES {
            w.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    padding: UiRect::axes(Val::Px(26.0 * k), Val::Px(2.0 * k)),
                    column_gap: Val::Px(6.0 * k),
                    align_items: AlignItems::Center,
                    ..default()
                },
                haze(0.80, 9.0 * k),
                UiTransform::default(),
                Visibility::Hidden,
                Fade(0.0),
                Plate::default(),
            ))
            .with_child(look.write(Ink::strong(size(form, 17.0)).lit().one_line(), ""));
        }
        for _ in 0..NUMBERS {
            w.spawn((
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..spot(-90.0, -25.0, 180.0, 50.0)
                },
                UiTransform::default(),
                Visibility::Hidden,
                Fade(0.0),
                Number::default(),
            ))
            .with_child(look.write(Ink::strong(size(form, 25.0)).lit().one_line(), ""));
        }
        w.spawn((
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            UiTransform::default(),
            Visibility::Hidden,
            Prompt::default(),
        ));
    });
}

/// Letters of the world: on a phone they are closer to the eye.
fn size(form: &Form, desk: f32) -> f32 {
    if form.touch {
        (desk * 0.62).max(11.0)
    } else {
        desk
    }
}

// ---- numbers

const NUMBERS: usize = 24;

#[derive(Component)]
struct Number {
    age: f32,
    /// Seconds it is seen; none left means it is free.
    time: f32,
    at: Vec3,
    /// Beside the place of the blow, so that none covers another.
    aside: Vec2,
    half: Vec2,
    great: bool,
    of: Entity,
    /// What burns and bleeds adds up while it is read, and so do blows at almost the same time.
    sum: f32,
    drain: bool,
}

/// Seconds in which blows on one body are one number, and pulses of what burns or bleeds.
const AT_ONCE: f32 = 0.15;
const PULSE: f32 = 0.55;

impl Default for Number {
    fn default() -> Self {
        Self {
            age: 1.0,
            time: 0.0,
            at: Vec3::ZERO,
            aside: Vec2::ZERO,
            half: Vec2::ZERO,
            great: false,
            of: Entity::PLACEHOLDER,
            sum: 0.0,
            drain: false,
        }
    }
}

impl Number {
    fn free(&self) -> bool {
        self.age >= self.time
    }

    /// How far it has risen.
    fn risen(&self) -> f32 {
        settle(self.age / 0.9) * if self.great { 62.0 } else { 44.0 }
    }
}

fn count(
    settings: Res<Settings>,
    eye: Eye,
    mut hurts: MessageReader<Hurt>,
    mut all: Query<(Entity, &mut Number, &Children)>,
    mut texts: Query<(&mut Text, &mut TextFont, &mut TextColor, &mut Halo)>,
    mut turn: Local<u32>,
) {
    if !settings.numbers {
        hurts.clear();
        return;
    }
    let k = if eye.form.touch { 0.62 } else { 1.0 };
    for hurt in hurts.read() {
        let own = hurt.side == Side::Hero;
        let sum = hurt.life + hurt.barrier;
        if sum < 0.5 {
            continue;
        }
        let long = if hurt.drain { PULSE } else { AT_ONCE };
        let known = all
            .iter()
            .find(|(_, n, _)| n.of == hurt.to && n.drain == hurt.drain && n.age < long && !n.free())
            .map(|(entity, ..)| entity);
        let entity = known.or_else(|| {
            all.iter()
                .find(|(_, n, _)| n.free())
                .or_else(|| all.iter().max_by(|a, b| a.1.age.total_cmp(&b.1.age)))
                .map(|(entity, ..)| entity)
        });
        let Some(entity) = entity else { return };
        let before = known.and_then(|known| all.get(known).ok());
        let great = hurt.crit && !own || before.is_some_and(|(_, n, _)| n.great);
        let height = match (great, hurt.drain, own) {
            (true, ..) => 40.0,
            (_, true, _) => 19.0,
            (_, _, true) => 26.0,
            _ => 27.0,
        } * k;
        let sum = sum + before.map_or(0.0, |(_, n, _)| n.sum);
        let words = match own {
            true => format!("-{sum:.0}"),
            false => format!("{sum:.0}"),
        };
        let half = Vec2::new(words.len() as f32 * height * 0.29 + 3.0, height * 0.46);
        let mut aside = Vec2::ZERO;
        if known.is_none() {
            // Looks for room beside those that are still read.
            *turn += 1;
            let busy: Vec<(Vec2, Vec2)> = all
                .iter()
                .filter(|(other, n, _)| *other != entity && !n.free())
                .filter_map(|(_, n, _)| {
                    // They all rise the same way: room is needed for the way, too.
                    let place = eye.sees(n.at)? + n.aside - Vec2::Y * 14.0 * k;
                    Some((place, n.half + Vec2::new(4.0, 16.0) * k))
                })
                .collect();
            let start = eye.sees(hurt.at).unwrap_or_default();
            let lean = if turn.is_multiple_of(2) { 1.0 } else { -1.0 };
            for step in 0..18 {
                let way = Vec2::from_angle(step as f32 * 2.4 * lean - 1.57);
                aside = way * Vec2::new(1.5, 0.8) * (step as f32 * 10.0 + 6.0) * k;
                let here = start + aside;
                let free = busy
                    .iter()
                    .all(|(place, other)| (here - *place).abs().cmpgt(half + *other).any());
                if free {
                    break;
                }
            }
        }
        let Ok((_, mut number, children)) = all.get_mut(entity) else {
            continue;
        };
        *number = Number {
            age: match known {
                Some(_) if hurt.drain => 0.12,
                Some(_) => number.age,
                None => 0.0,
            },
            time: if great { 1.05 } else { 0.8 },
            at: hurt.at + Vec3::Y * 0.35,
            aside: if known.is_some() { number.aside } else { aside },
            half,
            great,
            of: hurt.to,
            sum,
            drain: hurt.drain,
        };
        let colour = if own {
            Color::srgb(1.0, 0.27, 0.19)
        } else if great {
            Color::srgb(1.0, 0.77, 0.30)
        } else {
            match hurt.kind {
                Kind::Steel | Kind::Bone if hurt.drain => Color::srgb(0.93, 0.36, 0.28),
                Kind::Steel | Kind::Bone => Color::srgb(0.97, 0.94, 0.87),
                Kind::Ember => Color::srgb(1.0, 0.72, 0.42),
                Kind::Frost => Color::srgb(0.70, 0.88, 1.0),
                Kind::Soul => Color::srgb(0.58, 0.95, 0.85),
                Kind::Storm => Color::srgb(0.80, 0.79, 1.0),
            }
        };
        for child in children {
            if let Ok((mut text, mut font, mut ink, mut halo)) = texts.get_mut(*child) {
                text.0.clone_from(&words);
                font.font_size = FontSize::Px(height);
                ink.0 = colour;
                halo.reach = (1.4 + height * 0.055).min(4.0);
            }
        }
    }
}

fn numbers(
    time: Res<Time>,
    eye: Eye,
    mut all: Query<(&mut Number, &mut UiTransform, &mut Fade, &mut Visibility)>,
) {
    let k = if eye.form.touch { 0.62 } else { 1.0 };
    for (mut number, mut place, mut fade, mut shown) in &mut all {
        if number.free() {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        }
        number.age += time.delta_secs();
        let Some(at) = eye.shows(number.at, -30.0) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        shown.set_if_neq(Visibility::Inherited);
        // Whole, even at the edge of the picture.
        let edge = number.half + 6.0;
        let at = at + number.aside - Vec2::Y * number.risen() * k;
        put(&mut place, at.clamp(edge, (eye.form.size - edge).max(edge)));
        let from = if number.great { 1.9 } else { 1.35 };
        let pop = settle(number.age / 0.13);
        place.scale = Vec2::splat(from + (1.0 - from) * pop);
        let rest = (number.time - number.age) / 0.28;
        fade.0 = smooth(number.age / 0.05).min(smooth(rest));
    }
}

// ---- bars over heads

const STRIPS: usize = 16;

/// The life of a wounded enemy, over its head.
#[derive(Component, Default)]
struct Strip {
    of: Option<Entity>,
    shown: f32,
}

fn strips(
    time: Res<Time>,
    eye: Eye,
    focus: Res<Focus>,
    foes: Query<(Entity, &Foe, &Vitals, &Transform, &Looks), Without<Strip>>,
    mut all: Query<(
        &mut Strip,
        &mut Node,
        &mut Tide,
        &mut Feed,
        &mut UiTransform,
        &mut Visibility,
    )>,
) {
    let dt = time.delta_secs();
    let k = if eye.form.touch { 0.66 } else { 1.0 };
    let wants = |entity: Entity| {
        let (_, foe, vitals, ..) = foes.get(entity).ok()?;
        let hurt = vitals.life < vitals.most || focus.foe == Some(entity);
        (!vitals.dead && foe.rank != Rank::Boss && hurt).then_some(())
    };
    let mut known = Vec::new();
    for (mut strip, _, mut tide, mut feed, mut place, mut shown) in &mut all {
        let Some(of) = strip.of else { continue };
        let body = foes.get(of).ok();
        let on = body.and_then(|(_, _, _, at, looks)| {
            let head = at.translation + Vec3::Y * (1.90 * looks.scale() + 0.16);
            eye.shows(head, 40.0)
        });
        let stays = wants(of).is_some() && on.is_some();
        strip.shown = (strip.shown + dt / if stays { 0.12 } else { -0.30 }).clamp(0.0, 1.0);
        if strip.shown <= 0.0 && !stays || body.is_none() {
            strip.of = None;
            strip.shown = 0.0;
            shown.set_if_neq(Visibility::Hidden);
            continue;
        }
        known.push(of);
        let Some(on) = on else { continue };
        shown.set_if_neq(Visibility::Inherited);
        put(&mut place, on.round());
        if let Some((_, foe, vitals, ..)) = body {
            let share = if vitals.dead { 0.0 } else { vitals.share() };
            tide.follow(share, dt);
            let barrier = (vitals.barrier / vitals.most).clamp(0.0, 1.0);
            let mut now = tide.bar(barrier, 0.0, 0.0, 0.78);
            now.0[0] = strip.shown * if foe.rank == Rank::Common { 0.92 } else { 1.0 };
            *feed = now;
        }
    }
    for (entity, foe, ..) in &foes {
        if known.contains(&entity) || wants(entity).is_none() {
            continue;
        }
        let Some((mut strip, mut node, mut tide, ..)) =
            all.iter_mut().find(|(strip, ..)| strip.of.is_none())
        else {
            return;
        };
        *strip = Strip {
            of: Some(entity),
            shown: 0.0,
        };
        *tide = Tide::default();
        let (wide, high): (f32, f32) = match foe.rank {
            Rank::Common => (58.0, 5.0),
            Rank::Champion => (82.0, 7.0),
            _ => (104.0, 8.0),
        };
        let (wide, high) = (wide * k, (high * k).max(4.0));
        *node = spot(-wide / 2.0, -high / 2.0, wide, high);
    }
}

// ---- names of things on the ground

const PLATES: usize = 14;
/// Metres from which a thing on the ground is named.
const NAMED: f32 = 15.0;

#[derive(Component, Default)]
struct Plate {
    of: Option<Entity>,
    /// Pixels it was pushed up to make room.
    lift: f32,
}

fn plates(
    time: Res<Time>,
    eye: Eye,
    hero: Query<&Transform, With<Hero>>,
    drops: Query<(Entity, &Drop, &Transform)>,
    mut all: Query<(
        Entity,
        &mut Plate,
        &ComputedNode,
        &mut UiTransform,
        &mut Fade,
        &mut Visibility,
        &Children,
    )>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    let Ok(hero) = hero.single() else { return };
    let dt = time.delta_secs();
    let near = |drop: &Drop, at: &Transform| {
        drop.lies() && at.translation.distance(hero.translation) < NAMED
    };
    // First those that have a plate, then new ones.
    let mut known = Vec::new();
    for (_, mut plate, _, _, mut fade, mut shown, _) in &mut all {
        let Some(of) = plate.of else { continue };
        if drops.get(of).is_ok_and(|(_, drop, at)| near(drop, at)) {
            known.push(of);
            fade.0 = (fade.0 + dt / 0.16).min(1.0);
        } else {
            fade.0 -= dt / 0.14;
            if fade.0 <= 0.0 {
                plate.of = None;
                shown.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for (entity, drop, at) in &drops {
        let Find::Item(item) = &drop.find else {
            continue;
        };
        if known.contains(&entity) || !near(drop, at) {
            continue;
        }
        let Some((_, mut plate, .., mut fade, _, children)) =
            all.iter_mut().find(|(_, plate, ..)| plate.of.is_none())
        else {
            break;
        };
        *plate = Plate {
            of: Some(entity),
            lift: 0.0,
        };
        fade.0 = 0.0;
        for child in children {
            if let Ok((mut text, mut colour)) = texts.get_mut(*child) {
                text.0 = item.name();
                colour.0 = colour_of(item.rarity);
            }
        }
    }
    // The lowest keeps its place, the others move up until nothing is covered.
    let mut lying: Vec<(Entity, Vec2, Vec2)> = Vec::new();
    for (entity, plate, node, ..) in &all {
        let at = plate.of.and_then(|of| drops.get(of).ok());
        let size = node.size() * node.inverse_scale_factor();
        if let Some(at) = at.and_then(|(_, _, at)| eye.shows(at.translation + Vec3::Y * 0.5, 60.0))
        {
            lying.push((entity, at - Vec2::new(size.x / 2.0, size.y), size));
        }
    }
    lying.sort_by(|a, b| b.1.y.total_cmp(&a.1.y));
    let mut laid: Vec<Rect> = Vec::new();
    for (entity, corner, size) in &lying {
        let mut place = Rect::from_corners(*corner, *corner + *size);
        for _ in 0..laid.len() {
            let Some(other) = laid.iter().find(|other| !other.intersect(place).is_empty()) else {
                break;
            };
            let up = place.max.y - other.min.y + 2.0;
            place.min.y -= up;
            place.max.y -= up;
        }
        laid.push(place);
        let Ok((_, mut plate, _, mut transform, _, mut shown, _)) = all.get_mut(*entity) else {
            continue;
        };
        let want = corner.y - place.min.y;
        // Its first place is taken at once; later it glides.
        plate.lift = if *shown == Visibility::Hidden {
            want
        } else {
            plate.lift + (want - plate.lift) * (1.0 - (-dt * 14.0).exp())
        };
        // A node gets its size a frame after its words.
        if size.x > 1.0 {
            shown.set_if_neq(Visibility::Inherited);
        }
        put(&mut transform, (*corner - Vec2::Y * plate.lift).round());
    }
    for (entity, plate, _, _, _, mut shown, _) in &mut all {
        if plate.of.is_some() && lying.iter().all(|(other, ..)| *other != entity) {
            shown.set_if_neq(Visibility::Hidden);
        }
    }
}

// ---- signs over what can be used

const SIGNS: usize = 10;
/// Metres from which a sign is seen.
const SIGNED: f32 = 17.0;

/// A sign over something.
#[derive(Component, Default)]
struct Hung {
    of: Option<Entity>,
}

/// Metres from the ground to a sign over something.
fn height_of(thing: &Thing) -> f32 {
    match thing {
        Thing::Folk(_) => 2.25,
        Thing::Well => 2.1,
        Thing::Shrine(_) => 2.9,
        Thing::Page(_) => 1.75,
        Thing::Seal { .. } => 1.8,
        Thing::Chest { .. } => 1.45,
        Thing::Gate { .. } => 3.4,
        Thing::Altar { .. } => 2.5,
        Thing::Rift { .. } | Thing::Font { .. } | Thing::Way { .. } => 2.6,
    }
}

fn signs(
    time: Res<Time>,
    look: Res<Look>,
    eye: Eye,
    near: Res<Near>,
    hero: Query<&Transform, With<Hero>>,
    things: Query<(Entity, &Usable, &Transform)>,
    mut all: Query<(
        &mut Hung,
        &mut UiTransform,
        &mut Fade,
        &mut Visibility,
        &Children,
    )>,
    mut images: Query<&mut ImageNode>,
) {
    let Ok(hero) = hero.single() else { return };
    let dt = time.delta_secs();
    let wants = |entity: Entity| {
        let (_, usable, at) = things.get(entity).ok()?;
        let far = at.translation.distance(hero.translation);
        let open = usable.used.is_none() && near.thing != Some(entity) && far < SIGNED;
        open.then_some(at.translation + Vec3::Y * height_of(&usable.placing.what))
    };
    let mut known = Vec::new();
    for (mut hung, mut place, mut fade, mut shown, _) in &mut all {
        let Some(of) = hung.of else { continue };
        known.push(of);
        let on = wants(of).and_then(|at| eye.shows(at, 40.0));
        fade.0 = (fade.0 + dt / if on.is_some() { 0.18 } else { -0.14 }).clamp(0.0, 1.0);
        if let Some(on) = on {
            let bob = (time.elapsed_secs() * 1.9 + of.index_u32() as f32).sin() * 3.0;
            put(&mut place, on + Vec2::Y * bob);
            shown.set_if_neq(Visibility::Inherited);
        } else if fade.0 <= 0.0 {
            hung.of = None;
            shown.set_if_neq(Visibility::Hidden);
        }
    }
    for (entity, usable, _) in &things {
        if known.contains(&entity) || wants(entity).is_none() {
            continue;
        }
        let (sign, colour) = sign_of(&usable.placing.what).unwrap_or(("journal", BONE));
        let Some((mut hung, _, mut fade, _, children)) =
            all.iter_mut().find(|(hung, ..)| hung.of.is_none())
        else {
            return;
        };
        hung.of = Some(entity);
        fade.0 = 0.0;
        for child in children {
            if let Ok(mut image) = images.get_mut(*child) {
                *image = look.sign_image(sign, colour);
            }
        }
    }
}

// ---- the word for the key

/// What stands over the thing the hero could use now.
#[derive(Component, Default)]
pub struct Prompt {
    says: Option<(Entity, String, Option<Bar>)>,
}

/// Why something cannot be used.
fn why(bar: Bar, thing: Option<&Thing>) -> String {
    match (bar, Lang::current()) {
        (Bar::Guarded, _) => L("守卫尚未倒下", "Its guards still stand").get().into(),
        (Bar::Sealed(n), Lang::Chinese) => format!("还缺 {n} 枚封印"),
        (Bar::Sealed(1), Lang::English) => "One seal is missing".into(),
        (Bar::Sealed(n), Lang::English) => format!("{n} seals are missing"),
        (Bar::Lacks(words), _) => words.get().into(),
        (Bar::Spent, _) => match thing {
            Some(Thing::Well) => L("井水正在涨回", "The water is rising again"),
            Some(Thing::Way { .. }) => L("道路仍被封锁", "The road is still barred"),
            _ => L("已经空了", "Nothing is left"),
        }
        .get()
        .into(),
    }
}

fn prompt(
    mut commands: Commands,
    look: Res<Look>,
    eye: Eye,
    near: Res<Near>,
    speech: Res<Speech>,
    things: Query<(&Usable, &Transform)>,
    banners: Query<(&ComputedNode, &UiGlobalTransform), (With<Banner>, Without<Prompt>)>,
    mut prompts: Query<(
        Entity,
        &mut Prompt,
        &ComputedNode,
        &mut UiTransform,
        &mut Visibility,
    )>,
) {
    let touch = eye.form.touch;
    // Nobody is asked to speak who is speaking already.
    let speaks = |thing: &Thing| {
        let voice = speech.current().map(|(voice, _)| voice);
        matches!((thing, voice), (Thing::Folk(id), Some(Voice::Of(who))) if who == id)
    };
    for (entity, mut prompt, node, mut place, mut shown) in &mut prompts {
        let thing = near.thing.and_then(|thing| things.get(thing).ok());
        let thing = thing.filter(|(usable, _)| !speaks(&usable.placing.what));
        let on = thing.and_then(|(usable, at)| {
            eye.sees(at.translation + Vec3::Y * (height_of(&usable.placing.what) + 0.1))
        });
        let Some((on, id)) = on.zip(near.thing) else {
            if prompt.says.take().is_some() {
                commands.entity(entity).despawn_children();
            }
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let says = (id, near.name.clone(), near.bar);
        if prompt.says.as_ref() != Some(&says) {
            prompt.says = Some(says);
            let (large, small) = if touch { (15.0, 13.0) } else { (21.0, 18.0) };
            commands
                .entity(entity)
                .despawn_children()
                .with_children(|p| {
                    let mut line = p.spawn((
                        Node {
                            padding: UiRect::axes(
                                Val::Px(large * 1.7),
                                Val::Px(if touch { 6.0 } else { 7.0 }),
                            ),
                            min_height: Val::Px(if touch { 46.0 } else { 0.0 }),
                            ..row(large * 0.55)
                        },
                        haze(0.80, if touch { 9.0 } else { 13.0 }),
                        Comes::from(0.0, 8.0).within(0.14),
                    ));
                    if near.bar.is_none() {
                        line.insert(Act::Use);
                    }
                    line.with_children(|l| {
                        match (near.bar, touch) {
                            (Some(_), _) => {
                                l.spawn(look.sign("lock", large * 1.35, DIM));
                            }
                            (None, true) => {
                                l.spawn(look.sign("finger", large * 1.6, GOLD));
                            }
                            (None, false) => key_cap(l, &look, key_name(key::USE), 1.0),
                        }
                        l.spawn(column(0.0)).with_children(|c| {
                            let ink = Ink::strong(large).of(GOLD).lit().one_line();
                            c.spawn(look.write(ink, near.name.clone()));
                            let (words, colour) = match (near.bar, near.verb) {
                                (Some(bar), _) => {
                                    (why(bar, thing.map(|(u, _)| &u.placing.what)), BLOOD)
                                }
                                (None, Some(verb)) => (verb.get().to_string(), BONE),
                                (None, None) => (String::new(), BONE),
                            };
                            let ink = Ink::text(small).of(colour).lit().one_line();
                            c.spawn(look.write(ink, words));
                        });
                    });
                });
        }
        // Over the thing, but never out of the window, under the bar or on the life of the foe
        // that is fought, which stands at the upper edge.
        let size = node.size() * node.inverse_scale_factor();
        let (room, above, below) = if touch {
            (8.0, 46.0 + eye.form.sky(), 60.0)
        } else {
            (20.0, 84.0, 270.0)
        };
        let least = Vec2::new(room, above);
        let most = (eye.form.size - size - Vec2::new(room, below)).max(least);
        let corner = (on - Vec2::new(size.x / 2.0, size.y)).clamp(least, most);
        put(&mut place, corner.round());
        // It is not written over great news: it waits until they have been read.
        let own = Rect::from_corners(corner, corner + size);
        let covered = banners.iter().any(|(node, place)| {
            let k = node.inverse_scale_factor();
            let news = Rect::from_center_size(place.translation * k, node.size() * k);
            !news.intersect(own).is_empty()
        });
        let ready = size.x > 1.0 && !covered;
        shown.set_if_neq(if ready {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// A key of bronze with its letter.
pub fn key_cap(parent: &mut ChildSpawnerCommands, look: &Look, key: &str, k: f32) {
    let piece = look.known("key");
    let wide = piece.size.x.max(key.chars().count() as f32 * 11.0 + 24.0);
    parent
        .spawn(Node {
            width: Val::Px(wide * k),
            height: Val::Px(piece.size.y * k),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|c| {
            c.spawn(look.plate("key", piece.size.y * k));
            c.spawn(middle())
                .with_child(look.write(Ink::strong(17.0 * k).of(GOLD).one_line(), key));
        });
}
