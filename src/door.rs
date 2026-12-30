//! The way in: nothing is shown before everything that it needs has arrived, and a
//! chapter not before its first picture stands whole.

use crate::GameState;
use crate::actor::{Looks, Rig, Wardrobe};
use crate::chapter::{ActiveChapter, ChapterId};
use crate::foe::{FoeKind, Role, foe_kind, kinds};
use crate::hero::{ClassId, companions};
use crate::quest::{Thing, person, tale};
use crate::record::Record;
use crate::world;
use bevy::asset::UntypedAssetId;
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp, RenderSystems};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Where the program goes once everything is there.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bound {
    #[default]
    Title,
    /// Into the chapter of the record, with its hero.
    Chapter,
}

impl Bound {
    pub fn enter_chapter(&mut self, state: &mut NextState<GameState>) {
        *self = Self::Chapter;
        state.set(GameState::Loading);
    }
}

/// For a run that is led from outside.
pub fn enter_chapter(world: &mut World) {
    world.resource_scope(|world, mut bound: Mut<Bound>| {
        bound.enter_chapter(&mut world.resource_mut());
    });
}

/// What has to arrive before the title is shown, and before any chapter begins.
#[derive(Resource, Default)]
pub struct Needed {
    pub title: Vec<UntypedHandle>,
    pub chapter: Vec<UntypedHandle>,
}

/// Share of it that is there, 0 to 1, and whether something of it cannot be read.
#[derive(Resource, Default)]
pub struct Arrived {
    pub share: f32,
    pub failed: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Bound>()
        .init_resource::<Needed>()
        .init_resource::<Arrived>()
        .add_systems(
            OnEnter(GameState::Loading),
            (open_chapter, send_for_cast).chain(),
        )
        .add_systems(Update, arrive.run_if(in_state(GameState::Loading)));
}

/// The chapter of the record begins. Nobody else changes the running one: until here the
/// things of the old chapter still stand around and are looked for on its map.
pub fn open_chapter(bound: Res<Bound>, record: Res<Record>, mut chapter: ResMut<ActiveChapter>) {
    if *bound == Bound::Chapter {
        chapter.0 = record.chapter;
    }
}

/// The figures of everybody who can appear in a chapter.
pub fn cast(chapter: ChapterId, class: ClassId) -> HashSet<&'static str> {
    let place = world::place(chapter);
    // Thieves walk about in every chapter.
    let thieves = kinds().iter().filter(|(_, kind)| kind.role == Role::Thief);
    let mut foes: Vec<&str> = thieves.map(|(id, _)| id.as_str()).collect();
    let mut all = HashSet::from_iter([class.class().figure]);
    if class == ClassId::Soulbinder {
        all.extend(companions());
    }
    for pack in &place.packs {
        foes.extend(pack.members().iter().map(String::as_str));
    }
    for (members, _) in world::plans().iter().filter_map(|plan| plan.pack(chapter)) {
        foes.extend(members.iter().map(String::as_str));
    }
    for placing in &tale(chapter).things {
        match &placing.what {
            Thing::Folk(id) => all.extend(person(id).map(|person| person.figure)),
            Thing::Altar { boss, .. } => foes.push(boss),
            Thing::Rift { call } | Thing::Font { call } => {
                foes.extend(call.iter().map(String::as_str))
            }
            _ => {}
        }
    }
    // Who is there may call others.
    let mut known = HashSet::new();
    while let Some(id) = foes.pop() {
        let (id, kind): (_, &FoeKind) = foe_kind(id);
        if known.insert(id) {
            all.insert(kind.figure);
            foes.extend(kind.helper);
            foes.extend(
                kind.turns
                    .iter()
                    .flat_map(|turn| &turn.call)
                    .map(|id| &**id),
            );
        }
    }
    all
}

/// Sends for everybody of the chapter ahead, and lets the others go.
fn send_for_cast(
    bound: Res<Bound>,
    chapter: Res<ActiveChapter>,
    record: Res<Record>,
    server: Option<Res<AssetServer>>,
    wardrobe: Option<ResMut<Wardrobe>>,
    mut arrived: ResMut<Arrived>,
) {
    *arrived = Arrived::default();
    if let (Bound::Chapter, Some(server), Some(mut wardrobe)) = (*bound, server, wardrobe) {
        wardrobe.make_ready(&server, &cast(chapter.0, record.class));
    }
}

/// Opens once everything is there. A file that cannot be read has been complained about
/// by the engine and holds nobody up.
fn arrive(
    bound: Res<Bound>,
    needed: Res<Needed>,
    server: Option<Res<AssetServer>>,
    wardrobe: Option<Res<Wardrobe>>,
    stacking: Option<Res<world::Stacking>>,
    drawn: Option<Res<world::KitMeshes>>,
    realm: Option<Res<world::Realm>>,
    mut arrived: ResMut<Arrived>,
    mut next: ResMut<NextState<GameState>>,
) {
    let mut failed = false;
    let mut share = |ids: &mut dyn Iterator<Item = UntypedAssetId>| {
        let Some(server) = &server else { return 1.0 };
        let (mut there, mut all) = (0, 0);
        for id in ids {
            let state = server.recursive_dependency_load_state(id);
            failed |= state.is_failed();
            there += usize::from(state.is_loaded() || state.is_failed());
            all += 1;
        }
        if all == 0 {
            1.0
        } else {
            there as f32 / all as f32
        }
    };
    arrived.share = match *bound {
        Bound::Title => share(&mut needed.title.iter().map(|one| one.id())),
        Bound::Chapter => {
            let files = share(&mut needed.chapter.iter().map(|one| one.id()));
            let cast = wardrobe.map_or(1.0, |wardrobe| share(&mut wardrobe.sent_for()));
            let land = world::loaded(stacking.as_deref(), drawn.as_deref(), realm.as_deref());
            // By what they weigh: a figure is eight times a sound.
            land * 0.40 + cast * 0.45 + files * 0.15
        }
    };
    arrived.failed = failed;
    if arrived.share > 0.9999 {
        next.set(match *bound {
            Bound::Title => GameState::Menu,
            Bound::Chapter => GameState::Playing,
        });
    }
}

/// Hangs before the title and before a chapter until the first picture stands whole:
/// everybody has a figure, and the graphics card knows every shader that is wanted.
#[derive(Resource, Default)]
pub struct Curtain {
    calm: u32,
    age: f32,
}

/// Pictures in a row that lack nothing, and seconds after which it goes up all the same.
const CALM: u32 = 4;
const PATIENCE: f32 = 20.0;

/// Shaders that are still being made ready, counted where the pictures are drawn.
#[derive(Resource, Clone, Default)]
struct Unready(Arc<AtomicUsize>);

/// Only where something is drawn.
pub struct CurtainPlugin;

impl Plugin for CurtainPlugin {
    fn build(&self, app: &mut App) {
        let hang = |mut commands: Commands| commands.insert_resource(Curtain::default());
        app.init_resource::<Unready>()
            .add_systems(OnEnter(GameState::Menu), hang)
            .add_systems(OnEnter(GameState::Playing), hang)
            .add_systems(OnEnter(GameState::Loading), |mut commands: Commands| {
                commands.remove_resource::<Curtain>();
            })
            .add_systems(Update, raise.run_if(resource_exists::<Curtain>));
    }

    fn finish(&self, app: &mut App) {
        let unready = app.world().resource::<Unready>().clone();
        app.sub_app_mut(RenderApp)
            .insert_resource(unready)
            .add_systems(Render, count_unready.after(RenderSystems::Render));
    }
}

fn count_unready(shaders: Res<PipelineCache>, unready: Res<Unready>) {
    let waiting = shaders.waiting_pipelines().count();
    unready.0.store(waiting, Ordering::Relaxed);
}

fn raise(
    mut commands: Commands,
    time: Res<Time<Real>>,
    unready: Res<Unready>,
    bare: Query<(), (With<Looks>, Without<Rig>)>,
    mut curtain: ResMut<Curtain>,
) {
    curtain.age += time.delta_secs();
    let whole = bare.is_empty() && unready.0.load(Ordering::Relaxed) == 0;
    curtain.calm = if whole { curtain.calm + 1 } else { 0 };
    if curtain.calm >= CALM || curtain.age > PATIENCE {
        commands.remove_resource::<Curtain>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Arena;

    #[test]
    fn everybody_has_a_chapter_to_appear_in() {
        let both: HashSet<&str> = ChapterId::ALL
            .into_iter()
            .flat_map(|chapter| cast(chapter, ClassId::Soulbinder))
            .collect();
        for (id, kind) in kinds() {
            assert!(both.contains(kind.figure), "{id} appears nowhere");
        }
    }

    #[test]
    fn the_land_comes_square_by_square_and_stands_when_the_door_opens() {
        let squares = |arena: &mut Arena| {
            let world = arena.app.world_mut();
            world.query::<&world::Chunk>().iter(world).count()
        };
        let mut arena = Arena::on_map(ClassId::Warden, 5, ChapterId::ALL[0], 3);
        arena.app.world_mut().resource_mut::<Record>().chapter = ChapterId::ALL[1];
        enter_chapter(arena.app.world_mut());
        arena.app.update();
        let mut there = squares(&mut arena);
        assert!(there <= 1, "{there} squares at once");
        while *arena.app.world().resource::<State<GameState>>() == GameState::Loading {
            arena.await_land();
            arena.app.update();
            let now = squares(&mut arena);
            assert!(now <= there + 1, "{} squares in one frame", now - there);
            there = now;
        }
        assert_eq!(there, 9);
    }

    #[test]
    fn heroes_and_their_companions_are_expected() {
        for class in ClassId::ALL {
            let cast = cast(ChapterId::default(), class);
            assert!(cast.contains(class.class().figure));
            assert_eq!(cast.contains("spirit"), class == ClassId::Soulbinder);
        }
    }
}
