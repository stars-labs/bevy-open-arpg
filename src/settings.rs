//! What the player has chosen about the program itself. Kept beside the books of the heroes.

use crate::lang::Lang;
use crate::record::{Keeping, shelf};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

const FILE: &str = "settings";

/// How much work the picture may make.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quality {
    Low,
    Medium,
    High,
}

impl Default for Quality {
    /// The first guess; `screen` looks how smoothly it moves.
    fn default() -> Self {
        #[cfg(target_arch = "wasm32")]
        if crate::web::has_touch() {
            return Self::Medium;
        }
        Self::High
    }
}

/// What hands have to learn. Each is taught until it has been done once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lesson {
    Walk,
    Use,
    Strike,
    Evade,
    Flask,
}

#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    /// Loudness, 0 to 1: everything, and then each part of it.
    pub all: f32,
    pub effects: f32,
    pub music: f32,
    pub quality: Quality,
    /// The player has chosen the quality: it stays.
    pub by_hand: bool,
    /// How much of the shaking of the picture is wanted, 0 to 1.
    pub shaking: f32,
    /// Numbers over those who are hurt.
    pub numbers: bool,
    /// What the player has done once and is not told again.
    pub learnt: Vec<Lesson>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::default(),
            all: 0.6,
            effects: 1.0,
            music: 1.0,
            quality: Quality::default(),
            by_hand: false,
            shaking: 1.0,
            numbers: true,
            learnt: Vec::new(),
        }
    }
}

pub fn plugin(app: &mut App) {
    let read = || ron::from_str(&shelf::take(FILE)?).ok();
    let settings: Settings = if app.world().resource::<Keeping>().0 {
        read().unwrap_or_default()
    } else {
        Settings::default()
    };
    settings.lang.make_current();
    app.insert_resource(settings)
        .add_systems(Last, keep.run_if(resource_changed::<Settings>));
}

fn keep(settings: Res<Settings>, keeping: Res<Keeping>, mut kept: Local<Option<Settings>>) {
    settings.lang.make_current();
    let known = kept.replace(settings.clone());
    if !keeping.0 || known.is_none_or(|known| known == *settings) {
        return;
    }
    match ron::to_string(&*settings) {
        Ok(text) => shelf::put(FILE, &text),
        Err(error) => error!("the settings cannot be written down: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_of_an_older_version_keep_what_they_have() {
        let settings: Settings = ron::from_str("(lang:English,music:0.2)").unwrap();
        assert_eq!((settings.lang, settings.music), (Lang::English, 0.2));
        assert_eq!(settings.all, Settings::default().all);
    }
}
