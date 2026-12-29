//! The story played without a picture, on the real map.

use super::*;
use crate::arena::Arena;
use crate::chapter::ChapterId;
use crate::hero::ClassId;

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
