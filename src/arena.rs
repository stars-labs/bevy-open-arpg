//! The rules without the picture: a flat field, a hero, some enemies, a fixed step.
//! Trials and the balance runs are played here.

use crate::actor;
use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::{CombatPlugin, Hurt};
use crate::dice::Dice;
use crate::foe::{self, FoePlugin};
use crate::hero::{ClassId, Hero, HeroPlugin};
use crate::input::Intent;
use crate::loot::LootPlugin;
use crate::quest::{Journey, QuestPlugin, Speech};
use crate::record::{self, Record};
use crate::settings::Settings;
use crate::wish;
use crate::world::{self, Ground};
use crate::{GameState, Page};
use bevy::ecs::schedule::SingleThreadedExecutor;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::tasks::{AsyncComputeTaskPool, block_on};
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

pub const STEP: f32 = 1.0 / 60.0;
/// Side of the squares in which the land is built.
const SQUARE: f32 = 32.0;
/// Frames in which a chapter has arrived for certain: without a picture there is not much to load.
const LOADING: u32 = 50;

pub struct Arena {
    pub app: App,
    pub hero: Entity,
    /// Everything that has hurt somebody since the last look, with the time.
    pub hurts: Vec<(f32, Hurt)>,
    reader: bevy::ecs::message::MessageCursor<Hurt>,
    pub time: f32,
    /// There is a land that is built square by square.
    has_land: bool,
}

impl Arena {
    /// A flat field without anybody on it.
    pub fn new(class: ClassId, level: u32, ground: Ground, seed: u64) -> Self {
        let mut arena = Self::open(class, level, seed, |app| world::bare(app, ground));
        let world = arena.app.world_mut();
        world.resource_mut::<foe::Packs>().dismiss();
        arena.change::<Transform>(arena.hero, |place| place.translation = Vec3::ZERO);
        arena
    }

    /// A chapter as it is played: its land, its packs, its story.
    pub fn on_map(class: ClassId, level: u32, chapter: ChapterId, seed: u64) -> Self {
        Self::open(class, level, seed, |app| {
            app.insert_resource(ActiveChapter(chapter))
                .add_plugins((world::WorldPlugin, QuestPlugin));
            app.world_mut().resource_mut::<Record>().chapter = chapter;
        })
    }

    fn open(class: ClassId, level: u32, seed: u64, lay: impl FnOnce(&mut App)) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<GameState>()
            .init_state::<Page>()
            .init_resource::<ActiveChapter>()
            .init_resource::<Intent>()
            .init_resource::<Journey>()
            .init_resource::<Speech>()
            .init_resource::<Settings>()
            .init_resource::<world::ViewRig>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                STEP,
            )))
            .add_plugins((
                actor::ActorPlugin,
                CombatPlugin,
                FoePlugin,
                LootPlugin,
                HeroPlugin,
                record::plugin,
                wish::plugin,
                crate::door::plugin,
            ))
            .insert_resource(Record::new(class, level))
            .insert_resource(Dice::new(seed));
        lay(&mut app);
        // One after the other, in the same order every time: the same seed ends the same way.
        for (_, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        let has_land = app.is_plugin_added::<world::WorldPlugin>();
        let mut arena = Self {
            app,
            hero: Entity::PLACEHOLDER,
            hurts: Vec::new(),
            reader: default(),
            time: 0.0,
            has_land,
        };
        arena.find_hero();
        arena
    }

    /// A fall or a journey brings the hero into the world anew; another chapter has to
    /// arrive before.
    fn find_hero(&mut self) {
        for _ in 0..LOADING {
            let world = self.app.world_mut();
            if world.get::<Hero>(self.hero).is_some() {
                return;
            }
            let mut heroes = world.query_filtered::<Entity, With<Hero>>();
            match heroes.single(world) {
                Ok(hero) => self.hero = hero,
                Err(_) => self.app.update(),
            }
        }
        panic!("no hero has come into the world");
    }

    /// The land is built beside the game, as fast as the machine can. Here the game waits
    /// for it, so that it arrives after the same step every time.
    fn await_land(&self) {
        let ground = self.app.world().resource::<Ground>();
        let at = self.at(self.hero);
        let mut around =
            (-1..=1).flat_map(|x| (-1..=1).map(move |z| Vec2::new(x as f32, z as f32)));
        if !around.all(|way| ground.there(at + way * SQUARE)) {
            // What was asked for before is done before.
            block_on(AsyncComputeTaskPool::get().spawn(async {}));
        }
    }

    /// Puts the hero somewhere and waits until the land around is built.
    pub fn put(&mut self, at: Vec2) {
        let place = self.app.world().resource::<Ground>().place(at);
        self.change::<Transform>(self.hero, |own| own.translation = place);
        let near = [-20.0, 0.0, 20.0];
        let there = |arena: &Self| {
            let ground = arena.app.world().resource::<Ground>();
            let mut spots = near
                .iter()
                .flat_map(|x| near.map(|z| at + Vec2::new(*x, z)));
            spots.all(|spot| ground.there(spot))
        };
        for _ in 0..2000 {
            if there(self) {
                break;
            }
            self.step();
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(there(self), "the land around {at} is not built");
        let place = self.app.world().resource::<Ground>().place(at);
        self.change::<Transform>(self.hero, |own| own.translation = place);
    }

    pub fn step(&mut self) {
        self.app.update();
        self.time += STEP;
        self.find_hero();
        if self.has_land {
            self.await_land();
        }
        let hurts = self.app.world().resource::<Messages<Hurt>>();
        for hurt in self.reader.read(hurts) {
            self.hurts.push((self.time, *hurt));
        }
    }

    pub fn intent(&mut self) -> Mut<'_, Intent> {
        self.app.world_mut().resource_mut::<Intent>()
    }

    pub fn at(&self, body: Entity) -> Vec2 {
        self.get::<Transform>(body).translation.xz()
    }

    pub fn get<T: Component>(&self, body: Entity) -> &T {
        self.app.world().get::<T>(body).expect("the component")
    }

    pub fn change<T: Component<Mutability = bevy::ecs::component::Mutable>>(
        &mut self,
        body: Entity,
        change: impl FnOnce(&mut T),
    ) {
        let mut entity = self.app.world_mut().entity_mut(body);
        change(&mut entity.get_mut::<T>().expect("the component"));
    }
}

/// What only trials do with the field.
#[cfg(test)]
mod staging {
    use super::*;
    use crate::actor::{Act, Body};
    use crate::combat::Vitals;
    use bevy::ecs::system::RunSystemOnce;

    impl Arena {
        /// Waits until the hero has got up from their knees.
        pub fn get_up(&mut self) {
            for _ in 0..240 {
                if !self.get::<Act>(self.hero).busy() {
                    return;
                }
                self.step();
            }
            panic!("the hero does not get up");
        }

        /// Puts an enemy on the field.
        pub fn foe(&mut self, id: &str, at: Vec2, level: u32) -> Entity {
            let id = id.to_string();
            self.app
                .world_mut()
                .run_system_once_with(
                    move |In(at): In<Vec2>,
                          mut commands: Commands,
                          mut dice: ResMut<Dice>,
                          ground: Res<Ground>| {
                        let facing = (-at).x.atan2((-at).y);
                        let place = foe::Place {
                            at,
                            level,
                            pack: 1,
                            facing,
                            rank: foe::Rank::Common,
                        };
                        foe::spawn(&mut commands, &mut dice, &ground, &id, place)
                    },
                    at,
                )
                .expect("the enemy stands")
        }

        /// Everybody of whom that is true falls at one blow of the hero.
        pub fn strike_down(&mut self, who: impl Fn(&foe::Foe) -> bool) {
            let hero = self.hero;
            let world = self.app.world_mut();
            let mut foes = world.query::<(Entity, &foe::Foe)>();
            let fallen: Vec<Entity> = foes
                .iter(world)
                .filter(|(_, foe)| who(foe))
                .map(|(entity, _)| entity)
                .collect();
            for to in fallen {
                world.write_message(crate::combat::Blow {
                    by: Some(hero),
                    to,
                    damage: 1e9,
                    kind: default(),
                    crit: false,
                    push: Vec2::ZERO,
                    shake: 0.0,
                    gift: default(),
                    source: default(),
                });
            }
            self.run(0.1);
        }

        pub fn run(&mut self, seconds: f32) {
            for _ in 0..(seconds / STEP).round() as usize {
                self.step();
            }
        }

        /// Sees and wants nothing any more: a target.
        pub fn numb(&mut self, body: Entity) {
            self.app.world_mut().entity_mut(body).remove::<foe::Mind>();
            self.change::<Body>(body, |body| body.wish = Vec2::ZERO);
        }

        pub fn life(&self, body: Entity) -> f32 {
            self.get::<Vitals>(body).life
        }

        /// How often someone has been struck, drains not counted.
        pub fn struck(&self, body: Entity) -> usize {
            self.hurts
                .iter()
                .filter(|(_, hurt)| hurt.to == body && !hurt.drain)
                .count()
        }
    }
}
