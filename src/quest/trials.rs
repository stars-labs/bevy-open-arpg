//! The story played without a picture, on the real map.

use super::tale::Placing;
use super::*;
use crate::arena::{Arena, STEP};
use crate::chapter::ChapterId;
use crate::dice::Dice;
use crate::hero::{Arsenal, ClassId, Growth, Slot, needed};
use crate::wish::Wish;
use crate::world::{Ground, find_site, ground_of, on_foot};
use bevy::platform::collections::HashMap;
use std::collections::VecDeque;

#[test]
fn a_hand_reaches_everything_there_is_to_use() {
    let far = |chapter: ChapterId, placing: &Placing| {
        let (at, _) = placing.spot(place(chapter));
        on_foot(chapter, at).distance(at) > placing.reach() - 0.3
    };
    let all = ChapterId::ALL.into_iter().flat_map(|chapter| {
        let things = tale(chapter).things.iter();
        things.map(move |own| (chapter, own))
    });
    let lost: Vec<_> = all.filter(|(chapter, own)| far(*chapter, own)).collect();
    assert!(lost.is_empty(), "{lost:?}");
}

/// Puts the hero beside something, where a player can walk to, and uses it.
fn go_and_use(arena: &mut Arena, thing: &str) {
    let world = arena.app.world_mut();
    let mut things = world.query::<(&Usable, &Transform)>();
    let there = things
        .iter(world)
        .find(|(own, _)| own.placing.at == thing)
        .map(|(_, place)| place.translation)
        .expect("the thing");
    let chapter = arena.app.world().resource::<ActiveChapter>().0;
    arena.put(on_foot(chapter, there.xz() + Vec2::new(0.0, 1.6)));
    arena.run(0.2);
    arena.intent().interact = true;
    arena.step();
    // Whatever stands around is looked for on the map of the running chapter.
    let world = arena.app.world_mut();
    let map = place(world.resource::<ActiveChapter>().0);
    for own in world.query::<&Usable>().iter(world) {
        own.placing.spot(map);
    }
    arena.intent().interact = false;
    arena.run(0.3);
}

/// Lets everybody of a pack fall at once.
fn beat(arena: &mut Arena, pack: &str) {
    let chapter = arena.app.world().resource::<ActiveChapter>().0;
    let mut inside = place(chapter).packs.iter();
    let inside = inside.find(|own| own.name() == pack);
    let outside = outposts(chapter).find(|own| own.name == pack);
    let at = inside.map_or_else(|| outside.expect("a pack").site.at, |own| own.at());
    arena.put(at + Vec2::new(0.0, 6.0));
    arena.run(1.0);
    let wild = outside.map(|own| foe::number_in(own.site.square));
    // With a pack of the story fall those who stood on the way to it, and whom a seal has roused.
    let inside = || foe::number_of(chapter, pack);
    arena.strike_down(|foe| match wild {
        Some(own) => foe.pack == own,
        None => foe.pack <= inside() || foe.pack == things::ROUSED_PACK,
    });
    arena.run(0.2);
}

fn step(arena: &Arena) -> usize {
    arena.app.world().resource::<Journey>().step
}

fn seals(arena: &Arena) -> usize {
    arena.app.world().resource::<Journey>().seals
}

/// Metres on foot from here to every spot within so many steps, half a metre apart.
pub fn paces(ground: &Ground, from: Vec2, most: f32) -> HashMap<IVec2, f32> {
    let spot = |node: IVec2| node.as_vec2() * 0.5;
    let start = (from * 2.0).round().as_ivec2();
    let mut found = HashMap::from_iter([(start, 0.0)]);
    let mut open = VecDeque::from([start]);
    while let Some(here) = open.pop_front() {
        let metres = found[&here] + 0.5;
        if metres > most {
            break;
        }
        for side in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            let next = here + side;
            let middle = (spot(here) + spot(next)) / 2.0;
            let free = [middle, spot(next)]
                .iter()
                .all(|at| ground.there(*at) && ground.fits(*at, 0.42));
            if free && !found.contains_key(&next) {
                found.insert(next, metres);
                open.push_back(next);
            }
        }
    }
    found
}

#[test]
fn the_story_leads_everywhere_on_foot_and_without_a_long_way_round() {
    for chapter in ChapterId::ALL {
        let map = place(chapter);
        let things = tale(chapter).things.iter();
        let packs = map.packs.iter();
        let goals: Vec<(&str, Vec2, f32)> = things
            .map(|own| (own.at, own.spot(map).0, own.reach()))
            .chain(packs.map(|pack| (pack.name(), pack.at(), 2.0)))
            .collect();
        let from = map.anchor("spawn").at();
        let low = goals.iter().fold(from, |low, goal| low.min(goal.1)) - 16.0;
        let high = goals.iter().fold(from, |high, goal| high.max(goal.1)) + 16.0;
        let found = paces(&ground_of(chapter, low, high), from, f32::INFINITY);
        let mut long = Vec::new();
        for (name, at, reach) in goals {
            let beside = found
                .iter()
                .filter(|(node, _)| (node.as_vec2() * 0.5).distance(at) < reach)
                .map(|(_, metres)| *metres)
                .min_by(f32::total_cmp);
            let metres = beside.unwrap_or_else(|| panic!("{chapter:?}: no way to {name}"));
            // Along a grid even a straight way is up to 1.4 times as long, and the causeways
            // of the bastion wind over the water.
            let straight = from.distance(at);
            if metres > straight * 2.0 + 8.0 {
                long.push(format!("{metres} m to {name}, {straight:.0} m away"));
            }
        }
        assert!(long.is_empty(), "{chapter:?}: {long:?}");
    }
}

#[test]
fn the_ground_breaks_open_before_the_dead_come_out_of_it() {
    let roused = |arena: &mut Arena| -> Vec<Vec2> {
        let world = arena.app.world_mut();
        let mut foes = world.query::<(&Foe, &Vitals, &Transform)>();
        let ours = foes.iter(world);
        ours.filter(|(foe, own, _)| foe.pack == things::ROUSED_PACK && own.life > 0.0)
            .map(|(_, _, place)| place.translation.xz())
            .collect()
    };
    for chapter in ChapterId::ALL {
        let mut arena = Arena::on_map(ClassId::Warden, 5, chapter, 7);
        arena.get_up();
        arena.change::<Vitals>(arena.hero, |own| own.elusive = f32::INFINITY);
        let mut seals = 0;
        for placing in &tale(chapter).things {
            let Thing::Seal { guard, rouses, .. } = &placing.what else {
                continue;
            };
            if rouses.is_empty() {
                continue;
            }
            seals += 1;
            beat(&mut arena, guard);
            go_and_use(&mut arena, placing.at);
            let world = arena.app.world_mut();
            let shown = world.query::<&things::Roused>().iter(world).next();
            let spots = shown.expect("the ground stirs").spots.clone();
            assert_eq!(spots.len(), rouses.len());
            let mut time = 0.0;
            while roused(&mut arena).is_empty() {
                arena.step();
                time += STEP;
                assert!(time < 5.0, "nobody comes out at {}", placing.at);
            }
            assert!(time > 1.8, "{}: they come after {time:.1} s", placing.at);
            let there = roused(&mut arena);
            assert_eq!(there.len(), spots.len());
            for at in &there {
                let near = spots.iter().any(|spot| spot.distance(*at) < 0.7);
                assert!(
                    near,
                    "{}: one comes out at {at} beside {spots:?}",
                    placing.at
                );
            }
            arena.strike_down(|_| true);
            arena.run(0.5);
        }
        assert!(seals > 0, "no seal of {chapter:?} rouses anybody");
    }
}

#[test]
fn a_level_that_comes_from_reading_opens_its_skill() {
    let mut arena = Arena::on_map(ClassId::Warden, 1, ChapterId::AshenReliquary, 11);
    let hero = arena.hero;
    arena.change::<Growth>(hero, |growth| growth.xp = needed(1) - 1.0);
    go_and_use(&mut arena, "lore_0");
    assert_eq!(arena.get::<Growth>(hero).level, 2);
    assert!(arena.get::<Arsenal>(hero).skill(Slot::Step).is_some());
}

#[test]
fn the_first_chapter_can_be_walked_from_the_camp_to_the_end() {
    let mut arena = Arena::on_map(ClassId::Warden, 9, ChapterId::AshenReliquary, 11);
    assert_eq!(step(&arena), 0);
    go_and_use(&mut arena, "spawn");
    assert_eq!(step(&arena), 1, "after talking");
    beat(&mut arena, "road_a");
    beat(&mut arena, "road_b");
    assert_eq!(step(&arena), 2, "after the road");
    beat(&mut arena, "crossing");
    assert_eq!(step(&arena), 3, "after the crossing");
    beat(&mut arena, "out_west");
    assert_eq!(step(&arena), 3, "one patrol is found");
    beat(&mut arena, "out_east");
    assert_eq!(step(&arena), 4, "both patrols are found");

    go_and_use(&mut arena, "cache");
    assert_eq!(seals(&arena), 0, "guarded");
    for (pack, seal) in [
        ("cache", "cache"),
        ("chapel_b", "fortune"),
        ("sanctum", "weapon_shrine"),
    ] {
        beat(&mut arena, pack);
        go_and_use(&mut arena, seal);
    }
    assert_eq!(step(&arena), 5, "with three seals");
    let blocked = |arena: &Arena| {
        let ground = arena.app.world().resource::<crate::world::Ground>();
        !ground.sees(Vec2::new(0.0, -51.0), Vec2::new(0.0, -59.0))
    };
    assert!(blocked(&arena), "the door is closed");
    go_and_use(&mut arena, "gate");
    assert!(blocked(&arena), "it takes the door time to roll aside");
    arena.run(4.0);
    assert!(!blocked(&arena), "the door is open");
    assert_eq!(step(&arena), 6);
    beat(&mut arena, "nave_a");
    beat(&mut arena, "nave_b");
    assert_eq!(step(&arena), 7, "after the nave");
    go_and_use(&mut arena, "altar");
    arena.run(2.0);
    assert_eq!(step(&arena), 8, "the boss is awake");
    arena.strike_down(|foe| foe.rank == Rank::Boss);
    arena.run(0.2);
    assert_eq!(step(&arena), 9, "the boss has fallen");
    go_and_use(&mut arena, "way");
    let chapter = arena.app.world().resource::<ActiveChapter>().0;
    assert_eq!(chapter, ChapterId::HollowBastion);
    assert_eq!(step(&arena), 0);
}

#[test]
fn the_second_chapter_can_be_walked_to_its_end() {
    let mut arena = Arena::on_map(ClassId::Warden, 14, ChapterId::HollowBastion, 12);
    for (watchman, who) in [
        ("watchman_2", "bound_2"),
        ("watchman_1", "bound_1"),
        ("watchman_3", "bound_3"),
    ] {
        assert_eq!(step(&arena), 0, "before {watchman}");
        arena.app.world_mut().resource_mut::<Speech>().hush();
        go_and_use(&mut arena, watchman);
        let speech = arena.app.world().resource::<Speech>();
        let voice = speech.current().map(|(voice, _)| voice.clone());
        assert_eq!(voice, Some(Voice::Of(who.to_string())));
    }
    assert_eq!(step(&arena), 1, "all three are free");
    go_and_use(&mut arena, "captain");
    assert_eq!(step(&arena), 2, "after the captain");

    beat(&mut arena, "bells");
    go_and_use(&mut arena, "great_bell");
    assert_eq!(step(&arena), 2, "the bell asks for a seal");
    go_and_use(&mut arena, "seal_choir");
    assert_eq!(seals(&arena), 0, "guarded");
    beat(&mut arena, "choir_b");
    go_and_use(&mut arena, "seal_choir");
    assert_eq!((step(&arena), seals(&arena)), (3, 1));
    go_and_use(&mut arena, "great_bell");
    arena.run(2.0);
    for (pack, chest) in [("ossuary", "ossuary_chest"), ("rampart", "lookout_chest")] {
        assert_eq!(step(&arena), 3, "the hammer is broken");
        beat(&mut arena, pack);
        go_and_use(&mut arena, chest);
    }
    assert_eq!(step(&arena), 4, "the hammer is whole");
    go_and_use(&mut arena, "great_bell");
    arena.run(2.0);
    assert_eq!(step(&arena), 5, "Vesper has come");
    arena.strike_down(|foe| foe.rank == Rank::Boss);
    arena.run(0.2);
    assert_eq!(step(&arena), 6, "Vesper has fallen");

    go_and_use(&mut arena, "seal_font");
    assert_eq!(seals(&arena), 1, "the font still burns");
    go_and_use(&mut arena, "font");
    for _ in 0..90 {
        arena.run(1.0);
        arena.strike_down(|_| true);
    }
    go_and_use(&mut arena, "seal_font");
    assert_eq!((step(&arena), seals(&arena)), (7, 2), "the font is out");

    beat(&mut arena, "hall");
    go_and_use(&mut arena, "throne");
    assert_eq!(step(&arena), 7, "the throne asks for all three seals");
    go_and_use(&mut arena, "seal_bell");
    go_and_use(&mut arena, "throne");
    arena.run(2.0);
    assert_eq!((step(&arena), seals(&arena)), (8, 3), "Nyxara has come");
    arena.strike_down(|foe| foe.rank == Rank::Boss);
    arena.run(0.2);
    let page = |arena: &Arena| *arena.app.world().resource::<State<Page>>().get();
    assert_eq!((step(&arena), page(&arena)), (9, Page::None), "last words");
    arena.run(80.0);
    assert_eq!(
        (step(&arena), page(&arena)),
        (10, Page::End),
        "the story is told"
    );
    arena
        .app
        .world_mut()
        .resource_mut::<NextState<Page>>()
        .set(Page::None);
    arena.run(2.0);
    assert_eq!(page(&arena), Page::None, "and is told once");
}

/// Calls Malrec, takes his life down to a share and falls; with how much he had come.
fn fall_before_malrec(arena: &mut Arena, share: f32) -> f32 {
    go_and_use(arena, "altar");
    arena.run(2.0);
    let world = arena.app.world_mut();
    let mut foes = world.query::<(Entity, &Foe)>();
    let malrec = foes.iter(world).find(|(_, foe)| foe.id == "malrec");
    let (malrec, _) = malrec.expect("Malrec");
    let came = arena.get::<Vitals>(malrec).share();
    arena.change::<Vitals>(malrec, |vitals| vitals.life = vitals.most * share);
    arena.change::<Vitals>(arena.hero, |vitals| {
        vitals.life = 0.0;
        vitals.dead = true;
    });
    arena.app.world_mut().write_message(Wish::Rise);
    arena.run(0.5);
    assert!(!arena.get::<Vitals>(arena.hero).dead, "the hero rises");
    came
}

#[test]
fn a_boss_keeps_half_of_the_wounds_of_a_lost_fight() {
    let mut arena = Arena::on_map(ClassId::Warden, 12, ChapterId::AshenReliquary, 15);
    arena.app.world_mut().resource_mut::<Journey>().seals = 3;
    beat(&mut arena, "nave_b");
    let came = [0.4, 0.3, 0.1].map(|share| fall_before_malrec(&mut arena, share));
    for (came, share) in came.into_iter().zip([1.0, 0.7, 0.5]) {
        assert!(
            (came - share).abs() < 0.02,
            "he comes with {came}, not {share}"
        );
    }
}

/// Whether the way that a click finds brings feet from here to a place.
fn a_click_leads(ground: &Ground, from: Vec2, goal: Vec2) -> bool {
    let mut here = from;
    for corner in ground.path(from, goal, 0.42) {
        for _ in 0..200 {
            let gap = corner - here;
            if gap.length() > 0.2 {
                here = ground.walk(here, gap.normalize() * 0.1, 0.42);
            }
        }
    }
    here.distance(goal) < 1.0
}

/// Feet slide into gaps that hardly leave room for the body, and behind altars: a click has
/// to lead out of there as keys do.
#[test]
fn nobody_is_caught_where_a_click_leads_nowhere() {
    let mut caught = Vec::new();
    for chapter in ChapterId::ALL {
        let map = place(chapter);
        let from = map.anchor("spawn").at();
        let packs: Vec<Vec2> = map.packs.iter().map(|pack| pack.at()).collect();
        let low = packs.iter().fold(from, |low, at| low.min(*at)) - 16.0;
        let high = packs.iter().fold(from, |high, at| high.max(*at)) + 16.0;
        // The way around what stands at the edge leads over the land beyond it.
        let ground = ground_of(chapter, low - 48.0, high + 48.0);
        let spot = |node: IVec2| node.as_vec2() * 0.5;
        let inside = |node: &IVec2| spot(*node).cmpge(low).all() && spot(*node).cmple(high).all();
        let reached = paces(&ground, from, f32::INFINITY);
        let mut nodes: Vec<IVec2> = reached.keys().copied().filter(inside).collect();
        nodes.sort_by_key(|node| (node.x, node.y));
        let mut dice = Dice::new(5);
        let mut walks: Vec<(Vec2, Vec2)> = (0..8_000)
            .map(|_| {
                let ahead = Vec2::from_angle(dice.between(0.0, std::f32::consts::TAU));
                (spot(nodes[dice.below(nodes.len())]), ahead * 3.0)
            })
            .collect();
        // And straight at every near place to which the grid knows no way.
        for node in &nodes {
            for i in 0..49 {
                let other = *node + IVec2::new(i % 7 - 3, i / 7 - 3);
                if !reached.contains_key(&other) && ground.fits(spot(other), 0.42) {
                    walks.push((spot(*node), (spot(other) - spot(*node)) * 1.3));
                }
            }
        }
        for (begin, delta) in walks {
            let at = ground.walk(begin, delta, 0.42);
            if !a_click_leads(&ground, at, begin) {
                caught.push((chapter, at));
            }
        }
    }
    // Ruins of the wilderness with such gaps.
    for (chapter, x, z) in [
        (ChapterId::AshenReliquary, -36.8, -11.6),
        (ChapterId::HollowBastion, -209.0, 121.0),
        (ChapterId::HollowBastion, -159.0, 202.0),
    ] {
        let middle = Vec2::new(x, z);
        let ground = ground_of(chapter, middle - 24.0, middle + 24.0);
        let around = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
            .map(|way| ground.free_near(middle + way * 12.0, 0.42));
        for i in 0..225 {
            let at = middle + Vec2::new((i % 15 - 7) as f32, (i / 15 - 7) as f32) * 0.15;
            let leads = |goal: &Vec2| a_click_leads(&ground, at, *goal);
            if ground.fits(at, 0.42) && !around.iter().any(leads) {
                caught.push((chapter, at));
            }
        }
    }
    assert!(caught.is_empty(), "{} times: {caught:.2?}", caught.len());
}

#[test]
fn no_boss_carries_off_a_hero_who_stands_still() {
    let fights = [
        (ChapterId::AshenReliquary, "nave_b", "altar"),
        (ChapterId::HollowBastion, "bells", "great_bell"),
        (ChapterId::HollowBastion, "hall", "throne"),
    ];
    let carried = fights.map(|(chapter, guard, altar)| {
        let mut arena = Arena::on_map(ClassId::Embercaller, 18, chapter, 13);
        arena.app.world_mut().resource_mut::<Journey>().seals = 3;
        if altar == "great_bell" {
            for (pack, half) in [("ossuary", "ossuary_chest"), ("rampart", "lookout_chest")] {
                beat(&mut arena, pack);
                go_and_use(&mut arena, half);
            }
        }
        beat(&mut arena, guard);
        go_and_use(&mut arena, altar);
        let (hero, from) = (arena.hero, arena.at(arena.hero));
        let mut far = 0.0f32;
        for _ in 0..2400 {
            // Whoever wears nothing falls at one blow, and nobody strikes the fallen.
            arena.change::<Vitals>(hero, |vitals| (vitals.life, vitals.most) = (1e6, 1e6));
            arena.step();
            let at = arena.at(hero);
            let ground = arena.app.world().resource::<Ground>();
            assert!(ground.fits(at, 0.4), "{altar}: off the floor at {at}");
            far = far.max(at.distance(from));
        }
        let blows = arena.struck(hero);
        assert!(blows > 10, "{altar}: only {blows} blows");
        (altar, far, arena.at(hero))
    });
    assert!(carried.iter().all(|(_, far, _)| *far < 5.0), "{carried:?}");
}

#[test]
fn the_wilderness_remembers_who_has_fallen_and_what_was_opened() {
    let mut arena = Arena::on_map(ClassId::Warden, 9, ChapterId::AshenReliquary, 11);
    let spawn = arena.at(arena.hero);
    let site = find_site(arena.app.world(), "chapel", spawn).expect("a chapel");
    let visit = |arena: &mut Arena| {
        arena.put(site.at);
        arena.run(0.5);
        let world = arena.app.world_mut();
        let mut foes = world.query::<(&Transform, &Foe, &Vitals)>();
        let near = |at: &Transform| at.translation.xz().distance(site.at) < 20.0;
        let guards = foes.iter(world).filter(|(at, foe, vitals)| {
            near(at) && foe.kind.role != foe::Role::Thief && !vitals.dead
        });
        let guards = guards.count();
        let mut things = world.query::<(&Transform, &Usable)>();
        let mut chests = things
            .iter(world)
            .filter(|(at, own)| near(at) && matches!(own.placing.what, Thing::Chest { .. }));
        let full = chests.any(|(_, own)| own.used.is_none());
        (guards, full)
    };
    let (guards, full) = visit(&mut arena);
    assert!(guards > 3 && full, "{guards} guards, a full chest: {full}");
    arena.strike_down(|_| true);
    arena.run(0.2);
    let chest = site.chest().expect("a chest").0;
    arena.put(chest + (site.at - chest).normalize() * 1.6);
    arena.run(0.2);
    arena.intent().interact = true;
    arena.step();
    arena.intent().interact = false;
    arena.run(0.3);
    // A fall or a journey builds the whole chapter anew.
    let mut state = arena.app.world_mut().resource_mut::<NextState<GameState>>();
    state.set(GameState::Playing);
    arena.step();
    arena.step();
    assert_eq!(
        visit(&mut arena),
        (0, false),
        "guards and a full chest again"
    );
}

#[test]
fn a_page_is_put_away_when_a_fight_begins() {
    let mut arena = Arena::on_map(ClassId::Warden, 5, ChapterId::AshenReliquary, 3);
    let reads = |arena: &Arena| {
        let speech = arena.app.world().resource::<Speech>();
        matches!(speech.current(), Some((Voice::Page(_), _)))
    };
    let page = &tale(ChapterId::AshenReliquary).pages[0];
    arena.app.world_mut().resource_mut::<Speech>().read(page);
    arena.run(1.5);
    assert!(reads(&arena), "it is read in peace");
    let near = arena.at(arena.hero) + Vec2::new(0.0, 3.0);
    arena.foe("skeleton", near, 1);
    arena.run(1.5);
    assert!(!reads(&arena), "nobody reads in a fight");
}
