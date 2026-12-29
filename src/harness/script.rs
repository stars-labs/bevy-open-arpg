//! The capture script: one command per line or per `;`, `#` starts a comment.
//!
//! | Command | Effect |
//! | --- | --- |
//! | `wait SECS` | let the game run |
//! | `shot NAME` | save one frame |
//! | `rec NAME SECS [EVERY]` | save every EVERY-th step of a stretch (default 2 = 30 fps) |
//! | `key CODE`, `down CODE`, `up CODE` | tap, press, release a key (`KeyQ`, `Escape`, `F3`) |
//! | `mouse X Y`, `mouse off` | put the cursor on a screen position |
//! | `aim X Z`, `aim enemy` | keep the cursor over a ground point or the nearest enemy |
//! | `click`/`hold`/`release` `[left\|right]` | mouse buttons |
//! | `touch down\|move\|up X Y [ID]` | fingers |
//! | `play CLASS [CHAPTER]` | skip the menus into a chapter |
//! | `tp X Z` | put the hero somewhere |
//! | `undying on\|off` | keep the hero above half health |
//! | `level N`, `gold N`, `hp FRACTION` | set up the hero |
//! | `open inventory\|build\|journal`, `close` | panels |
//! | `state NAME` | switch the game state (`menu`, `victory`, `gameover`) |

use crate::{
    BuildOpen, GameState, InventoryOpen, JournalOpen, RunStats,
    chapter::{ActiveChapter, ChapterId},
    class::{HeroClass, SelectedClass},
    player::{Health, Player, PlayerLevel},
};
use bevy::{input::touch::TouchPhase, prelude::*};

pub enum Command {
    Wait(f32),
    Shot(String),
    Record {
        name: String,
        seconds: f32,
        every: u32,
    },
    Tap(KeyCode),
    KeyDown(KeyCode),
    KeyUp(KeyCode),
    Click(MouseButton),
    Hold(MouseButton),
    Release(MouseButton),
    /// `None` takes the cursor off the window.
    Mouse(Option<Vec2>),
    /// `None` follows the nearest enemy.
    Aim(Option<Vec2>),
    Touch {
        phase: TouchPhase,
        position: Vec2,
        id: u64,
    },
    Undying(bool),
    World(WorldChange),
}

pub enum WorldChange {
    Play(HeroClass, ChapterId),
    Teleport(Vec2),
    Level(u32),
    Gold(u32),
    HealthFraction(f32),
    Panels {
        inventory: bool,
        build: bool,
        journal: bool,
    },
    State(GameState),
}

impl WorldChange {
    pub fn apply(self, world: &mut World) {
        match self {
            Self::Play(class, chapter) => {
                world.resource_mut::<SelectedClass>().0 = class;
                world.resource_mut::<ActiveChapter>().0 = chapter;
                world
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::InGame);
            }
            Self::Teleport(to) => {
                let mut hero = world.query_filtered::<&mut Transform, With<Player>>();
                for mut transform in hero.iter_mut(world) {
                    transform.translation.x = to.x;
                    transform.translation.z = to.y;
                }
            }
            Self::Level(level) => {
                let mut hero = world.query_filtered::<&mut PlayerLevel, With<Player>>();
                for mut current in hero.iter_mut(world) {
                    current.level = level;
                }
            }
            Self::Gold(gold) => world.resource_mut::<RunStats>().gold = gold,
            Self::HealthFraction(fraction) => {
                let mut hero = world.query_filtered::<&mut Health, With<Player>>();
                for mut health in hero.iter_mut(world) {
                    health.current = health.max * fraction;
                }
            }
            Self::Panels {
                inventory,
                build,
                journal,
            } => {
                world.resource_mut::<InventoryOpen>().open = inventory;
                world.resource_mut::<BuildOpen>().open = build;
                world.resource_mut::<JournalOpen>().open = journal;
            }
            Self::State(state) => world.resource_mut::<NextState<GameState>>().set(state),
        }
    }
}

pub fn parse(source: &str) -> Result<Vec<Command>, String> {
    source
        .lines()
        .map(|line| line.split('#').next().unwrap_or(""))
        .flat_map(|line| line.split(';'))
        .map(str::trim)
        .filter(|command| !command.is_empty())
        .map(|command| {
            parse_command(command).ok_or_else(|| format!("bad capture command: {command}"))
        })
        .collect()
}

fn parse_command(command: &str) -> Option<Command> {
    let words: Vec<&str> = command.split_whitespace().collect();
    let (name, rest) = words.split_first()?;
    let number = |index: usize| rest.get(index)?.parse::<f32>().ok();
    let point = || Some(Vec2::new(number(0)?, number(1)?));
    let key = || ron::from_str::<KeyCode>(rest.first()?).ok();
    let button = || match rest.first() {
        None | Some(&"left") => Some(MouseButton::Left),
        Some(&"right") => Some(MouseButton::Right),
        _ => None,
    };
    Some(match *name {
        "wait" => Command::Wait(number(0)?),
        "shot" => Command::Shot(rest.first()?.to_string()),
        "rec" => Command::Record {
            name: rest.first()?.to_string(),
            seconds: number(1)?,
            every: number(2).map_or(2, |every| (every as u32).max(1)),
        },
        "key" => Command::Tap(key()?),
        "down" => Command::KeyDown(key()?),
        "up" => Command::KeyUp(key()?),
        "click" => Command::Click(button()?),
        "hold" => Command::Hold(button()?),
        "release" => Command::Release(button()?),
        "mouse" if rest == ["off"] => Command::Mouse(None),
        "mouse" => Command::Mouse(Some(point()?)),
        "aim" if rest == ["enemy"] => Command::Aim(None),
        "aim" => Command::Aim(Some(point()?)),
        "touch" => Command::Touch {
            phase: match *rest.first()? {
                "down" => TouchPhase::Started,
                "move" => TouchPhase::Moved,
                "up" => TouchPhase::Ended,
                _ => return None,
            },
            position: Vec2::new(number(1)?, number(2)?),
            id: number(3).unwrap_or(0.0) as u64,
        },
        "undying" => Command::Undying(*rest.first()? == "on"),
        "play" => Command::World(WorldChange::Play(
            HeroClass::ALL
                .into_iter()
                .find(|class| format!("{class:?}").eq_ignore_ascii_case(rest[0]))?,
            match rest.get(1) {
                Some(&"2") => ChapterId::HollowBastion,
                _ => ChapterId::AshenReliquary,
            },
        )),
        "tp" => Command::World(WorldChange::Teleport(point()?)),
        "level" => Command::World(WorldChange::Level(number(0)? as u32)),
        "gold" => Command::World(WorldChange::Gold(number(0)? as u32)),
        "hp" => Command::World(WorldChange::HealthFraction(number(0)?)),
        "open" | "close" => {
            let panel = rest.first().copied().unwrap_or("");
            Command::World(WorldChange::Panels {
                inventory: panel == "inventory",
                build: panel == "build",
                journal: panel == "journal",
            })
        }
        "state" => Command::World(WorldChange::State(match *rest.first()? {
            "menu" => GameState::MainMenu,
            "game" => GameState::InGame,
            "victory" => GameState::Victory,
            "gameover" => GameState::GameOver,
            _ => return None,
        })),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_split_on_lines_and_semicolons_and_drop_comments() {
        let commands = parse("wait 1; key KeyQ # skill\n\nshot a").unwrap();
        assert!(matches!(
            commands.as_slice(),
            [Command::Wait(1.0), Command::Tap(KeyCode::KeyQ), Command::Shot(name)] if name == "a"
        ));
    }

    #[test]
    fn unknown_commands_are_reported_by_name() {
        assert_eq!(
            parse("wait 1; dance").err().unwrap(),
            "bad capture command: dance"
        );
    }
}
