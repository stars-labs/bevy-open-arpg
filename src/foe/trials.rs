//! Enemies on a flat field: do they behave like a pack?

use super::mind::{Patient, State};
use super::{Curse, Foe, Mind, Role, kinds};
use crate::GameState;
use crate::actor::{Act, Body};
use crate::arena::{Arena, STEP};
use crate::chapter::ChapterId;
use crate::combat::{FEET, Vitals, What};
use crate::hero::{Arsenal, ClassId};
use crate::quest::{Speech, Voice, tale};
use crate::world::{Ground, TALL, ViewRig, from_screen, place};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

fn ring(count: usize, radius: f32) -> impl Iterator<Item = Vec2> {
    (0..count).map(move |i| Vec2::from_angle(i as f32 * 0.35) * radius)
}

/// A hero who does nothing and cannot fall.
fn patient(ground: Ground) -> Arena {
    let mut arena = Arena::new(ClassId::Warden, 1, ground, 11);
    let hero = arena.hero;
    arena.change::<Vitals>(hero, |vitals| {
        vitals.most = 1e6;
        vitals.life = 1e6;
    });
    arena
}

#[test]
fn a_pack_surrounds_the_hero_and_strikes_in_turns() {
    let mut arena = patient(Ground::flat(1));
    let pack: Vec<Entity> = ring(6, 9.0)
        .map(|at| arena.foe("skeleton", at, 1))
        .collect();
    arena.run(4.0);
    let mut most = 0;
    let (mut crowded, mut frames) = (0, 0);
    let mut widest: f32 = 0.0;
    for _ in 0..600 {
        arena.step();
        let busy = pack
            .iter()
            .filter(|foe| arena.get::<Act>(**foe).deed().is_some())
            .count();
        most = most.max(busy);
        let spots: Vec<Vec2> = pack.iter().map(|foe| arena.at(*foe)).collect();
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                frames += 1;
                crowded += (a.distance(*b) < 0.72) as usize;
            }
        }
        let mut angles: Vec<f32> = spots.iter().map(|spot| spot.to_angle()).collect();
        angles.sort_by(f32::total_cmp);
        let gap = angles
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .chain([angles[0] + std::f32::consts::TAU - angles[5]])
            .fold(0.0, f32::max);
        widest = widest.max(std::f32::consts::TAU - gap);
    }
    assert!(arena.struck(arena.hero) >= 6, "they do strike");
    // From six on four may strike together.
    assert!((2..=4).contains(&most), "{most} at once");
    assert!(crowded * 50 < frames, "{crowded} of {frames} too close");
    assert!(widest > 3.4, "they only stand within {widest} radians");
}

#[test]
fn announced_blows_of_a_pack_come_one_after_the_other() {
    for (id, kind) in kinds() {
        let loud = kind.attacks.iter().filter(|own| own.attack.tell);
        let loud: Vec<&str> = loud.map(|own| own.attack.clip).collect();
        if loud.is_empty() || kind.role == Role::Boss {
            continue;
        }
        let mut arena = patient(Ground::flat(2));
        let pack: Vec<Entity> = ring(5, 8.0).map(|at| arena.foe(id, at, 5)).collect();
        let (mut last, mut begun) = (HashMap::new(), Vec::new());
        for frame in 0..3_000 {
            arena.step();
            for foe in &pack {
                let act = arena.get::<Act>(*foe);
                let announced = act.deed().is_some_and(|deed| loud.contains(&deed.clip));
                if announced && last.insert(*foe, act.serial()) != Some(act.serial()) {
                    begun.push(frame as f32 * STEP);
                }
            }
        }
        let gaps = begun.windows(2).map(|pair| pair[1] - pair[0]);
        let least = gaps.fold(f32::INFINITY, f32::min);
        assert!(begun.len() >= 4, "{id} announces only {}", begun.len());
        assert!(least > 0.8, "two of {id} within {least:.2} s");
    }
}

#[test]
fn shooters_keep_their_distance_and_look_for_a_free_line() {
    let mut ground = Ground::flat(1);
    ground.block(Vec2::new(-4.0, 4.0), Vec2::new(4.0, 4.5), TALL);
    let mut arena = patient(ground);
    let foe = arena.foe("marksman", Vec2::new(0.0, 8.0), 1);
    arena.change::<Mind>(foe, |mind| mind.startle(0.1));
    arena.run(12.0);
    assert!(arena.struck(arena.hero) >= 2, "it found a line");
    let gap = arena.at(foe).length();
    assert!((3.5..14.0).contains(&gap), "stands {gap} m away");
}

#[test]
fn nobody_strikes_from_outside_the_picture() {
    let right = from_screen(Vec3::X).xz();
    for (id, far) in [("marksman", 12.0), ("cantor", 12.0), ("vhal", 11.0)] {
        let mut arena = patient(Ground::flat(1));
        let foe = arena.foe(id, right * far, 1);
        arena.change::<Mind>(foe, |mind| mind.startle(0.1));
        let mut strikes = 0;
        for _ in 0..720 {
            let before = arena.get::<Act>(foe).busy();
            arena.step();
            if !before && arena.get::<Act>(foe).busy() {
                strikes += 1;
                let at = arena.get::<Transform>(foe).translation;
                let rig = arena.app.world().resource::<ViewRig>();
                assert!(rig.shows(at), "{id} strikes unseen from {at}");
            }
        }
        assert!(strikes > 0, "{id} comes into the picture and strikes");
    }
}

#[test]
fn a_boss_comes_close_while_its_farthest_attack_is_still_forbidden() {
    let mut arena = patient(Ground::flat(1));
    let foe = arena.foe("vhal", from_screen(Vec3::NEG_Z).xz() * 10.8, 1);
    arena.change::<Mind>(foe, |mind| mind.startle(0.1));
    arena.run(6.0);
    let gap = arena.at(foe).distance(arena.at(arena.hero));
    assert!(gap < 4.6, "it stands {gap} m away");
}

/// A hero who stands still is hit from as far as a drawn blow is begun.
#[test]
fn a_drawn_blow_reaches_whom_it_is_meant_for() {
    for (id, kind) in kinds() {
        for one in &kind.attacks {
            let own = &one.attack;
            let reach = match own.what {
                What::Strike(shape) => shape.reach(),
                What::Rush { .. } => kind.radius + 0.5,
                _ => continue,
            };
            let farthest = one.near.1 + 0.42;
            let there = own.lunge.0 + reach + FEET;
            assert!(!own.tell || there >= farthest, "{id}: {}", own.clip);
        }
    }
}

#[test]
fn a_ward_is_as_strong_as_the_one_who_gives_it() {
    let mut arena = patient(Ground::flat(1));
    let cantor = arena.foe("cantor", Vec2::new(0.0, 7.0), 10);
    let boss = arena.foe("vesper", Vec2::new(2.0, 6.0), 10);
    let (small, great) = (arena.life(cantor), arena.life(boss));
    let mut most: f32 = 0.0;
    for _ in 0..600 {
        arena.step();
        most = most.max(arena.get::<Vitals>(boss).barrier);
    }
    assert!(
        most > 0.0 && most < small * 0.5 && most < great * 0.02,
        "{most} for {great}"
    );
}

#[test]
fn whoever_sees_nothing_goes_home() {
    let mut arena = patient(Ground::flat(2));
    let foe = arena.foe("skeleton", Vec2::new(8.0, 0.0), 1);
    arena.run(2.0);
    assert!(arena.get::<Mind>(foe).fights());
    let hero = arena.hero;
    arena.change::<Transform>(hero, |place| {
        place.translation = Vec3::new(-55.0, 0.0, -55.0)
    });
    arena.run(25.0);
    assert!(!arena.get::<Mind>(foe).fights());
    assert!(arena.at(foe).distance(Vec2::new(8.0, 0.0)) < 1.5);
}

#[test]
fn whoever_has_met_the_hero_is_not_left_behind_a_corner() {
    let mut ground = Ground::flat(2);
    ground.block(Vec2::new(-7.0, 6.0), Vec2::new(7.0, 7.0), TALL);
    let mut arena = patient(ground);
    let foe = arena.foe("skeleton", Vec2::new(0.0, 10.0), 1);
    arena.run(3.0);
    assert_eq!(arena.get::<Mind>(foe).state, State::Resting);
    arena.change::<Mind>(foe, |mind| {
        mind.startle(0.0);
        mind.state = State::Resting;
    });
    arena.run(12.0);
    let hero = arena.hero;
    let gap = arena.at(foe).distance(arena.at(hero));
    assert!(gap < 3.0, "still {gap} m away");
}

#[test]
fn one_that_is_hurt_wakes_its_pack() {
    let mut arena = patient(Ground::flat(2));
    let near = arena.foe("skeleton", Vec2::new(0.0, 14.0), 1);
    let far = arena.foe("skeleton", Vec2::new(3.0, 18.0), 1);
    arena.run(1.0);
    assert!(!arena.get::<Mind>(far).fights());
    let hero = arena.hero;
    arena.app.world_mut().write_message(crate::combat::Blow {
        by: Some(hero),
        to: near,
        damage: 1.0,
        kind: default(),
        crit: false,
        push: Vec2::ZERO,
        shake: 0.0,
        gift: default(),
        source: default(),
    });
    arena.run(1.5);
    assert!(arena.get::<Mind>(near).fights() && arena.get::<Mind>(far).fights());
}

#[test]
fn a_patient_pack_waits_until_the_other_is_beaten() {
    for patient_one in [true, false] {
        let mut arena = patient(Ground::flat(2));
        let one = arena.foe("skeleton", Vec2::new(0.0, 6.0), 1);
        let other = arena.foe("skeleton", Vec2::new(0.0, -9.0), 1);
        let mut entity = arena.app.world_mut().entity_mut(other);
        entity.get_mut::<Foe>().expect("a foe").pack += 1;
        if patient_one {
            entity.insert(Patient);
        }
        arena.change::<Mind>(one, |mind| mind.startle(0.0));
        arena.run(4.0);
        assert!(arena.get::<Mind>(one).fights());
        assert_eq!(arena.get::<Mind>(other).fights(), !patient_one);
        arena.change::<Vitals>(one, |vitals| vitals.dead = true);
        arena.run(2.0);
        assert!(arena.get::<Mind>(other).fights(), "it never comes");
    }
}

/// Whoever leaves the camp for the first time meets few at once, and one pack after the
/// other.
#[test]
fn the_first_packs_are_small_and_patient() {
    let chapter = ChapterId::AshenReliquary;
    let map = place(chapter);
    let camp = map.anchor("camp").at();
    let mut near = 0;
    for pack in map
        .packs
        .iter()
        .filter(|pack| pack.at().distance(camp) < 45.0)
    {
        near += 1;
        assert!((3..=4).contains(&pack.members().len()), "{}", pack.name());
        assert!(tale(chapter).orders(pack.name()).expect("orders").patient);
    }
    assert_eq!(near, 2);
}

#[test]
fn an_evasion_at_the_right_moment_costs_no_life() {
    let mut arena = Arena::new(ClassId::Warden, 1, Ground::flat(1), 3);
    let foe = arena.foe("skeleton", Vec2::new(0.0, 2.2), 1);
    let hero = arena.hero;
    let full = arena.life(hero);
    let mut dodged = 0;
    let mut last = 0;
    for _ in 0..1_800 {
        let act = arena.get::<Act>(foe);
        let falls = act.deed().is_some_and(|deed| deed.time > deed.windup - 0.2);
        let serial = act.serial();
        let ready = arena.get::<Arsenal>(hero).evades >= 1.0;
        let now = falls && ready && serial != last;
        if now {
            last = serial;
            dodged += 1;
        }
        arena.intent().evade = now;
        arena.step();
        if dodged >= 3 {
            break;
        }
    }
    arena.intent().evade = false;
    arena.run(0.5);
    assert!(dodged >= 3, "only {dodged} attacks came");
    assert_eq!(arena.life(hero), full);
}

#[test]
fn a_body_falls_to_ashes() {
    let mut arena = patient(Ground::flat(1));
    let foe = arena.foe("skeleton", Vec2::new(0.0, 5.0), 1);
    arena.run(0.1);
    arena.change::<Vitals>(foe, |vitals| vitals.life = 1.0);
    arena.app.world_mut().write_message(crate::combat::Blow {
        by: None,
        to: foe,
        damage: 50.0,
        kind: default(),
        crit: false,
        push: Vec2::ZERO,
        shake: 0.0,
        gift: default(),
        source: default(),
    });
    arena.run(1.0);
    assert!(arena.get::<Act>(foe).fall.is_some());
    assert!(!arena.get::<Body>(foe).solid);
    arena.run(4.0);
    assert!(arena.app.world().get_entity(foe).is_err());
}

#[test]
fn every_foe_of_the_data_finds_something_to_do() {
    let mut idle: Vec<&String> = kinds()
        .iter()
        .filter(|(_, kind)| kind.role != Role::Thief)
        .filter(|(id, _)| {
            let mut arena = patient(Ground::flat(1));
            arena.foe(id, Vec2::new(0.0, 7.0), 1);
            arena.run(14.0);
            arena.struck(arena.hero) < 2
        })
        .map(|(id, _)| id)
        .collect();
    idle.sort();
    assert!(idle.is_empty(), "{idle:?} never hit");
}

#[test]
fn a_great_one_is_heard_when_it_changes_its_way_of_fighting() {
    let mut arena = patient(Ground::flat(1));
    let boss = arena.foe("vhal", Vec2::new(0.0, 6.0), 1);
    arena.run(2.0);
    arena.change::<Vitals>(boss, |vitals| vitals.life = vitals.most * 0.5);
    arena.run(0.5);
    let voice = arena.app.world().resource::<Speech>().current();
    assert!(
        matches!(voice, Some((Voice::Of(who), _)) if who == "vhal"),
        "{voice:?}"
    );
}

#[test]
fn whoever_is_called_comes_out_on_the_heros_side_of_the_walls() {
    // The edge of the fight lies outside this room.
    let mut ground = Ground::flat(2);
    for (low, high) in [
        ((-6.0, -6.0), (6.0, -5.0)),
        ((-6.0, 5.0), (6.0, 6.0)),
        ((-6.0, -6.0), (-5.0, 6.0)),
        ((5.0, -6.0), (6.0, 6.0)),
    ] {
        ground.block(Vec2::from(low), Vec2::from(high), TALL);
    }
    let mut arena = patient(ground);
    let boss = arena.foe("vhal", Vec2::new(0.0, 2.0), 1);
    arena.run(2.0);
    let there = |arena: &mut Arena| -> Vec<Entity> {
        let world = arena.app.world_mut();
        let mut foes = world.query_filtered::<Entity, With<Foe>>();
        foes.iter(world).collect()
    };
    let before = there(&mut arena);
    arena.change::<Vitals>(boss, |vitals| vitals.life = vitals.most * 0.5);
    arena.run(0.5);
    let mut called = there(&mut arena);
    called.retain(|foe| !before.contains(foe));
    let spots: Vec<Vec2> = called.iter().map(|foe| arena.at(*foe)).collect();
    assert_eq!(spots.len(), 3);
    let inside = |at: &Vec2| at.abs().max_element() < 5.0;
    assert!(spots.iter().all(inside), "behind the walls: {spots:?}");
}

#[test]
fn whoever_was_called_falls_with_the_caller() {
    let living = |arena: &mut Arena| {
        let world = arena.app.world_mut();
        let mut foes = world.query_filtered::<&Vitals, With<Foe>>();
        foes.iter(world).filter(|vitals| !vitals.dead).count()
    };
    for id in ["vhal", "brute"] {
        let mut arena = patient(Ground::flat(2));
        let caller = arena.foe(id, Vec2::new(0.0, 6.0), 1);
        let other = arena.foe("skeleton", Vec2::new(3.0, 8.0), 1);
        if id == "brute" {
            let curses = [Some(Curse::Raiser), None];
            arena.change::<Foe>(caller, |foe| foe.curses = curses);
        }
        arena.run(1.0);
        let before = living(&mut arena);
        arena.change::<Vitals>(caller, |vitals| vitals.life = vitals.most * 0.45);
        arena.run(0.5);
        assert_eq!(living(&mut arena), before + 3, "{id} calls three");
        arena.strike_down(|foe| foe.id == id);
        arena.run(0.2);
        assert_eq!(living(&mut arena), before - 1, "the others stay");
        assert!(!arena.get::<Vitals>(other).dead);
    }
}

#[test]
fn whoever_was_lured_too_far_goes_home_and_does_not_stand_about() {
    let mut arena = Arena::new(ClassId::Stalker, 5, Ground::flat(3), 3);
    let foe = arena.foe("skeleton", Vec2::new(0.0, 6.0), 5);
    arena.change::<Mind>(foe, |mind| {
        mind.home = Vec2::new(0.0, 42.0);
        mind.state = State::Fighting;
    });
    arena.run(3.0);
    let gone = arena.at(foe).y - 6.0;
    assert!(gone > 5.0, "{gone} m toward home in three seconds");
}

#[test]
fn now_and_then_a_thief_keeps_near_a_pack_and_leaves_it_alone() {
    let mut arena = Arena::on_map(ClassId::Warden, 1, ChapterId::AshenReliquary, 7);
    let mut met = 0;
    for _ in 0..60 {
        let world = arena.app.world_mut();
        world
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        arena.step();
        arena.step();
        let world = arena.app.world_mut();
        let mut foes = world.query::<&Foe>();
        let thieves: Vec<u32> = foes
            .iter(world)
            .filter(|foe| foe.kind.role == Role::Thief)
            .map(|foe| foe.pack)
            .collect();
        met += thieves.len();
        // Whoever has cleared the pack has not to run after the thief as well.
        let shared = foes
            .iter(world)
            .filter(|foe| foe.kind.role != Role::Thief && thieves.contains(&foe.pack));
        assert_eq!(shared.count(), 0);
    }
    assert!((1..30).contains(&met), "{met} thieves");
}
