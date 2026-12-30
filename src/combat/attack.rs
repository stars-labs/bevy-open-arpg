//! Attacks as the data files describe them, and how they are carried out: the same for
//! the hero and for everyone they fight.

use super::blow::{Blow, Gift, Kind, Side, Vitals};
use super::shape::Shape;
use super::shot::Shot;
use super::wave::{Warded, Wave};
use super::zone::Zone;
use crate::actor::{Act, Body, Deed, Struck};
use crate::dice::Dice;
use crate::world::{Ground, TALL, Trail};
use bevy::prelude::*;
use serde::{Deserialize, Deserializer};

/// A name from a data file. The files are read once and stay. (Spelled out as a
/// reference, serde would borrow it from the text of the file.)
pub type Word = &'static str;

pub fn name<'de, D: Deserializer<'de>>(from: D) -> Result<Word, D::Error> {
    String::deserialize(from).map(|name| &*name.leak())
}

/// A name that may be left out.
pub fn held<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Word>, D::Error> {
    name(from).map(Some)
}

/// What a blow comes from. Virtues answer to blows, but never to their own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    #[default]
    Basic,
    Skill,
    Virtue,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    /// The move of the library that shows it.
    #[serde(deserialize_with = "name")]
    pub clip: Word,
    /// Seconds until the blow falls.
    pub windup: f32,
    /// Seconds after the last blow.
    pub recovery: f32,
    /// Compared with the attacker's strength.
    #[serde(default = "one")]
    pub damage: f32,
    #[serde(default)]
    pub kind: Kind,
    pub what: What,
    /// Metres per second it throws an ordinary body.
    #[serde(default = "nudge")]
    pub push: f32,
    /// How hard it shakes.
    #[serde(default = "tremor")]
    pub shake: f32,
    #[serde(default)]
    pub gift: Gift,
    /// Metres the attacker goes along with the blow, and the seconds before it in which
    /// that happens.
    #[serde(default)]
    pub lunge: (f32, f32),
    /// Shows on the ground where it will hit.
    #[serde(default)]
    pub tell: bool,
    /// Further blows, and the seconds between them.
    #[serde(default)]
    pub again: (u32, f32),
    /// Seconds the ground it struck stays harmful.
    #[serde(default)]
    pub stay: f32,
    /// The effect that shows it.
    #[serde(default, deserialize_with = "name")]
    pub look: Word,
    #[serde(skip)]
    pub source: Source,
}

impl Attack {
    /// Seconds from its beginning until the body is free again.
    pub fn secs(&self) -> f32 {
        self.windup + self.again.0 as f32 * self.again.1 + self.recovery
    }
}

fn one() -> f32 {
    1.0
}

fn nudge() -> f32 {
    2.0
}

fn tremor() -> f32 {
    8.0
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub enum What {
    /// Hits everyone within the outline.
    Strike(Shape),
    /// Cuts everyone it passes while the body is carried forward.
    Rush {
        width: f32,
    },
    /// Jumps to the target and hits all around.
    Leap {
        range: f32,
        radius: f32,
    },
    /// Is gone, and stands at the target; hits all around the place it left.
    Blink {
        range: f32,
        radius: f32,
    },
    Shots(Volley),
    Blast(Blast),
    /// A ring runs outwards from the attacker and hits whom it passes.
    Wave {
        range: f32,
        /// Metres per second.
        speed: f32,
    },
    /// Everyone of the own side around gets a barrier: a share of the life of who gives it, so
    /// a great one is hardly helped by a small one.
    Ward {
        radius: f32,
        share: f32,
    },
    /// Only its effect counts: a shout, a call.
    Nothing,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Volley {
    /// Metres per second.
    pub speed: f32,
    pub range: f32,
    #[serde(default = "slim")]
    pub radius: f32,
    #[serde(default = "single")]
    pub count: u32,
    /// Degrees between the outermost ones.
    #[serde(default)]
    pub spread: f32,
    #[serde(default)]
    pub pierce: bool,
    /// Bursts this wide where it ends.
    #[serde(default)]
    pub burst: f32,
    /// Degrees a second it turns after its target.
    #[serde(default)]
    pub seek: f32,
}

fn slim() -> f32 {
    0.3
}

fn single() -> u32 {
    1
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blast {
    pub range: f32,
    pub radius: f32,
    /// Seconds between the marking and the blow.
    #[serde(default)]
    pub delay: f32,
    /// How many fall, how far around the target, and the seconds between them.
    #[serde(default = "single")]
    pub count: u32,
    #[serde(default)]
    pub scatter: f32,
    #[serde(default)]
    pub every: f32,
    /// Seconds the ground stays harmful; it hurts twice a second.
    #[serde(default)]
    pub stay: f32,
}

impl What {
    /// From how far away it can be used against a target.
    pub fn range(&self, lunge: f32) -> f32 {
        match self {
            Self::Strike(shape) => shape.reach() + lunge,
            Self::Rush { .. } => lunge,
            Self::Leap { range, .. } | Self::Blink { range, .. } => *range,
            Self::Shots(volley) => volley.range,
            Self::Blast(blast) => blast.range,
            Self::Wave { range, .. } => *range,
            Self::Ward { .. } | Self::Nothing => f32::INFINITY,
        }
    }
}

/// How strong someone is.
#[derive(Component, Clone, Copy, Debug)]
pub struct Power {
    /// Damage of an attack of size 1.
    pub strength: f32,
    /// Chance of a telling blow, and how many times harder it hits.
    pub crit: f32,
    pub crit_size: f32,
    /// More damage to targets at least six metres away, as a share.
    pub far: f32,
    /// More damage while the own life is low.
    pub desperate: f32,
}

impl Power {
    pub fn plain(strength: f32) -> Self {
        Self {
            strength,
            crit: 0.0,
            crit_size: 1.5,
            far: 0.0,
            desperate: 0.0,
        }
    }
}

/// What a blow, a shot or a blast carries from the one who sent it.
#[derive(Clone, Copy, Debug)]
pub struct Payload {
    pub by: Entity,
    pub side: Side,
    pub from: Vec2,
    pub power: Power,
    pub damage: f32,
    pub kind: Kind,
    pub push: f32,
    pub shake: f32,
    pub gift: Gift,
    pub look: &'static str,
    pub source: Source,
}

impl Payload {
    /// What an attack carries when its attacker stands there.
    fn new(by: Entity, attack: &Attack, power: &Power, vitals: &Vitals, from: Vec2) -> Self {
        let desperate = if vitals.share() < 0.4 {
            1.0 + power.desperate
        } else {
            1.0
        };
        Self {
            by,
            side: vitals.side,
            from,
            power: *power,
            damage: attack.damage * power.strength * desperate,
            kind: attack.kind,
            push: attack.push,
            shake: attack.shake,
            gift: attack.gift,
            look: attack.look,
            source: attack.source,
        }
    }

    /// The blow for someone at `at`, thrown along `way`.
    pub fn blow(&self, to: Entity, at: Vec2, way: Vec2, dice: &mut Dice) -> Blow {
        let power = &self.power;
        let crit = dice.chance(power.crit);
        let far = if self.from.distance(at) >= 6.0 {
            1.0 + power.far
        } else {
            1.0
        };
        let damage = self.damage * far * dice.between(0.93, 1.07);
        Blow {
            by: Some(self.by),
            to,
            damage: if crit {
                damage * power.crit_size
            } else {
                damage
            },
            kind: self.kind,
            crit,
            push: way * self.push,
            shake: self.shake * if crit { 1.5 } else { 1.0 },
            gift: self.gift,
            source: self.source,
        }
    }
}

/// The attack a body is carrying out.
#[derive(Component, Debug, Default)]
pub struct Swing(Option<Active>);

#[derive(Debug)]
pub struct Active {
    pub attack: Attack,
    /// The deed it belongs to; when another one begins, the attack is broken off.
    serial: u32,
    pub from: Vec2,
    pub aim: Vec2,
    pub way: Vec2,
    /// Whom the attacker keeps turning to until the blow is on its way.
    pub prey: Option<Entity>,
    /// Metres it is carried, and how far it would leap if everything were open.
    carry: f32,
    reach: f32,
    /// Who has been cut on the way, and where the ground was last set alight.
    cut: Vec<Entity>,
    trail: Option<Vec2>,
    /// Where a blink ends.
    arrive: Option<Vec2>,
}

impl Active {
    /// The outline that will be hit and the place it starts from, as long as the attacker
    /// stands where they began.
    pub fn outline(&self, radius: f32) -> Option<(Shape, Vec2)> {
        let end = self.from + self.way * self.carry;
        match self.attack.what {
            What::Strike(shape) => Some((shape, end)),
            What::Rush { width } => Some((
                Shape::Lane {
                    length: self.carry + radius + 0.5,
                    width,
                },
                self.from,
            )),
            What::Leap { radius, .. } => Some((Shape::Ring { radius }, end)),
            // It bursts where the attacker leaves.
            What::Blink { radius, .. } => Some((Shape::Ring { radius }, self.from)),
            // Where its ring begins.
            What::Wave { .. } => Some((Shape::Ring { radius: 1.6 }, end)),
            _ => None,
        }
    }
}

impl Swing {
    pub fn active(&self) -> Option<&Active> {
        self.0.as_ref()
    }
}

/// Raises the weapon. `pace` below 1 slows everything down.
pub fn start(
    attack: Attack,
    act: &mut Act,
    body: &mut Body,
    swing: &mut Swing,
    from: Vec2,
    aim: Vec2,
    prey: Option<Entity>,
    pace: f32,
) {
    let way = (aim - from).normalize_or(body.way());
    body.look_along(way);
    body.wish = Vec2::ZERO;
    let distance = from.distance(aim);
    let carry = match attack.what {
        // A step up to the target, never through it.
        What::Strike(shape) => (distance - shape.reach() * 0.62).clamp(0.0, attack.lunge.0),
        What::Leap { range, .. } => distance.min(range),
        _ => attack.lunge.0,
    };
    let deed = Deed {
        again: (attack.again.0, attack.again.1.max(0.05) / pace),
        ..Deed::new(attack.clip, attack.windup / pace, attack.recovery / pace)
    };
    act.begin(deed);
    swing.0 = Some(Active {
        attack,
        serial: act.serial(),
        from,
        aim,
        way,
        prey,
        carry,
        reach: carry,
        cut: Vec::new(),
        trail: None,
        arrive: None,
    });
}

/// A goal, or the spot before the wall that hides it.
fn in_sight(ground: &Ground, from: Vec2, goal: Vec2) -> Vec2 {
    let wall = ground.first_hit(from, goal, TALL);
    wall.map_or(goal, |wall| from.lerp(wall, 0.94))
}

/// Where somebody comes down who leaps towards a goal: as far as feet can stand and walk on
/// from there. Between stones that stand in a ring they would be shut in.
pub fn landing(ground: &Ground, trail: &Trail, from: Vec2, goal: Vec2, radius: f32) -> Vec2 {
    let goal = in_sight(ground, from, goal);
    let count = (from.distance(goal) / 0.2).ceil().max(1.0) as usize;
    let mut spots = (0..count).map(|i| goal.lerp(from, i as f32 / count as f32));
    let good = spots.find(|spot| ground.fits(*spot, radius) && trail.leads_to(ground, *spot));
    good.unwrap_or(from)
}

/// Turns and carries the attackers along while the weapon is raised.
pub fn carry(
    ground: Res<Ground>,
    trail: Res<Trail>,
    mut attackers: Query<(&Act, &mut Body, &mut Swing, &Transform)>,
    places: Query<&Transform>,
) {
    for (act, mut body, mut swing, place) in &mut attackers {
        let Some(active) = &mut swing.0 else { continue };
        if let Some(there) = active.arrive.take() {
            body.jump = Some(there);
        }
        let at = place.translation.xz();
        // Comes down where there is room, even if the leap is broken off over the stones.
        let come_down = |body: &mut Body, from: Vec2| {
            if body.lift > 0.0 {
                body.jump = Some(landing(&ground, &trail, from, at, body.radius));
                body.lift = 0.0;
            }
        };
        let own = act.serial() == active.serial;
        let Some(deed) = act.deed().filter(|_| own) else {
            come_down(&mut body, active.from);
            swing.0 = None;
            continue;
        };
        body.wish = Vec2::ZERO;
        if act.holding() {
            continue;
        }
        if deed.time < deed.windup * 0.55
            && let Some(prey) = active.prey
            && let Ok(prey) = places.get(prey)
        {
            active.aim = prey.translation.xz();
            active.way = (active.aim - at).normalize_or(active.way);
            body.look_along(active.way);
        }
        let leaping = matches!(active.attack.what, What::Leap { .. });
        let window = if leaping {
            deed.windup * 0.72
        } else {
            active.attack.lunge.1.min(deed.windup)
        };
        let begin = deed.windup - window;
        if leaping && deed.time < begin {
            let goal = at + active.way * active.reach;
            active.carry = landing(&ground, &trail, at, goal, body.radius).distance(at);
        }
        if active.carry != 0.0 && deed.time >= begin && deed.time < deed.windup {
            body.wish = active.way * active.carry / window.max(1e-3);
            if leaping {
                let t = (deed.time - begin) / window;
                body.lift = 4.0 * t * (1.0 - t) * (0.5 + active.carry * 0.22);
            }
        } else {
            come_down(&mut body, active.from);
        }
    }
}

pub type Targets<'w, 's> =
    Query<'w, 's, (Entity, &'static Vitals, &'static Body, &'static Transform)>;

/// Metres around the middle of a body in which its feet stand.
pub const FEET: f32 = 0.18;

/// Everyone of the other side whom an outline touches and no wall covers. From an outline of
/// an enemy that is `drawn` on the ground it is enough to have both feet out.
pub fn touched<'a>(
    targets: &'a Targets,
    ground: &'a Ground,
    side: Side,
    shape: Shape,
    from: Vec2,
    way: Vec2,
    drawn: bool,
) -> impl Iterator<Item = (Entity, Vec2)> + 'a {
    let most = if drawn && side == Side::Foe {
        FEET
    } else {
        f32::MAX
    };
    targets
        .iter()
        .filter(move |(_, vitals, ..)| vitals.side != side && !vitals.dead)
        .map(|(entity, _, body, place)| (entity, place.translation.xz(), body.radius))
        .filter(move |(_, at, radius)| {
            shape.touches(from, way, *at, radius.min(most)) && ground.sees(from, *at)
        })
        .map(|(entity, at, _)| (entity, at))
}

/// Attacks whose moment has come, for the effects that show them.
#[derive(Message, Clone, Copy, Debug)]
pub struct Performed {
    pub by: Entity,
    pub what: What,
    pub look: &'static str,
    pub from: Vec2,
    pub aim: Vec2,
    pub way: Vec2,
}

/// Lets the blows fall whose moment has come.
pub fn perform(
    mut commands: Commands,
    mut struck: MessageReader<Struck>,
    mut blows: MessageWriter<Blow>,
    mut performed: MessageWriter<Performed>,
    mut warded: MessageWriter<Warded>,
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    trail: Res<Trail>,
    mut attackers: Query<(&mut Swing, &Act, &Power, &Vitals, &Body, &Transform)>,
    targets: Targets,
) {
    for Struck(entity) in struck.read() {
        let Ok((mut swing, act, power, vitals, body, place)) = attackers.get_mut(*entity) else {
            continue;
        };
        let Some(active) = &mut swing.0 else { continue };
        let attack = &active.attack;
        let (at, way) = (place.translation.xz(), active.way);
        let load = Payload::new(*entity, attack, power, vitals, at);
        let within_reach =
            |shape: Shape| touched(&targets, &ground, vitals.side, shape, at, way, attack.tell);
        // Where a cast lands: no farther than it reaches.
        let within = |range: f32| at + (active.aim - at).clamp_length_max(range);
        let mut aim = active.aim;
        match attack.what {
            What::Strike(shape) => {
                for (to, there) in within_reach(shape) {
                    let away = (there - at).normalize_or(way).lerp(way, 0.35);
                    blows.write(load.blow(to, there, away.normalize_or(way), &mut dice));
                }
                if attack.stay > 0.0 && act.is_last_beat() {
                    let (spots, radius) = shape.cover(at, way);
                    for spot in spots {
                        commands.spawn(Zone::lingering(load, radius, attack.stay, spot));
                    }
                }
            }
            What::Leap { radius, .. } => {
                if attack.stay > 0.0 {
                    commands.spawn(Zone::lingering(load, radius, attack.stay, at));
                }
                aim = at;
                for (to, there) in within_reach(Shape::Ring { radius }) {
                    blows.write(load.blow(to, there, (there - at).normalize_or(way), &mut dice));
                }
            }
            What::Blink { range, radius } => {
                for (to, there) in within_reach(Shape::Ring { radius }) {
                    blows.write(load.blow(to, there, (there - at).normalize_or(way), &mut dice));
                }
                aim = landing(&ground, &trail, at, within(range), body.radius);
                active.arrive = Some(aim);
            }
            What::Shots(volley) => {
                for i in 0..volley.count {
                    let share = if volley.count > 1 {
                        i as f32 / (volley.count - 1) as f32 - 0.5
                    } else {
                        0.0
                    };
                    let way = Vec2::from_angle((volley.spread * share).to_radians()).rotate(way);
                    commands.spawn(Shot::bundle(
                        load,
                        volley,
                        at,
                        way,
                        active.prey,
                        body.radius,
                    ));
                }
            }
            What::Blast(mut blast) => {
                blast.stay = blast.stay.max(attack.stay);
                aim = in_sight(&ground, at, within(blast.range));
                for i in 0..blast.count {
                    let spot = if i == 0 && blast.count < 3 {
                        aim
                    } else {
                        aim + dice.spot(blast.scatter)
                    };
                    commands.spawn(Zone::bundle(load, blast, spot, i));
                }
            }
            What::Wave { range, speed } => {
                commands.spawn(Wave::bundle(load, range, speed, at));
            }
            What::Ward { radius, share } => {
                let friends = targets.iter().filter(|(to, own, _, place)| {
                    *to != *entity
                        && own.side == vitals.side
                        && place.translation.xz().distance(at) < radius
                });
                let points = vitals.most * share;
                warded.write_batch(friends.map(|(to, ..)| Warded { to, points }));
            }
            What::Rush { .. } | What::Nothing => {}
        }
        performed.write(Performed {
            by: *entity,
            what: attack.what,
            look: attack.look,
            from: at,
            aim,
            way,
        });
    }
}

/// A rush cuts everyone at the moment the attacker passes them.
pub fn cut_through(
    mut commands: Commands,
    mut blows: MessageWriter<Blow>,
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    mut attackers: Query<(Entity, &mut Swing, &Power, &Vitals, &Body, &Transform)>,
    targets: Targets,
) {
    for (entity, mut swing, power, vitals, body, place) in &mut attackers {
        let Some(active) = &mut swing.0 else { continue };
        let What::Rush { width } = active.attack.what else {
            continue;
        };
        if body.wish == Vec2::ZERO {
            continue;
        }
        let (at, way) = (place.translation.xz(), active.way);
        let attack = &active.attack;
        let load = Payload::new(entity, attack, power, vitals, at);
        let ahead = Shape::Lane {
            length: body.radius + 0.5,
            width,
        };
        let far = |last: Vec2| last.distance(at) > width * 0.6;
        if attack.stay > 0.0 && active.trail.is_none_or(far) {
            commands.spawn(Zone::lingering(load, width * 0.55, attack.stay, at));
            active.trail = Some(at);
        }
        for (to, there) in touched(
            &targets,
            &ground,
            vitals.side,
            ahead,
            at,
            way,
            active.attack.tell,
        ) {
            if active.cut.contains(&to) {
                continue;
            }
            active.cut.push(to);
            let aside = (there - at)
                .normalize_or(way)
                .lerp(way, 0.5)
                .normalize_or(way);
            blows.write(load.blow(to, there, aside, &mut dice));
        }
    }
}
