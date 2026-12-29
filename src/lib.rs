//! Bevy Open ARPG: a dark action role-playing game in two chapters.

mod actor;
mod app;
#[cfg(any(test, feature = "harness"))]
mod arena;
mod chapter;
mod combat;
mod data;
mod dice;
mod foe;
mod fx;
#[cfg(feature = "harness")]
pub mod harness;
mod hero;
mod input;
mod lang;
mod options;
mod pictures;
mod world;

pub use app::run;

use bevy::prelude::*;

/// The great steps of the program. What happens inside a chapter is `quest`.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum GameState {
    #[default]
    Loading,
    Menu,
    Playing,
}

/// Which page lies over the game. The world stands still under all of them.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum Page {
    #[default]
    None,
    Pause,
}

/// The world moves: the hero is in it and no page is open.
pub fn running(state: Res<State<GameState>>, page: Res<State<Page>>) -> bool {
    *state.get() == GameState::Playing && *page.get() == Page::None
}
