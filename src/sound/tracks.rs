//! Sounds that go on: the air of a place, its fires, the heart of a hero who is nearly
//! dead, and the music, which answers to danger.

use super::{Sounds, falloff, wish};
use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::Vitals;
use crate::foe::{Foe, Mind, Rank, Slain};
use crate::hero::Hero;
use crate::settings::Settings;
use crate::world::{Burning, from_screen, place};
use crate::{GameState, Page};
use bevy::audio::Volume;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// Everything this file asks for.
#[cfg(test)]
pub const NAMES: [&str; 13] = [
    "music_menu",
    "music_reliquary",
    "music_fight",
    "music_boss",
    "music_bastion",
    "music_boss_2",
    "air_ruins",
    "air_nave",
    "air_wild",
    "air_bastion",
    "fire_loop",
    "water_loop",
    "low_life",
];

/// Seconds in which one piece of music gives way to the next, and the air of a place.
const TURN: f32 = 2.6;
/// A boss falls: its music breaks off this fast, and for so long only the victory is heard.
const BREAK: f32 = 0.5;
const VICTORY: f32 = 6.0;
/// The pieces the drums of a fight run along with.
const CALM_PIECES: [&str; 2] = ["music_reliquary", "music_bastion"];
const DRUMS: &str = "music_fight";
/// So many enemies nearby make a fight; it is over when nobody has come for a while.
const CROWD: usize = 3;
const CALM: f32 = 5.0;

/// What is going on, and how loud each part is.
#[derive(Resource, Default)]
pub struct Tracks {
    playing: HashMap<&'static str, (Entity, f32)>,
    danger: f32,
    victory: f32,
}

/// How near the black water around the bastion is heard in its places.
fn lapping(zone: Option<&str>) -> f32 {
    match zone {
        Some("shore" | "causeway" | "drowned") => 1.0,
        Some("gate" | "rampart" | "font") => 0.55,
        Some("garden" | "matron") => 0.35,
        _ => 0.0,
    }
}

/// What should be heard now, and how loud.
fn wanted(
    state: GameState,
    page: Page,
    chapter: ChapterId,
    zone: Option<&str>,
    boss: bool,
    fight: bool,
    victory: bool,
) -> Vec<(&'static str, f32)> {
    if state != GameState::Playing {
        return vec![("music_menu", 1.0)];
    }
    let first = chapter == ChapterId::AshenReliquary;
    let air = match (first, zone) {
        (true, Some("nave" | "ossuary_hall" | "chapel")) => "air_nave",
        (true, Some(_)) => "air_ruins",
        (false, Some(_)) => "air_bastion",
        (_, None) => "air_wild",
    };
    let calm = if first {
        "music_reliquary"
    } else {
        "music_bastion"
    };
    // Pages take the world away a little.
    let (near, loud) = if page == Page::None {
        (1.0, 1.0)
    } else {
        (0.45, 0.7)
    };
    let mut all = vec![(air, near)];
    let water = if first { 0.0 } else { lapping(zone) };
    if water > 0.0 {
        all.push(("water_loop", water * near));
    }
    if victory {
        return all;
    }
    if boss {
        all.push((if first { "music_boss" } else { "music_boss_2" }, loud));
        return all;
    }
    // The drums run along with the calm piece from its beginning, unheard: both have one
    // key and one pace, and stay together.
    let (calm_share, drums) = if fight { (0.8, 1.0) } else { (1.0, 0.0) };
    all.extend([(calm, loud * calm_share), (DRUMS, loud * drums)]);
    all
}

pub fn conduct(
    mut commands: Commands,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    sounds: Option<Res<Sounds>>,
    state: Res<State<GameState>>,
    page: Res<State<Page>>,
    chapter: Res<ActiveChapter>,
    mut tracks: ResMut<Tracks>,
    hero: Query<(&Transform, &Vitals), With<Hero>>,
    foes: Query<(&Foe, &Mind, &Vitals, &Transform), Without<Hero>>,
    mut slain: MessageReader<Slain>,
    fires: Query<&GlobalTransform, With<Burning>>,
    mut sinks: Query<&mut AudioSink>,
    mut placed: Query<(&mut SpatialAudioSink, &mut Transform), (Without<Hero>, Without<Foe>)>,
) {
    let Some(sounds) = sounds else { return };
    let dt = time.delta_secs();
    let hero = hero.single().ok();
    let ears = hero.map_or(Vec3::ZERO, |(place, _)| place.translation);
    let hunting = foes.iter().filter(|(_, mind, vitals, place)| {
        !vitals.dead && mind.fights() && place.translation.distance(ears) < 18.0
    });
    let (mut crowd, mut boss) = (0, false);
    for (foe, ..) in hunting {
        crowd += if foe.rank == Rank::Elite { CROWD } else { 1 };
        boss |= foe.rank == Rank::Boss;
    }
    tracks.danger = if crowd >= CROWD {
        CALM
    } else {
        tracks.danger - dt
    };
    tracks.victory = (tracks.victory - dt).max(0.0);
    if slain.read().any(|fallen| fallen.foe.rank == Rank::Boss) {
        tracks.victory = VICTORY;
    }
    let victory = tracks.victory > 0.0;
    let zone = place(chapter.0).zone(ears.xz());
    let mut all = wanted(
        *state.get(),
        *page.get(),
        chapter.0,
        zone,
        boss,
        tracks.danger > 0.0,
        victory,
    );
    let mut side = 0.0;
    if let Some((_, vitals)) = hero {
        let nearest = fires
            .iter()
            .map(|fire| fire.translation())
            .min_by(|a, b| a.distance(ears).total_cmp(&b.distance(ears)));
        if let Some(fire) = nearest {
            let reach = sounds.table["fire_loop"].reach;
            all.push(("fire_loop", falloff(fire.distance(ears), reach)));
            side = ((fire - ears).dot(from_screen(Vec3::X)) / 11.0).clamp(-1.0, 1.0) * 0.22;
        }
        let faint = (0.35 - vitals.share()) / 0.2;
        if !vitals.dead && faint > 0.0 && *page.get() == Page::None {
            all.push(("low_life", faint.min(1.0)));
        }
    }

    // The drums keep the pace of the calm piece only if both begin in the same moment.
    let begins =
        |name: &&'static str| CALM_PIECES.contains(name) && !tracks.playing.contains_key(name);
    if all.iter().any(|(name, _)| begins(name))
        && let Some((drums, _)) = tracks.playing.remove(DRUMS)
    {
        commands.entity(drums).despawn();
    }
    for (name, _) in &all {
        if tracks.playing.contains_key(name) {
            continue;
        }
        // What has a place loses its width: music and air must not.
        let track = commands.spawn((
            Name::new(*name),
            AudioPlayer(sounds.files[*name][0].clone()),
            PlaybackSettings::LOOP
                .with_volume(Volume::SILENT)
                .with_spatial(*name == "fire_loop"),
            Transform::from_xyz(0.0, 0.0, 0.12),
        ));
        tracks.playing.insert(name, (track.id(), 0.0));
    }
    let mut over = Vec::new();
    let calm = CALM_PIECES
        .iter()
        .any(|name| tracks.playing.contains_key(name));
    for (name, (entity, now)) in &mut tracks.playing {
        let goal = all.iter().find(|(own, _)| own == name);
        let goal = goal.map_or(0.0, |(_, loud)| *loud);
        let falls = victory && name.starts_with("music");
        let step = dt / if falls { BREAK } else { TURN };
        *now += (goal - *now).clamp(-step, step);
        // Equal loudness while one gives way to the other.
        let loud = (*now * std::f32::consts::FRAC_PI_2).sin();
        let gain = Volume::Linear(sounds.table[*name].gain * loud * wish(name, &settings));
        if let Ok(mut sink) = sinks.get_mut(*entity) {
            sink.set_volume(gain);
        } else if let Ok((mut sink, mut place)) = placed.get_mut(*entity) {
            sink.set_volume(gain);
            place.translation.x = side;
        }
        let needed = *name == DRUMS && calm;
        if *now <= 0.0 && !needed && all.iter().all(|(own, _)| own != name) {
            over.push((*name, *entity));
        }
    }
    for (name, entity) in over {
        tracks.playing.remove(name);
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boss_has_its_own_music_and_a_crowd_brings_the_drums() {
        let heard = |boss, fight, victory| -> Vec<&str> {
            let first = ChapterId::AshenReliquary;
            let all = wanted(
                GameState::Playing,
                Page::None,
                first,
                Some("road"),
                boss,
                fight,
                victory,
            );
            let loud = all.into_iter().filter(|(_, share)| *share > 0.0);
            loud.map(|(name, _)| name).collect()
        };
        assert_eq!(heard(true, true, false), ["air_ruins", "music_boss"]);
        assert_eq!(
            heard(false, true, false),
            ["air_ruins", "music_reliquary", "music_fight"]
        );
        assert_eq!(heard(false, false, false), ["air_ruins", "music_reliquary"]);
        assert_eq!(heard(false, false, true), ["air_ruins"]);
    }
}
