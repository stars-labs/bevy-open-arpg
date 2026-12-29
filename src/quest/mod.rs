//! The way through a chapter: what has to be done, what has been done, who says what.

mod folk;
mod rift;
mod scene;
mod speech;
mod tale;
mod things;

pub use folk::{person, speaker};
pub use rift::{RiftNews, Torn};
pub use speech::{Speech, Spoken, Voice};
pub use tale::{Gift, Orders, Tale, Thing, Want, tale};
pub use things::{Awakened, Bar, Near, Usable, Used};

use crate::chapter::ActiveChapter;
use crate::combat::{BlowSet, Vitals};
use crate::foe::{self, Foe, Packs, Rank, Slain};
use crate::fx::FxSet;
use crate::hero::Hero;
use crate::record::{Record, WriteDown};
use crate::world::{Map, WorldBuilt, place};
use crate::{GameState, Page, running};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// The number of a boss that was woken, beyond those of the map's packs.
const BOSS_PACK: u32 = 500;

/// How far the hero has come in the running chapter.
#[derive(Resource, Clone, Debug, Default, Serialize, Deserialize)]
pub struct Journey {
    pub step: usize,
    pub seals: usize,
    cleared: Vec<String>,
    slain: Vec<String>,
    used: Vec<String>,
    /// Squares of the wilderness whose guards have fallen, and whose chest is empty.
    quiet: Vec<IVec2>,
    emptied: Vec<IVec2>,
    /// The anchor at which a fallen hero comes back.
    rest: Option<String>,
}

/// A step is done and the next one begins.
#[derive(Message, Clone, Copy, Debug)]
pub struct Advanced;

fn note(list: &mut Vec<String>, name: &str) {
    if !list.iter().any(|own| own == name) {
        list.push(name.to_string());
    }
}

impl Journey {
    pub fn has_cleared(&self, pack: &str) -> bool {
        self.cleared.iter().any(|own| own == pack)
    }

    pub fn has_slain(&self, boss: &str) -> bool {
        self.slain.iter().any(|own| own == boss)
    }

    pub fn has_used(&self, thing: &str) -> bool {
        self.used.iter().any(|own| own == thing)
    }

    /// Whether anything has been done in it yet.
    pub fn has_begun(&self) -> bool {
        self.step > 0 || self.rest.is_some() || !self.used.is_empty()
    }

    fn note_use(&mut self, thing: &str) {
        note(&mut self.used, thing);
    }

    /// Nobody guards that place of the wilderness any more.
    pub fn is_quiet(&self, square: IVec2) -> bool {
        self.quiet.contains(&square)
    }

    /// A boss that still stands has to be called again, a rift stays closed for good.
    pub fn leave_unfinished(&mut self, tale: &Tale) {
        for placing in &tale.things {
            if let Thing::Altar { boss, .. } = &placing.what
                && !self.has_slain(boss)
            {
                self.used.retain(|used| used != placing.at);
            }
        }
    }

    /// From now on the hero comes back here.
    pub fn settle(&mut self, anchor: &str) {
        self.rest = Some(anchor.to_string());
    }

    /// Where the hero comes into the world, and the way they look.
    pub fn rest(&self, map: &Map) -> (Vec2, Vec2) {
        let anchor = map.anchor(self.rest.as_deref().unwrap_or("spawn"));
        let ahead = (anchor.turn() * Vec3::Z).xz();
        if self.rest.is_none() {
            return (anchor.at(), ahead);
        }
        // A step aside: nobody stands in a well.
        (anchor.at() + ahead * 2.2, -ahead)
    }

    fn wants_to_talk(&self, tale: &Tale, who: &str) -> bool {
        let step = tale.steps.get(self.step);
        step.is_some_and(|step| step.want == Want::Talk(who.to_string()))
    }

    /// As if everything before a step had been done.
    #[cfg(feature = "harness")]
    pub fn at_step(tale: &Tale, step: usize) -> Self {
        let mut journey = Self { step, ..default() };
        for step in &tale.steps[..step.min(tale.steps.len())] {
            match &step.want {
                Want::Talk(name) | Want::Use(name) => journey.note_use(name),
                Want::Clear(packs) => {
                    for pack in packs {
                        note(&mut journey.cleared, pack);
                    }
                }
                Want::Seals(count) => {
                    journey.seals = *count;
                    for placing in &tale.things {
                        if let Thing::Seal { guard } = &placing.what {
                            note(&mut journey.used, placing.at);
                            note(&mut journey.cleared, guard);
                        }
                    }
                }
                Want::Slay(boss) => note(&mut journey.slain, boss),
                Want::Leave => {}
            }
        }
        journey
    }

    /// How much of a wish is fulfilled, and how much there is to do.
    pub fn progress(&self, want: &Want) -> (usize, usize) {
        let one = |done: bool| (done as usize, 1);
        match want {
            Want::Talk(who) => one(self.has_used(who)),
            Want::Clear(packs) => {
                let done = packs.iter().filter(|pack| self.has_cleared(pack)).count();
                (done, packs.len())
            }
            Want::Seals(count) => (self.seals.min(*count), *count),
            Want::Use(thing) => one(self.has_used(thing)),
            Want::Slay(boss) => one(self.has_slain(boss)),
            Want::Leave => one(false),
        }
    }
}

/// Places the running step points to.
pub fn goals(journey: &Journey, tale: &Tale, map: &Map) -> Vec<Vec2> {
    let Some(step) = tale.steps.get(journey.step) else {
        return Vec::new();
    };
    let things = |test: &dyn Fn(&Thing) -> bool| -> Vec<Vec2> {
        let open = tale
            .things
            .iter()
            .filter(|placing| test(&placing.what) && !journey.has_used(placing.at));
        open.map(|placing| placing.spot(map).0).collect()
    };
    match &step.want {
        Want::Talk(who) => things(&|thing| matches!(thing, Thing::Folk(id) if id == who)),
        Want::Clear(packs) => {
            let open = map.packs.iter().filter(|pack| {
                packs.iter().any(|own| own == pack.name()) && !journey.has_cleared(pack.name())
            });
            open.map(|pack| pack.at()).collect()
        }
        Want::Seals(_) => things(&|thing| matches!(thing, Thing::Seal { .. })),
        Want::Use(at) => vec![map.anchor(at).at()],
        Want::Slay(_) => Vec::new(),
        Want::Leave => things(&|thing| matches!(thing, Thing::Way { .. })),
    }
}

/// Shows the things of the story.
pub struct QuestRenderPlugin;

impl Plugin for QuestRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::Playing),
            scene::open_on_hero.after(WorldBuilt),
        )
        .add_systems(
            Update,
            (
                scene::furnish,
                scene::play,
                (scene::glimmer, scene::answer, scene::stir).in_set(FxSet),
                scene::quench,
            )
                .run_if(running),
        );
    }
}

pub struct QuestPlugin;

impl Plugin for QuestPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Journey>()
            .init_resource::<Speech>()
            .init_resource::<Near>()
            .add_message::<Advanced>()
            .add_message::<Spoken>()
            .add_message::<Used>()
            .add_message::<Awakened>()
            .add_message::<RiftNews>()
            .add_message::<WriteDown>()
            .add_systems(
                OnEnter(GameState::Playing),
                (
                    open_book.before(WorldBuilt),
                    things::set_out.after(WorldBuilt),
                ),
            )
            .add_systems(OnExit(GameState::Playing), |mut speech: ResMut<Speech>| {
                speech.hush();
            })
            .add_systems(
                Update,
                (
                    things::hide_chests,
                    things::settle,
                    things::look_around,
                    things::make_use,
                    things::wake,
                    rift::pour,
                    count_the_fallen.after(BlowSet),
                    advance,
                    has_fallen,
                    speech::talk,
                )
                    .chain()
                    .run_if(running),
            );
    }
}

/// The journey of the record goes on.
fn open_book(record: Res<Record>, chapter: Res<ActiveChapter>, mut journey: ResMut<Journey>) {
    *journey = if record.chapter == chapter.0 {
        record.journey.clone()
    } else {
        Journey::default()
    };
}

/// Notes the packs and the bosses that have fallen.
fn count_the_fallen(
    chapter: Res<ActiveChapter>,
    packs: Res<Packs>,
    mut slain: MessageReader<Slain>,
    mut journey: ResMut<Journey>,
    foes: Query<(&Foe, &Vitals)>,
) {
    for fallen in slain.read() {
        if fallen.foe.rank == Rank::Boss {
            note(&mut journey.slain, fallen.foe.id);
        }
        let number = fallen.foe.pack;
        let mut own = foes.iter().filter(|(foe, _)| foe.pack == number);
        if !own.all(|(_, vitals)| vitals.dead) {
            continue;
        }
        let map = place(chapter.0);
        if let Some(pack) = map.packs.get((number as usize).wrapping_sub(1))
            && packs.has_come(number)
        {
            debug_assert_eq!(foe::number_of(chapter.0, pack.name()), number);
            note(&mut journey.cleared, pack.name());
        }
        if let Some(square) = foe::square_of(number)
            && !journey.is_quiet(square)
        {
            journey.quiet.push(square);
        }
    }
}

/// Seconds between the fall of the hero and the page that says so.
const LIES: f32 = 2.0;

fn has_fallen(
    time: Res<Time>,
    mut since: Local<f32>,
    mut page: ResMut<NextState<Page>>,
    hero: Query<&Vitals, With<Hero>>,
) {
    if hero.single().is_ok_and(|vitals| vitals.dead) {
        *since += time.delta_secs();
        if *since >= LIES {
            *since = 0.0;
            page.set(Page::Fallen);
        }
    } else {
        *since = 0.0;
    }
}

/// Goes on with the story when a step is done.
fn advance(
    chapter: Res<ActiveChapter>,
    mut journey: ResMut<Journey>,
    mut speech: ResMut<Speech>,
    mut record: ResMut<Record>,
    mut advanced: MessageWriter<Advanced>,
    mut write: MessageWriter<WriteDown>,
    mut said: Local<(usize, usize)>,
) {
    let tale = tale(chapter.0);
    let Some(step) = tale.steps.get(journey.step) else {
        return;
    };
    let (done, all) = journey.progress(&step.want);
    if *said != (journey.step, done) {
        if done > 0
            && said.0 == journey.step
            && let Some((who, line)) = step.every.get(done - 1)
        {
            speech.say(who, line);
        }
        *said = (journey.step, done);
    }
    if done >= all {
        speech.tell(&step.after);
        journey.step += 1;
        advanced.write(Advanced);
        write.write(WriteDown);
    }
    if journey.is_changed() {
        record.journey = journey.clone();
    }
}

#[cfg(test)]
mod trials;
