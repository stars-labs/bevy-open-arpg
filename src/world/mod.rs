//! The world: ground, buildings, light and air, and what of it stands in the way.
//!
//! `land` says what is where, `chunk` turns a square of it into meshes and into
//! the cells of `ground`, and this module keeps the squares around the hero.

mod chunk;
mod cover;
mod fire;
mod forms;
mod ground;
mod kit;
mod land;
mod map;
mod material;
mod mood;
mod road;
mod sites;
mod view;
mod wild;

#[cfg(test)]
pub use chunk::on_foot;
pub use fire::{Burning, FireMaterial};
#[cfg(test)]
pub use ground::LOW;
pub use ground::{Ground, STEP, TALL, Trail, way_to};
pub use map::{Map, Pack};
pub use material::{KitMaterial, WorldMaterials};
pub use mood::Mood;
pub use sites::{Site, plans};
pub use view::{ViewRig, follow_hero, from_screen, lens};

use crate::GameState;
use crate::actor::Body;
use crate::chapter::ChapterId;
use crate::door::Bound;
use crate::hero::Hero;
use crate::record::Record;
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use chunk::Built;
use forms::{Form, Forms};
use ground::{CHUNK, chunk_of};
use kit::Kit;
use land::Land;
use std::sync::{Arc, OnceLock};

/// Squares kept on every side of the one the hero is in.
const AROUND: i32 = 1;

/// The world is there from here on; whoever puts something on the ground on
/// entering the game runs after it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorldBuilt;

/// The mood of this frame is known from here on.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MoodSet;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KitRules>()
            .init_resource::<Ground>()
            .init_resource::<Trail>()
            .init_resource::<ViewRig>()
            .add_message::<Reached>()
            .add_systems(OnEnter(GameState::Loading), survey)
            .add_systems(OnEnter(GameState::Playing), enter.in_set(WorldBuilt))
            .add_systems(OnExit(GameState::Playing), leave)
            .add_systems(OnEnter(GameState::Menu), leave)
            .add_systems(
                Update,
                (
                    stream.run_if(resource_exists::<Realm>),
                    (reach_sites, refresh_trail).run_if(in_state(GameState::Playing)),
                )
                    .chain(),
            );
    }
}

/// Only the rules of a given ground, without a land around it.
#[cfg(any(test, feature = "harness"))]
pub fn bare(app: &mut App, ground: Ground) {
    app.insert_resource(ground)
        .init_resource::<Trail>()
        .add_message::<Reached>()
        .add_systems(Update, refresh_trail);
}

/// Everything that needs a graphics card.
pub struct WorldRenderPlugin;

impl Plugin for WorldRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<material::GroundMaterial>::default(),
            MaterialPlugin::<material::KitMaterial>::default(),
            MaterialPlugin::<FireMaterial>::default(),
        ))
        .init_asset::<Forms>()
        .init_asset_loader::<forms::FormsLoader>()
        .add_systems(
            Startup,
            (
                material::load_surfaces,
                load_kit,
                fire::set_up_fires,
                mood::hang_lantern,
                moon,
            ),
        )
        .add_systems(
            Update,
            (
                material::stack_surfaces.run_if(resource_exists::<material::Stacking>),
                hand_on.run_if(resource_exists::<KitMeshes>),
                fire::flicker,
            ),
        )
        .init_resource::<Mood>()
        .init_resource::<mood::Moods>()
        .add_systems(
            OnEnter(GameState::Playing),
            |mut moods: ResMut<mood::Moods>| {
                moods.jump();
            },
        )
        .add_systems(
            PostUpdate,
            (
                cover::give_way.after(follow_hero),
                mood::set_mood.after(follow_hero),
            )
                .in_set(MoodSet),
        )
        .add_systems(
            PostUpdate,
            view::await_hero
                .before(TransformSystems::Propagate)
                .run_if(in_state(GameState::Loading).and_then(resource_exists::<Realm>)),
        );
    }
}

#[derive(Resource)]
pub struct KitRules(Arc<Kit>);

impl Default for KitRules {
    fn default() -> Self {
        Self(kit().clone())
    }
}

impl KitRules {
    /// How far a piece reaches up from its origin.
    pub fn height(&self, piece: &str) -> f32 {
        self.0.piece(self.0.index(piece)).height
    }
}

fn kit() -> &'static Arc<Kit> {
    static KIT: OnceLock<Arc<Kit>> = OnceLock::new();
    KIT.get_or_init(|| Arc::new(Kit::load()))
}

/// The hand-made part of a chapter.
pub fn place(chapter: ChapterId) -> &'static Map {
    static RELIQUARY: OnceLock<Map> = OnceLock::new();
    static BASTION: OnceLock<Map> = OnceLock::new();
    match chapter {
        ChapterId::AshenReliquary => RELIQUARY.get_or_init(|| Map::load("reliquary")),
        ChapterId::HollowBastion => BASTION.get_or_init(|| Map::load("bastion")),
    }
}

/// The ground of a rectangle at once, with all that stands there and every door open.
#[cfg(any(test, feature = "harness"))]
pub fn ground_of(chapter: ChapterId, low: Vec2, high: Vec2) -> Ground {
    let land = Land::new(kit().clone(), place(chapter), seed_of(chapter));
    let small = vec![None; land.kit.len()];
    let (first, last) = (chunk_of(low), chunk_of(high));
    let mut ground = Ground::default();
    for y in first.y..=last.y {
        for x in first.x..=last.x {
            let chunk = IVec2::new(x, y);
            ground.insert(chunk, chunk::build(&land, &small, chunk).ground);
        }
    }
    ground
}

/// What the wilderness of a chapter grows from.
fn seed_of(chapter: ChapterId) -> u32 {
    match chapter {
        ChapterId::AshenReliquary => 0x0A5E,
        ChapterId::HollowBastion => 0x4011,
    }
}

/// A place of the wilderness to which a road leads out of the hand-made one.
#[derive(Clone, Copy)]
pub struct Outpost {
    /// The anchor at which the road begins; orders and errands know the place by it.
    pub name: &'static str,
    pub exit: Vec2,
    pub site: Site,
}

pub fn outposts(chapter: ChapterId) -> impl Iterator<Item = Outpost> {
    let map = place(chapter);
    map.exits().filter_map(move |(name, exit)| {
        let site = land::beyond(seed_of(chapter), map, exit)?;
        Some(Outpost {
            name,
            exit: exit.at(),
            site,
        })
    })
}

/// Drawn forms of the kit's pieces, in the order of `Kit`.
#[derive(Resource)]
pub struct KitMeshes {
    meshes: Vec<Handle<Mesh>>,
    /// The file they come from, and how many have been taken out of it.
    file: Handle<Forms>,
    done: usize,
    /// What lies around in such numbers that it is drawn together.
    small: Arc<Vec<Option<Form>>>,
}

impl KitMeshes {
    /// The form of a piece by its name, for what is carried around.
    pub fn form(&self, rules: &KitRules, piece: &str) -> Handle<Mesh> {
        self.meshes[rules.0.index(piece) as usize].clone()
    }
}

fn load_kit(
    mut commands: Commands,
    server: Res<AssetServer>,
    rules: Res<KitRules>,
    meshes: Res<Assets<Mesh>>,
) {
    let count = rules.0.len();
    commands.insert_resource(KitMeshes {
        meshes: (0..count).map(|_| meshes.reserve_handle()).collect(),
        file: server.load("models/kit.forms"),
        done: 0,
        small: Arc::new(vec![None; count]),
    });
}

/// Bytes of forms that go to the graphics card in one frame: with all of them at once the
/// picture would stand still.
const HELPING: usize = 1_000_000;

/// Hands the forms on, some in every frame, once their file has arrived.
fn hand_on(
    mut drawn: ResMut<KitMeshes>,
    rules: Res<KitRules>,
    mut files: ResMut<Assets<Forms>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(file) = files.get(&drawn.file) else {
        return;
    };
    let mut handed = 0;
    while drawn.done < drawn.meshes.len() && handed < HELPING {
        let i = drawn.done;
        let form = file.read(i);
        handed += file.size(i);
        let piece = rules.0.piece(i as u16);
        let burns = piece.fire.is_some() || piece.flames.is_some();
        if piece.plan.is_none() && !burns && piece.height < 1.3 {
            Arc::make_mut(&mut drawn.small)[i] = Some(form.clone());
        }
        let slot = meshes.insert(&drawn.meshes[i], form.mesh());
        slot.expect("a place for the form");
        drawn.done += 1;
    }
    if drawn.done == drawn.meshes.len() {
        files.remove(&drawn.file);
    }
}

/// Share of the world's surfaces and forms and of the land around the hero that is there; 1
/// when it can be entered.
pub fn loaded(
    stacking: Option<&material::Stacking>,
    drawn: Option<&KitMeshes>,
    realm: Option<&Realm>,
) -> f32 {
    let surfaces = stacking.map_or(1.0, |stacking| stacking.share());
    let forms = drawn.map_or(1.0, |drawn| drawn.done as f32 / drawn.meshes.len() as f32);
    let squares = realm.map_or(0.0, |realm| {
        realm.roots.len() as f32 / around(IVec2::ZERO).count() as f32
    });
    surfaces * 0.4 + forms * 0.3 + squares * 0.3
}

pub use material::Stacking;

/// The land of the running chapter and the squares of it that are there.
#[derive(Resource)]
pub struct Realm {
    land: Arc<Land>,
    /// Where the hero comes into it.
    arrival: Vec2,
    roots: HashMap<IVec2, Entity>,
    coming: HashMap<IVec2, Task<Built>>,
    /// Squares whose place has been reached.
    known: HashSet<IVec2>,
}

/// The hero comes near a place of the wilderness for the first time.
#[derive(Message, Clone, Copy, Debug)]
pub struct Reached(pub Site);

/// Metres from which those who wait at a place are there.
pub const NEAR: f32 = 34.0;

fn reach_sites(
    realm: Option<ResMut<Realm>>,
    ground: Res<Ground>,
    hero: Query<&Transform, With<Hero>>,
    mut reached: MessageWriter<Reached>,
) {
    let (Some(mut realm), Ok(hero)) = (realm, hero.single()) else {
        return;
    };
    for site in realm.land.sites_near(hero.translation.xz(), NEAR) {
        if ground.there(site.at) && realm.known.insert(site.square) {
            reached.write(Reached(site));
        }
    }
}

/// The nearest place of the wilderness that was built after this plan.
#[cfg(any(test, feature = "harness"))]
pub fn find_site(world: &World, plan: &str, from: Vec2) -> Option<Site> {
    let land = &world.get_resource::<Realm>()?.land;
    let mut sites = land.sites_near(from, 600.0);
    sites.retain(|site| site.plan.name == plan);
    sites
        .into_iter()
        .min_by(|a, b| a.at.distance(from).total_cmp(&b.at.distance(from)))
}

/// Whether every square of the land that was begun is built.
#[cfg(any(test, feature = "harness"))]
pub fn is_built(world: &World) -> bool {
    let realm = world.get_resource::<Realm>();
    realm.is_none_or(|realm| realm.coming.values().all(Task::is_finished))
}

/// The roads that begin within some metres: the points each leads through, and the place at
/// its end.
#[cfg(feature = "harness")]
pub fn roads_from(world: &World, from: Vec2, reach: f32) -> Vec<(Vec<Vec2>, Site)> {
    let Some(realm) = world.get_resource::<Realm>() else {
        return Vec::new();
    };
    let land = &realm.land;
    let survey = land.survey(from - reach, from + reach);
    let ways = survey.roads.iter().flat_map(|road| {
        let there: Vec<Vec2> = road.way().collect();
        let back = there.iter().rev().copied().collect();
        [there, back]
    });
    ways.filter(|way| way[0].distance(from) < reach)
        .filter_map(|way| {
            let end = *way.last()?;
            let near = land.sites_near(end, 16.0).into_iter();
            let site = near.min_by(|a, b| a.at.distance(end).total_cmp(&b.at.distance(end)))?;
            Some((way, site))
        })
        .collect()
}

/// A square of the world; everything drawn there hangs on it.
#[derive(Component)]
pub struct Chunk;

/// What it takes to draw a square; absent when nothing is drawn.
#[derive(bevy::ecs::system::SystemParam)]
struct Drawing<'w> {
    kit: Res<'w, KitRules>,
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    drawn: Option<Res<'w, KitMeshes>>,
    materials: Option<Res<'w, WorldMaterials>>,
    fires: Option<Res<'w, fire::Fires>>,
}

impl Drawing<'_> {
    /// The forms of what is drawn together, once all have arrived.
    fn small(&self) -> Option<Arc<Vec<Option<Form>>>> {
        match &self.drawn {
            None => Some(Arc::new(vec![None; self.kit.0.len()])),
            Some(drawn) => (drawn.done == drawn.meshes.len()).then(|| drawn.small.clone()),
        }
    }
}

impl Realm {
    /// The bare land of the hero's chapter.
    fn of(record: &Record, kit: &KitRules) -> Self {
        let (map, seed) = (place(record.chapter), seed_of(record.chapter));
        Self {
            land: Arc::new(Land::new(kit.0.clone(), map, seed)),
            arrival: record.journey.rest(map).0,
            roots: HashMap::default(),
            coming: HashMap::default(),
            known: HashSet::default(),
        }
    }
}

/// Lays out the land of the chapter that comes next. Its squares are put up one by one behind
/// the painting, while the last files arrive.
fn survey(mut commands: Commands, bound: Res<Bound>, record: Res<Record>, kit: Res<KitRules>) {
    if *bound == Bound::Chapter {
        commands.insert_resource(Realm::of(&record, &kit));
    }
}

/// Around whoever rises or travels the land stands at once; from outside they find it there.
fn enter(
    mut commands: Commands,
    realm: Option<Res<Realm>>,
    record: Res<Record>,
    mut ground: ResMut<Ground>,
    mut rig: ResMut<ViewRig>,
    mut drawing: Drawing,
) {
    rig.jump();
    if realm.is_some() {
        return;
    }
    let mut realm = Realm::of(&record, &drawing.kit);
    let small = drawing.small().expect("the forms are there");
    let wanted: Vec<IVec2> = around(chunk_of(realm.arrival)).collect();
    let built = AsyncComputeTaskPool::get().scope(|scope| {
        for chunk in &wanted {
            let (land, small) = (&realm.land, &small);
            scope.spawn(async move { chunk::build(land, small, *chunk) });
        }
    });
    for (chunk, built) in wanted.into_iter().zip(built) {
        let root = put_up(&mut commands, &mut ground, &mut drawing, chunk, built);
        realm.roots.insert(chunk, root);
    }
    commands.insert_resource(realm);
}

fn leave(mut commands: Commands, realm: Option<Res<Realm>>, mut ground: ResMut<Ground>) {
    let Some(realm) = realm else { return };
    for root in realm.roots.values() {
        commands.entity(*root).despawn();
    }
    ground.clear();
    commands.remove_resource::<Realm>();
}

fn around(middle: IVec2) -> impl Iterator<Item = IVec2> {
    (-AROUND..=AROUND).flat_map(move |y| (-AROUND..=AROUND).map(move |x| middle + IVec2::new(x, y)))
}

/// Builds what comes near and drops what is left behind.
fn stream(
    mut commands: Commands,
    mut realm: ResMut<Realm>,
    hero: Query<&Transform, With<Hero>>,
    mut ground: ResMut<Ground>,
    mut drawing: Drawing,
) {
    let Some(small) = drawing.small() else {
        return;
    };
    let realm = &mut *realm;
    let at = hero
        .single()
        .map_or(realm.arrival, |hero| hero.translation.xz());
    let middle = chunk_of(at);
    // One square a frame is put up, and one is begun: in a browser all of it happens between two
    // pictures. The hero never waits for the one they stand on.
    let ready = if realm.roots.contains_key(&middle) {
        let mut coming = realm.coming.iter_mut();
        coming.find_map(|(chunk, task)| Some((*chunk, block_on(poll_once(task))?)))
    } else {
        Some((middle, chunk::build(&realm.land, &small, middle)))
    };
    if let Some((chunk, built)) = ready {
        realm.coming.remove(&chunk);
        let root = put_up(&mut commands, &mut ground, &mut drawing, chunk, built);
        realm.roots.insert(chunk, root);
    }
    let known = |chunk: &IVec2| realm.roots.contains_key(chunk) || realm.coming.contains_key(chunk);
    if let Some(next) = around(middle).find(|chunk| !known(chunk)) {
        let land = realm.land.clone();
        let task = async move { chunk::build(&land, &small, next) };
        realm
            .coming
            .insert(next, AsyncComputeTaskPool::get().spawn(task));
    }
    // Half a square of patience keeps a hero at the border from building in turns.
    let far = |chunk: &IVec2| {
        let gap = ((chunk.as_vec2() + 0.5) * CHUNK - at).abs().max_element();
        gap > (AROUND as f32 + 1.0) * CHUNK + CHUNK * 0.5
    };
    realm.coming.retain(|chunk, _| !far(chunk));
    realm.roots.retain(|chunk, root| {
        let keep = !far(chunk);
        if !keep {
            commands.entity(*root).despawn();
            ground.remove(*chunk);
        }
        keep
    });
}

/// What was put so high above the ground stands on something else.
const HANGS: f32 = 0.35;

fn put_up(
    commands: &mut Commands,
    ground: &mut Ground,
    drawing: &mut Drawing,
    chunk: IVec2,
    built: Built,
) -> Entity {
    ground.insert(chunk, built.ground);
    let corner = chunk.as_vec2() * CHUNK;
    let root = commands
        .spawn((
            Chunk,
            Name::new(format!("Chunk {chunk}")),
            Transform::from_xyz(corner.x, 0.0, corner.y),
            Visibility::default(),
        ))
        .id();
    let (Some(meshes), Some(drawn), Some(materials), Some(fires)) = (
        drawing.meshes.as_mut(),
        &drawing.drawn,
        &drawing.materials,
        &drawing.fires,
    ) else {
        return root;
    };
    commands.entity(root).with_children(|children| {
        children.spawn((
            Mesh3d(meshes.add(built.surface)),
            MeshMaterial3d(materials.ground.clone()),
            Name::new("Ground"),
        ));
        for mesh in built.small {
            children.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(materials.kit.clone()),
                bevy::light::NotShadowCaster,
            ));
        }
        for standing in built.standing {
            let phase = standing.place.translation.x * 3.7 + standing.place.translation.z * 5.1;
            let rule = drawing.kit.0.piece(standing.piece);
            let mut whole = children.spawn((
                Mesh3d(drawn.meshes[standing.piece as usize].clone()),
                MeshMaterial3d(materials.kit.clone()),
                standing.place,
                cover::Cover::new(
                    rule.gives,
                    rule.wide,
                    standing.lift > HANGS,
                    fire::room(rule),
                ),
            ));
            whole.with_children(|piece| {
                fires.light(piece, &drawing.kit.0, standing.piece, phase);
                if let Some(flames) = rule.flames {
                    piece.spawn((
                        Mesh3d(drawn.meshes[flames as usize].clone()),
                        MeshMaterial3d(materials.kit.clone()),
                        bevy::light::NotShadowCaster,
                        cover::Aflame::Candles.burn(),
                        Burning,
                    ));
                }
            });
        }
    });
    root
}

fn refresh_trail(
    time: Res<Time>,
    mut wait: Local<f32>,
    ground: Res<Ground>,
    mut trail: ResMut<Trail>,
    hero: Query<(&Transform, &Body), With<Hero>>,
) {
    *wait -= time.delta_secs();
    let Ok((hero, body)) = hero.single() else {
        return;
    };
    // It starts from the ground, not from the air above the stones.
    if body.lift > 0.0 {
        return;
    }
    let at = hero.translation.xz();
    // Whoever is suddenly somewhere else does not wait for it.
    if *wait <= 0.0 || trail.target().distance(at) > 5.0 {
        *wait = 0.2;
        trail.refresh(&ground, at);
    }
}

/// The moon: here only its shadows; its light is in `assets/shaders/world.wgsl`.
fn moon(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            contact_shadows_enabled: true,
            #[cfg(feature = "native")]
            soft_shadow_size: Some(1.6),
            ..default()
        },
        bevy::light::CascadeShadowConfigBuilder {
            num_cascades: 2,
            minimum_distance: 4.0,
            first_cascade_far_bound: 24.0,
            maximum_distance: 46.0,
            ..default()
        }
        .build(),
        Transform::from_translation(mood::MOON).looking_at(Vec3::ZERO, Vec3::Y),
        Name::new("Moon"),
    ));
}
