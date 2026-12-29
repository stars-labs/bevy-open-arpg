//! Attacks on a flat field: do they hit what is seen, when it is seen?

use super::{Attack, Blow, Power, Swing, Vitals, start};
use crate::actor::{Act, Body};
use crate::arena::{Arena, STEP};
use crate::hero::ClassId;
use crate::world::{Ground, LOW, TALL};
use bevy::prelude::*;

/// A hero in the middle and targets that only stand there.
fn field(ground: Ground, targets: &[(f32, f32)]) -> (Arena, Vec<Entity>) {
    let mut arena = Arena::new(ClassId::Warden, 1, ground, 7);
    let targets = targets
        .iter()
        .map(|(x, z)| {
            let target = arena.foe("skeleton", Vec2::new(*x, *z), 1);
            arena.step();
            arena.numb(target);
            arena.change::<Vitals>(target, |vitals| {
                vitals.most = 1e6;
                vitals.life = 1e6;
            });
            target
        })
        .collect();
    (arena, targets)
}

fn strike(arena: &mut Arena, attack: &str, aim: Vec2) {
    strike_by(arena, arena.hero, attack, aim);
}

fn strike_by(arena: &mut Arena, who: Entity, attack: &str, aim: Vec2) {
    let attack: Attack = ron::from_str(attack).expect("an attack");
    let from = arena.at(who);
    let mut entity = arena.app.world_mut().entity_mut(who);
    let (mut act, mut body, mut swing) = entity
        .get_components_mut::<(&mut Act, &mut Body, &mut Swing)>()
        .expect("a fighter");
    start(
        attack, &mut act, &mut body, &mut swing, from, aim, None, 1.0,
    );
}

const SWEEP: &str = r#"(clip: "slash_a", windup: 0.3, recovery: 0.3,
    what: Strike(Sweep(reach: 2.5, arc: 120)))"#;

#[test]
fn a_sweep_hits_those_before_the_blade_and_nobody_else() {
    let (mut arena, targets) = field(
        Ground::flat(1),
        &[(0.0, 2.0), (1.6, 1.4), (0.0, -1.5), (0.0, 4.5)],
    );
    strike(&mut arena, SWEEP, Vec2::new(0.0, 5.0));
    arena.run(1.0);
    let struck: Vec<usize> = targets.iter().map(|target| arena.struck(*target)).collect();
    assert_eq!(struck, [1, 1, 0, 0]);
}

#[test]
fn a_blow_counts_when_the_blade_arrives() {
    let (mut arena, _) = field(Ground::flat(1), &[(0.0, 2.0)]);
    let begin = arena.time;
    strike(&mut arena, SWEEP, Vec2::new(0.0, 2.0));
    arena.run(1.0);
    let after = arena.hurts[0].0 - begin;
    assert!((after - 0.3).abs() < 2.5 * STEP, "after {after} s");
}

#[test]
fn whoever_is_thrown_off_balance_does_not_strike() {
    let (mut arena, targets) = field(Ground::flat(1), &[(0.0, 2.0)]);
    strike(&mut arena, SWEEP, Vec2::new(0.0, 2.0));
    arena.run(0.15);
    let hero = arena.hero;
    arena.app.world_mut().write_message(Blow {
        by: None,
        to: hero,
        damage: 1.0,
        kind: default(),
        crit: false,
        push: Vec2::ZERO,
        shake: 1e3,
        gift: default(),
        source: default(),
    });
    arena.run(1.0);
    assert_eq!(arena.struck(hero), 1);
    assert_eq!(arena.struck(targets[0]), 0, "the broken blow has fallen");
}

#[test]
fn a_wall_covers_from_steel_shots_and_fire() {
    for attack in [
        SWEEP,
        r#"(clip: "bow", windup: 0.2, recovery: 0.2, what: Shots((speed: 20, range: 12)))"#,
        r#"(clip: "cast", windup: 0.2, recovery: 0.2, what: Strike(Ring(radius: 4)))"#,
    ] {
        let mut ground = Ground::flat(1);
        ground.block(Vec2::new(-2.0, 0.8), Vec2::new(2.0, 1.2), TALL);
        let (mut arena, targets) = field(ground, &[(0.0, 1.8)]);
        strike(&mut arena, attack, Vec2::new(0.0, 2.0));
        arena.run(1.5);
        assert_eq!(arena.struck(targets[0]), 0, "{attack}");
    }
}

#[test]
fn a_rush_cuts_everyone_on_the_way_once_and_ends_at_the_wall() {
    let mut ground = Ground::flat(1);
    ground.block(Vec2::new(-3.0, 5.0), Vec2::new(3.0, 5.5), TALL);
    let (mut arena, targets) = field(ground, &[(0.5, 2.0), (-0.6, 3.5), (3.0, 2.5)]);
    strike(
        &mut arena,
        r#"(clip: "dash_cut", windup: 0.3, recovery: 0.3, lunge: (8, 0.25), what: Rush(width: 2))"#,
        Vec2::new(0.0, 8.0),
    );
    arena.run(1.0);
    let struck: Vec<usize> = targets.iter().map(|target| arena.struck(*target)).collect();
    assert_eq!(struck, [1, 1, 0]);
    let end = arena.at(arena.hero);
    assert!(end.y > 4.0 && end.y < 4.7, "ended at {end}");
}

#[test]
fn despair_makes_a_strike_and_a_rush_harder() {
    for what in [
        "what: Strike(Sweep(reach: 3, arc: 120))",
        "lunge: (6, 0.2), what: Rush(width: 2)",
    ] {
        let damage = |desperate: f32| -> f32 {
            let (mut arena, _) = field(Ground::flat(1), &[(0.0, 2.0)]);
            let hero = arena.hero;
            arena.change::<Vitals>(hero, |vitals| vitals.life = vitals.most * 0.3);
            arena.change::<Power>(hero, |power| {
                power.crit = 0.0;
                power.desperate = desperate;
            });
            let attack = format!(r#"(clip: "slash_a", windup: 0.3, recovery: 0.3, {what})"#);
            strike(&mut arena, &attack, Vec2::new(0.0, 6.0));
            arena.run(1.0);
            arena.hurts.iter().map(|(_, hurt)| hurt.life).sum()
        };
        let more = damage(1.0) / damage(0.0);
        assert!(more > 1.6, "{what}: {more} times as hard");
    }
}

#[test]
fn a_plain_shot_stops_in_the_first_body_a_piercing_one_goes_on() {
    for (pierce, expected) in [("false", [1, 0]), ("true", [1, 1])] {
        let (mut arena, targets) = field(Ground::flat(1), &[(0.0, 4.0), (0.1, 7.0)]);
        let attack = format!(
            r#"(clip: "bow", windup: 0.2, recovery: 0.2, what: Shots((speed: 25, range: 12, pierce: {pierce})))"#
        );
        strike(&mut arena, &attack, Vec2::new(0.0, 9.0));
        arena.run(1.2);
        let struck: Vec<usize> = targets.iter().map(|target| arena.struck(*target)).collect();
        assert_eq!(struck, expected, "pierce: {pierce}");
    }
}

#[test]
fn a_shot_arrives_after_the_time_its_way_takes() {
    let (mut arena, _) = field(Ground::flat(1), &[(0.0, 8.0)]);
    let begin = arena.time;
    strike(
        &mut arena,
        r#"(clip: "bow", windup: 0.2, recovery: 0.2, what: Shots((speed: 20, range: 14)))"#,
        Vec2::new(0.0, 8.0),
    );
    arena.run(1.5);
    let after = arena.hurts[0].0 - begin;
    assert!((0.48..0.62).contains(&after), "after {after} s");
}

#[test]
fn fire_from_the_sky_spares_who_has_left_the_mark() {
    let (mut arena, targets) = field(Ground::flat(1), &[(0.0, 6.0), (1.0, 6.5)]);
    strike(
        &mut arena,
        r#"(clip: "summon", windup: 0.2, recovery: 0.2, what: Blast((range: 10, radius: 2, delay: 0.8)))"#,
        Vec2::new(0.0, 6.0),
    );
    arena.run(0.6);
    arena.change::<Transform>(targets[0], |place| place.translation.x = 6.0);
    arena.run(1.0);
    assert_eq!(arena.struck(targets[0]), 0);
    assert_eq!(arena.struck(targets[1]), 1);
}

#[test]
fn both_feet_outside_the_mark_of_an_enemy_are_enough() {
    let quake = |tell: bool| {
        format!(
            r#"(clip: "pound", windup: 0.3, recovery: 0.3, what: Strike(Ring(radius: 3)), tell: {tell})"#
        )
    };
    let struck = |far: f32, tell: bool| {
        let (mut arena, foes) = field(Ground::flat(1), &[(0.0, far)]);
        strike_by(&mut arena, foes[0], &quake(tell), Vec2::ZERO);
        arena.run(0.6);
        arena.struck(arena.hero)
    };
    assert_eq!(struck(3.1, true), 1);
    assert_eq!(
        struck(3.3, true),
        0,
        "its ring at the ground is touched, its feet are not"
    );
    assert_eq!(
        struck(3.3, false),
        1,
        "what is not drawn hits the whole body"
    );
}

#[test]
fn nobody_leaps_or_blinks_through_a_wall() {
    for what in ["Leap(range: 9, radius: 2)", "Blink(range: 9, radius: 2)"] {
        let mut ground = Ground::flat(1);
        ground.block(Vec2::new(-8.0, 3.0), Vec2::new(8.0, 3.5), TALL);
        let (mut arena, _) = field(ground, &[]);
        let attack = format!(r#"(clip: "leap_slam", windup: 0.4, recovery: 0.2, what: {what})"#);
        strike(&mut arena, &attack, Vec2::new(0.0, 7.0));
        arena.run(1.2);
        let end = arena.at(arena.hero);
        assert!(end.y < 3.0, "{what} ended at {end}");
        assert!(end.y > 1.5, "{what} ended at {end}");
    }
}

#[test]
fn nobody_leaps_or_blinks_to_where_no_feet_lead_out() {
    for what in ["Leap(range: 9, radius: 2)", "Blink(range: 9, radius: 2)"] {
        let mut ground = Ground::flat(1);
        // Low stones in a ring around (0, 5), and two metres of room between them.
        ground.block(Vec2::new(-2.0, 3.0), Vec2::new(2.0, 7.0), LOW);
        ground.block(Vec2::new(-1.0, 4.0), Vec2::new(1.0, 6.0), 0);
        let (mut arena, _) = field(ground, &[]);
        let attack = format!(r#"(clip: "leap_slam", windup: 0.4, recovery: 0.2, what: {what})"#);
        strike(&mut arena, &attack, Vec2::new(0.0, 5.0));
        arena.run(1.2);
        let end = arena.at(arena.hero);
        assert!((1.5..3.0).contains(&end.y), "{what} ended at {end}");
        // Whoever is in there for another reason gets out that way.
        let hero = arena.hero;
        arena.change::<Transform>(hero, |place| place.translation = Vec3::new(0.0, 0.0, 5.0));
        arena.run(0.4);
        strike(&mut arena, &attack, Vec2::new(0.0, 9.0));
        arena.run(1.2);
        let end = arena.at(hero);
        assert!(end.y > 7.0, "{what} ended at {end}");
    }
}

#[test]
fn a_leap_that_is_broken_off_does_not_end_between_the_stones() {
    let mut ground = Ground::flat(1);
    ground.block(Vec2::new(-2.0, 3.0), Vec2::new(2.0, 7.0), LOW);
    ground.block(Vec2::new(-1.0, 4.0), Vec2::new(1.0, 6.0), 0);
    let (mut arena, _) = field(ground, &[]);
    let hero = arena.hero;
    strike(
        &mut arena,
        r#"(clip: "leap_slam", windup: 0.6, recovery: 0.2, what: Leap(range: 12, radius: 2))"#,
        Vec2::new(0.0, 10.0),
    );
    arena.run(0.4);
    let over = arena.at(hero);
    assert!((4.4..5.6).contains(&over.y), "not above it but at {over}");
    arena.app.world_mut().write_message(Blow {
        by: None,
        to: hero,
        damage: 1.0,
        kind: default(),
        crit: false,
        push: Vec2::ZERO,
        shake: 1e3,
        gift: default(),
        source: default(),
    });
    arena.run(0.5);
    let end = arena.at(hero);
    assert!((1.5..3.0).contains(&end.y), "ended at {end}");
}

#[test]
fn a_mighty_blow_throws_the_unbalanced_on_their_backs() {
    for (push, falls) in [(1, false), (9, true)] {
        let (mut arena, targets) = field(Ground::flat(1), &[(0.0, 2.0)]);
        let attack = format!(
            r#"(clip: "slam", windup: 0.2, recovery: 0.2, shake: 500, push: {push},
                what: Strike(Ring(radius: 4)))"#
        );
        strike(&mut arena, &attack, Vec2::Y);
        arena.run(0.4);
        let clip = arena.get::<Act>(targets[0]).deed().map(|deed| deed.clip);
        assert_eq!(clip == Some("knocked"), falls, "{clip:?}");
        arena.run(1.2);
        assert!(!arena.get::<Act>(targets[0]).busy(), "up again");
    }
}

#[test]
fn a_ring_strikes_those_it_carries_along_only_once() {
    let (mut arena, targets) = field(Ground::flat(1), &[(0.0, 3.0)]);
    strike(
        &mut arena,
        r#"(clip: "roar", windup: 0.2, recovery: 0.2, push: 12, what: Wave(range: 14, speed: 7))"#,
        Vec2::Y,
    );
    arena.run(2.5);
    assert_eq!(arena.struck(targets[0]), 1);
}

#[test]
fn a_whirl_strikes_as_often_as_it_turns() {
    let (mut arena, targets) = field(Ground::flat(1), &[(1.5, 0.0)]);
    strike(
        &mut arena,
        r#"(clip: "whirl", windup: 0.2, recovery: 0.3, push: 0, again: (2, 0.22), what: Strike(Ring(radius: 3)))"#,
        Vec2::new(0.0, 5.0),
    );
    arena.run(1.5);
    assert_eq!(arena.struck(targets[0]), 3);
}

#[test]
fn a_wave_hits_when_it_passes_and_a_pillar_throws_a_shadow() {
    let mut ground = Ground::flat(1);
    ground.block(Vec2::new(-0.6, 1.6), Vec2::new(0.6, 2.4), TALL);
    let (mut arena, targets) = field(ground, &[(3.0, 0.0), (-6.0, 0.0), (0.0, 4.0), (9.0, 1.0)]);
    let begin = arena.time;
    strike(
        &mut arena,
        r#"(clip: "slam", windup: 0.2, recovery: 0.3, what: Wave(range: 8, speed: 6))"#,
        Vec2::new(0.0, 5.0),
    );
    arena.run(2.5);
    let struck: Vec<usize> = targets.iter().map(|target| arena.struck(*target)).collect();
    assert_eq!(
        struck,
        [1, 1, 0, 0],
        "near, far, behind the pillar, too far"
    );
    let times: Vec<f32> = arena.hurts.iter().map(|(time, _)| time - begin).collect();
    assert!((times[0] - 0.7).abs() < 0.05, "at 3 m after {} s", times[0]);
    assert!((times[1] - 1.2).abs() < 0.05, "at 6 m after {} s", times[1]);
}
