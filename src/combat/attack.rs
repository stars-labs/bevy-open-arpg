//! Attacks as the data files describe them, and how they are carried out: the same for
//! the hero and for everyone they fight.

use super::blow::{Blow, Gift, Kind, Side, Vitals};
use super::shape::Shape;
use super::shot::Shot;
use super::zone::Zone;
use crate::actor::{Act, Body, Deed, Struck};
use crate::dice::Dice;
use crate::world::Ground;
use bevy::prelude::*;
use serde::{Deserialize, Deserializer};

/// A name from a data file. The files are read once and stay. (Spelled out as a
/// reference, serde would borrow it from the text of the file.)
pub type Word = &'static str;

pub fn name<'de, D: Deserializer<'de>>(from: D) -> Result<Word, D::Error> {
    String::deserialize(from).map(|name| &*name.leak())
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    /// The move of the library that shows it.
    #[serde(deserialize_with = "name")]
    pub clip: Word,
    /// Seconds until the blow falls.
    pub windup: f32,
    /// Seconds after it.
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
    /// The effect that shows it.
    #[serde(default, deserialize_with = "name")]
    pub look: Word,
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
    /// Only its effect counts: a shout, a ward, a call.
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
            Self::Nothing => f32::INFINITY,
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
}

impl Payload {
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
        }
    }
}

/// The attack a body is carrying out.
#[derive(Component, Debug, Default)]
pub struct Swing(Option<Active>);

#[derive(Debug)]
pub struct Active {
    pub attack: Attack,
    pub from: Vec2,
    pub aim: Vec2,
    pub way: Vec2,
    /// Whom the attacker keeps turning to until the blow is on its way.
    pub prey: Option<Entity>,
    /// Metres it is carried.
    carry: f32,
    /// Who has been cut on the way.
    cut: Vec<Entity>,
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
        from,
        aim,
        way,
        prey,
        carry,
        cut: Vec::new(),
        arrive: None,
    });
}

/// Turns and carries the attackers along while the weapon is raised.
pub fn carry(
    mut attackers: Query<(&Act, &mut Body, &mut Swing, &Transform)>,
    places: Query<&Transform>,
) {
    for (act, mut body, mut swing, place) in &mut attackers {
        let Some(active) = &mut swing.0 else { continue };
        if let Some(there) = active.arrive.take() {
            body.jump = Some(there);
        }
        let Some(deed) = act.deed() else {
            swing.0 = None;
            body.lift = 0.0;
            continue;
        };
        body.wish = Vec2::ZERO;
        if act.holding() {
            continue;
        }
        let at = place.translation.xz();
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
        if active.carry > 0.0 && deed.time >= begin && deed.time < deed.windup {
            body.wish = active.way * active.carry / window.max(1e-3);
            if leaping {
                let t = (deed.time - begin) / window;
                body.lift = 4.0 * t * (1.0 - t) * (0.5 + active.carry * 0.22);
            }
        } else {
            body.lift = 0.0;
        }
    }
}

pub type Targets<'w, 's> =
    Query<'w, 's, (Entity, &'static Vitals, &'static Body, &'static Transform)>;

/// Everyone of the other side whom an outline touches and no wall covers.
pub fn touched<'a>(
    targets: &'a Targets,
    ground: &'a Ground,
    side: Side,
    shape: Shape,
    from: Vec2,
    way: Vec2,
) -> impl Iterator<Item = (Entity, Vec2)> + 'a {
    targets
        .iter()
        .filter(move |(_, vitals, ..)| vitals.side != side && !vitals.dead)
        .map(|(entity, _, body, place)| (entity, place.translation.xz(), body.radius))
        .filter(move |(_, at, radius)| {
            shape.touches(from, way, *at, *radius) && ground.sees(from, *at)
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
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    mut attackers: Query<(&mut Swing, &Power, &Vitals, &Body, &Transform)>,
    targets: Targets,
) {
    for Struck(entity) in struck.read() {
        let Ok((mut swing, power, vitals, body, place)) = attackers.get_mut(*entity) else {
            continue;
        };
        let Some(active) = &mut swing.0 else { continue };
        let attack = &active.attack;
        let (at, way) = (place.translation.xz(), active.way);
        let desperate = if vitals.share() < 0.4 {
            1.0 + power.desperate
        } else {
            1.0
        };
        let load = Payload {
            by: *entity,
            side: vitals.side,
            from: at,
            power: *power,
            damage: attack.damage * power.strength * desperate,
            kind: attack.kind,
            push: attack.push,
            shake: attack.shake,
            gift: attack.gift,
            look: attack.look,
        };
        // Where a cast lands: no farther than it reaches, and not behind a wall.
        let within = |range: f32| {
            let goal = at + (active.aim - at).clamp_length_max(range);
            match ground.first_hit(at, goal, crate::world::TALL) {
                Some(wall) => at + (wall - at) * 0.94,
                None => goal,
            }
        };
        let mut aim = active.aim;
        match attack.what {
            What::Strike(shape) => {
                for (to, there) in touched(&targets, &ground, vitals.side, shape, at, way) {
                    let away = (there - at).normalize_or(way).lerp(way, 0.35);
                    blows.write(load.blow(to, there, away.normalize_or(way), &mut dice));
                }
            }
            What::Leap { radius, .. } => {
                aim = at;
                let ring = Shape::Ring { radius };
                for (to, there) in touched(&targets, &ground, vitals.side, ring, at, way) {
                    blows.write(load.blow(to, there, (there - at).normalize_or(way), &mut dice));
                }
            }
            What::Blink { range, radius } => {
                let ring = Shape::Ring { radius };
                for (to, there) in touched(&targets, &ground, vitals.side, ring, at, way) {
                    blows.write(load.blow(to, there, (there - at).normalize_or(way), &mut dice));
                }
                aim = ground.free_near(within(range), body.radius);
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
                    commands.spawn(Shot::new(load, volley, at, way, active.prey, body.radius));
                }
            }
            What::Blast(blast) => {
                aim = within(blast.range);
                for i in 0..blast.count {
                    let spot = if i == 0 && blast.count < 3 {
                        aim
                    } else {
                        aim + dice.spot(blast.scatter)
                    };
                    commands.spawn(Zone::new(load, blast, spot, i));
                }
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
        let load = Payload {
            by: entity,
            side: vitals.side,
            from: at,
            power: *power,
            damage: attack.damage * power.strength,
            kind: attack.kind,
            push: attack.push,
            shake: attack.shake,
            gift: attack.gift,
            look: attack.look,
        };
        let ahead = Shape::Lane {
            length: body.radius + 0.5,
            width,
        };
        for (to, there) in touched(&targets, &ground, vitals.side, ahead, at, way) {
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
