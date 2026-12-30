//! What the interface tells about itself: a card beside whatever the pointer rests on, or a
//! finger is held on.

use super::hud::bar::{Tells, seconds, stat_sign};
use super::look::{
    BLOOD, BONE, COLD, DIM, EMBER, FAINT, Form, GOLD, Ink, LEAF, Look, TEAL, at_dots, column, row,
    spot,
};
use super::motion::{Comes, Goes};
use super::paint::Feed;
use super::press::{Under, key_name};
use crate::combat::{Attack, Vitals, What};
use crate::hero::{
    Arsenal, Bond, Boons, ClassId, FLASKS, Growth, Hero, LAST_LEVEL, Memory, ROW, Rune, Sheet,
    Skill, Slot, Spirit, Stat, branches, needed,
};
use crate::input::key;
use crate::lang::{L, Lang};
use crate::loot::{Gear, Item, Place, Rarity, Stock};
use crate::wish::Wish;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform, UiSystems};

/// Seconds the pointer has to rest before a card comes, and once one is open already.
pub const PATIENCE: (f32, f32) = (0.24, 0.05);
/// Width of a card, and of one with two columns.
pub const WIDE: f32 = 330.0;
const WIDER: f32 = 560.0;
/// It keeps this far from the edge of the window and from what it explains.
const EDGE: f32 = 12.0;
const GAP: f32 = 14.0;

pub fn plugin(app: &mut App) {
    app.init_resource::<Shown>()
        .add_systems(Update, explain.before(super::page::Turned))
        .add_systems(PostUpdate, place.after(UiSystems::Layout));
}

/// What there is to say about something.
#[derive(Component, Clone, Debug, PartialEq)]
pub enum Tip {
    /// One line, and the key that does the same.
    Words(L, Option<&'static str>),
    Tells(Tells),
    Slot(Option<Slot>),
    Skill(usize),
    Talent(usize, usize),
    Flasks,
    Evasions,
    Learning,
    Boon(Stat),
    Feast,
    Harm(Harm),
    Stat(Stat),
    /// Things: in the bag, on the body, at the merchant's; what they are for on the page.
    Bag(usize, Use),
    Worn(Place, Use),
    Offer(usize),
}

/// What a press does to a thing on the page where it lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Wear,
    Trade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harm {
    Burning,
    Bleeding,
    Chilled,
    Exposed,
}

/// Everything the interface reads about the hero.
#[derive(SystemParam)]
pub struct Facts<'w, 's> {
    pub hero: Query<'w, 's, Own, With<Hero>>,
    spirits: Query<'w, 's, &'static Vitals, With<Spirit>>,
    pub stock: Res<'w, Stock>,
}

impl Facts<'_, '_> {
    /// Whether nobody has looked at this thing of the bag yet.
    fn is_new(&self, index: usize) -> bool {
        let gear = self.hero.single().map(|(.., gear, _, _, _)| gear);
        gear.is_ok_and(|gear| gear.bag.get(index).is_some_and(|item| item.new))
    }
}

pub type Own = (
    &'static Arsenal,
    &'static Vitals,
    &'static Sheet,
    &'static Growth,
    &'static Gear,
    &'static Boons,
    &'static Memory,
    &'static Bond,
);

/// One card, before it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    picture: Option<Picture>,
    name: String,
    colour: Color,
    under: String,
    lines: Vec<Line>,
}

#[derive(Clone, Debug, PartialEq)]
enum Picture {
    Skill(String),
    Thing(Shows),
    Sign(String, Color),
}

/// How a thing is drawn: its picture and its light.
#[derive(Clone, Debug, PartialEq)]
pub struct Shows {
    pub id: &'static str,
    pub light: f32,
}

#[derive(Clone, Debug, PartialEq)]
enum Line {
    Say(String, Color),
    /// Something that is given.
    Gain(String, Color),
    /// A number with its name.
    Value(String, String, Color),
    /// Signs with numbers, side by side.
    Row(Vec<(&'static str, String, Color)>),
    /// How much harder and tougher it would make the hero.
    Weigh(f32, f32),
    Rule,
    /// What the buttons of the mouse do.
    Hands(Vec<(&'static str, String)>),
}

impl Card {
    fn new(name: impl Into<String>, colour: Color) -> Self {
        Self {
            picture: None,
            name: name.into(),
            colour,
            under: String::new(),
            lines: Vec::new(),
        }
    }

    fn under(mut self, words: impl Into<String>) -> Self {
        self.under = words.into();
        self
    }

    fn picture(mut self, picture: Picture) -> Self {
        self.picture = Some(picture);
        self
    }

    fn say(self, words: impl Into<String>) -> Self {
        self.line(Line::Say(words.into(), BONE))
    }

    fn line(mut self, line: Line) -> Self {
        self.lines.push(line);
        self
    }

    fn lines(mut self, lines: impl IntoIterator<Item = Line>) -> Self {
        self.lines.extend(lines);
        self
    }

    /// The card without what was added to the skill itself: the page shows that beside it.
    pub fn bare(mut self) -> Self {
        self.lines.retain(|line| !matches!(line, Line::Gain(..)));
        self
    }

    /// How wide it is where there is more room beside it than below it.
    pub fn spread(&self) -> f32 {
        let gains = |line: &&Line| matches!(line, Line::Gain(..));
        if self.lines.iter().filter(gains).count() > 3 {
            WIDER
        } else {
            WIDE
        }
    }

    /// Everything that is written on it.
    #[cfg(test)]
    pub fn words(&self) -> Vec<String> {
        let mut words = vec![self.name.clone(), self.under.clone()];
        for line in &self.lines {
            match line {
                Line::Say(text, _) | Line::Gain(text, _) => words.push(text.clone()),
                Line::Value(name, value, _) => words.extend([name.clone(), value.clone()]),
                Line::Row(row) => words.extend(row.iter().map(|(_, text, _)| text.clone())),
                Line::Hands(hands) => words.extend(hands.iter().map(|(_, text)| text.clone())),
                Line::Weigh(..) | Line::Rule => {}
            }
        }
        words
    }
}

/// A whole number, split into threes.
pub fn number(value: f32) -> String {
    let whole = value.round() as i64;
    let digits = whole.abs().to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    if whole < 0 { format!("-{out}") } else { out }
}

pub fn share(value: f32) -> String {
    format!("{:.0}%", value * 100.0)
}

pub fn level_words(level: u32) -> String {
    match Lang::current() {
        Lang::Chinese => format!("{level} 级"),
        Lang::English => format!("Level {level}"),
    }
}

/// How long something takes, in words.
fn time_words(seconds: f32) -> String {
    let number = if (seconds - seconds.round()).abs() < 0.05 {
        format!("{seconds:.0}")
    } else {
        format!("{seconds:.1}")
    };
    match Lang::current() {
        Lang::Chinese => format!("{number} 秒"),
        Lang::English => format!("{number} s"),
    }
}

pub fn slot_name(slot: Slot) -> L {
    match slot {
        Slot::Step => L("身法", "Mobility"),
        Slot::Field => L("领域", "Area"),
        Slot::Finish => L("终结", "Finisher"),
        Slot::Great => L("终极", "Ultimate"),
    }
}

pub fn slot_key(slot: Slot) -> &'static str {
    key_name(match slot {
        Slot::Step => key::SKILLS[0],
        Slot::Field => key::SKILLS[1],
        Slot::Finish => key::SKILLS[2],
        Slot::Great => key::GREAT,
    })
}

pub fn rune_name(rune: Rune) -> L {
    match rune {
        Rune::Expose => L("碎甲", "Sunder"),
        Rune::Hemorrhage => L("血裂", "Hemorrhage"),
        Rune::Cleanse => L("净心", "Cleansing"),
        Rune::Reap => L("收割", "Reaping"),
        Rune::Ember => L("余烬", "Embers"),
        Rune::Frost => L("寒霜", "Frost"),
    }
}

pub fn rune_text(rune: Rune) -> L {
    match rune {
        Rune::Expose => L(
            "命中的敌人在 6 秒内承受的伤害提高 25%。",
            "Enemies it hits take 25% more damage for 6 seconds.",
        ),
        Rune::Hemorrhage => L(
            "命中的敌人流血 3 秒，每秒失去这一击伤害的 18%。",
            "Enemies it hits bleed for 3 seconds, losing 18% of the hit's damage each second.",
        ),
        Rune::Cleanse => L(
            "施放时洗去燃烧、流血与寒冷，并恢复 10% 的生命，多余的部分化为护盾。",
            "Removes burning, bleeding and chill and restores 10% of your life. Any excess becomes a barrier.",
        ),
        Rune::Reap => L(
            "每命中一名敌人，恢复 4% 的生命，多余的部分化为护盾。",
            "Restores 4% of your life for every enemy it hits. Any excess becomes a barrier.",
        ),
        Rune::Ember => L(
            "点燃命中的敌人 3 秒，每秒造成这一击伤害的 18%。",
            "Sets enemies it hits ablaze for 3 seconds, dealing 18% of the hit's damage each second.",
        ),
        Rune::Frost => L(
            "命中的敌人被寒霜拖慢 4 秒。",
            "Enemies it hits are slowed by frost for 4 seconds.",
        ),
    }
}

/// The sign of what a class is born with.
pub fn passive_sign(class: ClassId) -> &'static str {
    match class {
        ClassId::Warden => "blood",
        ClassId::Stalker => "hunters_eye",
        ClassId::Embercaller | ClassId::Soulbinder => "guard",
    }
}

pub fn rune_sign(rune: Rune) -> &'static str {
    match rune {
        Rune::Expose => "cracked",
        Rune::Hemorrhage => "blood",
        Rune::Cleanse => "cleanse",
        Rune::Reap => "harvest",
        Rune::Ember => "flame",
        Rune::Frost => "icicle",
    }
}

impl Harm {
    fn words(self) -> (L, L) {
        match self {
            Self::Burning => (
                L("燃烧", "Burning"),
                L("火焰正在吞噬你的生命。", "Fire is eating away your life."),
            ),
            Self::Bleeding => (
                L("流血", "Bleeding"),
                L("伤口还在流血。", "The wound has not closed."),
            ),
            Self::Chilled => (
                L("寒冷", "Chilled"),
                L(
                    "四肢冻僵，行动变慢。",
                    "Your limbs are stiff with cold; you are slower.",
                ),
            ),
            Self::Exposed => (
                L("破绽", "Exposed"),
                L("承受的伤害提高 25%。", "You take 25% more damage."),
            ),
        }
    }
}

/// Damage of one hit of an attack in the hero's hands, and how many hits it has.
pub fn force(
    attack: &Attack,
    own: &<Own as bevy::ecs::query::QueryData>::Item<'_, '_>,
    skill: bool,
) -> (f32, u32) {
    let (arsenal, _, sheet, growth, ..) = own;
    let strength = sheet.strength(arsenal.class, growth.level);
    let more = 1.0 + sheet.get(if skill { Stat::Skill } else { Stat::Basic });
    let count = match &attack.what {
        What::Shots(volley) => volley.count,
        What::Blast(blast) => blast.count,
        _ => 1,
    };
    (
        attack.damage * strength * more,
        count.max(1) * (attack.again.0 + 1),
    )
}

/// The attack of a skill as the talents have changed it.
fn grown(arsenal: &Arsenal, index: usize) -> Attack {
    let skill = &arsenal.class.skills[index];
    let mut attack = skill.spirit.as_ref().unwrap_or(&skill.attack).clone();
    for (_, twist) in arsenal.twists.iter().filter(|(own, _)| *own == index) {
        twist.apply(&mut attack);
    }
    attack
}

/// The numbers of a skill: damage, cost, seconds.
fn numbers(own: &<Own as bevy::ecs::query::QueryData>::Item<'_, '_>, index: usize) -> Line {
    let (arsenal, _, sheet, ..) = own;
    let skill = &arsenal.class.skills[index];
    let (each, hits) = force(&grown(arsenal, index), own, true);
    let mut row = Vec::new();
    if each >= 1.0 {
        let times = if hits > 1 {
            format!("{} × {hits}", number(each))
        } else {
            number(each)
        };
        row.push(("sword", times, BONE));
    }
    if skill.barrier > 0.0 {
        row.push(("guard", share(skill.barrier), BONE));
    }
    if skill.cost > 0.0 {
        row.push(("flow", format!("{:.0}", skill.cost), COLD));
    }
    row.push((
        "hourglass",
        time_words(arsenal.cooldown(index, sheet)),
        GOLD,
    ));
    Line::Row(row)
}

fn skill_card(own: &<Own as bevy::ecs::query::QueryData>::Item<'_, '_>, index: usize) -> Card {
    let (arsenal, _, _, growth, ..) = own;
    let skill = &arsenal.class.skills[index];
    let mut card = Card::new(skill.name.get(), GOLD)
        .picture(Picture::Skill(skill.id.to_string()))
        .under(slot_name(skill.slot).get())
        .line(numbers(own, index))
        .say(skill.text.get());
    if let Some(rune) = arsenal.rune(index) {
        card = card.line(Line::Gain(
            format!("{} · {}", rune_name(rune), rune_text(rune)),
            EMBER,
        ));
    }
    if growth.level < skill.level {
        card = card.line(Line::Say(opens_at(skill.level), BLOOD));
    }
    card
}

fn opens_at(level: u32) -> String {
    match Lang::current() {
        Lang::Chinese => format!("达到 {level} 级后领悟"),
        Lang::English => format!("Learned at level {level}"),
    }
}

/// The light of a thing: common, magic, rare, or the own fire of a legend.
pub fn shows(item: &Item) -> Shows {
    let light = match item.legend() {
        None => item.rarity as usize as f32 + 1.0,
        Some(legend) => match legend.id {
            "frostwake" => 5.0,
            "stormgrasp" => 6.0,
            "soulreaver" => 7.0,
            "echoes" => 8.0,
            "aegis_saint" | "overflow" | "bellringer" => 9.0,
            "headsman" | "thornmail" | "crown_of_hunger" => 10.0,
            _ => 4.0,
        },
    };
    let id = match item.legend() {
        Some(legend) if legend.place != Place::Weapon => legend.id,
        _ => item.base().id,
    };
    Shows { id, light }
}

pub fn colour_of(rarity: Rarity) -> Color {
    rarity.colour().into()
}

/// What an item is and does.
fn item_card(item: &Item) -> Card {
    let kind = if item.legend().is_some() || item.rarity == Rarity::Rare {
        // Its own name does not say what it is.
        item.base().name.get().to_string()
    } else {
        item.place().name().get().to_string()
    };
    let mut card = Card::new(item.name(), colour_of(item.rarity))
        .picture(Picture::Thing(shows(item)))
        .under(format!(
            "{} · {kind} · {}",
            item.rarity.name(),
            level_words(item.level)
        ))
        .lines(
            item.steady()
                .map(|(stat, value)| Line::Gain(stat.line(value), BONE)),
        )
        .lines(
            item.extras
                .iter()
                .map(|(stat, value)| Line::Gain(stat.line(*value), colour_of(Rarity::Magic))),
        );
    if let Some(legend) = item.legend() {
        card = card
            .line(Line::Rule)
            .line(Line::Say(legend.virtue.text().get().to_string(), EMBER))
            .line(Line::Say(legend.tale.get().to_string(), DIM));
    }
    card
}

fn price_line(price: u32, name: L) -> Line {
    Line::Value(name.get().to_string(), number(price as f32), GOLD)
}

fn hands(left: L, right: Option<L>) -> Line {
    let mut hands = vec![("mouse_left", left.get().to_string())];
    if let Some(right) = right {
        hands.push(("mouse_right", right.get().to_string()));
    }
    Line::Hands(hands)
}

impl Tip {
    /// The cards that explain it; none if it is not there any more. `touch`: nobody is told
    /// about the buttons of a mouse.
    pub fn cards(&self, facts: &Facts, touch: bool) -> Vec<Card> {
        if let Self::Words(words, key) = self {
            let mut card = Card::new(words.get(), BONE);
            if let Some(key) = key.filter(|_| !touch) {
                card.under = key.to_string();
            }
            return vec![card];
        }
        let Ok(own) = facts.hero.single() else {
            return Vec::new();
        };
        let mut cards = self.of_hero(&own, facts);
        if touch {
            for card in &mut cards {
                card.lines.retain(|line| !matches!(line, Line::Hands(_)));
                if matches!(card.lines.last(), Some(Line::Rule)) {
                    card.lines.pop();
                }
            }
        }
        cards
    }

    fn of_hero(
        &self,
        own: &<Own as bevy::ecs::query::QueryData>::Item<'_, '_>,
        facts: &Facts,
    ) -> Vec<Card> {
        let (arsenal, vitals, sheet, growth, gear, boons, memory, bond) = own;
        let class = arsenal.class;
        let card = match self {
            Self::Words(..) => return Vec::new(),
            Self::Tells(Tells::Life) => {
                let mut card = Card::new(L("生命", "Life").get(), BLOOD)
                    .under(format!("{} / {}", number(vitals.life), number(vitals.most)));
                if vitals.barrier >= 1.0 {
                    card = card.line(Line::Value(
                        L("护盾", "Barrier").get().into(),
                        number(vitals.barrier),
                        GOLD,
                    ));
                }
                card.line(Line::Value(
                    L("伤害减免", "Damage reduction").get().into(),
                    share(sheet.armour(class, growth.level)),
                    BONE,
                ))
            }
            Self::Tells(Tells::Power) => {
                let text = match class.resource.regen {
                    regen if regen > 0.0 => L(
                        "随时间恢复，用来施放技能。",
                        "Recovers over time and is spent on skills.",
                    ),
                    _ => L(
                        "普通攻击命中时获得，用来施放技能。",
                        "Gained when basic attacks hit and spent on skills.",
                    ),
                };
                Card::new(class.resource.name.get(), GOLD)
                    .under(format!("{} / {}", number(arsenal.resource), number(arsenal.most)))
                    .say(text.get())
            }
            Self::Tells(Tells::Spirit) => {
                let name = L("契灵", "Bound spirit").get();
                match bond.spirit.and_then(|spirit| facts.spirits.get(spirit).ok()) {
                    Some(spirit) => Card::new(name, TEAL)
                        .under(format!("{} / {}", number(spirit.life), number(spirit.most)))
                        .say(
                            L(
                                "它替你冲锋，也替你承受伤害。",
                                "It charges for you and suffers for you.",
                            )
                            .get(),
                        ),
                    None => Card::new(name, TEAL).under(seconds(bond.gone)).say(
                        L(
                            "它散去了，正从墓土中归来。",
                            "It has faded and is on its way back from the grave.",
                        )
                        .get(),
                    ),
                }
            }
            Self::Slot(None) => {
                let (each, _) = force(&class.basic[0], own, false);
                let gain = class.resource.gain * (1.0 + sheet.get(Stat::Flow));
                let mut row = vec![("sword", number(each), BONE)];
                if gain > 0.0 {
                    row.push(("flow", format!("+{gain:.0}"), COLD));
                }
                let words = if gain > 0.0 {
                    L(
                        "没有代价。每次命中都积攒施放技能的力量。",
                        "Costs nothing. Every hit gathers power for your skills.",
                    )
                } else {
                    L(
                        "没有代价。施放技能的力量会自行恢复。",
                        "Costs nothing. The power for your skills returns by itself.",
                    )
                };
                Card::new(L("普通攻击", "Basic attack").get(), GOLD)
                    .picture(Picture::Skill(super::hud::bar::basic_of(class)))
                    .line(Line::Row(row))
                    .say(words.get())
            }
            Self::Slot(Some(slot)) => match arsenal.skill(*slot) {
                Some((index, _)) => skill_card(own, index),
                None => {
                    let first = next_of(class.skills.iter(), *slot);
                    Card::new(slot_name(*slot).get(), DIM).line(Line::Say(opens_at(first), DIM))
                }
            },
            Self::Skill(index) => skill_card(own, *index),
            Self::Talent(branch, step) => {
                let branches = branches(class.id);
                let talent = &branches[*branch].talents[*step];
                let taken = growth.taken(*branch);
                let great = *step + 1 == ROW;
                // Of the three last ones only one can be had.
                let other = great && (0..branches.len()).any(|other| growth.taken(other) == ROW);
                let state = if *step < taken {
                    Line::Say(L("已领悟", "Learned").get().into(), LEAF)
                } else if *step == taken && growth.may_take(*branch) {
                    Line::Say(L("消耗 1 点天赋即可领悟", "Costs one talent point").get().into(), GOLD)
                } else if other {
                    let words = L("已领悟另一个最终天赋", "Another final talent is already learned");
                    Line::Say(words.get().into(), FAINT)
                } else if *step == taken {
                    Line::Say(L("没有可用的天赋点", "No talent points left").get().into(), FAINT)
                } else {
                    Line::Say(
                        L("先领悟上一层", "Requires the talent before it").get().into(),
                        FAINT,
                    )
                };
                Card::new(talent.name.get(), if great { EMBER } else { GOLD })
                    .picture(Picture::Sign(
                        talent.id.to_string(),
                        if *step < taken { EMBER } else { BONE },
                    ))
                    .under(branches[*branch].name.get())
                    .lines(
                        talent
                            .text(class.id)
                            .lines()
                            .map(|line| Line::Gain(line.to_string(), BONE)),
                    )
                    .lines(great.then(|| {
                        let words = L(
                            "三个最终天赋，只能领悟其中一个。",
                            "Only one of the three final talents can be learned.",
                        );
                        Line::Say(words.get().into(), DIM)
                    }))
                    .line(state)
            }
            Self::Flasks => Card::new(L("药瓶", "Flasks").get(), BLOOD)
                .under(format!("{:.0} / {FLASKS:.0}", arsenal.flasks.floor()))
                .say(
                    match Lang::current() {
                        Lang::Chinese => format!(
                            "饮下一瓶，迅速恢复 {} 的生命。每次击杀都会添上一些，井水能把它们全部斟满。",
                            share(0.42 * (1.0 + sheet.get(Stat::Flask)))
                        ),
                        Lang::English => format!(
                            "One of them quickly restores {} of your life. Every kill adds a little; a well fills them all.",
                            share(0.42 * (1.0 + sheet.get(Stat::Flask)))
                        ),
                    },
                ),
            Self::Evasions => Card::new(L("闪避", "Dodge").get(), GOLD)
                .under(format!("{:.0} / 2", arsenal.evades.floor()))
                .say(
                    L(
                        "朝行走的方向翻滚，站立时朝瞄准的方向，途中不会受伤。用过之后会慢慢恢复。",
                        "Roll the way you walk, or the way you aim when standing still. Nothing can hurt you meanwhile. Dodges return after a while.",
                    )
                    .get(),
                ),
            Self::Learning => {
                let mut card = Card::new(level_words(growth.level), GOLD);
                if growth.level < LAST_LEVEL {
                    card = card.under(format!(
                        "{} / {}",
                        number(growth.xp),
                        number(needed(growth.level))
                    ));
                }
                if let Some(next) = class
                    .skills
                    .iter()
                    .filter(|skill| skill.level > growth.level)
                    .min_by_key(|skill| skill.level)
                {
                    card = card.line(Line::Value(
                        next.name.get().to_string(),
                        level_words(next.level),
                        DIM,
                    ));
                }
                card
            }
            Self::Boon(stat) => {
                let Some((_, value, left)) = boons.0.iter().find(|(own, ..)| own == stat) else {
                    return Vec::new();
                };
                Card::new(stat.line(*value), GOLD)
                    .picture(Picture::Sign(stat_sign(*stat).into(), GOLD))
                    .under(seconds(*left))
            }
            Self::Feast => {
                let (_, left) = memory.feast();
                Card::new(L("饥馑", "Hunger").get(), EMBER)
                    .under(seconds(left))
                    .line(Line::Gain(Stat::Damage.line(memory.hunger() - 1.0), BONE))
            }
            Self::Harm(harm) => {
                let (name, text) = harm.words();
                Card::new(name.get(), BLOOD).say(text.get())
            }
            Self::Stat(stat) => stat_card(*stat),
            Self::Bag(index, use_) => {
                let Some(item) = gear.bag.get(*index) else {
                    return Vec::new();
                };
                let last = match use_ {
                    Use::Wear => vec![hands(
                        L("穿戴", "Wear"),
                        Some(L("丢弃", "Drop")),
                    )],
                    Use::Trade => vec![
                        price_line(item.price(), L("售价", "Sells for")),
                        hands(L("卖出", "Sell"), None),
                    ],
                };
                return compared(own, item, last);
            }
            Self::Offer(index) => {
                let Some(Some(item)) = facts.stock.offers.get(*index) else {
                    return Vec::new();
                };
                let price = Stock::price(item);
                let may = if gear.gold < price {
                    Line::Say(L("金币不足", "Not enough gold").get().into(), BLOOD)
                } else {
                    hands(L("买下", "Buy"), None)
                };
                let last = vec![price_line(price, L("价格", "Price")), may];
                return compared(own, item, last);
            }
            Self::Worn(place, use_) => {
                let Some(item) = gear.worn(*place) else {
                    return vec![
                        Card::new(place.name().get(), DIM)
                            .say(L("还没有穿戴。", "Nothing is worn here yet.").get()),
                    ];
                };
                let card = item_card(item).line(Line::Rule);
                match (use_, item.temper_price(growth.level)) {
                    (Use::Wear, _) if *place == Place::Weapon => card.line(Line::Say(
                        L("正握在手中", "In your hands").get().into(),
                        DIM,
                    )),
                    (Use::Wear, _) => card.line(hands(L("卸下", "Take off"), None)),
                    (Use::Trade, Some(price)) => {
                        let to = match Lang::current() {
                            Lang::Chinese => format!("淬炼至 {} 级", growth.level),
                            Lang::English => format!("Temper to level {}", growth.level),
                        };
                        let card = card.line(Line::Value(to, number(price as f32), GOLD));
                        if gear.gold < price {
                            card.line(Line::Say(
                                L("金币不足", "Not enough gold").get().into(),
                                BLOOD,
                            ))
                        } else {
                            card.line(hands(L("淬炼", "Temper"), None))
                        }
                    }
                    (Use::Trade, None) => card.line(Line::Say(
                        L("已经与你同级", "Already at your level").get().into(),
                        DIM,
                    )),
                }
            }
        };
        vec![card]
    }
}

/// A thing beside what is worn in its place. First comes what it would change, then what it
/// is, at the end what can be done with it.
fn compared(
    own: &<Own as bevy::ecs::query::QueryData>::Item<'_, '_>,
    item: &Item,
    last: Vec<Line>,
) -> Vec<Card> {
    let (arsenal, _, sheet, growth, gear, ..) = own;
    let mut first = Vec::new();
    if item.fits(arsenal.class.id) {
        let (attack, tough) = gear.compare(item, arsenal.class, growth.level, sheet);
        first.push(Line::Weigh(attack, tough));
        if item.level > growth.level {
            let words = match Lang::current() {
                Lang::Chinese => format!("需要 {} 级", item.level),
                Lang::English => format!("Needs level {}", item.level),
            };
            first.push(Line::Say(words, BLOOD));
        }
    } else {
        let words = L("你的职业无法使用", "Your class cannot use this");
        first.push(Line::Say(words.get().into(), BLOOD));
    }
    first.push(Line::Rule);
    let mut card = item_card(item);
    card.lines.splice(0..0, first);
    let mut cards = vec![card.line(Line::Rule).lines(last)];
    if let Some(worn) = gear.worn(item.place()) {
        let mut worn = item_card(worn);
        worn.under = format!("{} · {}", L("穿戴中", "Worn now"), worn.under);
        cards.push(worn);
    }
    cards
}

fn next_of<'a>(skills: impl Iterator<Item = &'a Skill>, slot: Slot) -> u32 {
    skills
        .filter(|skill| skill.slot == slot)
        .map(|skill| skill.level)
        .min()
        .unwrap_or(1)
}

fn stat_card(stat: Stat) -> Card {
    let text = match stat {
        Stat::Might => L(
            "武器本身的伤害，一切攻击由此而来。",
            "What the weapon itself adds to every blow.",
        ),
        Stat::Damage => L("所有攻击造成的伤害。", "Damage of all your attacks."),
        Stat::Basic => L("普通攻击造成的伤害。", "Damage of your basic attacks."),
        Stat::Skill => L("技能造成的伤害。", "Damage of your skills."),
        Stat::Crit => L("一击命中要害的几率。", "Chance of a critical hit."),
        Stat::CritSize => L("命中要害时造成的伤害。", "Damage of a critical hit."),
        Stat::Haste => L(
            "普通攻击的速度。",
            "How fast your basic attacks follow each other.",
        ),
        Stat::Life | Stat::Bulk => L("你能承受多少伤害。", "How much damage you can take."),
        Stat::Armour => L(
            "护甲挡下每次伤害的一部分。",
            "Armour blocks a share of all damage.",
        ),
        Stat::Guard => L(
            "每次受到的伤害都会减少这一部分，护甲使它提高。",
            "All damage you take is reduced by this share. Armour raises it.",
        ),
        Stat::LifeOnHit => L(
            "普通攻击每次命中恢复的生命。",
            "Life restored by every basic attack that hits.",
        ),
        Stat::LifeOnKill => L("每击杀一名敌人恢复的生命。", "Life restored by every kill."),
        Stat::Cooling => L("技能提前就绪。", "Skills are ready again sooner."),
        Stat::Flow => L(
            "获得更多施放技能的力量。",
            "You gather more power for your skills.",
        ),
        Stat::Speed => L("行走与奔跑的速度。", "How fast you walk."),
        Stat::Evade => L("闪避更快恢复。", "Your dodges return sooner."),
        Stat::Flask => L("每瓶药恢复更多生命。", "Every flask restores more life."),
    };
    let name = stat.name().get();
    let mut letters = name.chars();
    let name: String = letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default();
    Card::new(name, GOLD)
        .picture(Picture::Sign(stat_sign(stat).into(), GOLD))
        .say(text.get())
}

// ---- drawing

/// The card that is open.
#[derive(Resource, Default)]
struct Shown {
    root: Option<Entity>,
    about: Option<Tip>,
    cards: Vec<Card>,
}

/// Holds the cards; is put beside what they are about.
#[derive(Component)]
struct Beside {
    about: Entity,
    at: Option<Vec2>,
}

fn explain(
    mut commands: Commands,
    look: Res<Look>,
    form: Res<Form>,
    under: Res<Under>,
    facts: Facts,
    tips: Query<&Tip>,
    mut roots: Query<(&Children, &mut Beside)>,
    mut shown: ResMut<Shown>,
    mut wishes: MessageWriter<Wish>,
) {
    // A page that is drawn anew has other nodes that say the same.
    let known = |node: &Entity| {
        let tip = tips.get(*node).ok();
        tip.is_some() && tip == shown.about.as_ref()
    };
    let asked = if form.touch {
        under.resting
    } else {
        let patience = if shown.about.is_some() {
            PATIENCE.1
        } else {
            PATIENCE.0
        };
        let node = under.node.filter(|_| under.pressed.is_none());
        node.filter(|node| known(node) || under.since >= patience && !under.unasked)
    };
    let wanted = asked.and_then(|node| Some((node, tips.get(node).ok()?.clone())));
    let cards = wanted
        .as_ref()
        .map(|(_, tip)| tip.cards(&facts, form.touch))
        .unwrap_or_default();
    if cards.is_empty() {
        if let Some(root) = shown.root.take() {
            leave(&mut commands, root, &roots);
        }
        shown.about = None;
        shown.cards.clear();
        return;
    }
    let (about, tip) = wanted.expect("there are cards");
    let same = shown.about.as_ref() == Some(&tip);
    if same && shown.cards == cards {
        for (_, mut beside) in &mut roots {
            beside.about = about;
        }
        return;
    }
    if let Tip::Bag(index, _) = tip
        && !same
        && facts.is_new(index)
    {
        wishes.write(Wish::Seen(index));
    }
    // The same thing with other numbers does not come in again.
    if let Some(root) = shown.root.take() {
        if same {
            commands.entity(root).try_despawn();
        } else {
            leave(&mut commands, root, &roots);
        }
    }
    let root = commands
        .spawn((
            Name::new("Tip"),
            Node {
                position_type: PositionType::Absolute,
                align_items: AlignItems::FlexStart,
                column_gap: Val::Px(10.0),
                ..default()
            },
            GlobalZIndex(90),
            Beside { about, at: None },
        ))
        .with_children(|root| {
            for (i, card) in cards.iter().enumerate() {
                let mut place = root.spawn(Node::default());
                let room = Vec2::new(WIDE, form.size.y);
                place.with_children(|p| draw(p, &look, card, room, i > 0));
                if !same {
                    place.insert(Comes::from(0.0, 6.0).within(0.13).after(0.02));
                }
            }
        })
        .id();
    shown.root = Some(root);
    shown.about = Some(tip);
    shown.cards = cards;
}

fn leave(commands: &mut Commands, root: Entity, roots: &Query<(&Children, &mut Beside)>) {
    let children = roots.get(root).map(|(children, _)| children);
    for child in children.into_iter().flatten() {
        commands
            .entity(*child)
            .try_insert(Goes::to(0.0, 0.0).within(0.08));
    }
    commands
        .entity(root)
        .try_remove::<Beside>()
        .try_insert(Goes::to(0.0, 0.0).within(0.09));
}

/// `room` is what it may take. Its width is told, not found: only then it knows how many lines
/// there will be. On a phone that lies the lines stand closer, so that it ends in the window.
pub fn draw(parent: &mut ChildSpawnerCommands, look: &Look, card: &Card, room: Vec2, second: bool) {
    let small = card.lines.is_empty() && card.picture.is_none();
    let (side, edge, gap) = if small {
        (18.0, 12.0, 7.0)
    } else if room.y < 400.0 {
        (22.0, 16.0, 3.0)
    } else {
        (24.0, 22.0, 7.0)
    };
    parent
        .spawn(Node {
            padding: UiRect::axes(Val::Px(side), Val::Px(edge)),
            width: if small { Val::Auto } else { Val::Px(room.x) },
            max_width: Val::Px(room.x),
            flex_shrink: 0.0,
            ..column(gap)
        })
        .with_children(|c| {
            c.spawn(look.glass(if small { "slot" } else { "card" }, 1.0));
            fill(c, look, card, room.x - 2.0 * side, second);
        });
}

/// What stands on a card, in a room as wide as this.
pub fn fill(c: &mut ChildSpawnerCommands, look: &Look, card: &Card, wide: f32, second: bool) {
    let small = card.lines.is_empty() && card.picture.is_none();
    let size = if second { 48.0 } else { 60.0 };
    let gap = 14.0;
    let beside = card.picture.as_ref().map_or(0.0, |_| size + gap);
    c.spawn(Node {
        flex_shrink: 0.0,
        ..row(gap)
    })
    .with_children(|head| {
        if let Some(picture) = &card.picture {
            portrait(head, look, picture, size);
        }
        let words = if small { row(12.0) } else { column(2.0) };
        head.spawn(Node {
            flex_shrink: 1.0,
            ..words
        })
        .with_children(|names| {
            let ink = if small {
                Ink::text(17.0)
            } else {
                Ink::strong(20.0)
            };
            names.spawn(look.write(ink.of(card.colour), &card.name));
            if !card.under.is_empty() {
                let ink = Ink::text(15.0).of(if small { GOLD } else { DIM });
                let words = at_dots(&card.under, ink.size, wide - beside);
                names.spawn(look.write(ink, words));
            }
        });
    });
    let gain = |line: &Line| matches!(line, Line::Gain(..));
    for lines in card.lines.chunk_by(|one, next| gain(one) && gain(next)) {
        // What a thing gives stands in two columns on a card that is wider than others.
        if lines.len() == 1 || wide < WIDE {
            for line in lines {
                draw_line(c, look, line, wide);
            }
            continue;
        }
        let gap = 16.0;
        let each = ((wide - gap) / 2.0).floor();
        c.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            flex_shrink: 0.0,
            column_gap: Val::Px(gap),
            row_gap: Val::Px(3.0),
            ..default()
        })
        .with_children(|both| {
            for line in lines {
                let place = Node {
                    width: Val::Px(each),
                    ..default()
                };
                both.spawn(place)
                    .with_children(|c| draw_line(c, look, line, each));
            }
        });
    }
}

fn portrait(parent: &mut ChildSpawnerCommands, look: &Look, of: &Picture, size: f32) {
    let place = Node {
        width: Val::Px(size),
        height: Val::Px(size),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    parent.spawn(place).with_children(|p| match of {
        Picture::Skill(id) => {
            p.spawn((
                Node {
                    border_radius: BorderRadius::MAX,
                    ..spot(4.0, 4.0, size - 8.0, size - 8.0)
                },
                MaterialNode(look.skills.clone()),
                Feed([1.0, look.skill_index(id), 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]),
            ));
            let ring = look.known("round_m");
            let glass = ring.spot("glass").z;
            let k = (size / 2.0 - 4.0) / glass;
            let half = (ring.size.x / 2.0 + ring.pad) * k;
            let (_, material, feed) = look.frame("round_m");
            p.spawn((
                spot(size / 2.0 - half, size / 2.0 - half, half * 2.0, half * 2.0),
                material,
                feed,
            ));
        }
        Picture::Thing(shows) => {
            p.spawn(look.frame("slot"));
            p.spawn(picture(look, shows, size, 0.0));
        }
        Picture::Sign(name, colour) => {
            p.spawn(look.frame("slot"));
            p.spawn(look.sign(name, size * 0.72, *colour));
        }
    });
}

/// A thing on the plate of a slot as large as `size`, over its rim.
pub fn picture(look: &Look, shows: &Shows, size: f32, dim: f32) -> impl Bundle {
    /// The rim of a slot, and how much of it a thing may cover.
    const RIM: f32 = 9.4;
    const OVER: f32 = 4.4;
    let wide = size - 2.0 * (RIM - OVER);
    (
        spot(RIM - OVER, RIM - OVER, wide, wide),
        MaterialNode(look.things.clone()),
        Feed([
            1.0,
            look.thing_index(shows.id),
            1.0 - 2.0 * OVER / wide,
            0.0,
            shows.light,
            0.0,
            0.0,
            dim,
        ]),
    )
}

fn draw_line(parent: &mut ChildSpawnerCommands, look: &Look, line: &Line, wide: f32) {
    match line {
        Line::Say(words, colour) => {
            parent.spawn(look.told(Ink::text(16.0).of(*colour), words, wide));
        }
        Line::Gain(words, colour) => {
            parent
                .spawn(Node {
                    align_items: AlignItems::FlexStart,
                    ..row(9.0)
                })
                .with_children(|r| {
                    // A small nail of gold instead of a dot.
                    r.spawn((
                        Node {
                            width: Val::Px(5.0),
                            height: Val::Px(5.0),
                            margin: UiRect::top(Val::Px(9.0)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(GOLD.with_alpha(0.75)),
                        UiTransform::from_rotation(Rot2::degrees(45.0)),
                    ));
                    r.spawn(look.told(Ink::text(16.0).of(*colour), words, wide - 14.0));
                });
        }
        Line::Value(name, value, colour) => {
            parent
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(18.0)
                })
                .with_children(|r| {
                    r.spawn(look.write(Ink::text(16.0).of(DIM), name));
                    r.spawn(look.write(Ink::strong(17.0).of(*colour).one_line(), value));
                });
        }
        Line::Row(values) => {
            parent
                .spawn(Node {
                    column_gap: Val::Px(20.0),
                    margin: UiRect::vertical(Val::Px(2.0)),
                    ..row(20.0)
                })
                .with_children(|r| {
                    for (sign, value, colour) in values {
                        r.spawn(row(5.0)).with_children(|v| {
                            v.spawn(look.sign(sign, 20.0, *colour));
                            v.spawn(look.write(Ink::strong(17.0).of(*colour).one_line(), value));
                        });
                    }
                });
        }
        Line::Weigh(attack, tough) => {
            parent.spawn(row(24.0)).with_children(|r| {
                for (name, by) in [
                    (L("攻击", "Attack"), *attack),
                    (L("坚韧", "Toughness"), *tough),
                ] {
                    r.spawn(row(6.0)).with_children(|v| {
                        v.spawn(look.write(Ink::text(16.0).of(DIM).one_line(), name.get()));
                        let percent = (by * 100.0).round();
                        let (words, colour) = if percent > 0.0 {
                            (format!("+{percent:.0}%"), LEAF)
                        } else if percent < 0.0 {
                            (format!("{percent:.0}%"), BLOOD)
                        } else {
                            ("=".to_string(), DIM)
                        };
                        v.spawn(look.write(Ink::strong(18.0).of(colour).one_line(), words));
                    });
                }
            });
        }
        Line::Rule => {
            parent
                .spawn(Node {
                    height: Val::Px(8.0),
                    ..default()
                })
                .with_child((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        top: Val::Px(4.0),
                        height: Val::Px(1.0),
                        ..default()
                    },
                    BackgroundColor(GOLD.with_alpha(0.28)),
                ));
        }
        Line::Hands(hands) => {
            parent.spawn(row(20.0)).with_children(|r| {
                for (sign, words) in hands {
                    r.spawn(row(6.0)).with_children(|v| {
                        v.spawn(look.sign(sign, 18.0, DIM));
                        v.spawn(look.write(Ink::text(15.0).of(DIM).one_line(), words));
                    });
                }
            });
        }
    }
}

/// Beside what it is about, wherever there is room.
fn place(
    form: Res<Form>,
    nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut roots: Query<(&mut Node, &mut Beside, &ComputedNode)>,
) {
    for (mut node, mut beside, own) in &mut roots {
        let Ok((about, at)) = nodes.get(beside.about) else {
            continue;
        };
        let (size, about_size) = (own.size / form.dots, about.size / form.dots);
        if size.x <= 0.0 {
            continue;
        }
        let middle = at.translation / form.dots;
        let corner = beside_of(form.size, middle, about_size, size, form.touch);
        if beside.at != Some(corner) {
            beside.at = Some(corner);
            node.left = Val::Px(corner.x);
            node.top = Val::Px(corner.y);
        }
    }
}

/// The upper left corner of a card about something: above what lies low or under a finger,
/// else to the side.
fn beside_of(window: Vec2, middle: Vec2, about: Vec2, size: Vec2, touch: bool) -> Vec2 {
    let half = about / 2.0;
    let room = |corner: Vec2| {
        corner.x >= EDGE
            && corner.y >= EDGE
            && corner.x + size.x <= window.x - EDGE
            && corner.y + size.y <= window.y - EDGE
    };
    let most = (window - size - EDGE).max(Vec2::splat(EDGE));
    let kept = |corner: Vec2| corner.clamp(Vec2::splat(EDGE), most);
    let above = Vec2::new(middle.x - size.x / 2.0, middle.y - half.y - GAP - size.y);
    let below = Vec2::new(middle.x - size.x / 2.0, middle.y + half.y + GAP);
    let right = Vec2::new(middle.x + half.x + GAP, middle.y - half.y);
    let left = Vec2::new(middle.x - half.x - GAP - size.x, middle.y - half.y);
    let low = middle.y > window.y * 0.78;
    let order = if low || touch {
        [above, right, left, below]
    } else {
        [right, left, below, above]
    };
    for corner in order {
        // Along its edge a card may slide; across it, it may not.
        let slid = if corner == above || corner == below {
            Vec2::new(kept(corner).x, corner.y)
        } else {
            Vec2::new(corner.x, kept(corner).y)
        };
        if room(slid) {
            return slid.round();
        }
    }
    kept(order[0]).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_runes_tell_their_own_numbers() {
        let share = |own: f32| format!(" {:.0}%", own * 100.0);
        let secs = |own: f32| format!(" {own} ");
        for (rune, number) in [
            (Rune::Expose, secs(Rune::EXPOSE)),
            (Rune::Frost, secs(Rune::CHILL)),
            (Rune::Hemorrhage, share(Rune::DRAIN)),
            (Rune::Ember, share(Rune::DRAIN)),
            (Rune::Reap, share(Rune::REAP)),
            (Rune::Cleanse, share(Rune::CLEANSE)),
        ] {
            let L(chinese, english) = rune_text(rune);
            for text in [chinese, english] {
                assert!(text.contains(&number), "{text} does not say {number}");
            }
        }
    }

    #[test]
    fn a_card_never_covers_what_it_explains_nor_leaves_the_window() {
        let window = Vec2::new(1920.0, 1080.0);
        let size = Vec2::new(330.0, 260.0);
        let about = Vec2::new(76.0, 76.0);
        for x in [40.0, 500.0, 960.0, 1500.0, 1880.0] {
            for y in [40.0, 300.0, 700.0, 1000.0, 1040.0] {
                let middle = Vec2::new(x, y);
                let corner = beside_of(window, middle, about, size, false);
                let card = Rect::from_corners(corner, corner + size);
                let thing = Rect::from_center_size(middle, about);
                assert!(card.intersect(thing).is_empty(), "{x} {y}: {card:?}");
                assert!(card.min.min_element() >= 0.0);
                assert!(card.max.x <= window.x && card.max.y <= window.y);
            }
        }
    }

    #[test]
    fn large_numbers_are_split_into_threes() {
        assert_eq!(number(1234567.0), "1,234,567");
        assert_eq!(number(-120.0), "-120");
        assert_eq!(number(999.6), "1,000");
    }
}
