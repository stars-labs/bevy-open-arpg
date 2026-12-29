//! What lies there to be taken: the thing itself, the light above it, and how it comes to
//! the hero.

use super::{Form, Fx, Mark, Mote, Sign, Workshop, anywhere, flat, hue_of};
use crate::combat::Kind;
use crate::loot::{Drop, Find, Looted, Place, Rarity};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The body of a find. It turns over in the air and comes to lie as it should.
#[derive(Component)]
pub struct Body {
    lies: Quat,
}

/// Which piece shows it, how that lies, and how much larger than life it is.
fn piece(find: &Find) -> (&'static str, Quat, f32) {
    let flat = Quat::from_rotation_x(-FRAC_PI_2);
    let up = Quat::IDENTITY;
    match find {
        Find::Gold(..12) => ("coins_1", up, 1.5),
        Find::Gold(..45) => ("coins_2", up, 1.5),
        Find::Gold(_) => ("coins_3", up, 1.4),
        Find::Life => ("life_drop", up, 1.2),
        Find::Item(item) => match item.place() {
            Place::Weapon => (item.base().shows, flat, 1.0),
            Place::Helm => ("drop_helm", up, 1.2),
            Place::Chest => ("drop_chest", up, 1.1),
            Place::Gloves => ("drop_gloves", up, 1.3),
            Place::Boots => ("drop_boots", up, 1.2),
            Place::Amulet => ("drop_amulet", up, 1.9),
            Place::Ring => ("drop_ring", up, 2.4),
        },
    }
}

/// Light in the colour of a rarity.
pub fn gleam(rarity: Rarity) -> Vec3 {
    match rarity {
        Rarity::Common => Vec3::new(0.30, 0.29, 0.27),
        Rarity::Magic => Vec3::new(0.16, 0.42, 1.20),
        Rarity::Rare => Vec3::new(1.35, 0.85, 0.12),
        Rarity::Legendary => Vec3::new(1.90, 0.52, 0.06),
    }
}

pub fn lay_out(
    mut commands: Commands,
    workshop: Workshop,
    new: Query<(Entity, &Drop), Added<Drop>>,
) {
    for (entity, drop) in &new {
        let (name, lies, size) = piece(&drop.find);
        commands.spawn((
            workshop.piece(name),
            Body { lies },
            Transform::from_rotation(lies).with_scale(Vec3::splat(size)),
            ChildOf(entity),
        ));
    }
}

/// Turns what flies, and lets what is rare be seen from afar.
pub fn shimmer(
    time: Res<Time>,
    mut fx: Fx,
    drops: Query<(&Drop, &Transform, &Children), Without<Body>>,
    mut bodies: Query<(&Body, &mut Transform), Without<Drop>>,
) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    for (drop, place, children) in &drops {
        let left = drop.flight_left();
        for child in children {
            if let Ok((body, mut turn)) = bodies.get_mut(*child) {
                let spin = Quat::from_rotation_x(left * 11.0) * Quat::from_rotation_z(left * 5.0);
                turn.rotation = spin * body.lies;
            }
        }
        if left > 0.0 {
            continue;
        }
        let at = place.translation;
        match &drop.find {
            Find::Gold(_) => {
                if fx.motes.dice.chance(dt * 0.5) {
                    let spot = at + anywhere(&mut fx.motes.dice) * 0.12 + Vec3::Y * 0.12;
                    fx.star(spot, 0.16, Vec3::new(1.6, 1.2, 0.5));
                }
            }
            Find::Life => {
                let beat = 0.75 + 0.25 * (now * 5.0).sin();
                let light = Vec3::new(1.5, 0.10, 0.07) * beat;
                fx.marks
                    .show(Mark::round(Sign::Pool, at.xz(), 0.9).light(light * 0.35));
            }
            Find::Item(item) => {
                let light = gleam(item.rarity);
                let rarity = item.rarity;
                fx.marks
                    .show(Mark::round(Sign::Pool, at.xz(), 0.75).light(light * 0.22));
                if rarity > Rarity::Common {
                    fx.marks
                        .show(Mark::round(Sign::Stand, at.xz(), 0.46).light(light * 0.9));
                }
                if fx.motes.dice.chance(dt * 0.4) {
                    let spot = at + anywhere(&mut fx.motes.dice) * 0.2 + Vec3::Y * 0.2;
                    fx.star(spot, 0.22, light * 1.6);
                }
                if rarity < Rarity::Rare {
                    continue;
                }
                let tall = if rarity == Rarity::Rare { 11.0 } else { 17.0 };
                fx.motes.show(
                    Mote::new(Form::Pillar, at)
                        .size(0.17, 0.17)
                        .tall(tall)
                        .light(light * 1.5, light * 1.5),
                );
                let rising = if rarity == Rarity::Rare { 3.0 } else { 9.0 };
                if fx.motes.dice.chance(dt * rising) {
                    let dice = &mut fx.motes.dice;
                    let spot = at + flat(dice.spot(0.35));
                    let mote = Mote::new(Form::Dot, spot)
                        .speed(Vec3::Y * dice.between(0.6, 1.5), 0.2)
                        .life(dice.between(0.9, 1.8))
                        .size(0.035, 0.012)
                        .light(light * 2.0, light);
                    fx.motes.add(mote);
                }
                if rarity == Rarity::Legendary {
                    let ring = Mark::round(Sign::Halo, at.xz(), 0.85).light(light);
                    fx.marks.show(ring);
                    fx.flashes.glow(at + Vec3::Y * 0.8, light, 120_000.0, 6.0);
                }
            }
        }
    }
}

/// The moment something good lands, and the moment it is taken.
pub fn taken(mut looted: MessageReader<Looted>, mut fx: Fx) {
    for loot in looted.read() {
        match loot {
            Looted::Fell { find, at } => {
                if let Find::Item(item) = find
                    && item.rarity >= Rarity::Rare
                {
                    let light = gleam(item.rarity);
                    let shock = Mark::round(Sign::Shock, at.xz(), 2.2)
                        .light(light * 0.8)
                        .cover(0.1)
                        .life(0.6);
                    fx.marks.add(shock);
                    fx.star(*at + Vec3::Y * 0.3, 1.1, light * 2.0);
                    fx.flashes.add(*at + Vec3::Y, light, 320_000.0, 7.0, 0.5);
                }
            }
            Looted::Taken { find, at } => match find {
                Find::Gold(_) => sprinkle(&mut fx, *at, Vec3::new(1.7, 1.15, 0.35), 6),
                Find::Life => {
                    let hue = hue_of(Kind::Ember);
                    sprinkle(&mut fx, *at, Vec3::new(1.8, 0.12, 0.08), 10);
                    let red = Vec3::new(1.0, 0.10, 0.06);
                    fx.flashes
                        .add(*at + Vec3::Y, red * hue.lamp.x, 60_000.0, 4.0, 0.3);
                }
                Find::Item(item) => {
                    let light = gleam(item.rarity);
                    sprinkle(&mut fx, *at, light * 1.6, 14);
                    fx.star(*at + Vec3::Y * 0.6, 0.6, light * 1.6);
                }
            },
            Looted::NoRoom => {}
        }
    }
}

/// Sparks that rise in a turning ring.
fn sprinkle(fx: &mut Fx, at: Vec3, light: Vec3, count: usize) {
    fx.motes.burst(count, |dice, i| {
        let way = flat(Vec2::from_angle(i as f32 / count as f32 * TAU));
        Mote::new(Form::Dot, at + way * 0.3 + Vec3::Y * dice.between(0.1, 0.6))
            .speed(way * 0.5 + Vec3::Y * dice.between(1.2, 2.6), 1.6)
            .life(dice.between(0.35, 0.7))
            .size(0.045, 0.012)
            .light(light * 1.4, light)
    });
}
