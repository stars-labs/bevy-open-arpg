//! The ember rift: hunters in waves, against the clock. The soul font calls the same way,
//! but it waits until all have fallen.

use super::things::{Hoard, Usable};
use super::{BOSS_PACK, Journey, Thing, note};
use crate::combat::Vitals;
use crate::dice::Dice;
use crate::foe::{self, Emerged, Foe, Rank};
use crate::hero::{Arsenal, Hero};
use crate::loot::{Luck, Rarity};
use crate::world::{Ground, Trail};
use bevy::prelude::*;

/// Those who come out of a rift fight together.
pub const RIFT_PACK: u32 = BOSS_PACK + 1;
const WAVES: u32 = 3;
/// Seconds before a wave, and until the rift closes by itself.
const BREATH: f32 = 1.6;
const TIME: f32 = 90.0;

/// An open rift.
#[derive(Component, Debug)]
pub struct Torn {
    call: &'static [String],
    level: u32,
    pub wave: u32,
    wait: f32,
    pub left: f32,
}

/// How it went.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiftNews {
    Wave(u32),
    Won,
    Lost,
}

impl Torn {
    pub fn new(call: &'static [String], level: u32, hurries: bool) -> Self {
        Self {
            call,
            level,
            wave: 0,
            wait: BREATH,
            left: if hurries { TIME } else { f32::INFINITY },
        }
    }

    pub fn waves() -> u32 {
        WAVES
    }
}

pub fn pour(
    mut commands: Commands,
    time: Res<Time>,
    mut dice: ResMut<Dice>,
    mut luck: ResMut<Luck>,
    ground: Res<Ground>,
    trail: Res<Trail>,
    mut news: MessageWriter<RiftNews>,
    mut emerged: MessageWriter<Emerged>,
    mut journey: ResMut<Journey>,
    mut rifts: Query<(Entity, &Usable, &mut Torn, &Transform)>,
    foes: Query<(Entity, &Foe, &Vitals)>,
    hero: Query<&Arsenal, With<Hero>>,
) {
    let Ok(arsenal) = hero.single() else { return };
    let dt = time.delta_secs();
    for (entity, thing, mut rift, place) in &mut rifts {
        let living = || {
            foes.iter()
                .filter(|(_, foe, v)| foe.pack == RIFT_PACK && !v.dead)
        };
        rift.left -= dt;
        if rift.left <= 0.0 {
            for (foe, ..) in living() {
                commands.entity(foe).despawn();
            }
            commands.entity(entity).remove::<Torn>();
            news.write(RiftNews::Lost);
            continue;
        }
        if living().next().is_some() {
            continue;
        }
        rift.wait -= dt;
        if rift.wait > 0.0 {
            continue;
        }
        let middle = place.translation;
        if rift.wave == WAVES {
            let hoard = Hoard {
                at: middle + Vec3::Y,
                level: rift.level,
                best: Rarity::Rare,
                things: 3,
            };
            let class = arsenal.class.id;
            hoard.throw(&mut commands, &mut dice, &mut luck, &ground, class);
            commands.entity(entity).remove::<Torn>();
            if let Thing::Font { .. } = thing.placing.what {
                note(&mut journey.cleared, thing.placing.at);
            }
            news.write(RiftNews::Won);
            continue;
        }
        rift.wave += 1;
        rift.wait = BREATH;
        news.write(RiftNews::Wave(rift.wave));
        let count = 3 + rift.wave;
        for i in 0..count {
            let way = Vec2::from_angle(i as f32 / count as f32 * std::f32::consts::TAU);
            let id = &rift.call[dice.below(rift.call.len())];
            let spot = middle.xz() + way * dice.between(4.0, 6.5);
            let place = foe::Place {
                at: trail.free_near(&ground, spot, 0.5),
                level: rift.level,
                pack: RIFT_PACK,
                facing: (-way.x).atan2(-way.y),
                rank: if rift.wave == WAVES && i == 0 {
                    Rank::Champion
                } else {
                    Rank::Common
                },
            };
            foe::spawn(&mut commands, &mut dice, &ground, id, place);
            emerged.write(Emerged(ground.place(place.at)));
        }
    }
}
