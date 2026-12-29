//! A player without a screen. It plays the real rules through the same intents and wishes a
//! person gives, sees what the picture shows (`eyes`), needs the time a person needs, and
//! misses what a person misses. It is never told what the dice hold.

mod chart;
mod eyes;
mod hands;
mod purse;

use crate::Page;
use crate::arena::{Arena, STEP};
use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::Vitals;
use crate::dice::Dice;
use crate::foe::{Foe, number_of};
use crate::hero::{Arsenal, FLASKS, Growth, Sheet, Stat};
use crate::input::Intent;
use crate::loot::{Gear, ROOM};
use crate::quest::{Bar, Journey, Near, Thing, Usable, Want, tale};
use crate::wish::Wish;
use crate::world::{Ground, place, roads_from};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use chart::Feet;
use eyes::{Eyes, Prize, Sight};
use hands::Hands;
use std::collections::VecDeque;

/// Metres of the land that the map in the corner shows.
const SEEN: f32 = 19.0;

/// Who plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Person {
    New,
    Practised,
    Good,
}

impl Person {
    pub const ALL: [Self; 3] = [Self::New, Self::Practised, Self::Good];

    pub fn parse(name: &str) -> Option<Self> {
        let all = Self::ALL.into_iter();
        all.into_iter()
            .find(|own| format!("{own:?}").eq_ignore_ascii_case(name))
    }

    fn habits(self) -> Habits {
        match self {
            Self::New => Habits {
                react: 0.45,
                heed: 0.35,
                slip: 0.12,
                nimble: false,
                thirst: 0.32,
                off: 0.50,
                glide: 0.16,
                recall: 2.2,
                need: 0.8,
                great: 1.0,
                tidy: 40.0,
                breath: 2.5,
                curious: 0.35,
            },
            Self::Practised => Habits {
                react: 0.30,
                heed: 0.65,
                slip: 0.06,
                nimble: true,
                thirst: 0.45,
                off: 0.30,
                glide: 0.10,
                recall: 0.45,
                need: 1.8,
                great: 3.0,
                tidy: 6.0,
                breath: 1.2,
                curious: 0.5,
            },
            Self::Good => Habits {
                react: 0.20,
                heed: 0.88,
                slip: 0.03,
                nimble: true,
                thirst: 0.55,
                off: 0.16,
                glide: 0.07,
                recall: 0.20,
                need: 1.8,
                great: 4.5,
                tidy: 3.0,
                breath: 0.6,
                curious: 0.5,
            },
        }
    }
}

/// What sets the three apart.
#[derive(Clone, Copy, Debug)]
struct Habits {
    /// Seconds until something that was seen is answered.
    react: f32,
    /// Share of the announced blows that are answered at all.
    heed: f32,
    /// Seconds by which an evasion comes too early or too late.
    slip: f32,
    /// Moves between two blows instead of standing still.
    nimble: bool,
    /// Drinks below this share of life.
    thirst: f32,
    /// Metres the pointer is off, and seconds it takes to get where it is wanted.
    off: f32,
    glide: f32,
    /// Seconds until a skill that is ready is thought of.
    recall: f32,
    /// How much a skill must meet to be used, and how much the great one; a plain enemy
    /// counts one.
    need: f32,
    great: f32,
    /// Seconds between two looks at bag and talents.
    tidy: f32,
    /// Seconds after a fight until the way goes on.
    breath: f32,
    /// Share of the roads into the wilderness that are followed.
    curious: f32,
}

/// What this player likes: which skills, runes and talents are chosen.
#[derive(Clone, Copy, Debug)]
pub struct Taste {
    /// The branch that is learned first, and how many talents are learned at all.
    pub branch: usize,
    pub talents: usize,
    /// Whether the later of the two skills goes into a slot.
    pub later: [bool; 3],
    /// Which of its two runes each skill gets; none leaves it plain.
    pub runes: [Option<bool>; 7],
    /// Slots that are never used.
    pub idle: [bool; 4],
    /// Share of the roads into the wilderness that are followed, if it is not left to the
    /// habits of the person.
    pub wander: Option<f32>,
}

impl Taste {
    pub fn by(dice: &mut Dice) -> Self {
        Self {
            branch: dice.below(3),
            talents: usize::MAX,
            later: std::array::from_fn(|_| dice.chance(0.5)),
            runes: std::array::from_fn(|_| Some(dice.chance(0.5))),
            idle: [false; 4],
            wander: None,
        }
    }
}

/// What is done while nobody fights.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Errand {
    /// Picks up what lies there.
    Fetch(Entity, Vec2),
    /// Goes to something and uses it.
    Use(Entity, Vec2),
    /// Goes for somebody who has not noticed anything yet.
    Stalk(Entity),
    /// Goes on with the story.
    Go(Vec2),
}

/// Where the player got stuck, and in what.
#[derive(Clone, Debug)]
pub struct Snag {
    pub time: f32,
    pub at: Vec2,
    pub what: String,
}

pub struct Player {
    habits: Habits,
    person: Person,
    taste: Taste,
    dice: Dice,
    eyes: Eyes,
    foes: QueryState<(Entity, &'static Foe, &'static Vitals, &'static Transform)>,
    things: QueryState<(Entity, &'static Usable, &'static Transform)>,
    hands: Hands,
    feet: Feet,
    chapter: ChapterId,
    /// Seconds played, and since when nobody has fought.
    now: f32,
    quiet: f32,
    hero: Entity,
    errand: Option<Errand>,
    /// When the errand is thought over, and what has been given up until when.
    think: f32,
    dropped: HashMap<Entity, f32>,
    /// An old road that is being followed, all of them back to the story, and how many.
    road: VecDeque<Vec2>,
    trail: Vec<Vec2>,
    deep: u32,
    /// Places at the end of a road that have been thought about, and where that was last done.
    weighed: Vec<IVec2>,
    looked: IVec2,
    /// Where the hero was when they last got anywhere, and when.
    mark: (Vec2, f32),
    press: f32,
    tidy: f32,
    asked: bool,
    pub snags: Vec<Snag>,
    /// How often an enemy of the story had to be searched, and how far away it was.
    pub searched: Vec<f32>,
}

impl Player {
    pub fn new(arena: &mut Arena, person: Person, taste: Taste, seed: u64) -> Self {
        Self::in_place_of(arena.app.world_mut(), arena.hero, person, taste, seed)
    }

    /// Takes the hero of a game that is already running.
    pub fn in_place_of(
        world: &mut World,
        hero: Entity,
        person: Person,
        taste: Taste,
        seed: u64,
    ) -> Self {
        let mut habits = person.habits();
        habits.curious = taste.wander.unwrap_or(habits.curious);
        Self {
            habits,
            person,
            taste,
            dice: Dice::new(seed ^ 0x9_1A7E),
            eyes: Eyes::new(world),
            foes: world.query(),
            things: world.query(),
            hands: Hands::default(),
            feet: Feet::default(),
            chapter: ChapterId::default(),
            now: 0.0,
            quiet: 10.0,
            hero,
            errand: None,
            think: 0.0,
            dropped: HashMap::default(),
            road: VecDeque::new(),
            trail: Vec::new(),
            deep: 0,
            weighed: Vec::new(),
            looked: IVec2::MAX,
            mark: (Vec2::ZERO, 0.0),
            press: 0.0,
            tidy: 1.0,
            asked: false,
            snags: Vec::new(),
            searched: Vec::new(),
        }
    }

    /// Seconds played.
    pub fn now(&self) -> f32 {
        self.now
    }

    /// Plays one frame: looks at the picture and moves the hands.
    pub fn play(&mut self, arena: &mut Arena) {
        self.act(arena.app.world_mut(), arena.hero);
    }

    pub fn act(&mut self, world: &mut World, hero: Entity) {
        if hero != self.hero {
            self.wake_up(hero);
        }
        let page = *world.resource::<State<Page>>().get();
        let mut intent = Intent::default();
        let mut wish = None;
        match page {
            Page::None => {
                self.asked = false;
                self.now += STEP;
                wish = self.go_on(world, &mut intent);
            }
            Page::Fallen => {
                wish = (!self.asked).then_some(Wish::Rise);
                self.asked = true;
            }
            Page::Trade => {
                wish = self.trade(world);
                if wish.is_none() {
                    world.resource_mut::<NextState<Page>>().set(Page::None);
                }
            }
            _ => world.resource_mut::<NextState<Page>>().set(Page::None),
        }
        *world.resource_mut::<Intent>() = intent;
        if let Some(wish) = wish {
            world.write_message(wish);
        }
    }

    /// The hero has come into the world anew: nothing from before is where it was.
    fn wake_up(&mut self, hero: Entity) {
        self.hero = hero;
        self.hands = Hands::default();
        self.feet = Feet::default();
        self.errand = None;
        self.think = self.now + self.habits.react;
        self.dropped.clear();
        self.come_home();
        self.mark.1 = self.now;
        self.quiet = 10.0;
    }

    fn go_on(&mut self, world: &mut World, intent: &mut Intent) -> Option<Wish> {
        let chapter = world.resource::<ActiveChapter>().0;
        if chapter != self.chapter {
            self.chapter = chapter;
            self.weighed.clear();
        }
        let sight = self.eyes.look(world, self.hero)?;
        if world.get::<Vitals>(self.hero)?.dead {
            return None;
        }
        let fights = sight.foes.iter().any(|foe| foe.fights);
        self.quiet = if fights { 0.0 } else { self.quiet + STEP };
        if self.mark.0.distance(sight.at) > 1.5 || fights {
            self.mark = (sight.at, self.now);
        }
        let mut wish = None;
        let mut walk = Vec2::ZERO;
        let mut prey = None;
        if !fights {
            wish = self.tend(world);
            if wish.is_none() {
                wish = self.set_out(world, &sight);
            }
            (walk, prey) = self.run_errand(world, &sight, intent);
        }
        self.fight(world, &sight, walk, prey, intent);
        wish
    }

    /// Decides what to do next while nobody fights.
    fn set_out(&mut self, world: &mut World, sight: &Sight) -> Option<Wish> {
        if self.now - self.mark.1 > 7.0 {
            self.give_up(sight);
        }
        if self.now < self.think {
            return None;
        }
        self.think = self.now + 0.25;
        self.dropped.retain(|_, until| *until > self.now);
        // What was begun is finished, as long as it is there.
        let still = match self.errand {
            Some(Errand::Fetch(thing, _)) => sight.lying.iter().any(|own| own.body == thing),
            Some(Errand::Use(thing, _)) => {
                let journey = world.resource::<Journey>();
                let found = self.things.get(world, thing);
                found.is_ok_and(|(_, own, _)| own.bar(journey).is_none())
                    && !self.dropped.contains_key(&thing)
            }
            _ => false,
        };
        if still {
            return None;
        }
        self.errand = self.near_errand(world, sight);
        if self.errand.is_some() || self.quiet < self.habits.breath {
            return None;
        }
        if let Some(next) = self.wander(world, sight) {
            self.errand = Some(Errand::Go(next));
            return None;
        }
        let next = self.next_of_story(world, sight);
        if let Some((_, true)) = next
            && self.wants_rest(world)
        {
            return Some(Wish::Travel("well".into()));
        }
        self.errand = next.map(|(errand, _)| errand);
        None
    }

    /// Something in the picture that is worth the way.
    fn near_errand(&mut self, world: &World, sight: &Sight) -> Option<Errand> {
        let room = world.get::<Gear>(self.hero)?.bag.len() < ROOM;
        let life = sight.life;
        let open = |thing: &Entity| !self.dropped.contains_key(thing);
        let lying = sight
            .lying
            .iter()
            .filter(|own| match own.what {
                Prize::Thing => room,
                Prize::Gold => true,
                Prize::Life => life < 0.9,
            })
            .filter(|own| open(&own.body) && own.at.distance(sight.at) < 13.0)
            .min_by(|a, b| {
                let far = |own: Vec2| own.distance(sight.at);
                far(a.at).total_cmp(&far(b.at))
            });
        if let Some(own) = lying {
            return Some(Errand::Fetch(own.body, own.at));
        }
        let journey = world.resource::<Journey>();
        let arsenal = world.get::<Arsenal>(self.hero)?;
        let level = world.get::<Growth>(self.hero)?.level;
        let practised = self.person != Person::New;
        let business = self.has_business(world);
        let wanted = |thing: &Thing| match thing {
            Thing::Chest { .. } | Thing::Page(_) => true,
            Thing::Shrine(_) => practised || journey.step > 2,
            Thing::Well => {
                life < 0.85 || arsenal.flasks < FLASKS - 1.0 || {
                    // Whoever knows such games drinks once, to be able to come back here.
                    practised && !journey.has_used("well")
                }
            }
            Thing::Rift { .. } => practised && level >= 4 && life > 0.7 && arsenal.flasks >= 2.0,
            Thing::Folk(id) => id == "vey" && business,
            _ => false,
        };
        let things = self.things.iter(world);
        let near = things
            .filter(|(_, own, _)| own.bar(journey).is_none() && wanted(&own.placing.what))
            .map(|(thing, _, place)| (thing, place.translation.xz()))
            .filter(|(thing, at)| open(thing) && at.distance(sight.at) < 15.0)
            .min_by(|a, b| {
                let far = |own: Vec2| own.distance(sight.at);
                far(a.1).total_cmp(&far(b.1))
            });
        if let Some((thing, at)) = near {
            return Some(Errand::Use(thing, at));
        }
        // Nobody walks past enemies that can be seen.
        let ground = world.resource::<Ground>();
        sight
            .foes
            .iter()
            .filter(|foe| open(&foe.body) && foe.at.distance(sight.at) < 14.0)
            .filter(|foe| ground.sees(sight.at, foe.at))
            .min_by(|a, b| {
                let far = |own: Vec2| own.distance(sight.at);
                far(a.at).total_cmp(&far(b.at))
            })
            .map(|foe| Errand::Stalk(foe.body))
    }

    /// Follows an old road out into the wilderness now and then, and comes back the same way.
    fn wander(&mut self, world: &World, sight: &Sight) -> Option<Vec2> {
        while let Some(spot) = self.road.front().copied()
            && spot.distance(sight.at) < 2.5
        {
            self.road.pop_front();
            if self.road.is_empty() && self.trail.first() == Some(&spot) {
                self.come_home();
            }
        }
        if !self.road.is_empty() {
            return self.road.front().copied();
        }
        let here = (sight.at / 5.0).floor().as_ivec2();
        if here != self.looked {
            self.looked = here;
            let arsenal = world.get::<Arsenal>(self.hero)?;
            let level = world.get::<Growth>(self.hero)?.level;
            let fit = sight.life > 0.6 && arsenal.flasks >= 1.5;
            // Whoever knows such games first learns to fight.
            if fit && (level > 2 || self.person == Person::New) {
                let journey = world.resource::<Journey>();
                for (way, site) in roads_from(world, sight.at, SEEN) {
                    if journey.is_quiet(site.square) || self.weighed.contains(&site.square) {
                        continue;
                    }
                    self.weighed.push(site.square);
                    // The farther from the story, the less it tempts.
                    if self
                        .dice
                        .chance(self.habits.curious / (1 + self.deep) as f32)
                    {
                        self.deep += 1;
                        self.trail.extend(&way);
                        self.road = way.into_iter().chain([site.at]).collect();
                        return self.road.front().copied();
                    }
                }
            }
        }
        if self.trail.is_empty() {
            return None;
        }
        self.road = self.trail.iter().rev().copied().collect();
        self.road.front().copied()
    }

    fn come_home(&mut self) {
        self.road.clear();
        self.trail.clear();
        self.deep = 0;
    }

    /// Where the story leads, and whether a great fight waits there.
    fn next_of_story(&mut self, world: &World, sight: &Sight) -> Option<(Errand, bool)> {
        let journey = world.resource::<Journey>();
        let chapter = self.chapter;
        let (tale, map) = (tale(chapter), place(chapter));
        let step = tale.steps.get(journey.step)?;
        let far = |at: Vec2| at.distance(sight.at);
        let things: Vec<(Entity, &'static Thing, &'static str, Vec2, Option<Bar>)> = self
            .things
            .iter(world)
            .map(|(thing, own, stand)| {
                let at = stand.translation.xz();
                let placing = own.placing;
                (thing, &placing.what, placing.at, at, own.bar(journey))
            })
            .collect();
        let use_of = |test: &dyn Fn(&Thing, &str) -> bool| {
            let fits = things.iter().filter(|(_, what, name, ..)| test(what, name));
            fits.filter(|(.., bar)| *bar != Some(Bar::Spent))
                .min_by(|a, b| far(a.3).total_cmp(&far(b.3)))
                .copied()
        };
        let guard_of = |thing: &Thing| match thing {
            Thing::Seal { guard, .. } | Thing::Altar { guard, .. } => Some(guard.clone()),
            _ => None,
        };
        let mut clear: Vec<String> = Vec::new();
        let mut great = false;
        let mut goal = None;
        match &step.want {
            Want::Talk(who) => {
                goal = use_of(&|thing, _| matches!(thing, Thing::Folk(id) if who.contains(id)));
            }
            Want::Clear(packs) => clear.clone_from(packs),
            Want::Seals(_) => goal = use_of(&|thing, _| matches!(thing, Thing::Seal { .. })),
            Want::Use(at) => goal = use_of(&|_, name| name == at),
            Want::Slay(boss) => {
                let mut foes = self.foes.iter(world);
                if let Some((body, ..)) = foes.find(|(_, foe, v, _)| foe.id == boss && !v.dead) {
                    return Some((Errand::Stalk(body), false));
                }
                goal = use_of(
                    &|thing, _| matches!(thing, Thing::Altar { boss: own, .. } if own == boss),
                );
            }
            Want::Leave => goal = use_of(&|thing, _| matches!(thing, Thing::Way { .. })),
            Want::End => {}
        }
        if let Some((thing, what, _, at, bar)) = goal {
            great = matches!(what, Thing::Altar { .. });
            if bar == Some(Bar::Guarded) {
                clear.extend(guard_of(what));
            } else {
                return Some((Errand::Use(thing, at), great));
            }
        }
        let open = map.packs.iter().filter(|pack| {
            clear.iter().any(|own| own == pack.name()) && !journey.has_cleared(pack.name())
        });
        let pack = open.min_by(|a, b| far(a.at()).total_cmp(&far(b.at())))?;
        let boss = |id: &String| crate::foe::foe_kind(id).1.role == crate::foe::Role::Boss;
        great |= pack.members().iter().any(boss);
        if far(pack.at()) > 5.0 {
            return Some((Errand::Go(pack.at()), great));
        }
        // They stood here once: whoever is left has to be searched.
        let number = number_of(chapter, pack.name());
        let left = self
            .foes
            .iter(world)
            .filter(|(_, foe, vitals, _)| foe.pack == number && !vitals.dead)
            .map(|(body, _, _, place)| (body, place.translation.xz()))
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))?;
        self.searched.push(far(left.1));
        Some((Errand::Stalk(left.0), false))
    }

    /// Before a great fight a careful player goes back to the well, if that is worth it.
    fn wants_rest(&self, world: &World) -> bool {
        let known = world.resource::<Journey>().has_used("well");
        let (Some(arsenal), Some(vitals)) = (
            world.get::<Arsenal>(self.hero),
            world.get::<Vitals>(self.hero),
        ) else {
            return false;
        };
        let weak = arsenal.flasks < 1.5 || (arsenal.flasks < 2.5 && vitals.share() < 0.6);
        known && self.person != Person::New && (weak || self.has_business(world))
    }

    /// Moves toward what the errand is about. Says where to walk and whom to strike.
    fn run_errand(
        &mut self,
        world: &World,
        sight: &Sight,
        intent: &mut Intent,
    ) -> (Vec2, Option<Entity>) {
        let ground = world.resource::<Ground>();
        let (now, chapter) = (self.now, self.chapter);
        match self.errand {
            None => (Vec2::ZERO, None),
            Some(Errand::Go(goal) | Errand::Fetch(_, goal)) => {
                (self.feet.toward(ground, chapter, sight.at, goal, now), None)
            }
            Some(Errand::Stalk(body)) => {
                if sight.foes.iter().any(|foe| foe.body == body) {
                    return (Vec2::ZERO, Some(body));
                }
                let Ok((_, _, _, there)) = self.foes.get(world, body) else {
                    self.errand = None;
                    return (Vec2::ZERO, None);
                };
                let goal = there.translation.xz();
                (self.feet.toward(ground, chapter, sight.at, goal, now), None)
            }
            Some(Errand::Use(thing, at)) => {
                let near = world.resource::<Near>();
                if near.thing != Some(thing) {
                    return (self.feet.toward(ground, chapter, sight.at, at, now), None);
                }
                if near.bar.is_none() && now >= self.press {
                    intent.interact = true;
                    self.press = now + 0.5;
                    // Whoever has been asked once has nothing new to say for a while.
                    self.dropped.insert(thing, now + 20.0);
                }
                (Vec2::ZERO, None)
            }
        }
    }

    /// Nothing moves any more: tries something else, and remembers where that was.
    fn give_up(&mut self, sight: &Sight) {
        self.snags.push(Snag {
            time: self.now,
            at: sight.at,
            what: format!("{:?}", self.errand),
        });
        self.mark.1 = self.now;
        let given_up = self.errand.take();
        if let Some(Errand::Fetch(body, _) | Errand::Use(body, _) | Errand::Stalk(body)) = given_up
        {
            self.dropped.insert(body, self.now + 60.0);
        }
        // A stone lies on the road: on to the next stretch of it.
        self.road.pop_front();
        if self.road.is_empty() {
            self.come_home();
        }
        self.feet = Feet::default();
    }

    /// Metres per second the hero walks now.
    fn pace(world: &World, hero: Entity) -> f32 {
        let own = world.entity(hero);
        let (arsenal, sheet, vitals) = (
            own.get::<Arsenal>().expect("a fighter"),
            own.get::<Sheet>().expect("a sheet"),
            own.get::<Vitals>().expect("a life"),
        );
        arsenal.class.pace * vitals.pace() * (1.0 + sheet.get(Stat::Speed))
    }
}
