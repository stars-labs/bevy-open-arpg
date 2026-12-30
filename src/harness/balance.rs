//! Measures how the game plays: lets simulated players (`player`) go through it and tells
//! how long fights last, how much they hurt and what they give. See `docs/BALANCE.md`.
//!
//! ```text
//! balance chapter                                      one hero through both chapters
//! balance pack skeleton,acolyte --levels 1,5,10        one fight, the first may be --rank elite
//! balance still skeleton,skeleton --levels 1,5         how long somebody lasts who only stands
//! balance worth --levels 14                            each skill, rune, talent, virtue against none
//! ```
//! All take `--class`, `--player`, `--seeds`, `--from`, `--threads`; `chapter` and `pack` also
//! `--tell`, and `chapter` `--wander 0` (the share of the roads into the wilderness that are
//! followed) and `--chapter 2`, which may stand in the variable CHAPTER as well.

mod field;
mod table;
mod watch;

use super::player::{Person, Player, Taste};
use crate::arena::Arena;
use crate::chapter::ChapterId;
use crate::dice::Dice;
use crate::foe::Rank;
use crate::hero::ClassId;
use crate::loot::Gear;
use bevy::tasks::{AsyncComputeTaskPool, TaskPoolBuilder};
use field::{Bout, Champion, Part};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use watch::{End, Run, Watch};

/// What the command line asks for.
#[derive(Clone, Debug)]
struct Order {
    classes: Vec<ClassId>,
    persons: Vec<Person>,
    seeds: std::ops::Range<u64>,
    threads: usize,
    /// Minutes of play after which a run is given up.
    limit: f32,
    /// Tells every run as a story of its own, and every wound of a single fight.
    tell: bool,
    levels: Vec<u32>,
    /// By how many levels those who show what a part is worth stand above the hero.
    above: u32,
    rank: Rank,
    /// Only parts whose name holds this.
    only: String,
    /// Only this chapter, 1 or 2; both if it is empty.
    chapter: String,
    wander: Option<f32>,
}

impl Order {
    fn read(args: impl Iterator<Item = String>) -> Self {
        let mut order = Self {
            classes: ClassId::ALL.to_vec(),
            persons: Person::ALL.to_vec(),
            seeds: 1..9,
            threads: 10,
            limit: 45.0,
            tell: false,
            levels: vec![1, 4, 8, 12],
            above: 4,
            rank: Rank::Common,
            only: String::new(),
            chapter: std::env::var("CHAPTER").unwrap_or_default(),
            wander: None,
        };
        let (mut from, mut count) = (1, 8);
        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            let mut value = || args.next().unwrap_or_else(|| panic!("{arg} needs a value"));
            match arg.as_str() {
                "--class" => {
                    let name = value();
                    let own = ClassId::ALL
                        .into_iter()
                        .find(|class| format!("{class:?}").eq_ignore_ascii_case(&name));
                    order.classes = vec![own.unwrap_or_else(|| panic!("no class {name}"))];
                }
                "--player" => {
                    let name = value();
                    let own = Person::parse(&name);
                    order.persons = vec![own.unwrap_or_else(|| panic!("no player {name}"))];
                }
                "--seeds" => count = value().parse().expect("a number of seeds"),
                "--from" => from = value().parse().expect("the first seed"),
                "--threads" => order.threads = value().parse().expect("a number of threads"),
                "--limit" => order.limit = value().parse().expect("minutes"),
                "--tell" => order.tell = true,
                "--levels" => {
                    let levels = value();
                    let levels = levels.split(',').map(|own| own.parse().expect("a level"));
                    order.levels = levels.collect();
                }
                "--above" => order.above = value().parse().expect("a number of levels"),
                "--rank" => {
                    order.rank = match value().as_str() {
                        "champion" => Rank::Champion,
                        "elite" => Rank::Elite,
                        _ => Rank::Common,
                    }
                }
                "--only" => order.only = value(),
                "--chapter" => order.chapter = value(),
                "--wander" => order.wander = Some(value().parse().expect("a share")),
                _ => panic!("what is {arg}?"),
            }
        }
        order.seeds = from..from + count;
        order
    }
}

pub fn balance(mut args: impl Iterator<Item = String>) {
    let what = args.next().unwrap_or_else(|| "chapter".into());
    let mut foes = Vec::new();
    if matches!(what.as_str(), "pack" | "still") {
        let names = args.next().expect("the names of the foes");
        foes.extend(names.split(',').map(str::to_string));
    }
    let order = Order::read(args);
    // Every hero waits for their own land.
    let builders = TaskPoolBuilder::new().num_threads(order.threads);
    AsyncComputeTaskPool::get_or_init(|| builders.build());
    match what.as_str() {
        "chapter" => chapter(&order),
        "pack" => pack(&order, foes),
        "still" => still(&order, foes),
        "worth" => worth(&order),
        _ => panic!("balance chapter, pack, still or worth, not {what}"),
    }
}

/// Everybody walks through the chapters.
fn chapter(order: &Order) {
    let mut jobs = Vec::new();
    for class in &order.classes {
        for person in &order.persons {
            jobs.extend(order.seeds.clone().map(|seed| (*class, *person, seed)));
        }
    }
    let both = [ChapterId::AshenReliquary, ChapterId::HollowBastion];
    let chapters = match order.chapter.as_str() {
        "" => &both[..],
        "1" => &both[..1],
        "2" => &both[1..],
        other => panic!("there is no chapter {other}"),
    };
    let begin = Instant::now();
    let runs = side_by_side(&jobs, order.threads, |(class, person, seed)| {
        walk(*class, *person, *seed, chapters, order)
    });
    let runs = runs.concat();
    if order.tell {
        runs.iter().for_each(table::tell);
    }
    for chapter in chapters {
        let own: Vec<Run> = runs
            .iter()
            .filter(|run| run.chapter == *chapter)
            .cloned()
            .collect();
        table::of_chapter(*chapter, &own);
    }
    println!(
        "{} heroes in {:.0} s",
        jobs.len(),
        begin.elapsed().as_secs_f32()
    );
}

/// Everybody of the order at every level, once for each seed.
fn heroes(order: &Order) -> Vec<(Champion, u64)> {
    let mut all = Vec::new();
    for level in &order.levels {
        for class in &order.classes {
            for person in &order.persons {
                all.extend(order.seeds.clone().map(|seed| {
                    let hero = Champion {
                        class: *class,
                        person: *person,
                        level: *level,
                        taste: Taste::by(&mut Dice::new(seed.wrapping_mul(977))),
                        virtue: None,
                    };
                    (hero, seed)
                }));
            }
        }
    }
    all
}

/// One fight at several levels.
fn pack(order: &Order, foes: Vec<String>) {
    let jobs = heroes(order);
    let fights = side_by_side(&jobs, order.threads, |(hero, seed)| {
        let bout = Bout {
            foes: foes.clone(),
            rank: order.rank,
            level: hero.level,
        };
        field::fight(hero, &bout, *seed, order.tell)
    });
    println!("{:?} {}", order.rank, foes.join(" "));
    table::of_fights(&jobs, &fights);
}

/// Somebody stands in the middle of a pack and does nothing.
fn still(order: &Order, foes: Vec<String>) {
    let jobs = heroes(order);
    let secs = side_by_side(&jobs, order.threads, |(hero, seed)| {
        let bout = Bout {
            foes: foes.clone(),
            rank: order.rank,
            level: hero.level,
        };
        field::stand_still(hero, &bout, *seed)
    });
    println!("standing still among {}", foes.join(" "));
    table::of_stillness(&jobs, &secs);
}

/// Every part of every class against its absence, in three fights each.
fn worth(order: &Order) {
    let mut parts = Vec::new();
    for class in &order.classes {
        for part in Part::all(*class) {
            if part.name(*class).contains(&order.only) {
                parts.extend(order.levels.iter().map(|level| (*class, part, *level)));
            }
        }
    }
    // The new one gets hurt and shows what protects, the practised one uses what is ready.
    let persons = match &order.persons[..] {
        [only] => vec![*only],
        _ => vec![Person::New, Person::Practised],
    };
    let mut jobs = Vec::new();
    for (class, part, level) in &parts {
        for seed in order.seeds.clone() {
            for person in &persons {
                for hero in part.pair(*class, *person, *level, seed) {
                    let bouts = field::trial(*level, *level + order.above);
                    jobs.extend(bouts.map(|bout| (hero.clone(), bout, seed)));
                }
            }
        }
    }
    let fights = side_by_side(&jobs, order.threads, |(hero, bout, seed)| {
        field::fight(hero, bout, *seed, false).0
    });
    let each = fights.len() / parts.len().max(1);
    for ((class, part, level), fights) in parts.iter().zip(fights.chunks(each)) {
        table::of_worth(*class, *part, *level, fights);
    }
}

/// Does all jobs, some at a time; the answers stand in the order of the jobs.
fn side_by_side<J: Sync, R: Send>(
    jobs: &[J],
    threads: usize,
    work: impl Fn(&J) -> R + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, jobs.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(job) = jobs.get(index) else { break };
                    let result = work(job);
                    done.lock().expect("the answers").push((index, result));
                }
            });
        }
    });
    let mut done = done.into_inner().expect("the answers");
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}

/// One player goes with one hero from the first camp to the end of the last chapter.
fn walk(
    class: ClassId,
    person: Person,
    seed: u64,
    chapters: &[ChapterId],
    order: &Order,
) -> Vec<Run> {
    let new = |chapter: &ChapterId| Run::new(class, person, seed, *chapter);
    let mut runs: Vec<Run> = chapters.iter().map(new).collect();
    let mut begun = 0;
    // A run that breaks off keeps the end that a new one has.
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let mut taste = Taste::by(&mut Dice::new(seed.wrapping_mul(977) + class as u64));
        taste.wander = order.wander;
        let level = if chapters[0] == ChapterId::AshenReliquary {
            1
        } else {
            SECOND
        };
        let mut arena = Arena::on_map(class, level, chapters[0], seed);
        if level > 1 {
            let hero = Champion {
                class,
                person,
                level,
                taste,
                virtue: None,
            };
            let mut dice = Dice::new(seed);
            let body = arena.hero;
            arena.change::<Gear>(body, |gear| field::dress(gear, &hero, &mut dice));
        }
        let mut player = Player::new(&mut arena, person, taste, seed);
        for run in &mut runs {
            begun += 1;
            let mut watch = Watch::new(&mut arena, run);
            let end = go_through(&mut arena, &mut player, &mut watch, order.limit);
            watch.close(end);
            run.snags = std::mem::take(&mut player.snags);
            if end != End::Done {
                break;
            }
        }
    }));
    runs.truncate(begun);
    runs
}

/// The level at which the second chapter begins, for those who do not come from the first.
const SECOND: u32 = 10;

fn go_through(arena: &mut Arena, player: &mut Player, watch: &mut Watch, limit: f32) -> End {
    loop {
        player.play(arena);
        arena.step();
        watch.look(arena);
        if watch.is_over(arena) {
            return End::Done;
        }
        // Stuck for good: nothing has helped several times in a row.
        let lost = player.snags.iter().rev().take(6);
        let first = lost.clone().next_back().map_or(0.0, |snag| snag.time);
        if lost.count() == 6 && player.now() - first < 60.0 {
            return End::Stuck;
        }
        if watch.clock() > limit * 60.0 {
            return End::Late;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_plays_the_same_way() {
        let run = || {
            let chapter = [ChapterId::AshenReliquary];
            let order = Order::read(["--limit", "1.5"].map(String::from).into_iter());
            let runs = walk(ClassId::Warden, Person::Practised, 3, &chapter, &order);
            let run = &runs[0];
            assert_eq!(run.end, End::Late);
            (run.fights.len(), run.secs, run.wounds())
        };
        assert_eq!(run(), run());
    }
}
