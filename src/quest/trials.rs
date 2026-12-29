//! The story played without a picture, on the real map.

use super::tale::Placing;
use super::*;
use crate::arena::Arena;
use crate::chapter::ChapterId;
use crate::hero::ClassId;
use crate::world::on_foot;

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
    arena.intent().interact = false;
    arena.run(0.3);
}

/// Lets everybody of a pack fall at once.
fn beat(arena: &mut Arena, pack: &str) {
    let chapter = arena.app.world().resource::<ActiveChapter>().0;
    let at = place(chapter)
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

fn step(arena: &Arena) -> usize {
    arena.app.world().resource::<Journey>().step
}

fn seals(arena: &Arena) -> usize {
    arena.app.world().resource::<Journey>().seals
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
fn the_second_chapter_can_be_walked_to_its_end() {
    let mut arena = Arena::on_map(ClassId::Warden, 14, ChapterId::HollowBastion, 12);
    for watchman in ["watchman_1", "watchman_2", "watchman_3"] {
        assert_eq!(step(&arena), 0, "before {watchman}");
        go_and_use(&mut arena, watchman);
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
    assert_eq!(step(&arena), 4, "Vesper has come");
    arena.strike_down(|foe| foe.rank == Rank::Boss);
    arena.run(0.2);
    assert_eq!(step(&arena), 5, "Vesper has fallen");

    go_and_use(&mut arena, "seal_font");
    assert_eq!(seals(&arena), 1, "the font still burns");
    go_and_use(&mut arena, "font");
    for _ in 0..90 {
        arena.run(1.0);
        arena.strike_down(|_| true);
    }
    go_and_use(&mut arena, "seal_font");
    assert_eq!((step(&arena), seals(&arena)), (6, 2), "the font is out");

    beat(&mut arena, "hall");
    go_and_use(&mut arena, "throne");
    assert_eq!(step(&arena), 6, "the throne asks for all three seals");
    go_and_use(&mut arena, "seal_bell");
    go_and_use(&mut arena, "throne");
    arena.run(2.0);
    assert_eq!((step(&arena), seals(&arena)), (7, 3), "Nyxara has come");
    arena.strike_down(|foe| foe.rank == Rank::Boss);
    arena.run(0.2);
    let page = |arena: &Arena| *arena.app.world().resource::<State<Page>>().get();
    assert_eq!((step(&arena), page(&arena)), (8, Page::None), "last words");
    arena.run(80.0);
    assert_eq!(
        (step(&arena), page(&arena)),
        (9, Page::End),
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
