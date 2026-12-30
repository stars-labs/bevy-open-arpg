//! A player without a screen. It plays the real rules through the same intents and wishes a
//! person gives, sees what the picture shows (`eyes`), needs the time a person needs, and
//! misses what a person misses. It is never told what the dice hold.

mod chart;
mod eyes;
mod hands;
mod purse;
mod story;

use crate::Page;
use crate::arena::{Arena, STEP};
use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::Vitals;
use crate::dice::Dice;
use crate::foe::Foe;
use crate::hero::{Arsenal, FLASKS, Growth, Sheet, Slot, Stat};
use crate::input::Intent;
use crate::loot::{Gear, ROOM};
use crate::quest::{self, Journey, Near, Placing, Thing, Usable, sought};
use crate::wish::Wish;
use crate::world::{Ground, Outpost, place, roads_from};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use chart::Feet;
use eyes::{Eyes, Prize, Sight};
use hands::Hands;
use std::collections::VecDeque;
use story::{Enemy, Stand, Story};

/// Metres of the land that the map in the corner shows, and from which the path to an exit
/// has been seen.
const SEEN: f32 = 19.0;
const PATH: f32 = 45.0;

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
    /// Slots that are never used, and the one whose skill is used before all others.
    pub idle: [bool; 4],
    pub fond: Option<Slot>,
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
            fond: None,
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
    /// Until when something beside the way is gone for; 0 if the errand is the story's.
    keep: f32,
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
    /// A step aside to get free, until when, and how many of them this errand has cost.
    aside: (Vec2, f32),
    tries: u32,
    /// All the life in the picture when it last changed, and when that was.
    blood: (f32, f32),
    /// When the well was last visited for a rest.
    rested: f32,
    press: f32,
    tidy: f32,
    asked: bool,
    pub snags: Vec<Snag>,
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
            keep: 0.0,
            think: 0.0,
            dropped: HashMap::default(),
            road: VecDeque::new(),
            trail: Vec::new(),
            deep: 0,
            weighed: Vec::new(),
            looked: IVec2::MAX,
            mark: (Vec2::ZERO, 0.0),
            aside: (Vec2::ZERO, 0.0),
            tries: 0,
            blood: (0.0, 0.0),
            rested: f32::NEG_INFINITY,
            press: 0.0,
            tidy: 1.0,
            asked: false,
            snags: Vec::new(),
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
            Page::End => {}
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
        let mut sight = self.eyes.look(world, self.hero)?;
        if world.get::<Vitals>(self.hero)?.dead {
            return None;
        }
        let fights = self.let_go(&mut sight);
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
            // Whoever hangs on something steps aside and tries again.
            if walk != Vec2::ZERO && self.now - self.mark.1 > 2.0 {
                if self.now > self.aside.1 + 0.8 {
                    let way = Vec2::from_angle(self.dice.between(0.0, std::f32::consts::TAU));
                    self.aside = (way, self.now + 0.7);
                    self.tries += 1;
                }
                if self.now < self.aside.1 {
                    walk = self.aside.0;
                }
            }
        }
        self.fight(world, &sight, walk, prey, intent);
        wish
    }

    /// Whoever cannot be reached or caught is let go after a while without a blow, also if
    /// they are out of sight now and then. Says whether there is a fight.
    fn let_go(&mut self, sight: &mut Sight) -> bool {
        sight
            .foes
            .retain(|foe| !self.dropped.contains_key(&foe.body));
        let fighting = || sight.foes.iter().filter(|foe| foe.fights);
        if fighting().next().is_none() {
            self.quiet += STEP;
            return false;
        }
        let blood = sight.life + fighting().map(|foe| foe.life).sum::<f32>();
        if self.quiet > 6.0 || (blood - self.blood.0).abs() > 0.002 {
            self.blood = (blood, self.now);
        } else if self.now - self.blood.1 > 12.0 {
            let until = self.now + 30.0;
            self.dropped.extend(fighting().map(|foe| (foe.body, until)));
        }
        self.quiet = 0.0;
        true
    }

    /// Decides what to do next while nobody fights.
    fn set_out(&mut self, world: &mut World, sight: &Sight) -> Option<Wish> {
        if self.now - self.mark.1 > 7.0 || self.tries > 4 {
            self.give_up(world, sight);
        }
        if self.now < self.think {
            return None;
        }
        self.think = self.now + 0.25;
        self.dropped.retain(|_, until| *until > self.now);
        // What was begun is finished, as long as it is there.
        let still = match self.errand {
            Some(Errand::Fetch(thing, _)) => self.goes_on(thing, world.get_entity(thing).is_ok()),
            Some(Errand::Stalk(body)) => {
                let found = self.foes.get(world, body);
                let lives = found.is_ok_and(|(_, _, vitals, _)| !vitals.dead);
                self.goes_on(body, lives)
            }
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
        self.keep = 0.0;
        let near = self.near_errand(world, sight);
        if near.is_some() || self.quiet < self.habits.breath {
            self.take_on(near);
            self.keep = self.now + 9.0;
            return None;
        }
        if let Some(next) = self.wander(world, sight) {
            self.take_on(Some(Errand::Go(next)));
            return None;
        }
        let next = self.next_of_story(world, sight);
        if let Some((_, true)) = next
            && self.wants_rest(world)
        {
            self.rested = self.now;
            return Some(Wish::Travel("well".into()));
        }
        self.take_on(next.map(|(errand, _)| errand));
        None
    }

    /// Somebody or something beside the way is gone for until the hero is there, even if it
    /// leaves the picture meanwhile. What takes too long is let be.
    fn goes_on(&mut self, own: Entity, there: bool) -> bool {
        let late = self.now > self.keep;
        if there && late && self.keep > 0.0 {
            self.dropped.insert(own, self.now + 30.0);
        }
        there && !late
    }

    fn take_on(&mut self, errand: Option<Errand>) {
        if errand != self.errand {
            self.errand = errand;
            self.tries = 0;
        }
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
        let wanted = |own: &Placing| match &own.what {
            Thing::Chest { .. } | Thing::Page(_) => true,
            Thing::Shrine(_) => practised || journey.step > 2,
            Thing::Well => {
                life < 0.85 || arsenal.flasks < FLASKS - 1.0 || {
                    // Whoever knows such games drinks once, to be able to come back here.
                    practised && !journey.has_used(own.at)
                }
            }
            Thing::Rift { .. } => practised && level >= 4 && life > 0.7 && arsenal.flasks >= 2.0,
            Thing::Folk(id) => business && quest::person(id).is_some_and(|who| who.trades),
            _ => false,
        };
        let ground = world.resource::<Ground>();
        // What stands behind a wall is not seen; its own stones do not hide it. The map
        // shows the well and the merchant.
        let seen = |what: &Thing, at: Vec2| {
            let way = at - sight.at;
            let marked = matches!(what, Thing::Well | Thing::Folk(_));
            let open = || ground.sees(sight.at, at - way.clamp_length_max(1.5));
            way.length() < 15.0 && (marked || open())
        };
        let things = self.things.iter(world);
        let near = things
            .filter(|(_, own, _)| own.bar(journey).is_none() && wanted(own.placing))
            .filter(|(_, own, place)| seen(&own.placing.what, place.translation.xz()))
            .map(|(thing, _, place)| (thing, place.translation.xz()))
            .filter(|(thing, _)| open(thing))
            .min_by(|a, b| {
                let far = |own: Vec2| own.distance(sight.at);
                far(a.1).total_cmp(&far(b.1))
            });
        if let Some((thing, at)) = near {
            return Some(Errand::Use(thing, at));
        }
        // Nobody walks past enemies that can be seen.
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
        let sought: Vec<Outpost> = sought(world.resource::<Journey>(), self.chapter).collect();
        // Nobody leaves a place the story asks for before its guards have fallen.
        if sought
            .iter()
            .any(|own| own.site.at.distance(sight.at) < 16.0)
        {
            return None;
        }
        let leaves = sought.iter().any(|own| own.exit.distance(sight.at) < 3.0);
        let here = (sight.at / 5.0).floor().as_ivec2();
        if here != self.looked || leaves {
            self.looked = here;
            let arsenal = world.get::<Arsenal>(self.hero)?;
            let level = world.get::<Growth>(self.hero)?.level;
            let fit = sight.life > 0.6 && arsenal.flasks >= 1.5;
            // Whoever knows such games first learns to fight.
            let bold = fit && (level > 2 || self.person == Person::New);
            if bold || leaves {
                let journey = world.resource::<Journey>();
                let map = place(self.chapter);
                let is_exit = |at: Vec2| map.exits().any(|(_, exit)| exit.at().distance(at) < 1.0);
                for (way, site) in roads_from(world, sight.at, PATH) {
                    let known = way[0].distance(sight.at) < SEEN || is_exit(way[0]);
                    let must = sought.iter().any(|own| own.site.square == site.square);
                    let weighed = self.weighed.contains(&site.square) && !must;
                    if !known || journey.is_quiet(site.square) || weighed || !(bold || must) {
                        continue;
                    }
                    self.weighed.push(site.square);
                    // The farther from the story, the less it tempts.
                    let share = self.habits.curious / (1 + self.deep) as f32;
                    if must || self.dice.chance(share) {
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
    fn next_of_story(&mut self, world: &World, sight: &Sight) -> Option<story::Next> {
        let journey = world.resource::<Journey>();
        let things = self.things.iter(world).map(|(thing, own, stand)| Stand {
            thing,
            what: &own.placing.what,
            name: own.placing.at,
            at: stand.translation.xz(),
            bar: own.bar(journey),
        });
        let living = self
            .foes
            .iter(world)
            .filter(|(_, _, vitals, _)| !vitals.dead);
        let foes = living.map(|(body, foe, _, place)| Enemy {
            body,
            id: foe.id,
            pack: foe.pack,
            at: place.translation.xz(),
        });
        let story = Story {
            chapter: self.chapter,
            journey,
            at: sight.at,
            things: things.collect(),
            foes: foes.collect(),
        };
        story.next()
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
        let again = self.now - self.rested > 120.0;
        again && known && self.person != Person::New && (weak || self.has_business(world))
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
    fn give_up(&mut self, world: &World, sight: &Sight) {
        let whom = match self.errand {
            Some(Errand::Stalk(body)) => self.foes.get(world, body).ok(),
            _ => None,
        };
        let whom = whom.map(|(_, foe, _, there)| format!(" {} {:.1}", foe.id, there.translation));
        self.snags.push(Snag {
            time: self.now,
            at: sight.at,
            what: format!("{:?}{}", self.errand, whom.unwrap_or_default()),
        });
        self.mark.1 = self.now;
        self.tries = 0;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foe::{Rank, Role};
    use eyes::Seen;

    #[test]
    fn whoever_shows_up_and_hides_again_without_a_blow_is_let_be() {
        let mut world = World::new();
        let taste = Taste::by(&mut Dice::new(1));
        let nobody = Entity::PLACEHOLDER;
        let mut player = Player::in_place_of(&mut world, nobody, Person::Good, taste, 1);
        let foe = Seen {
            body: nobody,
            at: Vec2::new(0.0, 9.0),
            radius: 0.4,
            life: 1.0,
            rank: Rank::Common,
            role: Role::Shooter,
            fights: true,
        };
        let mut busy = 0.0;
        for second in 0..60 {
            let shows = second % 9 < 7;
            for _ in 0..60 {
                let mut sight = Sight {
                    at: Vec2::ZERO,
                    life: 1.0,
                    free: true,
                    foes: shows.then(|| foe.clone()).into_iter().collect(),
                    dangers: Vec::new(),
                    lying: Vec::new(),
                    spirit: None,
                };
                player.now += STEP;
                busy += player.let_go(&mut sight) as u32 as f32 * STEP;
            }
        }
        assert!(busy < 15.0, "{busy} s of a minute");
    }
}
