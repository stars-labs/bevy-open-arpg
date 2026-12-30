//! The hero in numbers: what level, gear, talents and shrines come to together.

use super::class::Class;
use crate::lang::L;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Something gear, talents and shrines can raise. Shares are fractions of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stat {
    /// Flat damage of the weapon hand.
    Might,
    Damage,
    Basic,
    Skill,
    Crit,
    CritSize,
    Haste,
    /// Flat life, and more life as a share.
    Life,
    Bulk,
    /// Points of armour, and wounds that are smaller by a share.
    Armour,
    Guard,
    LifeOnHit,
    LifeOnKill,
    /// Skills are ready sooner, blows and time give more of the resource.
    Cooling,
    Flow,
    Speed,
    /// Evasions and flasks come back sooner.
    Evade,
    Flask,
}

impl Stat {
    pub const COUNT: usize = Self::Flask as usize + 1;

    pub fn is_share(self) -> bool {
        !matches!(
            self,
            Self::Might | Self::Life | Self::Armour | Self::LifeOnHit | Self::LifeOnKill
        )
    }

    pub fn name(self) -> L {
        match self {
            Self::Might => L("武器伤害", "weapon damage"),
            Self::Damage => L("伤害", "damage"),
            Self::Basic => L("普通攻击伤害", "basic attack damage"),
            Self::Skill => L("技能伤害", "skill damage"),
            Self::Crit => L("暴击率", "critical chance"),
            Self::CritSize => L("暴击伤害", "critical damage"),
            Self::Haste => L("攻击速度", "attack speed"),
            Self::Life | Self::Bulk => L("生命上限", "maximum life"),
            Self::Armour => L("护甲", "armour"),
            Self::Guard => L("伤害减免", "damage reduction"),
            Self::LifeOnHit => L("生命（每次命中）", "life per hit"),
            Self::LifeOnKill => L("生命（每次击杀）", "life per kill"),
            Self::Cooling => L("冷却缩减", "cooldown reduction"),
            Self::Flow => L("资源获取", "resource gain"),
            Self::Speed => L("移动速度", "movement speed"),
            Self::Evade => L("闪避恢复", "dodge recovery"),
            Self::Flask => L("药瓶疗效", "flask healing"),
        }
    }

    /// `+12% damage`, as it stands on an item.
    pub fn line(self, value: f32) -> String {
        if self.is_share() {
            format!("+{:.0}% {}", value * 100.0, self.name())
        } else {
            format!("+{value:.0} {}", self.name())
        }
    }
}

/// A rule that only some gear and some talents bring along; `virtue.rs` carries it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Virtue {
    /// Every third basic attack that meets somebody bursts in fire.
    ThirdStrike,
    /// Critical blows burst in frost.
    FrostCrit,
    /// Blows may jump on as lightning.
    Chain,
    /// Whoever is slain sends a soul after the next.
    SoulHunt,
    /// A heavy wound raises a barrier.
    Aegis,
    /// Once in a while a deadly blow does not kill.
    Unburnt,
    /// The evasion leaves burning ground.
    EmberPath,
    /// The great skill makes all others ready.
    Overflow,
    /// The nearly dead die at once.
    Executioner,
    /// A skill may be ready again at once.
    Echo,
    /// Every tenth blow rings a bell that shakes everyone around.
    Bell,
    /// Whoever strikes is thrown back.
    Thorns,
    /// Every kill makes the next blows harder.
    Hunger,
}

impl Virtue {
    pub const ALL: [Self; 13] = [
        Self::ThirdStrike,
        Self::FrostCrit,
        Self::Chain,
        Self::SoulHunt,
        Self::Aegis,
        Self::Unburnt,
        Self::EmberPath,
        Self::Overflow,
        Self::Executioner,
        Self::Echo,
        Self::Bell,
        Self::Thorns,
        Self::Hunger,
    ];

    pub fn text(self) -> L {
        match self {
            Self::ThirdStrike => L(
                "每第三次命中的普通攻击会炸开一圈烈焰。",
                "Every third basic attack that hits bursts into a ring of fire.",
            ),
            Self::FrostCrit => L(
                "暴击会炸开霜环，迟缓周围的敌人。",
                "Critical hits burst into a ring of frost that slows the enemies around.",
            ),
            Self::Chain => L(
                "命中时有 25% 几率跃出闪电，连击至多三名敌人。",
                "Hits have a 25% chance to leap as lightning to up to three more enemies.",
            ),
            Self::SoulHunt => L(
                "被你击杀的敌人会放出一缕魂火，追击下一个目标。",
                "Enemies you slay release a soul that hunts the next one.",
            ),
            Self::Aegis => L(
                "受到重击时立刻升起护盾，每 8 秒一次。",
                "A heavy hit raises a barrier, once every 8 seconds.",
            ),
            Self::Unburnt => L(
                "致命一击不会杀死你，而是让你浴火重燃，每 90 秒一次。",
                "A deadly blow does not kill you: you rise again from the flames, once every 90 seconds.",
            ),
            Self::EmberPath => L(
                "闪避时在身后留下燃烧的地面。",
                "Your dodge leaves burning ground behind.",
            ),
            Self::Overflow => L(
                "施放终极技能后，其余技能立刻就绪。",
                "Using your ultimate makes all other skills ready at once.",
            ),
            Self::Executioner => L(
                "生命低于 18% 的普通敌人会被你的攻击直接处决。",
                "Your hits finish off common enemies below 18% life.",
            ),
            Self::Echo => L(
                "技能有 30% 几率返还消耗并立刻就绪。",
                "Skills have a 30% chance to cost nothing and be ready again.",
            ),
            Self::Bell => L(
                "每第十次命中敲响丧钟，震倒周围的敌人。",
                "Every tenth hit tolls a death bell that staggers the enemies around.",
            ),
            Self::Thorns => L(
                "近身打中你的敌人会被弹开并受到反击。",
                "Enemies that hit you up close are thrown back and hurt.",
            ),
            Self::Hunger => L(
                "每次击杀使伤害提高 6%，持续 6 秒，最多叠加十层。",
                "Each kill raises your damage by 6% for 6 seconds, up to ten times.",
            ),
        }
    }
}

/// Everything that has been added up.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    stats: [f32; Stat::COUNT],
    virtues: u32,
}

/// Life and strength grow with each level by these shares, before any gear.
const LIFE_GROWTH: f32 = 1.06;
const STRENGTH_GROWTH: f32 = 1.07;
/// Points of armour that halve a wound at level 1, and more of them at each level.
const ARMOUR_HALF: (f32, f32) = (90.0, 1.10);
const MOST_ARMOUR: f32 = 0.70;
const MOST_COOLING: f32 = 0.45;
const MOST_CRIT: f32 = 0.75;

impl Sheet {
    pub fn get(&self, stat: Stat) -> f32 {
        self.stats[stat as usize]
    }

    pub fn add(&mut self, stat: Stat, value: f32) {
        self.stats[stat as usize] += value;
    }

    pub fn grant(&mut self, virtue: Virtue) {
        self.virtues |= 1 << virtue as u32;
    }

    pub fn has(&self, virtue: Virtue) -> bool {
        self.virtues & (1 << virtue as u32) != 0
    }

    pub fn life(&self, class: &Class, level: u32) -> f32 {
        (class.life * LIFE_GROWTH.powi(level as i32 - 1) + self.get(Stat::Life))
            * (1.0 + self.get(Stat::Bulk))
    }

    /// Damage of an attack of size one.
    pub fn strength(&self, class: &Class, level: u32) -> f32 {
        (class.strength * STRENGTH_GROWTH.powi(level as i32 - 1) + self.get(Stat::Might))
            * (1.0 + self.get(Stat::Damage))
    }

    /// Share of a wound that does not arrive.
    pub fn armour(&self, class: &Class, level: u32) -> f32 {
        let points = self.get(Stat::Armour);
        let half = ARMOUR_HALF.0 * ARMOUR_HALF.1.powi(level as i32 - 1);
        let worn = points / (points + half);
        (1.0 - (1.0 - class.armour) * (1.0 - worn) * (1.0 - self.get(Stat::Guard))).min(MOST_ARMOUR)
    }

    pub fn crit(&self) -> f32 {
        (0.06 + self.get(Stat::Crit)).min(MOST_CRIT)
    }

    pub fn crit_size(&self) -> f32 {
        1.75 + self.get(Stat::CritSize)
    }

    pub fn cooling(&self) -> f32 {
        self.get(Stat::Cooling).min(MOST_COOLING)
    }

    /// How hard and how tough the hero is, for comparing gear. Only ratios mean anything.
    pub fn worth(&self, class: &Class, level: u32) -> (f32, f32) {
        let skills = (1.0 + self.get(Stat::Skill))
            * (1.0 + 0.6 * self.cooling())
            * (1.0 + 0.4 * self.get(Stat::Flow));
        let mix = 0.5 * (1.0 + self.get(Stat::Basic)) + 0.5 * skills;
        let rare = 1.0 + self.crit() * (self.crit_size() - 1.0);
        let attack = self.strength(class, level) * mix * rare * (1.0 + self.get(Stat::Haste));
        let life = self.life(class, level);
        let back = self.get(Stat::LifeOnHit) * 6.0 + self.get(Stat::LifeOnKill) * 1.5;
        let tough = (life + back) / (1.0 - self.armour(class, level))
            * (1.0 + 0.15 * self.get(Stat::Speed) + 0.1 * self.get(Stat::Evade));
        (attack, tough)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::ClassId;

    #[test]
    fn every_stat_makes_the_hero_worth_more() {
        let class = ClassId::Warden.class();
        let plain = Sheet::default().worth(class, 5);
        for index in 0..Stat::COUNT {
            let mut sheet = Sheet::default();
            sheet.stats[index] += 0.1;
            let (attack, tough) = sheet.worth(class, 5);
            let flask = index == Stat::Flask as usize;
            assert!(
                attack > plain.0 || tough > plain.1 || flask,
                "stat {index} is worth nothing"
            );
        }
    }

    #[test]
    fn armour_never_makes_anyone_safe() {
        let mut sheet = Sheet::default();
        sheet.add(Stat::Armour, 1e6);
        assert_eq!(sheet.armour(ClassId::Warden.class(), 1), MOST_ARMOUR);
    }

    #[test]
    fn virtues_do_not_get_in_each_others_way() {
        for virtue in Virtue::ALL {
            let mut sheet = Sheet::default();
            sheet.grant(virtue);
            let held = Virtue::ALL.iter().filter(|v| sheet.has(**v)).count();
            assert_eq!(held, 1, "{virtue:?}");
        }
    }
}
