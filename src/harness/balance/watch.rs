//! Looks on while somebody plays, and writes down what a player would remember of it.

use crate::Page;
use crate::arena::{Arena, STEP};
use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::{Hurt, Performed, Power, Source, Vitals};
use crate::foe::{Foe, Mind, Rank, Role};
use crate::harness::player::{Person, Snag};
use crate::hero::{Arsenal, ClassId, FLASK, Growth, Sheet, Slot, Stat};
use crate::loot::{Find, Gear, Looted, Rarity};
use crate::quest::{Journey, Thing, Used};
use crate::wish::{Granted, Wish};
use crate::world::place;
use bevy::ecs::message::MessageCursor;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Done,
    /// Nothing got the player any farther.
    Stuck,
    /// The time was up.
    Late,
    /// The program stopped.
    Broken,
}

/// One fight, from the first enemy that has noticed the hero to the last that fell.
#[derive(Clone, Debug, Default)]
pub struct Fight {
    /// The first pack that was met; those of the wilderness have no name.
    pub place: String,
    pub begin: f32,
    pub secs: f32,
    pub level: u32,
    pub packs: Vec<u32>,
    pub foes: usize,
    pub rank: Rank,
    /// The least share of life the hero had, what was left at the end, and all that was lost.
    pub lowest: f32,
    pub left: f32,
    pub lost: f32,
    pub flasks: u32,
    pub fell: bool,
    /// Plain strikes that a plain enemy takes.
    pub strikes: Option<f32>,
    /// The longest time without a wound on either side, and without the means for a skill.
    pub dull: f32,
    pub dry: f32,
    pub skills: u32,
}

impl Fight {
    /// What it cost in lives: what was missing at the end, what was drunk, and a fall. What a
    /// blow gives back makes it cheaper, and so does a barrier.
    pub fn cost(&self) -> f32 {
        1.0 - self.left + self.flasks as f32 * FLASK.0 + self.fell as u8 as f32
    }
}

#[derive(Clone, Debug)]
pub struct Fell {
    pub place: String,
    pub by: &'static str,
}

/// A visit to the merchant: what was there to spend, how many things were bought or
/// bettered, and what was left.
#[derive(Clone, Copy, Debug)]
pub struct Visit {
    pub gold: u32,
    pub deals: u32,
    pub left: u32,
}

/// Everything about one hero's way through a chapter.
#[derive(Clone, Debug)]
pub struct Run {
    pub class: ClassId,
    pub person: Person,
    pub seed: u64,
    pub chapter: ChapterId,
    pub end: End,
    /// The level at the beginning.
    pub from: u32,
    pub secs: f32,
    /// When each step of the story was done, and each level reached.
    pub steps: Vec<f32>,
    pub levels: Vec<f32>,
    pub fights: Vec<Fight>,
    pub falls: Vec<Fell>,
    /// How long champions and those above them stood after the first wound.
    pub stood: Vec<(&'static str, Rank, f32)>,
    /// Shares of life that single blows cost, by who gave them and how the attack looks.
    pub blows: HashMap<(&'static str, &'static str), Vec<f32>>,
    /// Damage done by plain strikes, skills, virtues and companions.
    pub dealt: [f32; 4],
    pub uses: Vec<(&'static str, u32)>,
    pub evades: u32,
    /// When something better was put on; when the first rare and the first legend came.
    pub better: Vec<f32>,
    pub first: [Option<f32>; 2],
    pub things: u32,
    /// Share of the flasks that was used between two rests.
    pub drunk: Vec<f32>,
    pub visits: Vec<Visit>,
    pub story: Vec<(f32, String)>,
    pub snags: Vec<Snag>,
}

impl Run {
    pub fn new(class: ClassId, person: Person, seed: u64, chapter: ChapterId) -> Self {
        Self {
            class,
            person,
            seed,
            chapter,
            end: End::Broken,
            from: 1,
            secs: 0.0,
            steps: Vec::new(),
            levels: Vec::new(),
            fights: Vec::new(),
            falls: Vec::new(),
            stood: Vec::new(),
            blows: HashMap::default(),
            dealt: [0.0; 4],
            uses: class.class().skills.iter().map(|s| (s.id, 0)).collect(),
            evades: 0,
            better: Vec::new(),
            first: [None; 2],
            things: 0,
            drunk: Vec::new(),
            visits: Vec::new(),
            story: Vec::new(),
            snags: Vec::new(),
        }
    }

    /// The level at the end.
    pub fn level(&self) -> u32 {
        self.from + self.levels.len() as u32
    }

    #[cfg(test)]
    pub fn wounds(&self) -> f32 {
        self.fights.iter().map(|fight| fight.lost).sum()
    }
}

/// Metres from which somebody who fights belongs to the fight.
const PART: f32 = 18.0;
/// Seconds without anybody who fights until a fight is over.
const OVER: f32 = 1.2;

pub struct Watch<'a> {
    run: &'a mut Run,
    clock: f32,
    looted: MessageCursor<Looted>,
    performed: MessageCursor<Performed>,
    /// How the last attack of everybody looks.
    looks: HashMap<Entity, &'static str>,
    granted: MessageCursor<Granted>,
    used: MessageCursor<Used>,
    foes: QueryState<(
        &'static Foe,
        &'static Mind,
        &'static Vitals,
        &'static Transform,
    )>,
    fight: Option<Open>,
    /// Champions and those above them who have been wounded, and when.
    hunted: HashMap<Entity, f32>,
    hero: Entity,
    level: u32,
    step: usize,
    flasks: f32,
    evades: f32,
    wait: Vec<f32>,
    /// Flasks that were drunk since the last rest.
    since_rest: f32,
    shop: Option<Visit>,
    fallen: bool,
}

/// A fight that is still going on.
struct Open {
    fight: Fight,
    quiet: f32,
    dull: f32,
    dry: f32,
    known: Vec<(u32, u32)>,
}

impl<'a> Watch<'a> {
    pub fn new(arena: &mut Arena, run: &'a mut Run) -> Self {
        let level = arena.get::<Growth>(arena.hero).level;
        run.from = level;
        let world = arena.app.world();
        Self {
            run,
            clock: 0.0,
            looted: world.resource::<Messages<Looted>>().get_cursor_current(),
            performed: world.resource::<Messages<Performed>>().get_cursor_current(),
            looks: HashMap::default(),
            granted: world.resource::<Messages<Granted>>().get_cursor_current(),
            used: world
                .get_resource::<Messages<Used>>()
                .map_or_else(default, Messages::get_cursor_current),
            foes: arena.app.world_mut().query(),
            fight: None,
            hunted: HashMap::default(),
            hero: arena.hero,
            level,
            step: 0,
            flasks: arena.get::<Arsenal>(arena.hero).flasks,
            evades: arena.get::<Arsenal>(arena.hero).evades,
            wait: Vec::new(),
            since_rest: 0.0,
            shop: None,
            fallen: false,
        }
    }

    /// Seconds played; the pages stop them.
    pub fn clock(&self) -> f32 {
        self.clock
    }

    /// Whether the hero has left the chapter.
    pub fn is_over(&self, arena: &Arena) -> bool {
        let world = arena.app.world();
        let told = *world.resource::<State<Page>>().get() == Page::End;
        told || world.resource::<ActiveChapter>().0 != self.run.chapter
    }

    pub fn close(&mut self, end: End) {
        self.end_fight();
        self.run.end = end;
        self.run.secs = self.clock;
    }

    fn note(&mut self, what: String) {
        self.run.story.push((self.clock, what));
    }

    pub fn look(&mut self, arena: &mut Arena) {
        let hurts: Vec<Hurt> = arena.hurts.drain(..).map(|(_, hurt)| hurt).collect();
        let hero = arena.hero;
        let world = arena.app.world();
        if *world.resource::<State<Page>>().get() == Page::None {
            self.clock += STEP;
        }
        let Some(arsenal) = world.get::<Arsenal>(hero) else {
            return;
        };
        let vitals = world.get::<Vitals>(hero).expect("a life");
        let level = world.get::<Growth>(hero).expect("a growth").level;
        if hero != self.hero {
            // A fall or a journey: everything is full again.
            self.hero = hero;
            self.rest();
            self.fallen = false;
            self.end_fight();
        } else {
            let drunk = self.flasks - arsenal.flasks;
            if drunk > 0.9 {
                self.since_rest += 1.0;
                if let Some(open) = &mut self.fight {
                    open.fight.flasks += 1;
                }
            }
            if self.evades - arsenal.evades > 0.9 {
                self.run.evades += 1;
            }
            for (index, (before, now)) in self.wait.iter().zip(&arsenal.wait).enumerate() {
                if *now > before + 0.05 {
                    self.run.uses[index].1 += 1;
                    if let Some(open) = &mut self.fight {
                        open.fight.skills += 1;
                    }
                }
            }
        }
        (self.flasks, self.evades) = (arsenal.flasks, arsenal.evades);
        self.wait.clone_from(&arsenal.wait);
        while self.level < level {
            self.level += 1;
            self.run.levels.push(self.clock);
            self.note(format!("level {}", self.level));
        }
        let step = world.resource::<Journey>().step;
        if step != self.step && !self.is_over(arena) {
            self.step = step;
            self.run.steps.push(self.clock);
            self.note(format!("story step {step}"));
        }
        self.look_at_things(world, hero);
        self.look_at_fight(world, hero, &hurts, arsenal, vitals);
        if vitals.dead && !self.fallen {
            self.fallen = true;
            let last = hurts
                .iter()
                .rev()
                .find(|hurt| hurt.to == hero && hurt.killed);
            let by = last.and_then(|hurt| hurt.by);
            let by = by
                .and_then(|by| world.get::<Foe>(by))
                .map_or("ground", |foe| foe.id);
            let place = self.fight.as_ref().map_or("", |open| &open.fight.place);
            let fell = Fell {
                place: place.to_string(),
                by,
            };
            self.note(format!("falls to {by} at {}", fell.place));
            self.run.falls.push(fell);
            if let Some(open) = &mut self.fight {
                open.fight.fell = true;
            }
            self.end_fight();
        }
    }

    fn rest(&mut self) {
        let share = self.since_rest / (self.since_rest + self.flasks).max(1.0);
        self.run.drunk.push(share);
        self.since_rest = 0.0;
    }

    fn look_at_things(&mut self, world: &World, hero: Entity) {
        let mut notes = Vec::new();
        for looted in self.looted.read(world.resource::<Messages<Looted>>()) {
            let Looted::Taken {
                find: Find::Item(item),
                ..
            } = looted
            else {
                continue;
            };
            self.run.things += 1;
            for (first, least) in [(0, Rarity::Rare), (1, Rarity::Legendary)] {
                if item.rarity >= least && self.run.first[first].is_none() {
                    self.run.first[first] = Some(self.clock);
                    notes.push(format!("first {:?}: {}", item.rarity, item.name()));
                }
            }
        }
        // A flat field has nothing that could be used.
        if let Some(all) = world.get_resource::<Messages<Used>>() {
            for used in self.used.read(all) {
                notes.push(match used.thing {
                    Thing::Well => "drinks at the well".into(),
                    _ => format!("uses {:?}", used.thing),
                });
            }
        }
        let gold = world.get::<Gear>(hero).map_or(0, |gear| gear.gold);
        for granted in self.granted.read(world.resource::<Messages<Granted>>()) {
            if !granted.done {
                continue;
            }
            match &granted.wish {
                Wish::Wear(_) => self.run.better.push(self.clock),
                Wish::Travel(_) => notes.push("goes back to the well".into()),
                Wish::Buy(_) | Wish::Temper(_) => {
                    if let Some(shop) = &mut self.shop {
                        shop.deals += 1;
                    }
                }
                _ => {}
            }
        }
        let trades = *world.resource::<State<Page>>().get() == Page::Trade;
        match &mut self.shop {
            Some(shop) => {
                // What was sold on the spot belongs to what could be spent.
                shop.gold = shop.gold.max(gold);
                shop.left = gold;
                if !trades {
                    notes.push(format!("trades: {shop:?}"));
                    self.run.visits.extend(self.shop.take());
                }
            }
            None if trades => {
                self.shop = Some(Visit {
                    gold,
                    deals: 0,
                    left: gold,
                });
            }
            None => {}
        }
        for note in notes {
            self.note(note);
        }
    }

    fn look_at_fight(
        &mut self,
        world: &World,
        hero: Entity,
        hurts: &[Hurt],
        arsenal: &Arsenal,
        vitals: &Vitals,
    ) {
        let at = world
            .get::<Transform>(hero)
            .expect("a place")
            .translation
            .xz();
        let mut met: Vec<&Foe> = Vec::new();
        for (foe, mind, life, place) in self.foes.iter(world) {
            let near = place.translation.xz().distance(at) < PART;
            // A thief runs away from fights.
            if !life.dead && mind.fights() && near && foe.kind.role != Role::Thief {
                met.push(foe);
            }
        }
        for done in self.performed.read(world.resource::<Messages<Performed>>()) {
            self.looks.insert(done.by, done.look);
        }
        for hurt in hurts {
            let whole = hurt.life + hurt.barrier;
            if hurt.to == hero {
                let foe = hurt.by.and_then(|by| world.get::<Foe>(by));
                // Burning ground and wounds that go on are not blows.
                if let Some(foe) = foe
                    && hurt.weight > 0.0
                    && !hurt.drain
                {
                    let look = hurt.by.and_then(|by| self.looks.get(&by).copied());
                    let blow = (foe.id, look.unwrap_or_default());
                    let shares = self.run.blows.entry(blow).or_default();
                    shares.push(whole / vitals.most);
                }
            } else if let Some(foe) = world.get::<Foe>(hurt.to) {
                if foe.rank != Rank::Common {
                    let since = *self.hunted.entry(hurt.to).or_insert(self.clock);
                    if hurt.killed {
                        self.run.stood.push((foe.id, foe.rank, self.clock - since));
                    }
                }
                let kind = match hurt.source {
                    _ if hurt.by.is_some_and(|by| by != hero) => 3,
                    Source::Basic => 0,
                    Source::Skill => 1,
                    Source::Virtue => 2,
                };
                self.run.dealt[kind] += whole;
            }
        }
        if self.fight.is_none() {
            if met.is_empty() || vitals.dead {
                return;
            }
            self.fight = Some(Open {
                fight: Fight {
                    place: name_of(met[0], world),
                    begin: self.clock,
                    level: self.level,
                    lowest: vitals.share(),
                    ..default()
                },
                quiet: 0.0,
                dull: 0.0,
                dry: 0.0,
                known: Vec::new(),
            });
        }
        let open = self.fight.as_mut().expect("a fight");
        let fight = &mut open.fight;
        for foe in &met {
            if !fight.packs.contains(&foe.pack) {
                fight.packs.push(foe.pack);
            }
            if rank(foe.rank) > rank(fight.rank) {
                fight.rank = foe.rank;
            }
            if fight.strikes.is_none() && foe.rank == Rank::Common {
                fight.strikes = Some(strikes(world, hero, foe));
            }
        }
        // Who joins later counts, too: the most of each pack that fought at once and fell.
        for foe in &met {
            let now = met.iter().filter(|own| own.pack == foe.pack).count() as u32;
            match open.known.iter_mut().find(|(pack, _)| *pack == foe.pack) {
                Some((_, most)) => *most = now.max(*most),
                None => open.known.push((foe.pack, now)),
            }
        }
        let own = hurts.iter().filter(|hurt| hurt.to == hero);
        fight.lost += own.map(|hurt| hurt.life).sum::<f32>() / vitals.most;
        fight.lowest = fight.lowest.min(vitals.share());
        fight.left = vitals.share();
        open.dull = if hurts.is_empty() {
            open.dull + STEP
        } else {
            0.0
        };
        fight.dull = fight.dull.max(open.dull);
        let slots = [Slot::Step, Slot::Field, Slot::Finish];
        let costs = slots.iter().filter_map(|slot| arsenal.skill(*slot));
        let least = costs
            .map(|(_, skill)| skill.cost)
            .fold(f32::INFINITY, f32::min);
        open.dry = if arsenal.resource < least {
            open.dry + STEP
        } else {
            0.0
        };
        fight.dry = fight.dry.max(open.dry);
        open.quiet = if met.is_empty() {
            open.quiet + STEP
        } else {
            0.0
        };
        if open.quiet > OVER {
            self.end_fight();
        }
    }

    fn end_fight(&mut self) {
        let Some(open) = self.fight.take() else {
            return;
        };
        let mut fight = open.fight;
        fight.secs = (self.clock - fight.begin - open.quiet).max(STEP);
        fight.foes = open.known.iter().map(|(_, most)| *most as usize).sum();
        self.note(format!(
            "{} {:?}: {} foes, {:.0} s, down to {:.0} %, lost {:.0} %, {} skills, {} flasks",
            fight.place,
            fight.rank,
            fight.foes,
            fight.secs,
            fight.lowest * 100.0,
            fight.lost * 100.0,
            fight.skills,
            fight.flasks,
        ));
        self.run.fights.push(fight);
    }
}

fn rank(rank: Rank) -> u8 {
    match rank {
        Rank::Common => 0,
        Rank::Champion => 1,
        Rank::Elite => 2,
        Rank::Boss => 3,
    }
}

/// What a pack is called.
fn name_of(foe: &Foe, world: &World) -> String {
    let map = place(world.resource::<ActiveChapter>().0);
    match (foe.pack as usize)
        .checked_sub(1)
        .and_then(|own| map.packs.get(own))
    {
        Some(pack) => pack.name().to_string(),
        None if foe.rank == Rank::Boss => foe.id.to_string(),
        None if foe.pack < 1000 => "rift".to_string(),
        None => "wild".to_string(),
    }
}

/// Plain strikes that an enemy takes from this hero, on average.
fn strikes(world: &World, hero: Entity, foe: &Foe) -> f32 {
    let own = world.entity(hero);
    let (power, sheet, arsenal) = (
        own.get::<Power>().expect("a power"),
        own.get::<Sheet>().expect("a sheet"),
        own.get::<Arsenal>().expect("a fighter"),
    );
    let basic = &arsenal.class.basic;
    let mean = basic.iter().map(|attack| attack.damage).sum::<f32>() / basic.len() as f32;
    let rare = 1.0 + power.crit * (power.crit_size - 1.0);
    let blow = power.strength * mean * (1.0 + sheet.get(Stat::Basic)) * rare;
    let (tougher, _) = crate::foe::growth(foe.level);
    foe.kind.life * tougher / (blow * (1.0 - foe.kind.armour))
}
