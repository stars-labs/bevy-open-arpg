//! The rules without the picture: a flat field, a hero, some enemies, a fixed step.
//! Trials and the balance runs are played here.

use crate::actor::{self, Body};
use crate::chapter::ActiveChapter;
use crate::combat::{CombatPlugin, Hurt, Vitals};
use crate::dice::Dice;
use crate::foe::{self, FoePlugin};
use crate::hero::{Choice, ClassId, Hero, HeroPlugin};
use crate::input::Intent;
use crate::world::{self, Ground};
use crate::{GameState, Page};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

pub const STEP: f32 = 1.0 / 60.0;

pub struct Arena {
    pub app: App,
    pub hero: Entity,
    /// Everything that has hurt somebody since the last look, with the time.
    pub hurts: Vec<(f32, Hurt)>,
    reader: bevy::ecs::message::MessageCursor<Hurt>,
    pub time: f32,
}

impl Arena {
    pub fn new(class: ClassId, level: u32, ground: Ground, seed: u64) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<GameState>()
            .init_state::<Page>()
            .init_resource::<ActiveChapter>()
            .init_resource::<Intent>()
            .init_resource::<world::ViewRig>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                STEP,
            )))
            .add_plugins((actor::ActorPlugin, CombatPlugin, FoePlugin, HeroPlugin))
            .insert_resource(Choice { class, level })
            .insert_resource(Dice::new(seed));
        world::bare(&mut app, ground);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        let world = app.world_mut();
        world.resource_mut::<foe::Packs>().dismiss();
        let mut heroes = world.query_filtered::<(Entity, &mut Transform), With<Hero>>();
        let (hero, mut place) = heroes.single_mut(world).expect("a hero");
        place.translation = Vec3::ZERO;
        Self {
            app,
            hero,
            hurts: Vec::new(),
            reader: default(),
            time: 0.0,
        }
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
                    };
                    foe::spawn(&mut commands, &mut dice, &ground, &id, place)
                },
                at,
            )
            .expect("the enemy stands")
    }

    pub fn step(&mut self) {
        self.app.update();
        self.time += STEP;
        let hurts = self.app.world().resource::<Messages<Hurt>>();
        for hurt in self.reader.read(hurts) {
            self.hurts.push((self.time, *hurt));
        }
    }

    pub fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / STEP).round() as usize {
            self.step();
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
