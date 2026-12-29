//! The two chapters of the campaign.

use crate::lang::L;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum ChapterId {
    #[default]
    AshenReliquary,
    HollowBastion,
}

impl ChapterId {
    #[cfg(test)]
    pub const ALL: [Self; 2] = [Self::AshenReliquary, Self::HollowBastion];

    pub fn number(self) -> L {
        match self {
            Self::AshenReliquary => L("第一章", "Chapter One"),
            Self::HollowBastion => L("第二章", "Chapter Two"),
        }
    }

    pub fn title(self) -> L {
        match self {
            Self::AshenReliquary => L("灰烬圣匣", "The Ashen Reliquary"),
            Self::HollowBastion => L("空洞堡垒", "The Hollow Bastion"),
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "ashen" | "ashen-reliquary" => Some(Self::AshenReliquary),
            "2" | "hollow" | "hollow-bastion" => Some(Self::HollowBastion),
            _ => None,
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ActiveChapter(pub ChapterId);
