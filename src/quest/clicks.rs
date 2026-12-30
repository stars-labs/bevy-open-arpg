//! Where a click leads: on flat fields and on the land of both chapters.

use super::trials::paces;
use super::*;
use crate::actor::{Act, Looks};
use crate::arena::Arena;
use crate::chapter::ChapterId;
use crate::dice::Dice;
use crate::hero::ClassId;
use crate::input::{Intent, Press, on_ground};
use crate::loot::{Find, Gear, Item, Rarity, toss};
use crate::world::{ground_of, on_foot};
use bevy::ecs::system::RunSystemOnce;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

fn spot(node: &IVec2) -> Vec2 {
    node.as_vec2() * 0.5
}

fn frames(arena: &mut Arena, a_second: f32) {
    let long = Duration::from_secs_f32(1.0 / a_second);
    arena
        .app
        .insert_resource(TimeUpdateStrategy::ManualDuration(long));
}

/// A short click on what is seen at that point: pressed and let go again within a frame. Says
/// which place on the ground that is.
fn click(arena: &mut Arena, point: Vec3) -> Vec2 {
    let eye = arena.app.world().resource::<ViewRig>().eye();
    let ray = Ray3d::new(eye, Dir3::new(point - eye).expect("a line of sight"));
    let ground = arena.app.world().resource::<Ground>();
    let aim = on_ground(ground, ray);
    *arena.intent() = Intent {
        ray: Some(ray),
        aim,
        main: Press::TAP,
        ..default()
    };
    arena.step();
    *arena.intent() = default();
    aim.expect("the ground").xz()
}

/// Lets the hero go until something is true or they have been standing for a while.
fn goes_until(arena: &mut Arena, mut done: impl FnMut(&Arena) -> bool) -> bool {
    let (mut at, mut still) = (arena.at(arena.hero), 0.0);
    for _ in 0..4_000 {
        if done(arena) {
            return true;
        }
        arena.step();
        let now = arena.at(arena.hero);
        still += arena.app.world().resource::<Time>().delta_secs();
        if now.distance(at) > 0.3 {
            (at, still) = (now, 0.0);
        }
        if still > 3.0 {
            return false;
        }
    }
    false
}

fn arrives(arena: &mut Arena, goal: Vec2) -> bool {
    goes_until(arena, |arena| arena.at(arena.hero).distance(goal) < 0.5)
}

/// A field with a wall across it, a hero before it and room to go round.
fn walled(class: ClassId) -> Arena {
    let mut ground = Ground::flat(2);
    ground.block(
        Vec2::new(-3.0, 2.0),
        Vec2::new(4.0, 2.5),
        crate::world::TALL,
    );
    ground.block(
        Vec2::new(3.5, -2.0),
        Vec2::new(4.0, 2.5),
        crate::world::TALL,
    );
    let mut arena = Arena::new(class, 5, ground, 5);
    arena.get_up();
    arena.run(0.3);
    arena
}

#[test]
fn a_click_leads_round_everything_in_the_way() {
    let (mut stuck, mut seen) = (Vec::new(), 0);
    for chapter in ChapterId::ALL {
        let map = place(chapter);
        let from = map.anchor("spawn").at();
        let packs: Vec<Vec2> = map.packs.iter().map(|pack| pack.at()).collect();
        let low = packs.iter().fold(from, |low, at| low.min(*at)) - 12.0;
        let high = packs.iter().fold(from, |high, at| high.max(*at)) + 12.0;
        let ground = ground_of(chapter, low - 48.0, high + 48.0);
        let inside = |node: &&IVec2| spot(node).cmpge(low).all() && spot(node).cmple(high).all();
        let reached = paces(&ground, from, f32::INFINITY);
        let mut starts: Vec<IVec2> = reached.keys().filter(inside).copied().collect();
        starts.sort_by_key(|node| (node.x, node.y));
        let mut arena = Arena::new(ClassId::Warden, 1, ground, 5);
        arena.get_up();
        let mut dice = Dice::new(9);
        for i in 0..240 {
            let start = spot(&starts[dice.below(starts.len())]);
            let ground = arena.app.world().resource::<Ground>();
            // As far as the picture shows, and round everything that a player sees there.
            let near = paces(ground, start, 45.0);
            let mut goals: Vec<Vec2> = near.keys().map(spot).collect();
            goals.retain(|goal| (3.0..14.0).contains(&goal.distance(start)));
            // Every other one lies behind something.
            goals.retain(|goal| i % 2 == 0 || !ground.clear_way(start, *goal, 0.42));
            goals.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
            if goals.is_empty() {
                continue;
            }
            let goal = goals[dice.below(goals.len())];
            let height = ground.place(start);
            frames(&mut arena, if i % 3 == 0 { 12.0 } else { 60.0 });
            arena.change::<Transform>(arena.hero, |own| own.translation = height);
            arena.run(0.25);
            let place = arena.app.world().resource::<Ground>().place(goal);
            // Some lie behind a hill.
            if click(&mut arena, place).distance(goal) > 0.2 {
                continue;
            }
            seen += 1;
            if !arrives(&mut arena, goal) {
                stuck.push((chapter, start, goal, arena.at(arena.hero)));
            }
        }
    }
    assert!(stuck.is_empty(), "{} times: {stuck:.2?}", stuck.len());
    assert!(seen > 400, "only {seen} ways were tried");
}

#[test]
fn a_click_means_the_ground_that_is_seen_there() {
    for chapter in ChapterId::ALL {
        let from = place(chapter).anchor("spawn").at();
        let ground = ground_of(chapter, from - 120.0, from + 120.0);
        let mut trodden: Vec<IVec2> = paces(&ground, from, 90.0).into_keys().collect();
        trodden.sort_by_key(|node| (node.x, node.y));
        let mut dice = Dice::new(4);
        for _ in 0..600 {
            let hero = ground.place(spot(&trodden[dice.below(trodden.len())]));
            let eye = hero + ViewRig::default().eye();
            let to = hero + dice.spot(14.0).extend(0.0).xzy();
            let ray = Ray3d::new(eye, Dir3::new(to - eye).expect("a line of sight"));
            let met = on_ground(&ground, ray).expect("the ground");
            let far = eye.distance(met);
            assert!(
                ray.get_point(far).distance(met) < 0.05,
                "{chapter:?}: {met} beside the line"
            );
            let hidden = (0..200).map(|i| ray.get_point(far * i as f32 / 200.0));
            let hidden = hidden
                .filter(|at| at.y + 0.1 < ground.height(at.xz()))
                .count();
            assert_eq!(hidden, 0, "{chapter:?}: {met} lies behind a hill");
        }
    }
}

#[test]
fn a_click_on_the_upper_part_of_anything_leads_there_and_uses_it() {
    let mut missed = Vec::new();
    for chapter in ChapterId::ALL {
        let mut arena = Arena::on_map(ClassId::Warden, 5, chapter, 7);
        arena.app.world_mut().resource_mut::<Packs>().dismiss();
        arena.get_up();
        arena.change::<Vitals>(arena.hero, |own| own.elusive = f32::INFINITY);
        let mut dice = Dice::new(3);
        let world = arena.app.world_mut();
        let mut all: Vec<(Entity, &Placing)> = world
            .query::<(Entity, &Usable)>()
            .iter(world)
            .map(|(entity, own)| (entity, own.placing))
            .collect();
        all.sort_by_key(|(_, placing)| placing.at);
        for (thing, placing) in all {
            let fights = matches!(placing.what, Thing::Rift { .. } | Thing::Font { .. });
            let bar = |arena: &Arena| {
                let journey = arena.app.world().resource::<Journey>();
                arena.get::<Usable>(thing).bar(journey)
            };
            if fights || bar(&arena) == Some(Bar::Spent) {
                continue;
            }
            let near = on_foot(chapter, arena.at(thing));
            arena.put(near);
            let there = arena.get::<Transform>(thing).translation;
            let ground = arena.app.world().resource::<Ground>();
            // From wherever feet can stand around it; some things fill the place where they are.
            let begin = ground.free_near(near, 0.6);
            let mut starts: Vec<Vec2> = paces(ground, begin, 14.0).keys().map(spot).collect();
            starts.retain(|start| (4.5..9.0).contains(&start.distance(there.xz())));
            assert!(
                !starts.is_empty(),
                "nobody gets to {} at {near}",
                placing.at
            );
            starts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
            for _ in 0..4 {
                let start = starts[dice.below(starts.len())];
                arena.put(start);
                arena.run(0.5);
                let (tall, _) = placing.what.size();
                click(&mut arena, there + Vec3::Y * tall * 0.85);
                let barred = bar(&arena).is_some();
                let used = goes_until(&mut arena, |arena| {
                    let used = arena.app.world().resource::<Messages<Used>>();
                    let mut used = used.iter_current_update_messages();
                    used.any(|used| std::ptr::eq(used.thing, &placing.what))
                });
                let gap = arena.at(arena.hero).distance(there.xz());
                if !used && !(barred && gap < placing.reach()) {
                    missed.push((chapter, placing.at, start, gap));
                }
                // Everything is as it was, and whoever that has called is gone.
                arena.strike_down(|_| true);
                arena.change::<Usable>(thing, |own| own.used = None);
                let world = arena.app.world_mut();
                world.resource_mut::<NextState<Page>>().set(Page::None);
                world.resource_mut::<Speech>().hush();
                arena.run(1.0);
            }
        }
    }
    assert!(missed.is_empty(), "{} times: {missed:.1?}", missed.len());
}

#[test]
fn a_click_on_something_that_lies_behind_a_wall_fetches_it() {
    let mut arena = walled(ClassId::Warden);
    let world = arena.app.world_mut();
    let toss = |mut commands: Commands, mut dice: ResMut<Dice>, ground: Res<Ground>| {
        let place = crate::loot::Place::Ring;
        let item = Item::make_for(&mut dice, ClassId::Warden, 5, Rarity::Rare, place);
        let from = Vec3::new(1.0, 0.0, 5.0);
        toss(
            &mut commands,
            &mut dice,
            &ground,
            Find::Item(item),
            from,
            0.1,
        )
    };
    let drop = world.run_system_once(toss).expect("a ring");
    arena.run(1.5);
    let lies = arena.get::<Transform>(drop).translation;
    click(&mut arena, lies + Vec3::Y * 0.3);
    let fetched = goes_until(&mut arena, |arena| {
        !arena.get::<Gear>(arena.hero).bag.is_empty()
    });
    assert!(fetched, "the hero stands at {}", arena.at(arena.hero));
}

#[test]
fn a_click_on_the_head_of_a_foe_behind_a_wall_leads_round_it_and_strikes() {
    for class in ClassId::ALL {
        let mut arena = walled(class);
        let foe = arena.foe("skeleton", Vec2::new(0.5, 6.0), 1);
        arena.numb(foe);
        arena.run(0.3);
        let tall = arena.get::<Looks>(foe).tall();
        let there = arena.get::<Transform>(foe).translation;
        click(&mut arena, there + Vec3::Y * tall * 0.95);
        let struck = goes_until(&mut arena, |arena| arena.struck(foe) > 0);
        assert!(struck, "{class:?} stands at {}", arena.at(arena.hero));
    }
}

#[test]
fn a_click_while_the_hero_still_kneels_is_not_forgotten() {
    let mut arena = Arena::new(ClassId::Warden, 1, Ground::flat(2), 5);
    arena.run(0.3);
    click(&mut arena, Vec3::new(2.0, 0.0, -7.0));
    assert!(arrives(&mut arena, Vec2::new(2.0, -7.0)));
}

#[test]
fn a_click_leads_past_those_who_stand_in_the_way() {
    for dodge in [0.0, 0.05, -0.2, 0.42] {
        let mut arena = Arena::new(ClassId::Warden, 1, Ground::flat(2), 5);
        arena.get_up();
        for x in [-0.95, 0.0, 0.95] {
            let one = arena.foe("skeleton", Vec2::new(x + dodge, 3.0), 1);
            arena.numb(one);
            arena.change::<crate::actor::Body>(one, |body| body.weight = 900.0);
        }
        arena.run(0.3);
        let goal = Vec2::new(0.0, 7.0);
        click(&mut arena, Vec3::new(goal.x, 0.0, goal.y));
        assert!(
            arrives(&mut arena, goal),
            "stands at {} before a row at {dodge}",
            arena.at(arena.hero)
        );
    }
}

#[test]
fn right_after_the_keys_a_click_walks_in_peace_and_strikes_in_a_fight() {
    for fight in [false, true] {
        let mut arena = Arena::new(ClassId::Warden, 5, Ground::flat(2), 5);
        arena.get_up();
        if fight {
            arena.foe("skeleton", Vec2::new(-7.0, 0.0), 1);
            arena.run(1.0);
        }
        arena.intent().walk = Vec2::X;
        arena.run(0.5);
        *arena.intent() = default();
        let before = arena.at(arena.hero);
        click(&mut arena, Vec3::new(before.x + 6.0, 0.0, 3.0));
        arena.step();
        let strikes = arena.get::<Act>(arena.hero).deed().is_some();
        assert_eq!(strikes, fight, "a fight: {fight}");
        arena.run(0.4);
        let walked = arena.at(arena.hero).distance(before) > 2.0;
        assert_eq!(walked, !fight, "a fight: {fight}");
    }
}
