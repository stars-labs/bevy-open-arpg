//! What the things of the story look like, before, while and after they are used.

use super::rift::Torn;
use super::tale::{Gift, Thing, tale};
use super::things::{Awakened, Roused, Usable, Used, Waking};
use super::{Journey, RiftNews};
use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::Kind;
use crate::foe::Emerged;
use crate::fx::{Form, Fx, Hue, Mark, Mote, Sign, Workshop, anywhere, flat, hue_of};
use crate::hero::Hero;
use crate::world::{Burning, Ground, ViewRig, place};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// The wheel of the sealed door: its middle, its radius, and how far it rolls aside.
const HUB: Vec3 = Vec3::new(0.0, 2.6, -1.0);
const RADIUS: f32 = 3.9;
const ROLL: f32 = 8.2;
/// Breaths that pass in a second, and metres before the font at which they are seen
/// going into it.
const BREATHS: f32 = 0.7;
const CLOSE: f32 = 13.0;
/// Seconds until the wheel begins to move, and until it stands again.
const HEAVE: f32 = 1.3;
const STILL: f32 = 4.6;

/// A part of a thing that moves.
#[derive(Component, Clone, Copy, Debug)]
pub enum Part {
    /// Hangs in the air and turns, this high above the ground.
    Floats(f32),
    Lid,
    Wheel,
    /// The fire in the seams of the door.
    Seams,
    /// The seal in one of its sockets.
    Socket(usize),
    /// Stones around the way.
    Ring,
    /// What shines in the water of the font until it is put out.
    Breath,
}

fn light_of(gift: Gift) -> Vec3 {
    match gift {
        Gift::Might => Vec3::new(1.5, 0.34, 0.06),
        Gift::Haste => Vec3::new(1.35, 0.88, 0.22),
        Gift::Ward => Vec3::new(0.24, 0.55, 1.35),
        Gift::Plenty => Vec3::new(0.20, 1.15, 0.45),
    }
}

/// The fire of the abbey, the breath of the bastion.
fn hue_here(chapter: &ActiveChapter) -> Hue {
    hue_of(match chapter.0 {
        ChapterId::AshenReliquary => Kind::Ember,
        ChapterId::HollowBastion => Kind::Soul,
    })
}

/// Which of the seals of its chapter a thing is.
fn number_of(chapter: ActiveChapter, at: &str) -> usize {
    let seals = tale(chapter.0)
        .things
        .iter()
        .filter(|placing| matches!(placing.what, Thing::Seal { .. }));
    1 + seals.take_while(|placing| placing.at != at).count()
}

/// A story opens close to the hero, who kneels by the fire.
pub fn open_on_hero(
    chapter: Res<ActiveChapter>,
    journey: Res<Journey>,
    ground: Res<Ground>,
    mut view: ResMut<ViewRig>,
) {
    if !journey.has_begun() {
        let hero = ground.place(journey.rest(place(chapter.0)).0);
        view.open(hero + Vec3::Y * 0.8, 6.6, 24.0, 1.9);
    }
}

/// Gives every new thing its parts.
pub fn furnish(
    mut commands: Commands,
    chapter: Res<ActiveChapter>,
    workshop: Workshop,
    new: Query<(Entity, &Usable), Added<Usable>>,
) {
    for (entity, thing) in &new {
        let mut hang = |name: &str, part: Part, place: Transform, on: Entity| {
            commands
                .spawn((workshop.piece(name), part, place, ChildOf(on)))
                .id()
        };
        let still = Transform::default();
        match &thing.placing.what {
            Thing::Seal { .. } => {
                let kind = match chapter.0 {
                    ChapterId::AshenReliquary => "seal",
                    ChapterId::HollowBastion => "choir_seal",
                };
                let piece = format!("{kind}_{}", number_of(*chapter, thing.placing.at));
                hang(&piece, Part::Floats(1.72), still, entity);
            }
            Thing::Shrine(gift) => {
                let piece = format!("shrine_gem_{}", *gift as usize + 1);
                hang(&piece, Part::Floats(1.46), still, entity);
            }
            Thing::Chest { .. } => {
                let hinge = Transform::from_xyz(0.0, 0.635, -0.37);
                hang("chest_lid", Part::Lid, hinge, entity);
            }
            Thing::Gate { .. } => {
                let wheel = hang(
                    "seal_door",
                    Part::Wheel,
                    Transform::from_translation(HUB),
                    entity,
                );
                hang("seal_door_light", Part::Seams, still, wheel);
                for k in 0..3 {
                    let turn = PI / 2.0 + k as f32 * TAU / 3.0;
                    let at = Vec3::new(turn.cos(), turn.sin(), 0.0) * 1.86 + Vec3::Z * 0.17;
                    let place = Transform::from_translation(at);
                    hang(&format!("seal_{}", k + 1), Part::Socket(k), place, wheel);
                }
            }
            Thing::Way { .. } => {
                let place = Transform::from_xyz(0.0, 2.15, 0.0);
                hang("way_ring", Part::Ring, place, entity);
            }
            Thing::Font { .. } => {
                hang("font_light", Part::Breath, still, entity);
            }
            Thing::Folk(_)
            | Thing::Well
            | Thing::Page(_)
            | Thing::Altar { .. }
            | Thing::Rift { .. } => {}
        }
    }
}

/// 0 to 1 without a jerk.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far the wheel has rolled, seconds after the door was opened.
fn rolled(time: f32) -> f32 {
    let t = ((time - HEAVE) / (STILL - HEAVE)).clamp(0.0, 1.0);
    // Slow to start, and it comes to rest against the wall.
    ROLL * ease(t.powf(1.25))
}

/// Moves the parts.
pub fn play(
    time: Res<Time>,
    journey: Res<Journey>,
    things: Query<&Usable>,
    mut parts: Query<(&Part, &ChildOf, &mut Transform, &mut Visibility)>,
    owners: Query<&ChildOf>,
) {
    let now = time.elapsed_secs();
    for (part, on, mut place, mut sight) in &mut parts {
        // Seams and sockets hang on the wheel, the wheel on the door.
        let owner = things
            .get(on.parent())
            .or_else(|_| things.get(owners.get(on.parent()).map_or(on.parent(), ChildOf::parent)));
        let Ok(thing) = owner else { continue };
        let used = thing.used;
        let mut show = true;
        match part {
            Part::Floats(high) => {
                place.translation.y = high + (now * 1.7).sin() * 0.055;
                place.rotation = Quat::from_rotation_y(now * 0.9);
                if let Some(used) = used {
                    let t = used / 0.55;
                    place.translation.y += ease(t) * 0.5;
                    place.rotation = Quat::from_rotation_y(now * 0.9 + t * t * 9.0);
                    place.scale = Vec3::splat((1.0 - t * t).max(0.01));
                    show = t < 1.0;
                }
            }
            Part::Lid => {
                let t = used.unwrap_or(0.0) / 0.5;
                let over = (t * 2.6).min(PI).sin() * 0.12 * (1.0 - t * 0.3).max(0.0);
                place.rotation = Quat::from_rotation_x(-1.82 * ease(t) - over * ease(t));
            }
            Part::Wheel => {
                let way = used.map_or(0.0, rolled);
                let heave = used.map_or(0.0, |used| {
                    let strain = (used / HEAVE).min(1.0);
                    if used < HEAVE {
                        (now * 47.0).sin() * 0.006 * strain
                    } else {
                        0.0
                    }
                });
                place.translation = HUB + Vec3::new(heave - way, 0.0, 0.0);
                place.rotation = Quat::from_rotation_z(way / RADIUS);
            }
            Part::Seams => show = used.is_some_and(|used| used < STILL + 6.0),
            Part::Socket(k) => show = journey.seals > *k,
            Part::Ring => {
                show = thing.bar(&journey).is_none();
                place.rotation = Quat::from_rotation_z((now * 0.13).sin() * 0.05);
            }
            Part::Breath => {
                show = !journey.has_cleared(thing.placing.at);
                place.rotation = Quat::from_rotation_y(-now * 0.35);
            }
        }
        let wanted = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        sight.set_if_neq(wanted);
    }
}

/// The breaths of the dying pass the hero on their way to the font, and point to it.
pub fn pass_by(
    time: Res<Time>,
    chapter: Res<ActiveChapter>,
    journey: Res<Journey>,
    hero: Query<&Transform, With<Hero>>,
    mut fx: Fx,
) {
    let Ok(hero) = hero.single() else { return };
    let mut open = tale(chapter.0)
        .things
        .iter()
        .filter(|own| matches!(own.what, Thing::Font { .. }) && !journey.has_cleared(own.at));
    let Some(font) = open.next() else { return };
    let here = hero.translation.xz();
    let way = place(chapter.0).anchor(font.at).at() - here;
    let far = way.length();
    if far < CLOSE || !fx.motes.dice.chance(time.delta_secs() * BREATHS) {
        return;
    }
    let way = way / far;
    let body = hue_of(Kind::Soul).body;
    let dice = &mut fx.motes.dice;
    let from = here - way * dice.between(4.0, 10.0) + way.perp() * dice.between(-7.0, 7.0);
    let from = flat(from) + Vec3::Y * (hero.translation.y + dice.between(0.7, 1.7));
    let speed = flat(way) * dice.between(1.7, 2.5) + Vec3::Y * dice.between(-0.05, 0.12);
    for k in 0..4 {
        // A head and what trails behind it.
        let share = 1.0 - k as f32 * 0.22;
        fx.motes.add(
            Mote::new(Form::Wisp, from - speed.normalize() * 0.26 * k as f32)
                .speed(speed, 0.0)
                .life(6.5)
                .size(0.07 * share, 0.05 * share)
                .tall(3.4)
                .light(body * 0.42 * share, body * 0.16 * share),
        );
    }
}

/// Light and motes around what can be used.
pub fn glimmer(
    time: Res<Time>,
    chapter: Res<ActiveChapter>,
    journey: Res<Journey>,
    mut fx: Fx,
    hero: Query<&Transform, With<Hero>>,
    things: Query<(&Usable, &Transform, Option<&Torn>), Without<Hero>>,
) {
    let Ok(hero) = hero.single() else { return };
    let dt = time.delta_secs();
    let hue = hue_here(&chapter);
    for (thing, place, torn) in &things {
        let at = place.translation;
        if at.distance(hero.translation) > 26.0 {
            continue;
        }
        let waits = thing.used.is_none();
        match &thing.placing.what {
            Thing::Seal { .. } if waits => {
                hallow(&mut fx, at, 1.7, hue.body * 0.5, dt);
            }
            Thing::Shrine(gift) if waits => {
                hallow(&mut fx, at, 1.45, light_of(*gift) * 0.8, dt);
            }
            Thing::Page(_) if waits => {
                let light = Vec3::new(1.2, 0.92, 0.45);
                fx.marks
                    .show(Mark::round(Sign::Pool, at.xz(), 1.4).light(light * 0.22));
                if fx.motes.dice.chance(dt * 2.5) {
                    let from = at + anywhere(&mut fx.motes.dice) * 0.3 + Vec3::Y * 1.2;
                    fx.motes.add(rising(from, light, 0.35));
                }
            }
            Thing::Chest { .. } => {
                let gold = Vec3::new(1.5, 1.0, 0.35);
                match thing.used {
                    None if thing.bar(&journey).is_none() && fx.motes.dice.chance(dt * 1.2) => {
                        let spot = at + anywhere(&mut fx.motes.dice) * 0.6 + Vec3::Y * 0.8;
                        fx.star(spot, 0.28, gold);
                    }
                    Some(used) if used < 5.0 => {
                        let left = 1.0 - used / 5.0;
                        let from = at + Vec3::Y * 0.9;
                        fx.flashes.glow(from, gold, 260_000.0 * left, 6.0);
                        if fx.motes.dice.chance(dt * 26.0 * left) {
                            let from = from + flat(fx.motes.dice.spot(0.6));
                            fx.motes.add(rising(from, gold, 1.4));
                        }
                    }
                    _ => {}
                }
            }
            Thing::Rift { .. } if waits || torn.is_some() => {
                rift(&mut fx, at, torn.is_some(), hue, dt);
            }
            Thing::Font { .. } if !journey.has_cleared(thing.placing.at) => {
                breaths(&mut fx, at, torn.is_some(), dt);
            }
            Thing::Gate { .. } => {
                if let Some(used) = thing.used
                    && used < STILL + 1.0
                {
                    door_moves(&mut fx, at, used, dt, hue);
                }
            }
            Thing::Way { .. } if thing.bar(&journey).is_none() => way_opens(&mut fx, at, dt),
            _ => {}
        }
        if let Thing::Well = &thing.placing.what {
            // A well that is lit glows on while its water rises again.
            let lit = journey.has_used(thing.placing.at);
            let (glow, motes) = match (lit, waits) {
                (true, true) => (0.30, 6.0),
                (true, false) => (0.20, 2.5),
                (false, _) => (0.13, 2.5),
            };
            let light = Vec3::new(0.35, 0.75, 0.95);
            fx.marks
                .show(Mark::round(Sign::Pool, at.xz(), 1.9).light(light * glow));
            if lit {
                let heart = at + Vec3::Y * 1.1;
                fx.flashes.glow(heart, light, 90_000.0, 5.0);
            }
            if fx.motes.dice.chance(dt * motes) {
                let from = at + flat(fx.motes.dice.spot(0.5)) + Vec3::Y * 0.8;
                fx.motes.add(rising(from, light, 0.6));
            }
        }
    }
}

fn rising(from: Vec3, light: Vec3, speed: f32) -> Mote {
    Mote::new(Form::Dot, from)
        .speed(Vec3::Y * speed, 0.3)
        .life(1.5)
        .size(0.040, 0.010)
        .light(light * 1.6, light)
}

/// The light of something holy that floats.
fn hallow(fx: &mut Fx, at: Vec3, high: f32, light: Vec3, dt: f32) {
    let heart = at + Vec3::Y * high;
    fx.marks
        .show(Mark::round(Sign::Pool, at.xz(), 2.3).light(light * 0.40));
    fx.marks
        .show(Mark::round(Sign::Halo, at.xz(), 1.25).light(light * 0.55));
    fx.motes.show(
        Mote::new(Form::Dot, heart)
            .size(0.95, 0.95)
            .light(light * 0.42, light * 0.42),
    );
    fx.flashes
        .glow(heart + Vec3::Y * 0.2, light, 150_000.0, 6.5);
    if fx.motes.dice.chance(dt * 7.0) {
        let from = at + flat(fx.motes.dice.spot(0.9)) + Vec3::Y * 0.2;
        fx.motes.add(rising(from, light, 0.9));
    }
}

/// The last breaths of the drowned circle over the basin; they hurry while it goes out.
fn breaths(fx: &mut Fx, at: Vec3, open: bool, dt: f32) {
    let hue = hue_of(Kind::Soul);
    let strength = if open { 1.0 } else { 0.45 };
    if fx.motes.dice.chance(dt * 26.0 * strength) {
        let out = Vec2::from_angle(fx.motes.dice.between(0.0, TAU));
        let from = at + flat(out * fx.motes.dice.between(0.3, 1.9)) + Vec3::Y * 1.0;
        let along = flat(out.perp()) * (0.5 + 1.3 * strength);
        let high = fx.motes.dice.between(1.2, 2.6);
        fx.motes.add(
            Mote::new(Form::Wisp, from)
                .speed(along + Vec3::Y * (0.4 + strength * 0.9), 0.2)
                .life(2.2)
                .size(0.05, 0.02)
                .tall(high)
                .light(hue.body * 0.9, hue.body * 0.2),
        );
    }
    if fx.motes.dice.chance(dt * 12.0) {
        let from = at + flat(fx.motes.dice.spot(2.0)) + Vec3::Y * 1.0;
        fx.motes.add(rising(from, hue.body, 0.7));
    }
}

/// A torn place glows, and burns while it is open.
fn rift(fx: &mut Fx, at: Vec3, open: bool, hue: Hue, dt: f32) {
    let strength = if open { 1.0 } else { 0.4 };
    let pool = Mark::round(Sign::Pool, at.xz(), 3.2).light(hue.body * 0.5 * strength);
    fx.marks.show(pool);
    fx.flashes
        .glow(at + Vec3::Y * 0.9, hue.lamp, 520_000.0 * strength, 9.0);
    if fx.motes.dice.chance(dt * 24.0 * strength) {
        let from = at + flat(fx.motes.dice.spot(1.1)) + Vec3::Y * 0.1;
        fx.motes.add(rising(from, hue.body, 1.6));
    }
    if open && fx.motes.dice.chance(dt * 30.0) {
        let from = at + flat(fx.motes.dice.spot(0.9));
        fx.flames(from, 0.2, 1, 0.55, hue);
    }
}

/// Dust, stones and fire while the great wheel moves.
fn door_moves(fx: &mut Fx, at: Vec3, used: f32, dt: f32, ember: Hue) {
    let glow = (used / HEAVE).min(1.0) * (1.0 - ((used - STILL) / 1.0).clamp(0.0, 1.0));
    let way = rolled(used);
    let hub = at + HUB - Vec3::X * way;
    fx.flashes
        .glow(hub + Vec3::Z * 1.6, ember.lamp, 1_500_000.0 * glow, 13.0);
    let moving = (HEAVE..STILL - 0.4).contains(&used);
    if fx.motes.dice.chance(dt * 40.0 * glow) {
        let turn = Vec2::from_angle(fx.motes.dice.between(0.0, TAU)) * 2.7;
        let from = hub + Vec3::new(turn.x, turn.y, 0.4);
        if from.y > at.y + 0.1 {
            fx.motes.add(rising(from, ember.body, 0.7));
        }
    }
    if moving {
        fx.shake(at, dt * 3.2);
        if fx.motes.dice.chance(dt * 16.0) {
            let x = fx.motes.dice.between(-2.6, 2.6);
            fx.dust(at + Vec3::new(x, 0.0, -0.4), 1.1, 2);
        }
        if fx.motes.dice.chance(dt * 9.0) {
            // Grit falls from the ring of stone.
            let turn = fx.motes.dice.between(0.3, PI - 0.3);
            let from = at + Vec3::new(turn.cos() * 3.5, 2.6 + turn.sin() * 3.5, 0.2);
            fx.rubble(from, 0.2, 1, 0.4);
        }
    }
}

/// The hole in the world behind the ring of stones.
fn way_opens(fx: &mut Fx, at: Vec3, dt: f32) {
    let hue = hue_of(Kind::Soul);
    let heart = at + Vec3::Y * 2.15;
    fx.motes.show(
        Mote::new(Form::Veil, heart)
            .size(1.62, 1.62)
            .light(hue.body * 0.75, hue.body * 0.75)
            .cover(0.94, 0.94),
    );
    fx.marks
        .show(Mark::round(Sign::Pool, at.xz(), 3.6).light(hue.body * 0.42));
    fx.flashes
        .glow(heart + Vec3::Y * 0.3, hue.lamp, 620_000.0, 10.0);
    if fx.motes.dice.chance(dt * 9.0) {
        let turn = Vec2::from_angle(fx.motes.dice.between(0.0, TAU)) * 1.9;
        let from = heart + Vec3::new(turn.x, turn.y, 0.2);
        let inwards = (heart - from) * 0.55;
        fx.motes.add(
            Mote::new(Form::Wisp, from)
                .speed(inwards, 0.1)
                .life(1.3)
                .size(0.07, 0.03)
                .tall(3.2)
                .light(hue.body, hue.body * 0.3),
        );
    }
}

/// The moment something is used.
pub fn answer(
    chapter: Res<ActiveChapter>,
    mut used: MessageReader<Used>,
    mut woken: MessageReader<Awakened>,
    mut news: MessageReader<RiftNews>,
    mut emerged: MessageReader<Emerged>,
    mut fx: Fx,
    hero: Query<&Transform, With<Hero>>,
    bosses: Query<&Transform, Without<Hero>>,
    rifts: Query<(&Usable, &Transform), Without<Hero>>,
) {
    let Ok(hero) = hero.single() else { return };
    let ember = hue_here(&chapter);
    let me = hero.translation;
    for Used { thing, at, .. } in used.read() {
        match thing {
            Thing::Seal { .. } => {
                ring(&mut fx, *at, 5.0, ember.body);
                burst(&mut fx, *at + Vec3::Y * 1.7, ember.body, 46);
                column(&mut fx, *at, ember.body, 0.9);
                fx.flashes
                    .add(*at + Vec3::Y * 1.9, ember.lamp, 1_600_000.0, 13.0, 0.9);
                fx.shake(*at, 0.4);
            }
            Thing::Shrine(gift) => {
                let light = light_of(*gift);
                ring(&mut fx, *at, 4.0, light);
                burst(&mut fx, *at + Vec3::Y * 1.5, light, 34);
                column(&mut fx, me, light, 0.7);
                fx.flashes
                    .add(me + Vec3::Y * 1.6, light, 700_000.0, 10.0, 0.8);
            }
            Thing::Well => {
                let light = Vec3::new(0.35, 0.85, 1.05);
                ring(&mut fx, me, 2.8, light);
                burst(&mut fx, *at + Vec3::Y * 0.9, light, 26);
                column(&mut fx, me, light * 0.7, 0.55);
                fx.flashes
                    .add(me + Vec3::Y * 1.4, light, 420_000.0, 8.0, 0.7);
            }
            Thing::Page(_) => {
                let light = Vec3::new(1.2, 0.92, 0.45);
                burst(&mut fx, *at + Vec3::Y * 1.2, light, 12);
            }
            Thing::Chest { .. } => {
                let gold = Vec3::new(1.6, 1.05, 0.35);
                burst(&mut fx, *at + Vec3::Y * 0.9, gold, 40);
                ring(&mut fx, *at, 2.6, gold);
                fx.flashes
                    .add(*at + Vec3::Y * 1.3, gold, 900_000.0, 9.0, 0.6);
            }
            Thing::Gate { .. } => {
                fx.view.glance(*at + Vec3::Y * 1.9, 25.0, 34.0, 3.4);
                fx.shake(*at, 0.5);
            }
            Thing::Altar { stands, .. } => {
                fx.smoke(*at + Vec3::Y * 1.3, 0.4, 16, 0.8, 0.0);
                fx.embers(*at + Vec3::Y * 1.4, 0.5, 30, ember);
                // Where the boss rises, and a little of the altar.
                let rises = place(chapter.0).anchor(stands).at();
                let stage = at.lerp(Vec3::new(rises.x, at.y, rises.y), 0.77);
                fx.view.glance(stage, 15.5, 40.0, 2.6);
            }
            Thing::Rift { .. } => {
                ring(&mut fx, *at, 6.0, ember.body);
                fx.rubble(*at, 1.6, 14, 6.0);
                fx.flames(*at, 1.4, 30, 0.9, ember);
                fx.flashes
                    .add(*at + Vec3::Y * 1.4, ember.lamp, 2_200_000.0, 14.0, 0.9);
                fx.shake(*at, 0.8);
            }
            Thing::Font { .. } => {
                ring(&mut fx, *at, 8.0, ember.body);
                burst(&mut fx, *at + Vec3::Y * 1.2, ember.body, 60);
                column(&mut fx, *at, ember.body, 1.4);
                fx.flashes
                    .add(*at + Vec3::Y * 1.6, ember.lamp, 2_200_000.0, 16.0, 1.2);
                fx.shake(*at, 0.7);
            }
            Thing::Folk(_) | Thing::Way { .. } => {}
        }
    }
    for Emerged(at) in emerged.read() {
        fx.rubble(*at, 0.6, 8, 4.5);
        fx.dust(*at, 1.0, 8);
        fx.embers(*at + Vec3::Y * 0.6, 0.6, 14, ember);
        fx.flashes
            .add(*at + Vec3::Y * 0.9, ember.lamp, 420_000.0, 6.0, 0.6);
        fx.shake(*at, 0.12);
    }
    for Awakened(boss) in woken.read() {
        let Ok(place) = bosses.get(*boss) else {
            continue;
        };
        let at = place.translation;
        ring(&mut fx, at, 7.0, ember.body);
        fx.rubble(at, 2.0, 22, 7.5);
        fx.dust(at, 3.0, 22);
        fx.flames(at, 1.8, 46, 1.0, ember);
        fx.embers(at + Vec3::Y, 2.0, 70, ember);
        fx.marks.add(
            Mark::round(Sign::Crack, at.xz(), 4.4)
                .light(ember.body)
                .heat(1.0)
                .life(26.0),
        );
        fx.flashes
            .add(at + Vec3::Y * 2.0, ember.lamp, 3_400_000.0, 18.0, 1.2);
        fx.shake(at, 1.0);
    }
    for word in news.read() {
        let open = rifts.iter().filter(|(thing, _)| {
            matches!(thing.placing.what, Thing::Rift { .. } | Thing::Font { .. })
        });
        for (_, place) in open {
            let at = place.translation;
            let strength = if *word == RiftNews::Lost { 2.6 } else { 5.0 };
            ring(&mut fx, at, strength, ember.body);
            fx.flames(at, 1.2, 20, 0.8, ember);
            fx.shake(at, 0.4);
        }
    }
}

fn ring(fx: &mut Fx, at: Vec3, radius: f32, light: Vec3) {
    fx.marks.add(
        Mark::round(Sign::Shock, at.xz(), radius)
            .light(light)
            .cover(0.1)
            .life(0.7),
    );
}

fn column(fx: &mut Fx, at: Vec3, light: Vec3, seconds: f32) {
    fx.motes.add(
        Mote::new(Form::Pillar, at)
            .life(seconds)
            .size(0.7, 1.1)
            .tall(4.2)
            .light(light, light * 0.2),
    );
}

fn burst(fx: &mut Fx, at: Vec3, light: Vec3, count: usize) {
    fx.motes.burst(count, |dice, _| {
        let way = anywhere(dice);
        Mote::new(Form::Dot, at + way * 0.15)
            .speed(way * dice.between(1.5, 5.0) + Vec3::Y * 1.2, 2.2)
            .lift(0.8)
            .life(dice.between(0.6, 1.4))
            .size(dice.between(0.035, 0.075), 0.010)
            .light(light * 1.8, light * 0.8)
    });
    fx.star(at, 1.6, light * 1.6);
}

/// The ground before somebody breaks out of it.
pub fn stir(
    time: Res<Time>,
    chapter: Res<ActiveChapter>,
    mut fx: Fx,
    waking: Query<(&Waking, &Transform)>,
    roused: Query<&Roused>,
) {
    let dt = time.delta_secs();
    let hue = hue_here(&chapter);
    for roused in &roused {
        let near = roused.nearing();
        for spot in &roused.spots {
            let at = fx.ground.place(*spot);
            fx.marks.show(
                Mark::round(Sign::Seal, *spot, 1.3)
                    .light(hue.body * near)
                    .cover(near),
            );
            fx.motes.show(
                Mote::new(Form::Pillar, at)
                    .size(0.15 + near * 0.35, 0.15 + near * 0.35)
                    .tall(1.0 + near * 1.6)
                    .light(hue.body * near * 0.8, hue.body * near * 0.8),
            );
            fx.flashes
                .glow(at + Vec3::Y * 0.6, hue.lamp, 380_000.0 * near, 5.0);
            if fx.motes.dice.chance(dt * 22.0 * near) {
                let from = at + flat(fx.motes.dice.spot(1.1));
                fx.motes.add(rising(from, hue.body, 1.8));
            }
            if fx.motes.dice.chance(dt * 8.0 * near) {
                fx.rubble(at, 0.6, 1, 1.6);
                fx.dust(at, 0.9, 1);
            }
            fx.shake(at, dt * 0.5 * near);
        }
    }
    for (waking, place) in &waking {
        let at = place.translation;
        let near = waking.nearing();
        fx.marks.show(
            Mark::round(Sign::Seal, at.xz(), 3.6)
                .light(hue.body * near * 0.8)
                .cover(near),
        );
        fx.motes.show(
            Mote::new(Form::Pillar, at)
                .size(0.4 + near * 1.1, 0.4 + near * 1.1)
                .tall(3.6)
                .light(hue.body * near, hue.body * near),
        );
        fx.flashes
            .glow(at + Vec3::Y * 1.2, hue.lamp, 1_700_000.0 * near, 13.0);
        if fx.motes.dice.chance(dt * 60.0 * near) {
            let from = at + flat(fx.motes.dice.spot(3.2));
            fx.motes.add(rising(from, hue.body, 2.2));
        }
        fx.shake(at, dt * 2.6 * near);
    }
}

/// Metres a second in which the dark runs from a seal that was taken.
const DARKENS: f32 = 13.0;

/// Metres around a used thing in which nothing burns any more.
fn dark(thing: &Usable, journey: &Journey) -> f32 {
    let used = thing.used.unwrap_or(0.0);
    match thing.placing.what {
        Thing::Altar { .. } if used > 0.25 => 3.6,
        Thing::Font { .. } if journey.has_cleared(thing.placing.at) => 3.6,
        Thing::Seal { darkens, .. } => (used * DARKENS).min(darkens),
        _ => 0.0,
    }
}

/// What was put out stays out.
pub fn quench(
    journey: Res<Journey>,
    things: Query<(&Usable, &Transform)>,
    mut fires: Query<(&GlobalTransform, &mut Visibility), With<Burning>>,
) {
    for (thing, place) in &things {
        let dark = dark(thing, &journey);
        if dark == 0.0 {
            continue;
        }
        for (fire, mut sight) in &mut fires {
            if fire.translation().xz().distance(place.translation.xz()) < dark {
                sight.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_stands_still_rolls_and_stands_again() {
        assert_eq!(rolled(0.0), 0.0);
        assert_eq!(rolled(HEAVE), 0.0);
        assert!((rolled(STILL) - ROLL).abs() < 1e-4);
        let ways: Vec<f32> = (0..=100).map(|i| rolled(i as f32 * 0.06)).collect();
        assert!(ways.windows(2).all(|pair| pair[0] <= pair[1]));
    }
}
