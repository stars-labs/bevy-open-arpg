//! The capture script: one command per line or per `;`, `#` starts a comment.
//!
//! | Command | Effect |
//! | --- | --- |
//! | `wait SECS` | let the game run |
//! | `shot NAME` | save one frame |
//! | `rec NAME SECS [EVERY]` | save every EVERY-th step of a stretch (default 2 = 30 fps) |
//! | `key CODE`, `down CODE`, `up CODE` | tap, press, release a key (`KeyQ`, `Escape`, `F3`) |
//! | `mouse X Y`, `mouse off` | put the cursor on a screen position |
//! | `aim X Z` | keep the cursor over a point of the ground |
//! | `click`/`hold`/`release` `[left\|right]` | mouse buttons |
//! | `touch down\|move\|up X Y [ID]` | fingers |
//! | `play [CHAPTER]` | skip the menus into a chapter |
//! | `hero CLASS LEVEL` | who sets out with the next `play` |
//! | `story STEP` | the next `play` begins as if all steps before had been done |
//! | `tp X Z` | put the hero somewhere |
//! | `site chapel` | put the hero into the nearest place of the wilderness built after that plan |
//! | `foe KIND X Z [LEVEL] [champion\|elite]` | an enemy, X to the right and Z towards the camera of the hero |
//! | `god` | the hero cannot fall and never lacks anything |
//! | `calm` | no enemy of the map comes, and the view stays with the hero |
//! | `eye DISTANCE PITCH` | bring the camera closer; no words: back to normal |
//! | `strip FIGURE CLIP COUNT [TURN]` | one figure many times: a clip from its beginning to its end |

use crate::GameState;
use crate::actor::{Act, Body, Looks, Marks, Posture};
use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::Vitals;
use crate::dice::Dice;
use crate::foe::{self, Rank};
use crate::hero::{Arsenal, ClassId, Hero};
use crate::quest::{Journey, tale};
use crate::record::Record;
use crate::world::{Ground, ViewRig, find_site, from_screen};
use bevy::{ecs::system::RunSystemOnce, input::touch::TouchPhase, prelude::*};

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
    Aim(Vec2),
    Touch {
        phase: TouchPhase,
        position: Vec2,
        id: u64,
    },
    World(WorldChange),
}

pub enum WorldChange {
    Play(ChapterId),
    Hero(ClassId, u32),
    Story(usize),
    Teleport(Vec2),
    /// To the nearest place of the wilderness with this plan.
    Site(String),
    Foe(String, Vec2, u32, Rank),
    God,
    Calm,
    Eye(f32, f32),
    Strip {
        figure: String,
        clip: String,
        count: usize,
        turn: f32,
    },
}

/// Figures of a `strip`; the next one takes their place.
#[derive(Component)]
struct Dummy;

impl WorldChange {
    pub fn apply(self, world: &mut World) {
        match self {
            Self::Play(chapter) => {
                world.resource_mut::<ActiveChapter>().0 = chapter;
                world
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::Playing);
            }
            Self::Hero(class, level) => world.insert_resource(Record::new(class, level)),
            Self::Story(step) => {
                let mut record = world.resource_mut::<Record>();
                record.journey = Journey::at_step(tale(record.chapter), step);
            }
            Self::Foe(id, offset, level, rank) => {
                let mut hero = world.query_filtered::<&Transform, With<Hero>>();
                let Ok(hero) = hero.single(world) else { return };
                let way = from_screen(Vec3::new(offset.x, 0.0, offset.y)).xz();
                let at = hero.translation.xz() + way;
                let placed = world.run_system_once(
                    move |mut commands: Commands, mut dice: ResMut<Dice>, ground: Res<Ground>| {
                        let place = foe::Place {
                            at,
                            level,
                            pack: 900,
                            facing: (-way).x.atan2((-way).y),
                            rank,
                        };
                        foe::spawn(&mut commands, &mut dice, &ground, &id, place);
                    },
                );
                placed.expect("the enemy stands");
            }
            Self::God => {
                let mut hero = world.query_filtered::<(&mut Vitals, &mut Arsenal), With<Hero>>();
                for (mut vitals, mut arsenal) in hero.iter_mut(world) {
                    vitals.most = 1e6;
                    vitals.life = 1e6;
                    arsenal.most = 1e6;
                    arsenal.resource = 1e6;
                }
            }
            Self::Calm => {
                world.resource_mut::<foe::Packs>().dismiss();
                let tale = tale(world.resource::<ActiveChapter>().0);
                world.resource_mut::<Journey>().see_all(tale);
            }
            Self::Teleport(to) => {
                let to = world.resource::<Ground>().place(to);
                let mut hero = world.query_filtered::<&mut Transform, With<Hero>>();
                for mut place in hero.iter_mut(world) {
                    place.translation = to;
                }
                world.resource_mut::<ViewRig>().jump();
            }
            Self::Site(plan) => {
                let site = find_site(world, &plan, Vec2::ZERO).expect("a place of that plan");
                let front = from_screen(Vec3::Z).xz() * site.radius() * 0.35;
                Self::Teleport(site.at + front).apply(world);
            }
            Self::Eye(distance, pitch) => {
                let mut rig = world.resource_mut::<ViewRig>();
                rig.pose(distance, pitch);
                rig.jump();
            }
            Self::Strip {
                figure,
                clip,
                count,
                turn,
            } => {
                let mut old = world.query_filtered::<Entity, With<Dummy>>();
                for old in old.iter(world).collect::<Vec<_>>() {
                    world.despawn(old);
                }
                let mut hero = world.query_filtered::<&Transform, With<Hero>>();
                let Ok(hero) = hero.single(world) else { return };
                let middle = hero.translation.xz();
                let right = from_screen(Vec3::X).xz();
                let looks = Looks::new(&figure);
                let clip: &'static str = clip.leak();
                for i in 0..count {
                    let share = i as f32 / count.max(2) as f32;
                    let at = middle + right * (i as f32 - (count as f32 - 1.0) / 2.0) * 1.7;
                    let mut body = Body::new(0.4, 80.0);
                    body.solid = false;
                    // Turn 0 looks at the camera.
                    body.look_along(
                        Vec2::from_angle(turn.to_radians()).rotate(from_screen(Vec3::Z).xz()),
                    );
                    body.facing = body.look;
                    let mut act = Act::default();
                    act.posture = Some(Posture {
                        clip,
                        still: Some(share),
                    });
                    let place = Transform::from_translation(world.resource::<Ground>().place(at));
                    world.spawn((
                        Dummy,
                        body,
                        act,
                        looks,
                        Marks::default(),
                        place,
                        Visibility::default(),
                        DespawnOnExit(GameState::Playing),
                    ));
                }
            }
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
        "aim" => Command::Aim(point()?),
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
        "play" => Command::World(WorldChange::Play(match rest.first() {
            Some(number) => ChapterId::parse(number)?,
            None => ChapterId::AshenReliquary,
        })),
        "eye" => Command::World(WorldChange::Eye(
            number(0).unwrap_or(19.5),
            number(1).unwrap_or(42.0),
        )),
        "strip" => Command::World(WorldChange::Strip {
            figure: rest.first()?.to_string(),
            clip: rest.get(1)?.to_string(),
            count: number(2)? as usize,
            turn: number(3).unwrap_or(0.0),
        }),
        "tp" => Command::World(WorldChange::Teleport(point()?)),
        "site" => Command::World(WorldChange::Site(rest.first()?.to_string())),
        "hero" => Command::World(WorldChange::Hero(
            ron::from_str(rest.first()?).ok()?,
            number(1)? as u32,
        )),
        "foe" => Command::World(WorldChange::Foe(
            rest.first()?.to_string(),
            Vec2::new(number(1)?, number(2)?),
            number(3).unwrap_or(1.0) as u32,
            match rest.get(4) {
                Some(&"champion") => Rank::Champion,
                Some(&"elite") => Rank::Elite,
                _ => Rank::Common,
            },
        )),
        "story" => Command::World(WorldChange::Story(number(0)? as usize)),
        "god" => Command::World(WorldChange::God),
        "calm" => Command::World(WorldChange::Calm),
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
