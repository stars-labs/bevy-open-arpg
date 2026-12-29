//! Two languages, side by side in the code: `L("中文", "English")`.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize, Reflect)]
pub enum Lang {
    #[default]
    Chinese,
    English,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

impl Lang {
    pub fn current() -> Self {
        if CURRENT.load(Ordering::Relaxed) == 0 {
            Self::Chinese
        } else {
            Self::English
        }
    }

    pub fn make_current(self) {
        CURRENT.store(self as u8, Ordering::Relaxed);
    }
}

/// A text in both languages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct L(pub &'static str, pub &'static str);

impl L {
    pub fn get(self) -> &'static str {
        match Lang::current() {
            Lang::Chinese => self.0,
            Lang::English => self.1,
        }
    }
}

impl std::fmt::Display for L {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.get())
    }
}

/// A text in both languages from a data file.
#[derive(Clone, Debug, Default, Eq, PartialEq, Deserialize)]
pub struct Both(pub String, pub String);

impl Both {
    pub fn get(&self) -> &str {
        match Lang::current() {
            Lang::Chinese => &self.0,
            Lang::English => &self.1,
        }
    }
}
