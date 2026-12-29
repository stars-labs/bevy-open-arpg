//! Everything that can be heard: `assets/data/sounds.ron`, made by `tools/audio`.
//!
//! Others say what happened with their messages; `events.rs` knows how that sounds,
//! `tracks.rs` keeps the air of a place and the music going.

mod events;
mod tracks;

use crate::GameState;
use crate::data::load_ron;
use crate::dice::Dice;
use crate::door::Needed;
use crate::hero::Hero;
use crate::settings::Settings;
use crate::world::from_screen;
use bevy::audio::Volume;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sound {
    /// Variants: `<name>_1.ogg` and so on.
    files: usize,
    gain: f32,
    /// Random change of the speed, as a share.
    pitch: f32,
    /// Metres after which it cannot be heard; 0 has no place.
    reach: f32,
    /// How many may sound at once, and the least seconds between two of them.
    most: usize,
    gap: f32,
    /// Begins again when it is over.
    #[serde(default)]
    turns: bool,
}

/// Everything there is to hear.
#[derive(Resource)]
struct Sounds {
    table: HashMap<String, Sound>,
    files: HashMap<String, Vec<Handle<AudioSource>>>,
    /// When each was heard last, and which variant.
    last: HashMap<&'static str, (f32, usize)>,
}

/// A sound that is being played.
#[derive(Component)]
struct Heard(&'static str);

/// Something shall be heard. Whoever knows of it says so; nothing happens without sound.
#[derive(Message, Clone, Copy, Debug)]
pub struct Cue {
    name: &'static str,
    at: Option<Vec3>,
    wait: f32,
    gain: f32,
    speed: f32,
}

impl Cue {
    /// Something without a place: a page, a reward.
    pub fn say(name: &'static str) -> Self {
        Self {
            name,
            at: None,
            wait: 0.0,
            gain: 1.0,
            speed: 1.0,
        }
    }

    pub fn at(name: &'static str, place: Vec3) -> Self {
        Self {
            at: Some(place),
            ..Self::say(name)
        }
    }

    pub fn after(self, wait: f32) -> Self {
        Self { wait, ..self }
    }

    fn loud(self, gain: f32) -> Self {
        Self { gain, ..self }
    }

    fn speed(self, speed: f32) -> Self {
        Self { speed, ..self }
    }
}

/// How loud the player wants this kind of sound.
fn wish(name: &str, settings: &Settings) -> f32 {
    let part = if name.starts_with("music") {
        settings.music
    } else {
        settings.effects
    };
    part * settings.all
}

/// Loudness at a distance: full nearby, and fading out softly.
fn falloff(distance: f32, reach: f32) -> f32 {
    if reach <= 0.0 {
        return 1.0;
    }
    let near = (1.0 - (distance - 3.0).max(0.0) / (reach - 3.0).max(1.0)).clamp(0.0, 1.0);
    near * near
}

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<tracks::Tracks>()
            .add_systems(Startup, open)
            .add_systems(
                PostUpdate,
                (
                    (
                        events::wounds,
                        events::casts,
                        events::endings,
                        events::beginnings,
                        events::voices,
                        events::steps,
                        events::fortunes,
                    )
                        .run_if(in_state(GameState::Playing)),
                    events::pages,
                    play,
                    tracks::conduct,
                )
                    .chain()
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Finds all files at once, so that nothing is missing in the first fight.
fn open(mut commands: Commands, server: Res<AssetServer>, mut needed: ResMut<Needed>) {
    let table: HashMap<String, Sound> = load_ron("sounds.ron");
    let files: HashMap<String, Vec<Handle<AudioSource>>> = table
        .iter()
        .map(|(name, sound)| {
            let files = (1..=sound.files).map(|i| server.load(format!("audio/{name}_{i}.ogg")));
            (name.clone(), files.collect())
        })
        .collect();
    let all = files.values().flatten().cloned();
    needed.chapter.extend(all.map(Handle::untyped));
    commands.insert_resource(Sounds {
        table,
        files,
        last: default(),
    });
    commands.spawn((Name::new("Ears"), SpatialListener::new(0.5)));
}

fn play(
    mut commands: Commands,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    sounds: Option<ResMut<Sounds>>,
    mut cues: MessageReader<Cue>,
    mut waiting: Local<Vec<Cue>>,
    mut dice: Local<Option<Dice>>,
    hero: Query<&Transform, With<Hero>>,
    heard: Query<&Heard>,
) {
    let Some(mut sounds) = sounds else { return };
    let dice = dice.get_or_insert_with(|| Dice::new(77));
    let ears = hero.single().map_or(Vec3::ZERO, |hero| hero.translation);
    let right = from_screen(Vec3::X);
    let now = time.elapsed_secs();
    let mut count: HashMap<&'static str, usize> = default();
    for Heard(name) in &heard {
        *count.entry(name).or_default() += 1;
    }
    waiting.extend(cues.read());
    for cue in waiting.iter_mut() {
        cue.wait -= time.delta_secs();
    }
    for cue in waiting.extract_if(.., |cue| cue.wait <= 0.0) {
        let sounds = &mut *sounds;
        let Some(sound) = sounds.table.get(cue.name) else {
            debug_assert!(false, "no sound is called {}", cue.name);
            continue;
        };
        let away = cue.at.map_or(0.0, |at| at.distance(ears));
        let near = falloff(away, sound.reach);
        let sounding = count.entry(cue.name).or_default();
        let last = sounds.last.get(cue.name).copied();
        let soon = last.is_some_and(|(then, _)| now - then < sound.gap);
        if near < 0.01 || soon || *sounding >= sound.most {
            continue;
        }
        // Never the same one twice in a row.
        let mut choice = dice.below(sound.files);
        if sound.files > 1 && last.is_some_and(|(_, last)| last == choice) {
            choice = (choice + 1) % sound.files;
        }
        *sounding += 1;
        sounds.last.insert(cue.name, (now, choice));
        let gain = sound.gain * cue.gain * near * wish(cue.name, &settings);
        let speed = cue.speed * (1.0 + dice.between(-sound.pitch, sound.pitch));
        // Loudness is already worked out: the place only says from which side it comes.
        let side = cue.at.map_or(0.0, |at| {
            ((at - ears).dot(right) / 11.0).clamp(-1.0, 1.0) * 0.22
        });
        // What has a place loses its width: music must not.
        commands.spawn((
            Heard(cue.name),
            AudioPlayer(sounds.files[cue.name][choice].clone()),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(gain))
                .with_speed(speed)
                .with_spatial(!cue.name.starts_with("music")),
            Transform::from_xyz(side, 0.0, 0.12),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_things_are_quiet_and_things_without_a_place_are_not() {
        assert_eq!(falloff(100.0, 0.0), 1.0);
        assert_eq!(falloff(2.0, 24.0), 1.0);
        assert!(falloff(12.0, 24.0) < 0.5);
        assert_eq!(falloff(24.0, 24.0), 0.0);
    }

    #[test]
    fn every_sound_of_the_table_has_its_files() {
        let table: HashMap<String, Sound> = load_ron("sounds.ron");
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/audio");
        for (name, sound) in &table {
            assert!(sound.most > 0 && sound.gain > 0.0, "{name}");
            for i in 1..=sound.files {
                let file = format!("{folder}/{name}_{i}.ogg");
                assert!(std::path::Path::new(&file).exists(), "{file}");
            }
        }
        let names = events::NAMES.iter().chain(&tracks::NAMES);
        for name in names {
            assert!(table.contains_key(*name), "nobody made {name}");
        }
    }
}
