//! The tables of what was measured.

use super::field::{Champion, Part};
use super::watch::{End, Fight, Run};
use crate::chapter::ChapterId;
use crate::combat::Attack;
use crate::foe::{Rank, Role, foe_kind};
use crate::harness::player::Person;
use crate::hero::ClassId;

fn mean(values: impl IntoIterator<Item = f32>) -> Option<f32> {
    let (mut sum, mut count) = (0.0, 0);
    for value in values {
        sum += value;
        count += 1;
    }
    (count > 0).then_some(sum / count as f32)
}

/// The value in the middle.
fn middle(values: impl IntoIterator<Item = f32>) -> Option<f32> {
    let mut all: Vec<f32> = values.into_iter().collect();
    all.sort_by(f32::total_cmp);
    (!all.is_empty()).then(|| all[all.len() / 2])
}

/// A number in a column, or a dash where there is none.
fn cell(value: Option<f32>, width: usize, digits: usize) -> String {
    match value {
        Some(value) => format!("{value:>width$.digits$}"),
        None => format!("{:>width$}", "-"),
    }
}

/// Seconds of the fights against one pack, by who is the greatest in it.
fn packs(runs: &[&Run], rank: Rank) -> Option<f32> {
    let fights = runs.iter().flat_map(|run| &run.fights);
    let fights = fights
        .filter(|fight| fight.rank == rank && fight.packs.len() == 1)
        .filter(|fight| fight.foes > 1 && !fight.fell);
    middle(fights.map(|fight| fight.secs))
}

/// Seconds from the first wound to the last of those of whom that is true.
fn stood(runs: &[&Run], of: impl Fn(&str, Rank) -> bool) -> Option<f32> {
    let all = runs.iter().flat_map(|run| &run.stood);
    middle(
        all.filter(|(id, rank, _)| of(id, *rank))
            .map(|(.., secs)| *secs),
    )
}

/// The bosses of a chapter in the order in which they are met.
fn bosses(chapter: ChapterId) -> [&'static str; 2] {
    match chapter {
        ChapterId::AshenReliquary => ["vhal", "malrec"],
        ChapterId::HollowBastion => ["vesper", "nyxara"],
    }
}

/// Shares of life that a blow costs, from those attacks of whom that is true.
fn blow(runs: &[&Run], of: impl Fn(&str, &str) -> bool) -> Option<f32> {
    let blows = runs.iter().flat_map(|run| &run.blows);
    let blows = blows
        .filter(|((id, look), _)| of(id, look))
        .flat_map(|(_, shares)| shares);
    mean(blows.map(|share| share * 100.0))
}

/// Everything somebody can do.
fn attacks(id: &str) -> impl Iterator<Item = &'static Attack> {
    let kind = foe_kind(id).1;
    let often = kind.attacks.iter().map(|own| &own.attack);
    often.chain(kind.turns.iter().map(|turn| &turn.attack))
}

/// Whether the ground shows where this attack will hit.
fn is_marked(id: &str, look: &str) -> bool {
    attacks(id).any(|attack| attack.tell && attack.look == look)
}

fn is_plain(id: &str) -> bool {
    !matches!(foe_kind(id).1.role, Role::Boss | Role::Heavy)
}

pub fn of_chapter(chapter: ChapterId, runs: &[Run]) {
    if runs.is_empty() {
        return;
    }
    let bosses = bosses(chapter);
    println!("{chapter:?}");
    println!(
        "{:<12}{:<10}{:>5}{:>6}{:>6}{:>6} |{:>5}{:>5}{:>5} |{:>5}{:>5}{:>7}{:>7} |{:>5}{:>5}{:>6}{:>6}{:>6} |{:>6}{:>6}{:>5}{:>5} |{:>6}{:>6}{:>6}{:>6}{:>7}{:>6}",
        "class",
        "player",
        "done",
        "min",
        "falls",
        "level",
        "pack",
        "+ch",
        "+el",
        "ch",
        "el",
        bosses[0],
        bosses[1],
        "<40%",
        "lost",
        "blow%",
        "1st%",
        "2nd%",
        "hits1",
        "hits2",
        "dull",
        "dry",
        "flask",
        "each",
        "worn",
        "rare",
        "legend",
        "deals",
    );
    let mut groups: Vec<(ClassId, Person)> = Vec::new();
    for run in runs {
        if !groups.contains(&(run.class, run.person)) {
            groups.push((run.class, run.person));
        }
    }
    for (class, person) in &groups {
        let own: Vec<&Run> = runs
            .iter()
            .filter(|run| (run.class, run.person) == (*class, *person))
            .collect();
        line(&format!("{class:?}"), &format!("{person:?}"), &own);
    }
    for person in Person::ALL {
        let own: Vec<&Run> = runs.iter().filter(|run| run.person == person).collect();
        if !own.is_empty() && groups.len() > 1 {
            line("all", &format!("{person:?}"), &own);
        }
    }
    println!();
    for person in Person::ALL {
        let own: Vec<&Run> = runs.iter().filter(|run| run.person == person).collect();
        if !own.is_empty() {
            way(person, &own);
        }
    }
    trouble(runs);
}

fn line(class: &str, person: &str, runs: &[&Run]) {
    let bosses = bosses(runs[0].chapter);
    let early = runs[0].chapter == ChapterId::AshenReliquary;
    let done: Vec<&&Run> = runs.iter().filter(|run| run.end == End::Done).collect();
    let fights: Vec<&Fight> = runs.iter().flat_map(|run| &run.fights).collect();
    // The first levels of a chapter, and the rest.
    let edge = if early { 4 } else { 13 };
    let hits = |early: bool| {
        let own = fights.iter().filter(|fight| (fight.level < edge) == early);
        mean(own.filter_map(|fight| fight.strikes))
    };
    let every = mean(
        done.iter()
            .map(|run| run.secs / 60.0 / run.better.len().max(1) as f32),
    );
    let first = |index: usize| {
        let come = runs.iter().filter_map(|run| run.first[index]);
        middle(come.map(|time| time / 60.0))
    };
    let legends = runs.iter().filter(|run| run.first[1].is_some()).count();
    let low = fights.iter().filter(|fight| fight.lowest < 0.4).count();
    let great: Vec<&&Fight> = fights.iter().filter(|fight| fight.foes > 2).collect();
    println!(
        "{class:<12}{person:<10}{:>5}{}{}{} |{}{}{} |{}{}{}{} |{:>5.0}{}{}{}{} |{}{}{}{} |{}{}{}{}{:>6.0}%{}",
        format!("{}/{}", done.len(), runs.len()),
        cell(mean(done.iter().map(|run| run.secs / 60.0)), 6, 1),
        cell(mean(runs.iter().map(|run| run.falls.len() as f32)), 6, 1),
        cell(mean(done.iter().map(|run| run.level() as f32)), 6, 1),
        cell(packs(runs, Rank::Common), 5, 0),
        cell(packs(runs, Rank::Champion), 5, 0),
        cell(packs(runs, Rank::Elite), 5, 0),
        cell(stood(runs, |_, rank| rank == Rank::Champion), 5, 0),
        cell(stood(runs, |_, rank| rank == Rank::Elite), 5, 0),
        cell(stood(runs, |id, _| id == bosses[0]), 7, 0),
        cell(stood(runs, |id, _| id == bosses[1]), 7, 0),
        low as f32 / fights.len().max(1) as f32 * 100.0,
        cell(mean(great.iter().map(|fight| fight.lost * 100.0)), 5, 0),
        cell(blow(runs, |id, _| is_plain(id)), 6, 1),
        cell(
            blow(runs, |id, look| id == bosses[0] && is_marked(id, look)),
            6,
            1
        ),
        cell(
            blow(runs, |id, look| id == bosses[1] && is_marked(id, look)),
            6,
            1
        ),
        cell(hits(true), 6, 1),
        cell(hits(false), 6, 1),
        cell(fights.iter().map(|fight| fight.dull).reduce(f32::max), 5, 0),
        cell(mean(fights.iter().map(|fight| fight.dry)), 5, 1),
        cell(
            mean(
                runs.iter()
                    .flat_map(|run| &run.drunk)
                    .map(|share| share * 100.0)
            ),
            6,
            0
        ),
        cell(mean(great.iter().map(|fight| fight.flasks as f32)), 6, 2),
        cell(every, 6, 1),
        cell(first(0), 6, 1),
        legends as f32 / runs.len() as f32 * 100.0,
        cell(
            mean(
                runs.iter()
                    .flat_map(|run| &run.visits)
                    .map(|visit| visit.deals as f32)
            ),
            6,
            1
        ),
    );
}

/// The curve of danger along the way.
fn way(person: Person, runs: &[&Run]) {
    println!("the way of the {person:?} player");
    println!(
        "  {:<10}{:>7}{:>7}{:>7}{:>7}{:>8}{:>8}{:>8}{:>8}",
        "place", "fights", "level", "foes", "secs", "lowest%", "lost%", "flasks", "falls"
    );
    let count = runs.len() as f32;
    let mut places: Vec<(&str, Vec<&Fight>)> = Vec::new();
    for fight in runs.iter().flat_map(|run| &run.fights) {
        match places.iter_mut().find(|(place, _)| *place == fight.place) {
            Some((_, own)) => own.push(fight),
            None => places.push((&fight.place, vec![fight])),
        }
    }
    // In the order in which most come there.
    let when = |own: &[&Fight]| middle(own.iter().map(|fight| fight.begin)).unwrap_or(0.0);
    places.sort_by(|a, b| when(&a.1).total_cmp(&when(&b.1)));
    for (place, own) in places {
        let of = |value: &dyn Fn(&Fight) -> f32| mean(own.iter().map(|fight| value(fight)));
        println!(
            "  {place:<10}{:>7.1}{}{}{}{}{}{}{:>8.2}",
            own.len() as f32 / count,
            cell(of(&|fight| fight.level as f32), 7, 1),
            cell(of(&|fight| fight.foes as f32), 7, 1),
            cell(middle(own.iter().map(|fight| fight.secs)), 7, 0),
            cell(of(&|fight| fight.lowest * 100.0), 8, 0),
            cell(of(&|fight| fight.lost * 100.0), 8, 0),
            cell(of(&|fight| fight.flasks as f32), 8, 1),
            own.iter().filter(|fight| fight.fell).count() as f32 / count,
        );
    }
    for boss in bosses(runs[0].chapter) {
        let mut looks: Vec<&str> = attacks(boss).map(|attack| attack.look).collect();
        looks.dedup();
        let of = |look: &str| {
            let own = runs.iter().filter_map(|run| run.blows.get(&(boss, look)));
            let times = own.map(Vec::len).sum::<usize>() as f32 / count;
            let share = blow(runs, |id, own| (id, own) == (boss, look)).unwrap_or(0.0);
            format!("{look} {share:.0} % x {times:.1}")
        };
        let blows: Vec<String> = looks.into_iter().map(of).collect();
        println!("  blows of {boss}: {}", blows.join(", "));
    }
    let mut ends: Vec<(String, u32)> = Vec::new();
    for fell in runs.iter().flat_map(|run| &run.falls) {
        let what = format!("{} at {}", fell.by, fell.place);
        match ends.iter_mut().find(|(own, _)| *own == what) {
            Some((_, times)) => *times += 1,
            None => ends.push((what, 1)),
        }
    }
    ends.sort_by_key(|(_, times)| std::cmp::Reverse(*times));
    for (what, times) in ends.iter().take(8) {
        println!("  slain {times} times by {what}");
    }
    println!();
}

/// Runs that did not come to an end, and places where somebody was stuck.
fn trouble(runs: &[Run]) {
    for run in runs {
        if run.end != End::Done {
            println!(
                "{:?} {:?} seed {}: {:?} after {:.1} min, {} steps done",
                run.class,
                run.person,
                run.seed,
                run.end,
                run.secs / 60.0,
                run.steps.len()
            );
        }
        for snag in run.snags.iter().take(4) {
            println!(
                "  stuck: {:?} {:?} seed {} at {:.1} min, {:.2} {:.2}: {}",
                run.class,
                run.person,
                run.seed,
                snag.time / 60.0,
                snag.at.x,
                snag.at.y,
                snag.what
            );
        }
    }
}

/// Fights on the flat field, a line for each level, class and player.
pub fn of_fights(jobs: &[(Champion, u64)], fights: &[(Fight, Run)]) {
    println!(
        "{:>5} {:<12}{:<10}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}",
        "level",
        "class",
        "player",
        "secs",
        "most",
        "low%",
        "lost%",
        "falls%",
        "flasks",
        "blow%",
        "hits",
        "dry",
    );
    for (jobs, fights) in groups(jobs, fights) {
        let hero = &jobs[0].0;
        let of = |value: &dyn Fn(&Fight) -> f32| mean(fights.iter().map(|(fight, _)| value(fight)));
        let blows = fights
            .iter()
            .flat_map(|(_, run)| run.blows.values().flatten());
        println!(
            "{:>5} {:<12}{:<10}{}{}{}{}{}{}{}{}{}",
            hero.level,
            format!("{:?}", hero.class),
            format!("{:?}", hero.person),
            cell(middle(fights.iter().map(|(fight, _)| fight.secs)), 7, 0),
            cell(
                fights.iter().map(|(fight, _)| fight.secs).reduce(f32::max),
                7,
                0
            ),
            cell(of(&|fight| fight.lowest * 100.0), 7, 0),
            cell(of(&|fight| fight.lost * 100.0), 7, 0),
            cell(of(&|fight| fight.fell as u8 as f32 * 100.0), 7, 0),
            cell(of(&|fight| fight.flasks as f32), 7, 1),
            cell(mean(blows.map(|share| share * 100.0)), 7, 1),
            cell(
                mean(fights.iter().filter_map(|(fight, _)| fight.strikes)),
                7,
                1
            ),
            cell(of(&|fight| fight.dry), 7, 1),
        );
    }
}

/// Jobs that differ only in their seed, with what came of them.
fn groups<'a, T>(
    jobs: &'a [(Champion, u64)],
    results: &'a [T],
) -> impl Iterator<Item = (&'a [(Champion, u64)], &'a [T])> {
    let same = |a: &(Champion, u64), b: &(Champion, u64)| {
        let own = |hero: &Champion| (hero.level, hero.class, hero.person);
        own(&a.0) == own(&b.0)
    };
    let mut done = 0;
    jobs.chunk_by(same).map(move |jobs| {
        let own = &results[done..done + jobs.len()];
        done += jobs.len();
        (jobs, own)
    })
}

pub fn of_stillness(jobs: &[(Champion, u64)], secs: &[f32]) {
    println!(
        "{:>5} {:<12}{:>7}{:>7}{:>7}",
        "level", "class", "secs", "least", "most"
    );
    for (jobs, secs) in groups(jobs, secs) {
        let hero = &jobs[0].0;
        println!(
            "{:>5} {:<12}{}{}{}",
            hero.level,
            format!("{:?}", hero.class),
            cell(middle(secs.iter().copied()), 7, 1),
            cell(secs.iter().copied().reduce(f32::min), 7, 1),
            cell(secs.iter().copied().reduce(f32::max), 7, 1),
        );
    }
}

/// How much faster a hero is with a part than without it, and how much less a fight costs of
/// the own life, each with its standard error. The fights stand in the order hero, with and
/// without, kind of fight.
pub fn of_worth(class: ClassId, part: Part, level: u32, fights: &[Fight]) {
    let pairs = || {
        let both = fights.chunks(6).map(|own| own.split_at(3));
        both.flat_map(|(with, without)| with.iter().zip(without))
    };
    // As ratios, so that one endless fight does not outweigh all others.
    let secs = |fight: &Fight| fight.secs.max(0.5).ln();
    let (longer, sway) = mean_and_error(pairs().map(|(with, own)| secs(with) - secs(own)));
    let (saved, unsure) = mean_and_error(pairs().map(|(with, own)| own.cost() - with.cost()));
    let price = mean(pairs().map(|(_, own)| own.cost()))
        .unwrap_or(0.0)
        .max(0.01);
    let time = mean(pairs().map(|(_, own)| own.secs)).unwrap_or(0.0);
    println!(
        "{:<12}{level:>3}  {:<34}{:>5.0} ±{:<3.0}% faster{:>5.0} ±{:<3.0}% safer   (than {time:.0} s and {:.0} % of the life)",
        format!("{class:?}"),
        part.name(class),
        (1.0 - longer.exp()) * 100.0,
        sway * 100.0,
        saved / price * 100.0,
        unsure / price * 100.0,
        price * 100.0,
    );
}

/// The mean, and how far it may be off.
fn mean_and_error(values: impl Iterator<Item = f32>) -> (f32, f32) {
    let all: Vec<f32> = values.collect();
    let middle = mean(all.iter().copied()).unwrap_or(0.0);
    let squares = all.iter().map(|value| (value - middle).powi(2));
    let sway = squares.sum::<f32>() / (all.len() as f32 - 1.0).max(1.0);
    (middle, (sway / all.len().max(1) as f32).sqrt())
}

/// One run as a story.
pub fn tell(run: &Run) {
    let Run {
        class,
        person,
        seed,
        chapter,
        end,
        ..
    } = run;
    println!("== {class:?} {person:?} seed {seed}, {chapter:?}: {end:?}");
    for (time, what) in &run.story {
        println!("  {:>5.1} {what}", time / 60.0);
    }
    let all: f32 = run.dealt.iter().sum::<f32>().max(1.0);
    println!(
        "  dealt: strikes {:.0} %, skills {:.0} %, virtues {:.0} %, companions {:.0} %",
        run.dealt[0] / all * 100.0,
        run.dealt[1] / all * 100.0,
        run.dealt[2] / all * 100.0,
        run.dealt[3] / all * 100.0,
    );
    println!(
        "  skills: {:?}, {} evasions, {} things",
        run.uses, run.evades, run.things
    );
    println!();
}
