//! The way through a chapter: what has to be done, what has been done, who says what.

#[cfg(test)]
mod clicks;
mod folk;
mod rift;
mod scene;
mod speech;
mod tale;
mod things;

pub use folk::{person, speaker};
#[cfg(feature = "harness")]
pub use rift::RIFT_PACK;
pub use rift::{RiftNews, Torn};
pub use speech::{Speech, Voice};
#[cfg(any(test, feature = "harness"))]
pub use tale::Placing;
pub use tale::{Orders, Tale, Thing, Want, meets, tale};
pub use things::{Awakened, Bar, Near, Roused, Usable, Used};

use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::{BlowSet, Vitals};
use crate::foe::{self, Foe, Mind, Packs, Rank, Slain};
use crate::fx::FxSet;
use crate::hero::Hero;
use crate::record::{Record, WriteDown};
use crate::world::{Ground, Map, Outpost, ViewRig, WorldBuilt, outposts, place};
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
    /// Zones whose sight has been shown.
    seen: Vec<String>,
    /// Squares of the wilderness whose guards have fallen, and whose chest is empty.
    quiet: Vec<IVec2>,
    emptied: Vec<IVec2>,
    /// The anchor at which a fallen hero comes back.
    rest: Option<String>,
    /// The share of its life that a boss has lost for good to a hero who fell before it.
    wounds: Vec<(String, f32)>,
}

/// What a boss does not get back of what a fallen hero took from it, and what it always keeps.
const STAYS: f32 = 0.5;
const KEEPS: f32 = 0.3;

/// A step is done and the next one begins.
#[derive(Message, Clone, Copy, Debug)]
pub struct Advanced;

fn note(list: &mut Vec<String>, name: &str) {
    if !list.iter().any(|own| own == name) {
        list.push(name.to_string());
    }
}

impl Journey {
    #[cfg(feature = "harness")]
    pub fn see_all(&mut self, tale: &tale::Tale) {
        for sight in &tale.sights {
            note(&mut self.seen, &sight.zone);
        }
    }

    pub fn has_cleared(&self, pack: &str) -> bool {
        self.cleared.iter().any(|own| own == pack)
    }

    pub fn has_slain(&self, boss: &str) -> bool {
        self.slain.iter().any(|own| own == boss)
    }

    /// Whatever guards something: a pack, a boss or a font.
    pub fn has_overcome(&self, guard: &str) -> bool {
        self.has_cleared(guard) || self.has_slain(guard)
    }

    pub fn has_used(&self, thing: &str) -> bool {
        self.used.iter().any(|own| own == thing)
    }

    pub fn wound_of(&self, boss: &str) -> f32 {
        let own = self.wounds.iter().find(|(own, _)| own == boss);
        own.map_or(0.0, |(_, wound)| *wound)
    }

    /// The hero has fallen before a boss that has this share of its life left. Half of what
    /// it lost since it was called stays open, so that every fight brings its end nearer.
    pub fn leave_wound(&mut self, boss: &str, share: f32) {
        let old = self.wound_of(boss);
        let lost = (1.0 - old - share).max(0.0);
        self.wounds.retain(|(own, _)| own != boss);
        let wound = (old + lost * STAYS).min(1.0 - KEEPS);
        self.wounds.push((boss.to_string(), wound));
    }

    /// Whether anything has been done in it yet.
    pub fn has_begun(&self) -> bool {
        self.step > 0 || self.rest.is_some() || !self.used.is_empty()
    }

    pub fn note_use(&mut self, thing: &str) {
        note(&mut self.used, thing);
    }

    /// Nobody guards that place of the wilderness any more.
    pub fn is_quiet(&self, square: IVec2) -> bool {
        self.quiet.contains(&square)
    }

    /// A boss that still stands has to be called again and a font put out again, a rift
    /// stays closed for good.
    pub fn leave_unfinished(&mut self, tale: &Tale) {
        for placing in &tale.things {
            let done = match &placing.what {
                Thing::Altar { boss, .. } => self.has_slain(boss),
                Thing::Font { .. } => self.has_cleared(placing.at),
                _ => true,
            };
            if !done {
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

    /// Whether the running step asks for the fall of a pack that still stands.
    fn seeks(&self, tale: &Tale, pack: &str) -> bool {
        let step = tale.steps.get(self.step);
        step.is_some_and(|step| match &step.want {
            Want::Clear(all) => all.iter().any(|own| own == pack) && !self.has_cleared(pack),
            _ => false,
        })
    }

    fn wants_to_talk(&self, tale: &Tale, who: &str) -> bool {
        let step = tale.steps.get(self.step);
        step.is_some_and(|step| match &step.want {
            Want::Talk(all) => all.iter().any(|own| own == who) && !self.has_used(who),
            _ => false,
        })
    }

    /// As if everything before a step had been done, and nothing barred the step itself.
    #[cfg(feature = "harness")]
    pub fn at_step(tale: &Tale, step: usize) -> Self {
        let mut journey = Self { step, ..default() };
        for step in &tale.steps[..step.min(tale.steps.len())] {
            match &step.want {
                Want::Talk(all) => all.iter().for_each(|name| journey.note_use(name)),
                Want::Use(all) => {
                    for name in all {
                        journey.note_use(name);
                        journey.take_seals(tale, |at| at == name);
                        for own in tale.things.iter().filter(|own| own.at == name) {
                            if let Thing::Chest {
                                guard: Some(guard), ..
                            } = &own.what
                            {
                                note(&mut journey.cleared, guard);
                            }
                        }
                    }
                }
                Want::Clear(packs) => {
                    for pack in packs {
                        note(&mut journey.cleared, pack);
                    }
                }
                Want::Seals(_) => journey.take_seals(tale, |_| true),
                Want::Slay(boss) => note(&mut journey.slain, boss),
                Want::Leave | Want::End => {}
            }
        }
        if let Some(Want::Use(all)) = tale.steps.get(step).map(|step| &step.want) {
            for placing in tale
                .things
                .iter()
                .filter(|own| all.iter().any(|at| at == own.at))
            {
                match &placing.what {
                    Thing::Altar { guard, seals, .. } => {
                        note(&mut journey.cleared, guard);
                        journey.seals = journey.seals.max(*seals);
                    }
                    Thing::Seal { guard, .. } => note(&mut journey.cleared, guard),
                    _ => {}
                }
            }
        }
        journey
    }

    /// As if these seals had been taken from those who guard them.
    #[cfg(feature = "harness")]
    fn take_seals(&mut self, tale: &Tale, wanted: impl Fn(&str) -> bool) {
        for placing in tale.things.iter().filter(|placing| wanted(placing.at)) {
            if let Thing::Seal { guard, .. } = &placing.what {
                self.seals += 1;
                self.note_use(placing.at);
                self.note_use(guard);
                note(&mut self.cleared, guard);
            }
        }
    }

    /// How much of a wish is fulfilled, and how much there is to do.
    pub fn progress(&self, want: &Want) -> (usize, usize) {
        let one = |done: bool| (done as usize, 1);
        match want {
            Want::Talk(all) => {
                let done = all.iter().filter(|who| self.has_used(who)).count();
                (done, all.len())
            }
            Want::Clear(packs) => {
                let done = packs.iter().filter(|pack| self.has_cleared(pack)).count();
                (done, packs.len())
            }
            Want::Seals(count) => (self.seals.min(*count), *count),
            Want::Use(all) => {
                let done = all.iter().filter(|thing| self.has_used(thing)).count();
                (done, all.len())
            }
            Want::Slay(boss) => one(self.has_slain(boss)),
            Want::Leave | Want::End => one(false),
        }
    }
}

/// Places of the wilderness that the running step asks for.
pub fn sought(journey: &Journey, chapter: ChapterId) -> impl Iterator<Item = Outpost> {
    outposts(chapter).filter(move |own| journey.seeks(tale(chapter), own.name))
}

/// Places the running step points to, for a hero who stands somewhere.
pub fn goals(journey: &Journey, chapter: ChapterId, hero: Vec2) -> Vec<Vec2> {
    let (tale, map) = (tale(chapter), place(chapter));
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
        Want::Talk(all) => things(
            &|thing| matches!(thing, Thing::Folk(id) if all.contains(id) && !journey.has_used(id)),
        ),
        Want::Clear(_) => {
            let open = map
                .packs
                .iter()
                .filter(|pack| journey.seeks(tale, pack.name()));
            // To a place outside leads the road that begins at the edge of the map.
            let outside = sought(journey, chapter).map(|own| {
                let near = own.site.at.distance(hero) < own.site.at.distance(own.exit);
                if near { own.site.at } else { own.exit }
            });
            open.map(|pack| pack.at()).chain(outside).collect()
        }
        Want::Seals(_) => things(&|thing| matches!(thing, Thing::Seal { .. })),
        Want::Use(all) => {
            let open = all.iter().filter(|at| !journey.has_used(at));
            open.map(|at| map.anchor(at).at()).collect()
        }
        Want::Slay(_) | Want::End => Vec::new(),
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
                (scene::pass_by, scene::glimmer, scene::answer, scene::stir).in_set(FxSet),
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
                    things::rouse,
                    bear_wounds,
                    rift::pour,
                    count_the_fallen.after(BlowSet),
                    advance,
                    behold,
                    has_fallen,
                    speech::talk,
                )
                    .chain()
                    .run_if(running),
            );
    }
}

/// The journey of the record goes on.
fn open_book(record: Res<Record>, mut journey: ResMut<Journey>) {
    *journey = record.journey.clone();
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
            let mut named = outposts(chapter.0);
            if let Some(own) = named.find(|own| own.site.square == square) {
                note(&mut journey.cleared, own.name);
            }
        }
    }
}

/// A boss comes with the wounds that have stayed open. The turns of its fight that the hero
/// has already lived through do not come again.
fn bear_wounds(journey: Res<Journey>, mut new: Query<(&Foe, &mut Mind, &mut Vitals), Added<Foe>>) {
    for (foe, mut mind, mut vitals) in &mut new {
        if foe.rank == Rank::Boss {
            let share = 1.0 - journey.wound_of(foe.id);
            vitals.life = vitals.most * share;
            mind.turned = foe
                .kind
                .turns
                .iter()
                .filter(|turn| share < turn.below)
                .count();
        }
    }
}

/// Metres around the hero in which no enemy may stand while they look somewhere else.
const QUIET: f32 = 18.0;

/// Shows the hero what is worth seeing where they come for the first time. A fight ends it.
fn behold(
    mut shown: Local<Vec3>,
    chapter: Res<ActiveChapter>,
    ground: Res<Ground>,
    mut journey: ResMut<Journey>,
    mut rig: ResMut<ViewRig>,
    hero: Query<&Transform, With<Hero>>,
    foes: Query<(&Transform, &Vitals), With<Foe>>,
) {
    let sights = &tale(chapter.0).sights;
    let Ok(hero) = hero.single() else { return };
    let near = |foe: &Transform| foe.translation.distance(hero.translation) < QUIET;
    if foes.iter().any(|(foe, vitals)| !vitals.dead && near(foe)) {
        rig.look_back(*shown);
        return;
    }
    let map = place(chapter.0);
    let zone = map.zone(hero.translation.xz());
    let Some(sight) = sights
        .iter()
        .find(|sight| zone == Some(sight.zone.as_str()) && !journey.seen.contains(&sight.zone))
    else {
        return;
    };
    note(&mut journey.seen, &sight.zone);
    let at = map.anchor(sight.at).at();
    *shown = Vec3::new(at.x, ground.height(at) + sight.high, at.y);
    rig.glance(*shown, sight.far, sight.pitch, sight.hold);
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
    mut page: ResMut<NextState<Page>>,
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
            // Of several people the one speaks who was just talked to.
            let last = journey.used.last().filter(|own| match &step.want {
                Want::Talk(all) => all.contains(own),
                _ => false,
            });
            speech.say(last.unwrap_or(who), line);
        }
        *said = (journey.step, done);
    }
    let told = step.want == Want::End && speech.current().is_none();
    if told {
        page.set(Page::End);
    }
    if told || done >= all {
        speech.tell(&step.after);
        journey.step += 1;
        advanced.write(Advanced);
        write.write(WriteDown);
    }
    // Whoever has just set out for another chapter has a new journey in the record.
    if journey.is_changed() && record.chapter == chapter.0 {
        record.journey = journey.clone();
    }
}

#[cfg(test)]
mod trials;
