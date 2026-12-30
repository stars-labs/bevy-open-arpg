//! The capture script: one command per line or per `;`, `#` starts a comment.
//!
//! | Command | Effect |
//! | --- | --- |
//! | `wait SECS` | let the game run |
//! | `bench SECS` | let it run and print how long the frames take |
//! | `shot NAME` | save one frame |
//! | `rec NAME SECS [EVERY]` | save every EVERY-th step of a stretch (default 2 = 30 fps) |
//! | `watch PERSON NAME SECS [EVERY]` | a simulated player (`new`, `practised`, `good`) plays on; saves every EVERY-th step (default 300) |
//! | `key CODE`, `down CODE`, `up CODE` | tap, press, release a key (`KeyQ`, `Escape`, `F3`) |
//! | `mouse X Y`, `mouse off` | put the cursor on a screen position |
//! | `aim X Z` | keep the cursor over a point of the ground |
//! | `click`/`hold`/`release` `[left\|right]` | mouse buttons |
//! | `touch down\|move\|up X Y [ID]` | fingers |
//! | `play [CHAPTER]` | skip the menus into a chapter |
//! | `door title\|chapter`, `door open` | wait before it while half of its files never arrive; let them arrive |
//! | `hero CLASS LEVEL` | who sets out with the next `play` |
//! | `story STEP` | the next `play` begins as if all steps before had been done |
//! | `tp X Z` | put the hero somewhere |
//! | `site chapel` | put the hero into the nearest place of the wilderness built after that plan |
//! | `foe KIND X Z [LEVEL] [champion\|elite]` | an enemy, X to the right and Z towards the camera of the hero |
//! | `lamps` | print every lamp that burns within 16 m of the hero: place, lumens, range |
//! | `god` | the hero cannot fall and never lacks anything |
//! | `calm` | no enemy of the map comes, and the view stays with the hero |
//! | `fell` | everybody who has come falls |
//! | `skill NAME` | choose a skill for its key |
//! | `eye DISTANCE PITCH [HEIGHT]` | bring the camera closer; it looks at this height above the feet of the hero |
//! | `turn DEGREES` | the hero turns that much away from the camera |
//! | `over WORDS` | move the cursor to what bears these words, whose explanation does, or that does this (`Bag(3`) |
//! | `press WORDS` | the same, and click it |
//! | `page NAME` | open a page of the game: `hero`, `skills`, `journal`, `trade`, `pause`, `fallen`, `end`, `none` |
//! | `bag COUNT` | dress the hero and put COUNT things and some gold into the bag |
//! | `wear NAME...` | the hero wears these things of `loot.ron` and nothing else |
//! | `lang zh\|en` | the language of everything |
//! | `life SHARE` | how much life the hero has left |
//! | `learn SHARE` | experience, as a share of what the level asks for (1: the hero rises) |
//! | `say PERSON WORDS` | somebody (`edda`) says something |
//! | `strip FIGURE CLIP COUNT [TURN [RIGHT [LEFT]]]` | one figure many times: a clip from its beginning to its end, with weapons in the hands (`-`: none) |

use super::player::Person;
use crate::actor::{Act, Body, Looks, Marks, Posture};
use crate::arena::strike_down;
use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::Vitals;
use crate::dice::Dice;
use crate::door::{Bound, enter_chapter};
use crate::foe::{self, Rank};
use crate::hero::{Arsenal, ClassId, Growth, Hero, Taught, needed};
use crate::lang::{Both, Lang};
use crate::loot::{Gear, Item, Place};
use crate::quest::{Journey, Speech, tale};
use crate::record::Record;
use crate::settings::Settings;
use crate::wish::Wish;
use crate::world::{Ground, ViewRig, find_site, from_screen};
use crate::{GameState, Page};
use bevy::{ecs::system::RunSystemOnce, input::touch::TouchPhase, prelude::*};

pub enum Command {
    Wait(f32),
    Bench(f32),
    Shot(String),
    Record {
        name: String,
        seconds: f32,
        every: u32,
    },
    Watch {
        person: Person,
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
    Over(String),
    Press(String),
    Aim(Vec2),
    Touch {
        phase: TouchPhase,
        position: Vec2,
        id: u64,
    },
    /// Stays shut before the title or the chapter; `None` opens it.
    Door(Option<Bound>),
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
    Lamps,
    God,
    Calm,
    Fell,
    Page(Page),
    Bag(usize),
    Wear(Vec<String>),
    Lang(Lang),
    Life(f32),
    Learn(f32),
    Say(String, String),
    Skill(String),
    Eye(f32, f32, Option<f32>),
    Turn(f32),
    Strip {
        figure: String,
        clip: String,
        count: usize,
        turn: f32,
        hands: [Option<String>; 2],
    },
}

/// From here on the hero cannot fall.
#[derive(Resource)]
pub struct Safe;

pub fn keep_safe(mut hero: Query<(&mut Vitals, &mut Arsenal), With<Hero>>) {
    for (mut vitals, mut arsenal) in &mut hero {
        vitals.life = vitals.most;
        vitals.armour = 0.98;
        arsenal.resource = arsenal.most;
    }
}

/// Figures of a `strip`; the next one takes their place.
#[derive(Component)]
struct Dummy;

impl WorldChange {
    pub fn apply(self, world: &mut World) {
        match self {
            Self::Play(chapter) => {
                let mut record = world.resource_mut::<Record>();
                if record.chapter != chapter {
                    record.chapter = chapter;
                    record.journey = Journey::default();
                }
                enter_chapter(world);
            }
            Self::Hero(class, level) => world.insert_resource(Record::new(class, level)),
            Self::Story(step) => {
                let mut record = world.resource_mut::<Record>();
                let journey = Journey::at_step(tale(record.chapter), step);
                record.journey = journey.clone();
                // The running journey is written into the record whenever it changes.
                world.insert_resource(journey);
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
            Self::Lamps => {
                let mut hero = world.query_filtered::<&Transform, With<Hero>>();
                let Ok(hero) = hero.single(world) else { return };
                let hero = hero.translation;
                let mut lamps = world.query::<(&PointLight, &GlobalTransform, &ViewVisibility)>();
                for (light, place, sight) in lamps.iter(world) {
                    let at = place.translation();
                    if sight.get() && light.intensity > 0.0 && at.distance(hero) < 16.0 {
                        println!("{at:.1} {:.0} lm {:.1} m", light.intensity, light.range);
                    }
                }
            }
            Self::Calm => {
                world.resource_mut::<foe::Packs>().dismiss();
                let tale = tale(world.resource::<ActiveChapter>().0);
                world.resource_mut::<Journey>().see_all(tale);
            }
            Self::Fell => strike_down(world, |_| true),
            Self::Page(page) => world.resource_mut::<NextState<Page>>().set(page),
            Self::Lang(lang) => world.resource_mut::<Settings>().lang = lang,
            Self::Life(share) => {
                let mut hero = world.query_filtered::<&mut Vitals, With<Hero>>();
                for mut vitals in hero.iter_mut(world) {
                    vitals.life = vitals.most * share;
                }
            }
            Self::Learn(share) => {
                let mut hero = world.query_filtered::<&Growth, With<Hero>>();
                let level = hero.iter(world).next().map_or(1, |growth| growth.level);
                world.write_message(Taught(needed(level) * share));
            }
            Self::Say(who, words) => {
                let words = Both(words.clone(), words);
                world.resource_mut::<Speech>().say(&who, &words);
            }
            Self::Wear(names) => {
                let id = |item: &Item| item.legend().map_or(item.base().id, |legend| legend.id);
                let mut gear = world.query_filtered::<&mut Gear, With<Hero>>();
                for mut gear in gear.iter_mut(world) {
                    for place in Place::ALL {
                        gear.take_off(place);
                    }
                    gear.bag = Item::every_kind();
                    gear.bag
                        .retain(|item| names.iter().any(|name| name == id(item)));
                    while !gear.bag.is_empty() {
                        let count = gear.bag.len();
                        gear.put_on(0);
                        // The weapon of before came back for the new one.
                        if gear.bag.len() == count {
                            gear.bag.remove(0);
                        }
                    }
                }
            }
            Self::Bag(count) => {
                let mut hero = world.query::<(&mut Gear, &Arsenal, &Growth)>();
                for (mut gear, arsenal, growth) in hero.iter_mut(world) {
                    gear.fill(arsenal.class.id, growth.level, count);
                }
            }
            Self::God => {
                world.insert_resource(Safe);
            }
            Self::Skill(id) => {
                let mut hero = world.query_filtered::<&Arsenal, With<Hero>>();
                let Ok(arsenal) = hero.single(world) else {
                    return;
                };
                let place = arsenal.class.skills.iter().position(|skill| skill.id == id);
                world.write_message(Wish::Skill(place.expect("a skill of this class")));
            }
            Self::Teleport(to) => {
                let to = world.resource::<Ground>().place(to);
                let mut hero = world.query_filtered::<(&mut Transform, &mut Act), With<Hero>>();
                for (mut place, mut act) in hero.iter_mut(world) {
                    place.translation = to;
                    act.stop();
                }
                world.resource_mut::<ViewRig>().jump();
            }
            Self::Site(plan) => {
                let site = find_site(world, &plan, Vec2::ZERO).expect("a place of that plan");
                let front = from_screen(Vec3::Z).xz() * site.radius() * 0.35;
                Self::Teleport(site.at + front).apply(world);
            }
            Self::Eye(distance, pitch, height) => {
                let mut rig = world.resource_mut::<ViewRig>();
                rig.pose(distance, pitch, height);
                rig.jump();
            }
            Self::Turn(degrees) => {
                let to_eye = world.resource::<ViewRig>().back().xz();
                let mut hero = world.query_filtered::<&mut Body, With<Hero>>();
                for mut body in hero.iter_mut(world) {
                    body.look_along(Vec2::from_angle(-degrees.to_radians()).rotate(to_eye));
                    body.facing = body.look;
                }
            }
            Self::Strip {
                figure,
                clip,
                count,
                turn,
                hands,
            } => {
                let mut old = world.query_filtered::<Entity, With<Dummy>>();
                for old in old.iter(world).collect::<Vec<_>>() {
                    world.despawn(old);
                }
                let mut hero = world.query_filtered::<&Transform, With<Hero>>();
                let Ok(hero) = hero.single(world) else { return };
                let middle = (hero.translation + from_screen(Vec3::Z) * 1.6).xz();
                let right = from_screen(Vec3::X).xz();
                let mut looks = Looks::new(&figure);
                [looks.right, looks.left] = hands.map(|name| name.map(|name| &*name.leak()));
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
        "bench" => Command::Bench(number(0)?),
        "shot" => Command::Shot(rest.first()?.to_string()),
        "rec" => Command::Record {
            name: rest.first()?.to_string(),
            seconds: number(1)?,
            every: number(2).map_or(2, |every| (every as u32).max(1)),
        },
        "watch" => Command::Watch {
            person: Person::parse(rest.first()?)?,
            name: rest.get(1)?.to_string(),
            seconds: number(2)?,
            every: number(3).map_or(300, |every| (every as u32).max(1)),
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
        "over" => Command::Over(rest.join(" ")),
        "press" => Command::Press(rest.join(" ")),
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
        "door" => Command::Door(match *rest.first()? {
            "title" => Some(Bound::Title),
            "chapter" => Some(Bound::Chapter),
            "open" => None,
            _ => return None,
        }),
        "eye" => Command::World(WorldChange::Eye(
            number(0).unwrap_or(19.5),
            number(1).unwrap_or(42.0),
            number(2),
        )),
        "turn" => Command::World(WorldChange::Turn(number(0)?)),
        "strip" => Command::World(WorldChange::Strip {
            figure: rest.first()?.to_string(),
            clip: rest.get(1)?.to_string(),
            count: number(2)? as usize,
            turn: number(3).unwrap_or(0.0),
            hands: [4, 5].map(|i| {
                let name = rest.get(i).filter(|name| **name != "-");
                name.map(|name| name.to_string())
            }),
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
        "lamps" => Command::World(WorldChange::Lamps),
        "god" => Command::World(WorldChange::God),
        "calm" => Command::World(WorldChange::Calm),
        "fell" => Command::World(WorldChange::Fell),
        "page" => Command::World(WorldChange::Page(match *rest.first()? {
            "none" => Page::None,
            "pause" => Page::Pause,
            "hero" => Page::Hero,
            "skills" => Page::Skills,
            "journal" => Page::Journal,
            "trade" => Page::Trade,
            "fallen" => Page::Fallen,
            "end" => Page::End,
            _ => return None,
        })),
        "bag" => Command::World(WorldChange::Bag(number(0)? as usize)),
        "wear" => Command::World(WorldChange::Wear(
            rest.iter().map(|name| name.to_string()).collect(),
        )),
        "lang" => Command::World(WorldChange::Lang(match *rest.first()? {
            "zh" => Lang::Chinese,
            "en" => Lang::English,
            _ => return None,
        })),
        "life" => Command::World(WorldChange::Life(number(0)?)),
        "learn" => Command::World(WorldChange::Learn(number(0)?)),
        "say" => {
            let (who, words) = rest.split_first()?;
            Command::World(WorldChange::Say(who.to_string(), words.join(" ")))
        }
        "skill" => Command::World(WorldChange::Skill(rest.first()?.to_string())),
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
