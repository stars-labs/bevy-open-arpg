//! The story played without a picture, on the real map.

use super::*;
use crate::arena::Arena;
use crate::chapter::ChapterId;
use crate::hero::{Arsenal, ClassId, Growth, Slot, needed};
use crate::world::{Ground, find_site, ground_of};
use bevy::platform::collections::HashMap;
use std::collections::VecDeque;

/// Puts the hero beside something and uses it.
fn go_and_use(arena: &mut Arena, thing: &str) {
    let world = arena.app.world_mut();
    let mut things = world.query::<(&Usable, &Transform)>();
    let there = things
        .iter(world)
        .find(|(own, _)| own.placing.at == thing)
        .map(|(_, place)| place.translation)
        .expect("the thing");
    arena.put(there.xz() + Vec2::new(0.0, 1.6));
    arena.run(0.2);
    arena.intent().interact = true;
    arena.step();
    arena.intent().interact = false;
    arena.run(0.3);
}

/// Lets everybody of a pack fall at once.
fn beat(arena: &mut Arena, pack: &str) {
    let map = place(ChapterId::AshenReliquary);
    let at = map
        .packs
        .iter()
        .find(|own| own.name() == pack)
        .unwrap()
        .at();
    arena.put(at + Vec2::new(0.0, 6.0));
    arena.run(1.0);
    arena.strike_down(|foe| foe.pack < 1000);
    arena.run(0.2);
}

/// Metres on foot from here to every spot, half a metre apart.
fn on_foot(ground: &Ground, from: Vec2) -> HashMap<IVec2, f32> {
    let spot = |node: IVec2| node.as_vec2() * 0.5;
    let start = (from * 2.0).round().as_ivec2();
    let mut found = HashMap::from_iter([(start, 0.0)]);
    let mut open = VecDeque::from([start]);
    while let Some(here) = open.pop_front() {
        for side in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            let next = here + side;
            let middle = (spot(here) + spot(next)) / 2.0;
            let free = [middle, spot(next)]
                .iter()
                .all(|at| ground.there(*at) && ground.fits(*at, 0.42));
            if free && !found.contains_key(&next) {
                found.insert(next, found[&here] + 0.5);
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
            .map(|own| (own.at, own.spot(map).0, things::reach(&own.what)))
            .chain(packs.map(|pack| (pack.name(), pack.at(), 2.0)))
            .collect();
        let from = map.anchor("spawn").at();
        let low = goals.iter().fold(from, |low, goal| low.min(goal.1)) - 16.0;
        let high = goals.iter().fold(from, |high, goal| high.max(goal.1)) + 16.0;
        let found = on_foot(&ground_of(chapter, low, high), from);
        for (name, at, reach) in goals {
            let beside = found
                .iter()
                .filter(|(node, _)| (node.as_vec2() * 0.5).distance(at) < reach)
                .map(|(_, metres)| *metres)
                .min_by(f32::total_cmp);
            let metres = beside.unwrap_or_else(|| panic!("{chapter:?}: no way to {name}"));
            // Along a grid even a straight way is up to 1.4 times as long.
            let most = from.distance(at) * 1.75 + 8.0;
            assert!(metres < most, "{chapter:?}: {metres} m to {name}");
        }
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
    let step = |arena: &Arena| arena.app.world().resource::<Journey>().step;
    assert_eq!(step(&arena), 0);
    go_and_use(&mut arena, "spawn");
    assert_eq!(step(&arena), 1, "after talking");
    beat(&mut arena, "road_a");
    beat(&mut arena, "road_b");
    assert_eq!(step(&arena), 2, "after the road");
    beat(&mut arena, "crossing");
    assert_eq!(step(&arena), 3, "after the crossing");

    go_and_use(&mut arena, "cache");
    assert_eq!(arena.app.world().resource::<Journey>().seals, 0, "guarded");
    for (pack, seal) in [
        ("cache", "cache"),
        ("chapel_b", "fortune"),
        ("sanctum", "weapon_shrine"),
    ] {
        beat(&mut arena, pack);
        go_and_use(&mut arena, seal);
    }
    assert_eq!(step(&arena), 4, "with three seals");
    let blocked = |arena: &Arena| {
        let ground = arena.app.world().resource::<crate::world::Ground>();
        !ground.sees(Vec2::new(0.0, -51.0), Vec2::new(0.0, -59.0))
    };
    assert!(blocked(&arena), "the door is closed");
    go_and_use(&mut arena, "gate");
    assert!(blocked(&arena), "it takes the door time to roll aside");
    arena.run(4.0);
    assert!(!blocked(&arena), "the door is open");
    assert_eq!(step(&arena), 5);
    beat(&mut arena, "nave_a");
    beat(&mut arena, "nave_b");
    assert_eq!(step(&arena), 6, "after the nave");
    go_and_use(&mut arena, "altar");
    arena.run(2.0);
    assert_eq!(step(&arena), 7, "the boss is awake");
    arena.strike_down(|foe| foe.rank == Rank::Boss);
    arena.run(0.2);
    assert_eq!(step(&arena), 8, "the boss has fallen");
    go_and_use(&mut arena, "way");
    let chapter = arena.app.world().resource::<ActiveChapter>().0;
    assert_eq!(chapter, ChapterId::HollowBastion);
    assert_eq!(step(&arena), 0);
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
