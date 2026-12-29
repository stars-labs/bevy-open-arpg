//! The skills of every class on a flat field, with everything that can be worked into them.

use super::{Arsenal, ClassId, Slot};
use crate::arena::Arena;
use crate::combat::Vitals;
use crate::input::Press;
use crate::world::Ground;
use bevy::prelude::*;

/// Every skill and every rune is open.
const LEVEL: u32 = 12;
const ONCE: Press = Press {
    new: true,
    held: true,
};

/// A hero with half their life among four enemies who do not fall.
fn field(class: ClassId) -> (Arena, Vec<Entity>) {
    let mut arena = Arena::new(class, LEVEL, Ground::flat(2), 5);
    arena.get_up();
    let spots = [(0.0, 2.4), (1.8, 1.6), (-1.6, 1.8), (0.4, 3.4)];
    let foes = spots.map(|(x, z)| arena.foe("skeleton", Vec2::new(x, z), 2));
    for foe in foes {
        arena.change::<Vitals>(foe, |vitals| (vitals.life, vitals.most) = (1e4, 1e4));
    }
    let hero = arena.hero;
    arena.change::<Vitals>(hero, |vitals| vitals.life *= 0.5);
    (arena, foes.to_vec())
}

fn choose(arena: &mut Arena, index: usize, rune: Option<bool>) {
    let hero = arena.hero;
    arena.change::<Arsenal>(hero, |arsenal| {
        assert!(arsenal.choose(index, LEVEL));
        assert!(arsenal.engrave(index, rune, LEVEL));
    });
}

/// Presses the key of a slot for one step.
fn press(arena: &mut Arena, slot: Slot) {
    match slot {
        Slot::Great => arena.intent().ultimate = ONCE,
        slot => arena.intent().skills[slot as usize] = ONCE,
    }
    arena.step();
    *arena.intent() = default();
}

/// What a skill did in the seconds after it was used: what was taken from the enemies, for
/// how long they were chilled and exposed, and how well the hero stood all the while.
fn outcome(class: ClassId, index: usize, rune: Option<bool>) -> [f32; 3] {
    let (mut arena, foes) = field(class);
    choose(&mut arena, index, rune);
    press(&mut arena, class.class().skills[index].slot);
    let hero = arena.hero;
    let (mut carried, mut stood) = (0.0, 0.0);
    for _ in 0..300 {
        arena.step();
        let vitals = foes.iter().filter_map(|foe| arena.app.world().get(*foe));
        carried += vitals
            .map(|own: &Vitals| own.chill + own.expose)
            .sum::<f32>();
        let own = arena.get::<Vitals>(hero);
        stood += own.life + own.barrier;
    }
    let taken = arena.hurts.iter().filter(|(_, hurt)| hurt.to != hero);
    [taken.map(|(_, hurt)| hurt.life).sum(), carried, stood]
}

#[test]
fn every_rune_changes_what_its_skill_does() {
    let mut idle = Vec::new();
    for class in ClassId::ALL {
        for (index, skill) in class.class().skills.iter().enumerate() {
            let plain = outcome(class, index, None);
            let (first, second) = skill.runes;
            for (other, rune) in [(false, first), (true, second)] {
                if outcome(class, index, Some(other)) == plain {
                    idle.push(format!("{} {rune:?}", skill.id));
                }
            }
        }
    }
    assert!(idle.is_empty(), "without any effect: {idle:?}");
}

#[test]
fn a_vault_springs_away_from_the_cursor() {
    let mut arena = Arena::new(ClassId::Stalker, LEVEL, Ground::flat(2), 5);
    arena.get_up();
    let skills = &ClassId::Stalker.class().skills;
    let vault = skills.iter().position(|skill| skill.id == "vault");
    choose(&mut arena, vault.expect("the vault"), None);
    let from = arena.at(arena.hero);
    arena.intent().aim = Some(Vec3::new(0.0, 0.0, 6.0));
    press(&mut arena, Slot::Step);
    arena.run(0.6);
    let way = arena.at(arena.hero) - from;
    assert!(way.y < -4.0 && way.x.abs() < 0.1, "went {way}");
}

#[test]
fn life_comes_back_from_a_blow_that_falls_while_the_hero_strikes_again() {
    let (mut arena, foes) = field(ClassId::Warden);
    for foe in &foes {
        arena.numb(*foe);
    }
    let skills = &ClassId::Warden.class().skills;
    let verdict = skills.iter().position(|skill| skill.id == "verdict");
    choose(&mut arena, verdict.expect("the great skill"), Some(true));
    press(&mut arena, Slot::Great);
    let before = arena.get::<Vitals>(arena.hero).share();
    // The next strikes begin before the great blade has come down.
    arena.intent().strike = ONCE;
    arena.run(3.0);
    let after = arena.get::<Vitals>(arena.hero).share();
    assert!(after > before + 0.08, "from {before} to {after}");
}
