//! How the things that happen in the rules sound.

use super::Cue;
use crate::actor::{Act, Deed, Rig};
use crate::chapter::ActiveChapter;
use crate::combat::{Attack, Fallen, Hurt, Kind, Landed, Performed, Side, Swing, Vitals, What};
use crate::foe::{Emerged, Foe, Made, Mind, Rank, Slain};
use crate::hero::{Arced, Arsenal, Hero, Refused, Risen, Spirit, Tolled};
use crate::loot::{Find, Item, Looted, Place, Rarity};
use crate::quest::{Awakened, RiftNews, Thing, Used};
use crate::wish::{Granted, Wish};
use crate::world::{Ground, STEP, place};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// Everything this file asks for.
#[cfg(test)]
pub const NAMES: [&str; 90] = [
    "swing_light",
    "swing_heavy",
    "claw",
    "hit_bone",
    "hit_cloth",
    "hit_armour",
    "hit_crit",
    "hit_hero",
    "ward_hit",
    "bones_fall",
    "body_fall",
    "ash",
    "bow_draw",
    "bow_shot",
    "arrow_hit",
    "arrow_stone",
    "arrow_rain",
    "fire_cast",
    "fire_hit",
    "fire_blast",
    "fire_ring",
    "pyre",
    "fall",
    "comet",
    "flame",
    "frost_burst",
    "frost_hit",
    "soul_cast",
    "soul_hit",
    "seal",
    "spirit",
    "exchange",
    "bolt",
    "bell",
    "quake",
    "fissure",
    "verdict",
    "roar",
    "warn",
    "dash",
    "evade",
    "blink",
    "land",
    "step_stone",
    "step_dirt",
    "step_water",
    "cloth",
    "skeleton_wake",
    "acolyte_wake",
    "stalker_wake",
    "brute_wake",
    "imp_wake",
    "boss_wake",
    "potion",
    "level_up",
    "empty",
    "fallen",
    "portal",
    "coins",
    "drop_plain",
    "drop_magic",
    "drop_rare",
    "drop_legend",
    "pick",
    "equip_steel",
    "equip_cloth",
    "chest",
    "shrine",
    "seal_break",
    "gate",
    "page",
    "ui_move",
    "ui_press",
    "ui_open",
    "ui_close",
    "ui_no",
    "ui_learn",
    "ui_trade",
    "music_victory",
    "low_life",
    "fire_loop",
    "water_loop",
    "air_ruins",
    "music_menu",
    "thrall_wake",
    "choir_wake",
    "toll",
    "wail",
    "drown",
    "choir_ward",
];

/// Blows that land.
pub fn wounds(
    mut hurts: MessageReader<Hurt>,
    mut slain: MessageReader<Slain>,
    mut cues: MessageWriter<Cue>,
    foes: Query<&Foe>,
    heroes: Query<(), With<Hero>>,
) {
    for hurt in hurts.read() {
        if hurt.drain {
            continue;
        }
        let at = hurt.at;
        let loud = 0.75 + 0.35 * hurt.weight.min(1.2);
        if hurt.life <= 0.0 && hurt.barrier > 0.0 {
            cues.write(Cue::at("ward_hit", at));
            continue;
        }
        if heroes.contains(hurt.to) {
            cues.write(Cue::at("hit_hero", at).loud(loud));
        }
        let made = foes.get(hurt.to).map(|foe| foe.kind.made);
        let name = match (hurt.kind, made) {
            (Kind::Ember, _) => "fire_hit",
            (Kind::Frost, _) => "frost_hit",
            (Kind::Soul, _) => "soul_hit",
            (Kind::Storm, _) => continue,
            (Kind::Bone, _) => "arrow_hit",
            (Kind::Steel, Ok(Made::Bone)) => "hit_bone",
            (Kind::Steel, Ok(Made::Cloth)) => "hit_cloth",
            (Kind::Steel, Ok(Made::Armour)) => "hit_armour",
            (Kind::Steel, Err(_)) => continue,
        };
        cues.write(Cue::at(name, at).loud(loud));
        if hurt.crit && hurt.side == Side::Foe {
            cues.write(Cue::at("hit_crit", at));
        }
    }
    for fallen in slain.read() {
        let name = match fallen.foe.kind.made {
            Made::Bone => "bones_fall",
            Made::Cloth | Made::Armour => "body_fall",
        };
        cues.write(Cue::at(name, fallen.at).after(0.34));
        cues.write(Cue::at("ash", fallen.at).after(2.4));
        if fallen.foe.rank == Rank::Boss {
            cues.write(Cue::say("music_victory"));
        }
    }
}

/// The moment of an attack that is no plain cut.
pub fn casts(
    mut done: MessageReader<Performed>,
    ground: Res<Ground>,
    mut cues: MessageWriter<Cue>,
) {
    for deed in done.read() {
        let at = ground.place(deed.from);
        let name = match deed.look {
            "quake" | "spirit_leap" => "quake",
            "pounce" => "land",
            "rupture" | "fissure" => "fissure",
            "roar" => "roar",
            "nova" => "fire_ring",
            "frost" => "frost_burst",
            "blink" => "blink",
            "ward" | "ward_soul" | "choir" => "seal",
            "recall" | "covenant" | "order" | "gather" => "spirit",
            "exchange" => "exchange",
            "spirit_burst" => "fire_blast",
            "ember_bolt" | "lance" | "comet" | "cinder" | "pyre" => "fire_cast",
            "flame" => "flame",
            "arrow" | "piercer" | "burst_arrow" | "rain" => "bow_shot",
            "soul_bolt" => "soul_cast",
            "wave" | "reap" => "swing_heavy",
            "shade" => "blink",
            "toll" | "wail" | "choir_ward" => deed.look,
            _ => continue,
        };
        cues.write(Cue::at(name, at));
    }
}

/// What flies, where it ends; what falls, when it falls.
pub fn endings(
    mut landed: MessageReader<Landed>,
    mut fallen: MessageReader<Fallen>,
    mut arced: MessageReader<Arced>,
    mut tolled: MessageReader<Tolled>,
    mut cues: MessageWriter<Cue>,
) {
    for end in landed.read() {
        let name = match end.load.kind {
            _ if end.burst > 0.0 => "fire_blast",
            Kind::Bone | Kind::Steel if end.missed => "arrow_stone",
            Kind::Ember if end.missed => "fire_hit",
            Kind::Soul if end.missed => "soul_hit",
            // The wound itself is heard.
            _ => continue,
        };
        cues.write(Cue::at(name, end.at));
    }
    for blast in fallen.read() {
        let name = match blast.load.look {
            "comet" => "comet",
            "cinder" => "fire_blast",
            "rain" => "arrow_rain",
            "pyre" | "drown" => blast.load.look,
            "frost_crit" | "frost_death" => "frost_burst",
            "unburnt" => "fire_ring",
            _ => continue,
        };
        cues.write(Cue::at(name, blast.at));
    }
    for Arced(points) in arced.read() {
        if let Some(first) = points.first() {
            cues.write(Cue::at("bolt", *first));
        }
    }
    for Tolled(at) in tolled.read() {
        cues.write(Cue::at("bell", *at));
    }
}

/// Seconds before the blow at which the air begins to sing.
const WHOOSH: f32 = 0.13;

/// What is heard of a deed before its moment: the drawn bow, the swung blade, the warning.
pub fn beginnings(
    mut cues: MessageWriter<Cue>,
    actors: Query<(Entity, &Act, &Swing, &Vitals, &Transform)>,
    mut known: Local<HashMap<Entity, (u32, bool)>>,
) {
    known.retain(|entity, _| actors.contains(*entity));
    for (entity, act, swing, vitals, place) in &actors {
        let (Some(deed), Some(active)) = (act.deed(), swing.active()) else {
            continue;
        };
        let at = place.translation;
        let attack = &active.attack;
        let known = known.entry(entity).or_insert((0, true));
        if known.0 != act.serial() {
            *known = (act.serial(), false);
            let falls = until_it_falls(deed, attack);
            let first = match attack.look {
                "evade" => Some(("evade", 0.0)),
                "arrow" | "piercer" | "burst_arrow" | "rain" => Some(("bow_draw", 0.0)),
                // These two end with the moment they strike.
                "comet" => Some(("fall", falls - 0.90)),
                "verdict" => Some(("verdict", falls - 0.20)),
                _ if attack.tell && vitals.side == Side::Foe => Some(("warn", 0.0)),
                _ => None,
            };
            cues.write_batch(first.map(|(name, wait)| Cue::at(name, at).after(wait)));
        }
        if known.1 || deed.time < deed.windup - WHOOSH {
            continue;
        }
        known.1 = true;
        let name = match attack.what {
            What::Rush { .. } => "dash",
            What::Strike(_) if attack.look == "claw" => "claw",
            What::Strike(_) if attack.look == "heavy_cut" || attack.damage >= 1.5 => "swing_heavy",
            What::Strike(_) if attack.look.starts_with("cut") => "swing_light",
            What::Leap { .. } => "cloth",
            _ => continue,
        };
        cues.write(Cue::at(name, at));
    }
}

/// Seconds until something called from the sky strikes.
fn until_it_falls(deed: &Deed, attack: &Attack) -> f32 {
    let delay = match attack.what {
        What::Blast(blast) => blast.delay,
        _ => 0.0,
    };
    deed.windup + delay - deed.time
}

/// Voices of those who notice the hero.
pub fn voices(
    mut cues: MessageWriter<Cue>,
    mut awakened: MessageReader<Awakened>,
    foes: Query<(&Foe, &Mind, &Transform), Changed<Mind>>,
    places: Query<&Transform>,
    mut known: Local<HashMap<u32, f32>>,
    time: Res<Time>,
) {
    let now = time.elapsed_secs();
    for (foe, mind, place) in &foes {
        if !mind.is_startled() {
            continue;
        }
        // One of the group speaks for all.
        let before = known.insert(foe.pack, now);
        if before.is_none_or(|then| now - then > 3.0) {
            cues.write(Cue::at(foe.kind.voice, place.translation));
        }
    }
    for Awakened(boss) in awakened.read() {
        if let Ok(place) = places.get(*boss) {
            cues.write(Cue::at("boss_wake", place.translation));
        }
    }
}

/// Feet on the ground, when they touch it.
pub fn steps(
    mut cues: MessageWriter<Cue>,
    chapter: Res<ActiveChapter>,
    walkers: Query<(
        Entity,
        &Rig,
        &Act,
        &Transform,
        Has<Hero>,
        Has<Spirit>,
        Option<&Foe>,
    )>,
    mut known: Local<HashMap<Entity, i32>>,
) {
    known.retain(|entity, _| walkers.contains(*entity));
    let map = place(chapter.0);
    for (entity, rig, act, there, hero, spirit, foe) in &walkers {
        let half = (rig.step() * 2.0).floor() as i32;
        let before = known.insert(entity, half);
        if act.busy() || !rig.walks() || before.is_none_or(|before| before == half) {
            continue;
        }
        let big = foe.is_some_and(|foe| foe.kind.radius > 0.55);
        let gain = match (hero, big) {
            (true, _) => 1.0,
            (_, true) => 1.3,
            _ if spirit => 0.35,
            _ => 0.45,
        };
        let at = there.translation;
        let node = (at.xz() / STEP).round().as_ivec2();
        let paint = map.sample(node).map(|(sample, _)| sample.paint);
        let name = match paint {
            Some(paint) if paint[9] > 0.4 => "step_water",
            Some(paint) if paint[5] + paint[6] + paint[7] + paint[8] > 0.45 => "step_stone",
            _ => "step_dirt",
        };
        cues.write(
            Cue::at(name, at)
                .loud(gain)
                .speed(if big { 0.72 } else { 1.0 }),
        );
    }
}

/// The hero's own affairs.
pub fn fortunes(
    mut cues: MessageWriter<Cue>,
    mut risen: MessageReader<Risen>,
    mut refused: MessageReader<Refused>,
    mut looted: MessageReader<Looted>,
    mut used: MessageReader<Used>,
    mut news: MessageReader<RiftNews>,
    mut emerged: MessageReader<Emerged>,
    hero: Query<(&Arsenal, &Vitals, &Transform), With<Hero>>,
    mut flasks: Local<f32>,
    mut dead: Local<bool>,
) {
    if risen.read().count() > 0 {
        cues.write(Cue::say("level_up"));
    }
    if refused.read().count() > 0 {
        cues.write(Cue::say("empty"));
    }
    for loot in looted.read() {
        cues.write(match loot {
            Looted::Fell { find, at } => match find {
                Find::Item(item) => Cue::at(fall_of(item), *at),
                Find::Gold(_) => Cue::at("coins", *at).loud(0.5),
                Find::Life => continue,
            },
            Looted::Taken { find, at } => match find {
                Find::Item(_) => Cue::at("pick", *at),
                Find::Gold(_) => Cue::at("coins", *at),
                Find::Life => Cue::at("potion", *at).loud(0.4).speed(1.3),
            },
            Looted::NoRoom => Cue::say("ui_no"),
        });
    }
    for used in used.read() {
        let name = match used.thing {
            Thing::Folk(_) => continue,
            Thing::Well => "potion",
            Thing::Shrine(_) => "shrine",
            Thing::Page(_) => "page",
            Thing::Seal { rouses, .. } => {
                if !rouses.is_empty() {
                    cues.write(Cue::say("warn").after(0.7));
                    cues.write(Cue::at("quake", used.at).loud(0.5).after(0.8));
                }
                "seal_break"
            }
            Thing::Chest { .. } => "chest",
            // The wheel falls into its bed as this ends.
            Thing::Gate { .. } => {
                cues.write(Cue::at("gate", used.at).after(0.8));
                continue;
            }
            Thing::Altar { sound, .. } => sound,
            Thing::Rift { .. } | Thing::Font { .. } | Thing::Way { .. } => "portal",
        };
        cues.write(Cue::at(name, used.at));
    }
    for (i, Emerged(at)) in emerged.read().enumerate() {
        cues.write(Cue::at("quake", *at).loud(0.35).after(i as f32 * 0.07));
    }
    for news in news.read() {
        let name = match news {
            RiftNews::Wave(_) => "warn",
            RiftNews::Won => "shrine",
            RiftNews::Lost => "ui_no",
        };
        cues.write(Cue::say(name));
    }
    let Ok((arsenal, vitals, place)) = hero.single() else {
        return;
    };
    if arsenal.flasks < *flasks - 0.9 {
        cues.write(Cue::at("potion", place.translation));
    }
    *flasks = arsenal.flasks;
    if vitals.dead && !*dead {
        cues.write(Cue::at("body_fall", place.translation).after(0.5));
        cues.write(Cue::say("fallen"));
    }
    *dead = vitals.dead;
}

fn fall_of(item: &Item) -> &'static str {
    match item.rarity {
        Rarity::Common => "drop_plain",
        Rarity::Magic => "drop_magic",
        Rarity::Rare => "drop_rare",
        Rarity::Legendary => "drop_legend",
    }
}

/// Answers to what was asked for on a page.
pub fn pages(mut granted: MessageReader<Granted>, mut cues: MessageWriter<Cue>) {
    for Granted { wish, done } in granted.read() {
        let name = match wish {
            Wish::Seen(_) => continue,
            _ if !done => "ui_no",
            Wish::Wear(_) | Wish::TakeOff(Place::Weapon) => "equip_steel",
            Wish::TakeOff(_) | Wish::Discard(_) => "equip_cloth",
            Wish::Sell(_) | Wish::SellUpTo(_) | Wish::Buy(_) | Wish::Temper(_) => "ui_trade",
            Wish::Learn(_) | Wish::Unlearn | Wish::Skill(_) | Wish::Rune(..) => "ui_learn",
            Wish::Rise | Wish::Travel(_) | Wish::Again => "portal",
            Wish::Begin(_) | Wish::Resume(_) | Wish::Leave => "ui_press",
        };
        cues.write(Cue::say(name));
    }
}
