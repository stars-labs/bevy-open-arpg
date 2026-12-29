//! What the hero has become: level, experience and talents, and how all of it together
//! with the gear turns into numbers.

use super::Hero;
use super::class::Skill;
use super::fight::Arsenal;
use super::sheet::{Sheet, Stat};
use super::talent::{ROW, branches};
use crate::actor::Looks;
use crate::combat::{Power, Vitals};
use crate::foe::{Rank, Slain};
use crate::loot::{Gear, Place};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const LAST_LEVEL: u32 = 30;

#[derive(Component, Clone, Debug, Serialize, Deserialize)]
pub struct Growth {
    pub level: u32,
    /// Experience since this level was reached.
    pub xp: f32,
    /// How many talents of every branch are taken: they open one after the other.
    taken: [usize; 3],
}

/// A new level has been reached.
#[derive(Message, Clone, Copy, Debug)]
pub struct Risen {
    pub level: u32,
    /// The skill it has opened, and whether there is a talent to choose.
    pub skill: Option<&'static Skill>,
    pub point: bool,
}

/// Something other than a kill has taught the hero.
#[derive(Message, Clone, Copy, Debug)]
pub struct Taught(pub f32);

/// Experience that leads from a level to the next.
pub fn needed(level: u32) -> f32 {
    let steps = level as f32 - 1.0;
    62.0 * worth(level) * (1.0 + 0.42 * steps)
}

/// How much more an enemy of a level teaches than one of the first.
fn worth(level: u32) -> f32 {
    1.12f32.powf(level.saturating_sub(1) as f32)
}

/// Talents that a level allows: one for each level at first, later for every second.
fn points(level: u32) -> usize {
    let level = level.min(20) as usize;
    level.min(10) - 1 + level.saturating_sub(10) / 2
}

impl Growth {
    pub fn new(level: u32) -> Self {
        Self {
            level,
            xp: 0.0,
            taken: [0; 3],
        }
    }

    pub fn taken(&self, branch: usize) -> usize {
        self.taken[branch]
    }

    /// Talents that can still be chosen.
    pub fn open(&self) -> usize {
        points(self.level).saturating_sub(self.taken.iter().sum())
    }

    /// Whether the next talent of a branch can be taken now.
    pub fn may_take(&self, branch: usize) -> bool {
        let next = self.taken[branch];
        self.open() > 0
            && next < ROW
            && (next + 1 < ROW || self.taken.iter().all(|taken| *taken < ROW))
    }

    pub fn take(&mut self, branch: usize) -> bool {
        let may = self.may_take(branch);
        if may {
            self.taken[branch] += 1;
        }
        may
    }

    /// Gives all talents back.
    pub fn unlearn(&mut self) {
        self.taken = [0; 3];
    }

    /// Takes experience in; says how many levels that made.
    pub fn learn(&mut self, xp: f32) -> u32 {
        let before = self.level;
        self.xp += xp;
        while self.level < LAST_LEVEL && self.xp >= needed(self.level) {
            self.xp -= needed(self.level);
            self.level += 1;
        }
        if self.level == LAST_LEVEL {
            self.xp = self.xp.min(needed(self.level));
        }
        self.level - before
    }
}

/// Help from a shrine: what it raises, by how much and for how many seconds.
#[derive(Component, Clone, Debug, Default)]
pub struct Boons(pub Vec<(Stat, f32, f32)>);

/// Lets boons run out.
pub fn pass(time: Res<Time>, mut boons: Query<&mut Boons>) {
    let dt = time.delta_secs();
    for mut boons in &mut boons {
        let quiet = boons.bypass_change_detection();
        for (_, _, left) in &mut quiet.0 {
            *left -= dt;
        }
        if boons.0.iter().any(|(_, _, left)| *left <= 0.0) {
            boons.0.retain(|(_, _, left)| *left > 0.0);
        }
    }
}

pub fn grow(
    mut slain: MessageReader<Slain>,
    mut taught: MessageReader<Taught>,
    mut risen: MessageWriter<Risen>,
    mut hero: Query<(&mut Growth, &mut Arsenal, &mut Vitals), With<Hero>>,
) {
    let Ok((mut growth, mut arsenal, mut vitals)) = hero.single_mut() else {
        return;
    };
    let kills = slain.read().map(|Slain { foe, .. }| {
        let rank = match foe.rank {
            Rank::Common | Rank::Boss => 1.0,
            Rank::Champion => 2.5,
            Rank::Elite => 5.0,
        };
        foe.kind.xp * worth(foe.level) * rank
    });
    for xp in kills.chain(taught.read().map(|Taught(xp)| *xp)) {
        let before = growth.level;
        let steps = growth.learn(xp);
        if steps == 0 || vitals.dead {
            continue;
        }
        arsenal.learn(growth.level);
        vitals.life = vitals.most;
        let opened = |level: &u32| arsenal.class.skills.iter().find(|s| s.level == *level);
        risen.write(Risen {
            level: growth.level,
            skill: (before + 1..=growth.level).rev().find_map(|l| opened(&l)),
            point: growth.open() > 0,
        });
    }
}

type Counted<'a> = (
    &'a Growth,
    &'a Gear,
    &'a Boons,
    &'a mut Sheet,
    &'a mut Arsenal,
    &'a mut Vitals,
    &'a mut Power,
    &'a mut Looks,
);

/// Adds everything up again when something about the hero has changed.
pub fn tally(
    mut hero: Query<
        Counted,
        (
            With<Hero>,
            Or<(Changed<Growth>, Changed<Gear>, Changed<Boons>)>,
        ),
    >,
) {
    let Ok((growth, gear, boons, mut sheet, mut arsenal, mut vitals, mut power, mut looks)) =
        hero.single_mut()
    else {
        return;
    };
    let class = arsenal.class;
    let mut sum = Sheet::default();
    for item in gear.all_worn() {
        item.wear(&mut sum);
    }
    arsenal.twists.clear();
    for (branch, taken) in branches(class.id).iter().zip(growth.taken) {
        for talent in &branch.talents[..taken] {
            talent.wear(&mut sum);
            if let Some((id, twist)) = talent.twist() {
                let index = class.skills.iter().position(|skill| skill.id == id);
                arsenal.twists.push((index.expect("the skill"), twist));
            }
        }
    }
    for (stat, value, _) in &boons.0 {
        sum.add(*stat, *value);
    }
    let share = vitals.share();
    vitals.most = sum.life(class, growth.level);
    vitals.life = vitals.most * share;
    vitals.armour = sum.armour(class, growth.level);
    power.strength = sum.strength(class, growth.level);
    power.crit = sum.crit();
    power.crit_size = sum.crit_size();
    *sheet = sum;

    let [right, left] = class.hands();
    let weapon = gear.worn(Place::Weapon).map(|item| item.base().shows);
    looks.right = right.map(|own| weapon.unwrap_or(own));
    looks.left = left.map(|own| weapon.unwrap_or(own));
    let shown = |place| {
        let item = gear.worn(place)?;
        Some(item.base().shows).filter(|piece| !piece.is_empty())
    };
    looks.crown = shown(Place::Helm);
    looks.shoulders = shown(Place::Chest);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_come_quickly_at_first_and_more_slowly_later() {
        let kills = |level| needed(level) / (13.0 * worth(level));
        assert!(kills(1) < 6.0);
        assert!((1..LAST_LEVEL).all(|level| kills(level + 1) > kills(level)));
        assert!(kills(15) < 40.0, "{}", kills(15));
    }

    #[test]
    fn talents_open_in_a_row_and_only_one_crown_is_worn() {
        let mut growth = Growth::new(20);
        assert_eq!(growth.open(), 14);
        for _ in 0..ROW {
            assert!(growth.take(0));
        }
        assert!(!growth.take(0));
        for _ in 0..ROW - 1 {
            assert!(growth.take(1));
        }
        assert!(!growth.may_take(1), "a second crown");
        assert!(growth.may_take(2));
        growth.unlearn();
        assert_eq!(growth.open(), 14);
        assert_eq!(Growth::new(1).open(), 0);
    }

    #[test]
    fn a_lot_of_experience_makes_several_levels_at_once() {
        let mut growth = Growth::new(1);
        let steps = growth.learn(needed(1) + needed(2) + 5.0);
        assert_eq!((steps, growth.level), (2, 3));
        assert!((growth.xp - 5.0).abs() < 1e-3);
    }
}
