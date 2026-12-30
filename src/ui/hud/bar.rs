//! The bar at the bottom: life, power, skills, flasks, evasion, what was learned.

use crate::Page;
use crate::combat::Vitals;
use crate::hero::{
    Arsenal, Bond, Boons, Class, ClassId, FLASKS, Growth, Hero, LAST_LEVEL, Memory, Refused, Sheet,
    Slot, Spirit, Stat, needed,
};
use crate::input::key;
use crate::settings::Lesson;
use crate::ui::hud::{self, hint::Teaches, say::Whisper, world::key_cap};
use crate::ui::look::{BONE, COLD, FAINT, Fill, Form, GOLD, Ink, Look, around, haze, row, spot};
use crate::ui::motion::{Comes, Shakes};
use crate::ui::paint::Feed;
use crate::ui::press::{Act, Glows, key_name};
use crate::ui::tip::Tip;
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            orbs, sockets, flasks, evasions, learning, spirit, marks, refuse,
        )
            .after(hud::Shown)
            .run_if(any_with_component::<hud::Hud>),
    );
}

/// What a class is filled with.
pub fn fill_of(class: ClassId) -> Fill {
    match class {
        ClassId::Warden => Fill::Fury,
        ClassId::Stalker => Fill::Malice,
        ClassId::Embercaller => Fill::Arcana,
        ClassId::Soulbinder => Fill::Soul,
    }
}

/// What a ball of glass or a bar shows.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tells {
    Life,
    Power,
    Spirit,
}

/// How the liquid moves.
#[derive(Component, Default)]
pub struct Tide {
    level: f32,
    ghost: f32,
    /// Seconds the ghost still waits.
    stays: f32,
    lean: f32,
    speed: f32,
    surge: f32,
    awake: bool,
}

impl Tide {
    /// Follows the true share: a loss shows at once and leaves a ghost, a gain flows in.
    pub fn follow(&mut self, share: f32, dt: f32) {
        if !self.awake {
            *self = Self {
                level: share,
                ghost: share,
                awake: true,
                ..default()
            };
        }
        let lost = self.level - share;
        if lost > 0.0005 {
            self.ghost = self.ghost.max(self.level);
            if lost > 0.004 {
                self.stays = 0.35;
                self.speed += (lost * 34.0).min(9.0) * if self.lean > 0.0 { -1.0 } else { 1.0 };
            }
            self.level = share;
        } else if lost < 0.0 {
            if lost < -0.02 {
                self.surge = self.surge.max(0.7);
            }
            self.level += (share - self.level) * (1.0 - (-dt * 9.0).exp());
            if share - self.level < 0.001 {
                self.level = share;
            }
        }
        self.stays -= dt;
        if self.stays <= 0.0 {
            self.ghost += (self.level - self.ghost) * (1.0 - (-dt * 6.0).exp());
        }
        self.ghost = self.ghost.max(self.level);
        self.surge = (self.surge - dt * 2.2).max(0.0);
        // The surface swings like a weight on a spring.
        let step = dt.min(0.05);
        self.speed += (-78.0 * self.lean - 3.4 * self.speed) * step;
        self.lean = (self.lean + self.speed * step).clamp(-0.6, 0.6);
    }

    /// For the shader of an orb.
    pub fn orb(&self, barrier: f32, pulse: f32, seed: f32) -> Feed {
        Feed([
            1.0, self.level, self.ghost, self.lean, barrier, pulse, seed, self.surge,
        ])
    }

    /// For the shader of a bar.
    pub fn bar(&self, barrier: f32, point: f32, steps: f32, back: f32) -> Feed {
        Feed([
            1.0, self.level, self.ghost, barrier, self.surge, point, steps, back,
        ])
    }
}

/// The lock on a slot whose first skill has not been learned.
#[derive(Component)]
struct Closed;

/// A place for a skill; `None` is the first strike.
#[derive(Component, Default)]
pub struct Socket {
    slot: Option<Slot>,
    flash: f32,
    waited: bool,
}

#[derive(Component)]
struct Seconds;

#[derive(Component)]
struct Vial(usize);

/// A mark of evasion.
#[derive(Component)]
pub struct Mark(pub usize);

/// The line of what was learned.
#[derive(Component)]
pub struct Learned;

#[derive(Component)]
pub struct LevelNumber;

/// Shows its liquid in a straight bar instead of a ball.
#[derive(Component)]
pub struct Flat;

#[derive(Component)]
struct BowlOf;

/// Signs over the bar: what helps, what harms.
#[derive(Component)]
pub struct Signs {
    harm: bool,
    known: Vec<&'static str>,
}

impl Signs {
    pub fn new(harm: bool) -> Self {
        Self {
            harm,
            known: Vec::new(),
        }
    }
}

/// How large the bar is on the screen, compared with its drawing: it lies over ground on which
/// somebody may stand.
pub const SHARE: f32 = 0.78;

pub fn build(root: &mut ChildSpawnerCommands, look: &Look, form: &Form, class: &'static Class) {
    let k = SHARE;
    let bar = look.known("bar");
    let size = bar.size * k;
    let place = |name: &str| bar.spot(name) * k;
    let piece = |name: &str, at: Vec2| look.scaled(name, at, k);
    root.spawn((
        Name::new("Bar"),
        spot(
            (form.size.x - size.x) / 2.0,
            form.size.y - size.y,
            size.x,
            size.y,
        ),
        Comes::from(0.0, 60.0).within(0.22),
    ))
    .with_children(|b| {
        b.spawn(piece("bar", size / 2.0));
        let life = place("life");
        let power = place("power");
        for (at, tells, fill) in [
            (life, Tells::Life, Fill::Life),
            (power, Tells::Power, fill_of(class.id)),
        ] {
            b.spawn((
                Node {
                    border_radius: BorderRadius::MAX,
                    ..around(at.xy(), at.z + 1.0)
                },
                look.orb(fill),
                Feed::default(),
                Tide::default(),
                tells,
                Tip::Tells(tells),
            ));
        }
        b.spawn(piece("over_life", life.xy()));
        b.spawn(piece("over_power", power.xy()));
        let slots = [
            ("slot0", None),
            ("slot1", Some(Slot::Step)),
            ("slot2", Some(Slot::Field)),
            ("slot3", Some(Slot::Finish)),
            ("great", Some(Slot::Great)),
        ];
        for (name, slot) in slots {
            let at = place(name);
            let act = (Act::Page(Page::Skills), Tip::Slot(slot));
            socket(b, look, at.xy(), at.z + 1.0, slot, 17.0 + at.z * 0.12, act);
            if slot.is_none() {
                b.spawn((around(at.xy(), at.z + 4.0), Teaches(Lesson::Strike)));
            }
        }
        b.spawn(piece("over_great", place("great").xy()));
        // The letters of the keys.
        for (name, key) in [
            ("key1", key::SKILLS[0]),
            ("key2", key::SKILLS[1]),
            ("key3", key::SKILLS[2]),
            ("key4", key::GREAT),
        ] {
            let at = place(name);
            b.spawn(centred(at.xy(), 24.0, 18.0))
                .with_child(look.write(Ink::strong(14.0).of(GOLD).one_line(), key_name(key)));
        }
        let mouse = place("key0");
        b.spawn((centred(mouse.xy(), 14.0, 20.0), haze(0.9, 5.0)))
            .with_child(look.sign("mouse_left", 24.0, GOLD));
        // Flasks and evasions.
        for i in 0..FLASKS as usize {
            let at = place(&format!("vial{i}"));
            b.spawn((piece("vial_on", at.xy() - Vec2::new(0.0, 5.0 * k)), Vial(i)));
        }
        let (high, low) = (place("vial0"), place("vial3"));
        b.spawn((
            spot(
                low.x.min(high.x) - 14.0 * k,
                high.y - 26.0 * k,
                44.0 * k,
                low.y - high.y + 52.0 * k,
            ),
            Tip::Flasks,
        ));
        // Their key hangs from the last bead.
        b.spawn((
            centred(low.xy() + Vec2::new(6.0, 40.0) * k, 34.0, 30.0),
            Teaches(Lesson::Flask),
        ))
        .with_children(|c| key_cap(c, look, key_name(key::FLASK), 0.84));
        for i in 0..2 {
            let at = place(&format!("evade{i}"));
            b.spawn((piece("pip_on", at.xy()), Mark(i)));
        }
        let (high, low) = (place("evade0"), place("evade1"));
        b.spawn((
            spot(
                high.x - 16.0 * k,
                high.y - 24.0 * k,
                32.0 * k,
                low.y - high.y + 48.0 * k,
            ),
            Tip::Evasions,
        ));
        b.spawn((
            centred(low.xy() + Vec2::new(18.0, 64.0) * k, 68.0, 30.0),
            Teaches(Lesson::Evade),
        ))
        .with_children(|c| key_cap(c, look, key_name(key::EVADE), 0.84));
        // What was learned, and the level.
        let line = place("line");
        b.spawn((
            spot(line.x - line.z, line.y - 3.5, line.z * 2.0, 7.0),
            look.gauge(Fill::Learning),
            Feed::default(),
            Tide::default(),
            Learned,
            Tip::Learning,
        ));
        let level = place("level");
        // The diamond lies over the groove.
        b.spawn(piece("medal", level.xy()));
        b.spawn((centred(level.xy(), 40.0, 24.0), Tip::Learning))
            .with_child((
                look.write(Ink::strong(15.0).of(BONE).one_line(), ""),
                LevelNumber,
            ));
        if class.id == ClassId::Soulbinder {
            bowl(b, look, power.xy() + Vec2::new(-92.0, -84.0) * k, k);
        }
        // Signs over the rail, between the orbs and the sun.
        for (harm, left) in [(false, -252.0), (true, 84.0)] {
            b.spawn((
                Node {
                    justify_content: if harm {
                        JustifyContent::FlexEnd
                    } else {
                        JustifyContent::FlexStart
                    },
                    ..spot(size.x / 2.0 + left * k, size.y - 146.0 * k, 168.0 * k, 40.0)
                },
                Signs::new(harm),
            ));
        }
    });
}

/// A small box around a point that centres what it holds.
pub fn centred(at: Vec2, wide: f32, high: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..spot(at.x - wide / 2.0, at.y - high / 2.0, wide, high)
    }
}

/// A round place for a skill.
pub fn socket(
    parent: &mut ChildSpawnerCommands,
    look: &Look,
    at: Vec2,
    half: f32,
    slot: Option<Slot>,
    letters: f32,
    more: impl Bundle,
) {
    parent
        .spawn((
            Node {
                border_radius: BorderRadius::MAX,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..around(at, half)
            },
            Socket { slot, ..default() },
            more,
        ))
        .with_children(|s| {
            s.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                MaterialNode(look.skills.clone()),
                Feed([1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]),
                Glows {
                    number: 6,
                    from: 0.0,
                    to: 1.0,
                },
            ));
            s.spawn((
                look.write(Ink::strong(letters).of(BONE).lit().one_line(), ""),
                Seconds,
            ));
            // It lies over the middle and takes no room beside the seconds.
            s.spawn((
                around(Vec2::splat(half), half * 0.35),
                look.sign_image("lock", FAINT),
                Visibility::Hidden,
                Closed,
            ));
        });
}

/// The life of the spirit.
pub fn bowl(parent: &mut ChildSpawnerCommands, look: &Look, at: Vec2, k: f32) {
    let piece = look.known("bowl");
    let glass = piece.spot("glass") * k;
    let side = piece.size.x * k;
    parent
        .spawn((centred(at, side, side), BowlOf))
        .with_children(|b| {
            b.spawn((
                Node {
                    border_radius: BorderRadius::MAX,
                    ..around(glass.xy(), glass.z + 1.0)
                },
                look.orb(Fill::Soul),
                Feed::default(),
                Tide::default(),
                Tells::Spirit,
                Tip::Tells(Tells::Spirit),
            ));
            b.spawn(look.scaled("bowl", Vec2::splat(side / 2.0), k));
            let ink = Ink::strong(16.0 * k.max(0.8)).lit().one_line();
            b.spawn((look.write(ink, ""), Seconds));
        });
}

type Self_<'a> = (
    &'a Arsenal,
    &'a Vitals,
    &'a Sheet,
    &'a Growth,
    &'a Boons,
    &'a Memory,
    &'a Bond,
);

fn orbs(
    time: Res<Time<Real>>,
    hero: Query<(&Arsenal, &Vitals, &Bond), With<Hero>>,
    spirits: Query<&Vitals, With<Spirit>>,
    mut shown: Query<(&Tells, &mut Tide, &mut Feed, Has<Flat>)>,
) {
    let Ok((arsenal, vitals, bond)) = hero.single() else {
        return;
    };
    let dt = time.delta_secs();
    for (tells, mut tide, mut feed, flat) in &mut shown {
        let (share, barrier, pulse, seed) = match tells {
            Tells::Life => {
                let share = if vitals.dead { 0.0 } else { vitals.share() };
                let low = ((0.35 - share) / 0.2).clamp(0.0, 1.0);
                (share, vitals.barrier / vitals.most, low, 0.0)
            }
            Tells::Power => (arsenal.resource / arsenal.most, 0.0, 0.0, 0.37),
            Tells::Spirit => {
                let spirit = bond.spirit.and_then(|spirit| spirits.get(spirit).ok());
                (spirit.map_or(0.0, Vitals::share), 0.0, 0.0, 0.71)
            }
        };
        tide.follow(share.clamp(0.0, 1.0), dt);
        let barrier = barrier.clamp(0.0, 1.0);
        *feed = if flat {
            tide.bar(barrier, 1.0, 0.0, 0.9)
        } else {
            tide.orb(barrier, pulse, seed)
        };
    }
}

fn sockets(
    time: Res<Time<Real>>,
    look: Res<Look>,
    hero: Query<(&Arsenal, &Sheet), With<Hero>>,
    mut sockets: Query<(&mut Socket, &Children)>,
    mut icons: Query<&mut Feed, With<Glows>>,
    mut words: Query<(&mut Text, &mut TextColor), With<Seconds>>,
    mut locks: Query<&mut Visibility, With<Closed>>,
) {
    let Ok((arsenal, sheet)) = hero.single() else {
        return;
    };
    for (mut socket, children) in &mut sockets {
        let mut left = 0.0;
        let (id, wait, cold, dim) = match socket.slot {
            None => (basic_of(arsenal.class), 0.0, 0.0, 0.0),
            Some(slot) => match arsenal.skill(slot) {
                Some((index, skill)) => {
                    left = arsenal.wait[index];
                    let full = arsenal.cooldown(index, sheet).max(0.1);
                    let lacks = arsenal.resource < skill.cost;
                    let cold = if lacks { 1.0 } else { 0.0 };
                    (skill.id.to_string(), (left / full).min(1.0), cold, 0.0)
                }
                None => {
                    // The first skill that will come here, still ash.
                    let skills = arsenal.class.skills.iter();
                    let next = skills
                        .filter(|skill| skill.slot == slot)
                        .min_by_key(|skill| skill.level);
                    (
                        next.expect("a skill for every slot").id.to_string(),
                        0.0,
                        0.0,
                        1.0,
                    )
                }
            },
        };
        if socket.waited && left <= 0.0 {
            socket.flash = 1.0;
        }
        socket.waited = left > 0.0 && (socket.waited || left > 0.4);
        socket.flash = (socket.flash - time.delta_secs() / 0.45).max(0.0);
        for child in children {
            if let Ok(mut feed) = icons.get_mut(*child) {
                let [.., over, _] = feed.0;
                let index = look.skill_index(&id);
                let now = Feed([1.0, index, wait, 1.0, cold, socket.flash, over, dim]);
                feed.set_if_neq(now);
            }
            if let Ok(mut shown) = locks.get_mut(*child) {
                shown.set_if_neq(if dim > 0.0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
            if let Ok((mut text, mut colour)) = words.get_mut(*child) {
                let say = seconds(left);
                if text.0 != say {
                    text.0 = say;
                }
                let want = if cold > 0.5 { COLD } else { BONE };
                if colour.0 != want {
                    colour.0 = want;
                }
            }
        }
    }
}

/// The picture of the first strike of a class.
pub fn basic_of(class: &Class) -> String {
    format!("{}_basic", format!("{:?}", class.id).to_lowercase())
}

/// Whole seconds, and tenths at the very end. While something is left it never says that
/// nothing is.
pub fn seconds(left: f32) -> String {
    let tenths = (left * 10.0).ceil();
    if tenths <= 0.0 {
        String::new()
    } else if tenths < 10.0 {
        format!("0.{tenths:.0}")
    } else {
        format!("{:.0}", left.ceil())
    }
}

fn flasks(
    look: Res<Look>,
    hero: Query<&Arsenal, With<Hero>>,
    mut vials: Query<(&Vial, &mut Feed)>,
) {
    let Ok(arsenal) = hero.single() else {
        return;
    };
    let (full, empty) = (look.index("vial_on"), look.index("vial_off"));
    for (vial, mut feed) in &mut vials {
        let on = arsenal.flasks >= vial.0 as f32 + 1.0;
        let mut now = *feed;
        now.0[1] = if on { full } else { empty };
        feed.set_if_neq(now);
    }
}

fn evasions(
    look: Res<Look>,
    hero: Query<&Arsenal, With<Hero>>,
    mut marks: Query<(&Mark, &mut Feed)>,
) {
    let Ok(arsenal) = hero.single() else {
        return;
    };
    let (full, empty) = (look.index("pip_on"), look.index("pip_off"));
    for (mark, mut feed) in &mut marks {
        let share = (arsenal.evades - mark.0 as f32).clamp(0.0, 1.0);
        let mut now = *feed;
        now.0[1] = if share >= 1.0 { full } else { empty };
        // What gathers again grows lighter.
        now.0[3] = if share >= 1.0 { 1.0 } else { 0.8 + share * 3.0 };
        feed.set_if_neq(now);
    }
}

fn learning(
    time: Res<Time<Real>>,
    hero: Query<&Growth, With<Hero>>,
    mut line: Query<(&mut Tide, &mut Feed), With<Learned>>,
    mut number: Query<&mut Text, With<LevelNumber>>,
) {
    let Ok(growth) = hero.single() else {
        return;
    };
    let share = if growth.level >= LAST_LEVEL {
        1.0
    } else {
        growth.xp / needed(growth.level)
    };
    for (mut tide, mut feed) in &mut line {
        tide.follow(share, time.delta_secs());
        *feed = tide.bar(0.0, 0.0, 10.0, 0.6);
    }
    for mut text in &mut number {
        let say = growth.level.to_string();
        if text.0 != say {
            text.0 = say;
        }
    }
}

/// While the spirit is gone, its bowl counts the seconds.
fn spirit(
    hero: Query<&Bond, With<Hero>>,
    bowls: Query<&Children, With<BowlOf>>,
    mut words: Query<&mut Text, With<Seconds>>,
) {
    let Ok(bond) = hero.single() else {
        return;
    };
    for children in &bowls {
        for child in children {
            if let Ok(mut text) = words.get_mut(*child) {
                let say = match bond.spirit {
                    Some(_) => String::new(),
                    None => seconds(bond.gone),
                };
                if text.0 != say {
                    text.0 = say;
                }
            }
        }
    }
}

/// The sign of a number of the sheet.
pub fn stat_sign(stat: Stat) -> &'static str {
    match stat {
        Stat::Might => "sword",
        Stat::Damage => "axe",
        Stat::Basic => "grip",
        Stat::Skill => "palm",
        Stat::Crit => "burst",
        Stat::CritSize => "cleft",
        Stat::Haste => "wing",
        Stat::Life => "heart",
        Stat::Bulk => "iron_bones",
        Stat::Armour => "soul_armour",
        Stat::Guard => "guard",
        Stat::LifeOnHit => "fang",
        Stat::LifeOnKill => "harvest",
        Stat::Cooling => "hourglass",
        Stat::Flow => "flow",
        Stat::Speed => "stride",
        Stat::Evade => "evade",
        Stat::Flask => "flask",
    }
}

/// Small round signs for what helps and what harms.
fn marks(
    mut commands: Commands,
    look: Res<Look>,
    hero: Query<Self_, With<Hero>>,
    mut rows: Query<(Entity, &mut Signs)>,
) {
    let Ok((_, vitals, _, _, boons, memory, _)) = hero.single() else {
        return;
    };
    for (row_, mut signs) in &mut rows {
        let mut now: Vec<(&'static str, Tip)> = Vec::new();
        if signs.harm {
            use crate::ui::tip::Harm;
            for (on, sign, harm) in [
                (vitals.burning(), "flame", Harm::Burning),
                (vitals.bleeding(), "blood", Harm::Bleeding),
                (vitals.chill > 0.0, "icicle", Harm::Chilled),
                (vitals.expose > 0.0, "cracked", Harm::Exposed),
            ] {
                if on {
                    now.push((sign, Tip::Harm(harm)));
                }
            }
        } else {
            for (stat, ..) in &boons.0 {
                now.push((stat_sign(*stat), Tip::Boon(*stat)));
            }
            if memory.feast().0 > 0 {
                now.push(("maw", Tip::Feast));
            }
        }
        now.truncate(4);
        let names: Vec<_> = now.iter().map(|(sign, _)| *sign).collect();
        if signs.known == names {
            continue;
        }
        let new: Vec<_> = names
            .iter()
            .filter(|name| !signs.known.contains(name))
            .copied()
            .collect();
        signs.known = names;
        let tint = if signs.harm {
            crate::ui::look::BLOOD
        } else {
            GOLD
        };
        commands.entity(row_).despawn_children().with_children(|r| {
            for (sign, tip) in now {
                let mut place = r.spawn((
                    Node {
                        width: Val::Px(40.0),
                        height: Val::Px(40.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::horizontal(Val::Px(1.0)),
                        ..row(0.0)
                    },
                    tip,
                ));
                place.with_children(|p| {
                    p.spawn(look.frame("round_s"));
                    p.spawn(look.sign(sign, 24.0, tint));
                });
                if new.contains(&sign) {
                    place.insert(Comes::from(0.0, 10.0).grown(1.5));
                }
            }
        });
    }
}

/// A key that does nothing says why.
fn refuse(
    mut commands: Commands,
    mut refused: MessageReader<Refused>,
    hero: Query<&Arsenal, With<Hero>>,
    sockets: Query<(Entity, &Socket)>,
    vials: Query<Entity, With<Vial>>,
    mut whispers: MessageWriter<Whisper>,
) {
    let Ok(arsenal) = hero.single() else {
        return;
    };
    for why in refused.read() {
        whispers.write(Whisper::why(*why, arsenal.class));
        let Some(slot) = why.slot() else {
            for vial in &vials {
                commands.entity(vial).try_insert(Shakes(0.0));
            }
            continue;
        };
        for (entity, socket) in &sockets {
            if socket.slot == Some(slot) {
                commands.entity(entity).try_insert(Shakes(0.0));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seconds_end_with_one_tenth() {
        let said = [12.3, 1.0, 0.93, 0.9, 0.31, 0.04, 0.0, -1.0].map(seconds);
        assert_eq!(said, ["13", "1", "1", "0.9", "0.4", "0.1", "", ""]);
    }
}
