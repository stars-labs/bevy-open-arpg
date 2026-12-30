//! Fights on a flat field, for what a whole chapter answers too slowly: how fast a pack
//! falls at a level, how long somebody lasts who only stands there, and what each skill,
//! rune, talent and virtue is worth.

use super::watch::{End, Fight, Run, Watch};
use crate::arena::Arena;
use crate::chapter::ChapterId;
use crate::combat::Vitals;
use crate::dice::Dice;
use crate::foe::{self, Foe, Rank};
use crate::harness::player::{Person, Player, Taste};
use crate::hero::{ClassId, Slot, Virtue};
use crate::loot::{Gear, Item, Place, Rarity};
use crate::world::Ground;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

/// Who stands on the field; the first one may be somebody special.
#[derive(Clone, Debug)]
pub struct Bout {
    pub foes: Vec<String>,
    pub rank: Rank,
    pub level: u32,
}

/// Who comes to fight them.
#[derive(Clone, Debug)]
pub struct Champion {
    pub class: ClassId,
    pub person: Person,
    pub level: u32,
    pub taste: Taste,
    /// A legend among the things that are worn.
    pub virtue: Option<Virtue>,
}

/// Seconds after which a fight is given up.
const LIMIT: f32 = 240.0;

/// Puts on what most wear at that level: rarer things with every level.
pub fn dress(gear: &mut Gear, hero: &Champion, dice: &mut Dice) {
    let level = hero.level.saturating_sub(1).max(1);
    for place in Place::ALL {
        let rare = dice.chance((level as f32 - 1.0) / 9.0);
        let rarity = if rare { Rarity::Rare } else { Rarity::Magic };
        gear.bag
            .push(Item::make_for(dice, hero.class, level, rarity, place));
        gear.put_on(gear.bag.len() - 1);
    }
    if let Some(virtue) = hero.virtue {
        let own = |item: &Item| item.legend().is_some_and(|legend| legend.virtue == virtue);
        let mut made = (0..2_000).map(|_| Item::make(dice, hero.class, level, Rarity::Legendary));
        gear.bag
            .push(made.find(own).expect("a legend with that virtue"));
        gear.put_on(gear.bag.len() - 1);
    }
    gear.bag.clear();
}

fn muster(In(bout): In<Bout>, mut commands: Commands, mut dice: ResMut<Dice>, ground: Res<Ground>) {
    for (i, id) in bout.foes.iter().enumerate() {
        let spot =
            Vec2::new(0.0, 11.0) + Vec2::from_angle(i as f32 * 2.4) * (i as f32).sqrt() * 1.7;
        let place = foe::Place {
            at: spot,
            level: bout.level,
            pack: 1,
            facing: dice.between(0.0, std::f32::consts::TAU),
            rank: if i == 0 { bout.rank } else { Rank::Common },
        };
        foe::spawn(&mut commands, &mut dice, &ground, id, place);
    }
}

/// Sets the field: a hero who stands and has put everything in order, and those who wait
/// for them.
fn field(hero: &Champion, bout: &Bout, seed: u64) -> (Arena, Player) {
    let mut arena = Arena::new(hero.class, hero.level, Ground::flat(2), seed);
    let mut dice = Dice::new(seed.wrapping_mul(7_919));
    let body = arena.hero;
    arena.change::<Gear>(body, |gear| dress(gear, hero, &mut dice));
    let mut player = Player::new(&mut arena, hero.person, hero.taste, seed);
    for _ in 0..240 {
        player.play(&mut arena);
        arena.step();
    }
    let world = arena.app.world_mut();
    world
        .run_system_once_with(muster, bout.clone())
        .expect("a field");
    (arena, player)
}

fn anybody_left(arena: &mut Arena) -> bool {
    let world = arena.app.world_mut();
    let mut foes = world.query_filtered::<&Vitals, With<Foe>>();
    foes.iter(world).any(|vitals| !vitals.dead)
}

/// Prints every wound of the last step.
fn tell(arena: &Arena, clock: f32) {
    let world = arena.app.world();
    let name = |body: Entity| match world.get::<Foe>(body) {
        Some(foe) => format!("{} {body}", foe.id),
        None if body == arena.hero => "hero".into(),
        None => "companion".into(),
    };
    for (_, hurt) in &arena.hurts {
        let by = hurt.by.map_or("ground".into(), name);
        let life = world.get::<Vitals>(hurt.to).map_or(0.0, Vitals::share);
        let lost = hurt.life + hurt.barrier;
        let far = arena.at(arena.hero).distance(hurt.at.xz());
        let to = name(hurt.to);
        println!(
            "{clock:6.2} {by:>20} {:?} {to:<20} -{lost:.0}, {:.0} % left, {far:.1} m{}",
            hurt.source,
            life * 100.0,
            if hurt.killed { ", falls" } else { "" }
        );
    }
}

/// One fight from the first glance to the last blow.
pub fn fight(hero: &Champion, bout: &Bout, seed: u64, told: bool) -> (Fight, Run) {
    let (mut arena, mut player) = field(hero, bout, seed);
    let mut run = Run::new(hero.class, hero.person, seed, ChapterId::default());
    let mut watch = Watch::new(&mut arena, &mut run);
    let body = arena.hero;
    while watch.clock() < LIMIT {
        player.play(&mut arena);
        arena.step();
        if told {
            tell(&arena, watch.clock());
        }
        watch.look(&mut arena);
        if arena.get::<Vitals>(body).dead || !anybody_left(&mut arena) {
            break;
        }
    }
    let end = if watch.clock() < LIMIT {
        End::Done
    } else {
        End::Late
    };
    watch.close(end);
    // A pause in the middle does not make two fights of it.
    let mut fights = run.fights.iter();
    let mut whole = fights.next().cloned().unwrap_or_default();
    for more in fights {
        whole.secs = more.begin + more.secs - whole.begin;
        whole.lowest = whole.lowest.min(more.lowest);
        whole.lost += more.lost;
        whole.flasks += more.flasks;
        whole.skills += more.skills;
        whole.fell |= more.fell;
        whole.dull = whole.dull.max(more.dull);
        whole.dry = whole.dry.max(more.dry);
    }
    (whole, run)
}

/// Seconds until somebody falls who only stands in the middle of a pack.
pub fn stand_still(hero: &Champion, bout: &Bout, seed: u64) -> f32 {
    let (mut arena, _) = field(hero, bout, seed);
    let body = arena.hero;
    *arena.intent() = default();
    arena.put(Vec2::new(0.0, 8.0));
    let mut hurt = None;
    for frame in 0..(LIMIT * 60.0) as u32 {
        arena.step();
        let vitals = arena.get::<Vitals>(body);
        if vitals.share() < 1.0 && hurt.is_none() {
            hurt = Some(frame);
        }
        if vitals.dead {
            return (frame - hurt.unwrap_or(frame)) as f32 / 60.0;
        }
    }
    LIMIT
}

/// One thing a hero may have or lack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Skill(usize),
    Rune(usize, bool),
    /// Of a branch, the talent with that number.
    Talent(usize, usize),
    Virtue(Virtue),
}

impl Part {
    pub fn all(class: ClassId) -> Vec<Self> {
        let skills = class.class().skills.len();
        let runes = (0..skills).flat_map(|i| [Self::Rune(i, false), Self::Rune(i, true)]);
        let talents = (0..3).flat_map(|b| (0..5).map(move |k| Self::Talent(b, k)));
        (0..skills)
            .map(Self::Skill)
            .chain(runes)
            .chain(talents)
            .chain(Virtue::ALL.map(Self::Virtue))
            .collect()
    }

    pub fn name(self, class: ClassId) -> String {
        let skills = &class.class().skills;
        match self {
            Self::Skill(i) => format!("skill {}", skills[i].id),
            Self::Rune(i, other) => {
                let (first, second) = skills[i].runes;
                let rune = if other { second } else { first };
                format!("rune {} {rune:?}", skills[i].id)
            }
            Self::Talent(branch, k) => {
                let talent = &crate::hero::branches(class)[branch].talents[k];
                format!("talent {branch}.{k} {}", talent.id)
            }
            Self::Virtue(virtue) => format!("virtue {virtue:?}"),
        }
    }

    /// The same hero with it and without it.
    pub fn pair(self, class: ClassId, person: Person, level: u32, seed: u64) -> [Champion; 2] {
        let skills = &class.class().skills;
        let mut taste = Taste::by(&mut Dice::new(seed.wrapping_mul(31)));
        let later = |index: usize| {
            let slot = skills[index].slot;
            let same = skills.iter().filter(|other| other.slot == slot);
            same.map(|other| other.level).max() == Some(skills[index].level)
        };
        // Who chooses a part leans on the skill it belongs to.
        let mut bring = |index: usize| {
            let slot = skills[index].slot;
            if slot != Slot::Great {
                taste.later[slot as usize] = later(index);
            }
            taste.fond = Some(slot);
        };
        match self {
            Self::Skill(index) | Self::Rune(index, _) => bring(index),
            Self::Talent(branch, k) => {
                let talent = &crate::hero::branches(class)[branch].talents[k];
                let changes = talent.changes();
                let index = skills.iter().position(|own| Some(own.id) == changes);
                index.into_iter().for_each(bring);
            }
            Self::Virtue(_) => {}
        }
        let with = Champion {
            class,
            person,
            level,
            taste,
            virtue: None,
        };
        let mut pair = [with.clone(), with];
        match self {
            Self::Skill(index) => pair[1].taste.idle[skills[index].slot as usize] = true,
            Self::Rune(index, second) => {
                pair[0].taste.runes[index] = Some(second);
                pair[1].taste.runes[index] = None;
            }
            Self::Talent(branch, k) => {
                for (own, count) in pair.iter_mut().zip([k + 1, k]) {
                    own.taste.branch = branch;
                    own.taste.talents = count;
                }
            }
            Self::Virtue(virtue) => pair[0].virtue = Some(virtue),
        }
        pair
    }
}

/// The three fights in which parts are compared: such packs as a hero of that level meets.
/// On an open field and well dressed that is too easy, so they are of a higher level.
pub fn trial(hero: u32, level: u32) -> [Bout; 3] {
    let packs: [&[&str]; 3] = if hero < 12 {
        [
            &[
                "skeleton",
                "skeleton",
                "acolyte",
                "skeleton",
                "marksman",
                "bonestalker",
            ],
            &["bonestalker", "skeleton", "skeleton", "acolyte", "marksman"],
            &["brute", "skeleton", "skeleton", "marksman"],
        ]
    } else {
        [
            &[
                "thrall",
                "thrall",
                "thrall",
                "hollowstalker",
                "hollowstalker",
                "choiracolyte",
            ],
            &[
                "hollowstalker",
                "thrall",
                "thrall",
                "choiracolyte",
                "cantor",
            ],
            &["reaver", "thrall", "thrall", "choiracolyte"],
        ]
    };
    let ranks = [Rank::Common, Rank::Champion, Rank::Elite];
    std::array::from_fn(|i| Bout {
        foes: packs[i].iter().map(|id| id.to_string()).collect(),
        rank: ranks[i],
        level,
    })
}
