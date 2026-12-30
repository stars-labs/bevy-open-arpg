//! Enemies: who they are, where they wait, what they want, and how they end.

mod curse;
mod kind;
mod mind;
#[cfg(test)]
mod trials;

pub use curse::Curse;
pub use kind::{FoeKind, Made, Role, foe_kind, kinds};
pub use mind::{Alarm, Mind};

use crate::GameState;
use crate::actor::{Act, ActSet, Body, Looks, Marks, Posture};
use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::{Blow, BlowSet, Hurt, Kind, Power, Side, Swing, Vitals};
use crate::dice::Dice;
use crate::hero::{Growth, Hero};
use crate::lang::L;
use crate::quest::{Journey, Orders, Speech, meets, tale};
use crate::running;
use crate::world::{Ground, NEAR, Reached, Trail, WorldBuilt, outposts, place};
use bevy::prelude::*;
use kind::Turn;

#[derive(Component, Clone, Copy, Debug)]
pub struct Foe {
    pub id: &'static str,
    pub kind: &'static FoeKind,
    pub level: u32,
    pub rank: Rank,
    pub curses: [Option<Curse>; 2],
    /// Those with the same number fight together.
    pub pack: u32,
}

impl Foe {
    pub fn has(&self, curse: Curse) -> bool {
        self.curses.contains(&Some(curse))
    }

    /// Its name, with the words of its curses before it.
    pub fn name(&self) -> String {
        let mut name = String::new();
        for curse in self.curses.iter().flatten() {
            name.push_str(curse.word().get());
            name.push_str(L("", " ").get());
        }
        let joint = if name.is_empty() {
            ""
        } else {
            L("之", "").get()
        };
        format!("{name}{joint}{}", self.kind.name.get())
    }

    /// How fast it does everything.
    pub fn haste(&self) -> f32 {
        if self.has(Curse::Swift) { 1.3 } else { 1.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rank {
    #[default]
    Common,
    Champion,
    Elite,
    Boss,
}

/// An enemy has fallen.
#[derive(Message, Clone, Copy, Debug)]
pub struct Slain {
    pub body: Entity,
    pub foe: Foe,
    pub at: Vec3,
}

/// A big one calls for help.
#[derive(Message, Clone, Copy, Debug)]
pub struct Called {
    pub by: Entity,
    pub turn: &'static Turn,
    pub pack: u32,
    pub level: u32,
}

/// Came at somebody's call, and falls when the caller falls: nobody has to search for the last
/// of them behind a wall.
#[derive(Component, Clone, Copy, Debug)]
struct Minion(Entity);

/// Somebody has come out of the ground here; for pictures and sounds.
#[derive(Message, Clone, Copy, Debug)]
pub struct Emerged(pub Vec3);

/// Seconds a body lies before it falls to ashes, and how long that takes.
const LIE: f32 = 2.4;
const CRUMBLE: f32 = 1.5;

/// A body that is going to crumble; seconds since it fell.
#[derive(Component)]
pub struct Corpse(f32);

impl Corpse {
    /// One that goes sooner by some seconds.
    pub fn fresh(sooner: f32) -> Self {
        Self(sooner)
    }
}

pub struct FoePlugin;

impl Plugin for FoePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Slain>()
            .add_message::<Called>()
            .add_message::<Emerged>()
            .init_resource::<Packs>()
            .init_resource::<Alarm>()
            .add_systems(OnEnter(GameState::Playing), draw_up.after(WorldBuilt))
            .add_systems(
                Update,
                (
                    (
                        (muster, haunt),
                        mind::notice,
                        mind::take_turns,
                        mind::decide,
                        mind::turn_about,
                    )
                        .chain()
                        .before(ActSet),
                    (fall, let_go, curse::last_words, answer, crumble)
                        .chain()
                        .after(BlowSet),
                    (curse::work, mind::ring).after(BlowSet),
                )
                    .run_if(running),
            );
    }
}

/// The level from which on enemies have all their strength, and the shares of life and of
/// strength that those of the first level lack.
const GROWN: u32 = 4;
const TENDER: (f32, f32) = (0.38, 0.2);

/// How tough and how strong an enemy of a level is, compared with what `foes.ron` says.
pub fn growth(level: u32) -> (f32, f32) {
    let steps = level.saturating_sub(1) as f32;
    let young = GROWN.saturating_sub(level) as f32 / (GROWN - 1) as f32;
    (
        1.18f32.powf(steps) * (1.0 - TENDER.0 * young),
        1.12f32.powf(steps) * (1.0 - TENDER.1 * young),
    )
}

/// Where and as what an enemy comes into the world.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: Vec2,
    pub level: u32,
    pub pack: u32,
    pub facing: f32,
    /// A boss is one by its kind.
    pub rank: Rank,
}

/// The ground around a place from which some come out together.
pub struct Around<'a> {
    pub ground: &'a Ground,
    pub trail: &'a Trail,
    /// How far from the middle.
    pub reach: f32,
    /// At whose call.
    pub by: Option<Entity>,
}

impl Around<'_> {
    /// A spot for each of so many: in a direction of its own, where feet lead to the hero.
    pub fn spots(&self, dice: &mut Dice, middle: Vec2, count: usize) -> Vec<Vec2> {
        let begin = dice.between(0.0, std::f32::consts::TAU);
        let spot = |i: usize| {
            let angle = begin + i as f32 / count as f32 * std::f32::consts::TAU;
            let at = middle + Vec2::from_angle(angle) * self.reach;
            self.trail.free_near(self.ground, at, 0.5)
        };
        (0..count).map(spot).collect()
    }

    /// Everybody comes out at a spot of their own. The place says where the middle is and how
    /// strong they are.
    pub fn emerge(
        &self,
        commands: &mut Commands,
        dice: &mut Dice,
        who: &[String],
        place: Place,
        emerged: &mut MessageWriter<Emerged>,
    ) {
        let spots = self.spots(dice, place.at, who.len());
        self.come_out(commands, dice, who, &spots, place, emerged);
    }

    /// The same at spots that have been chosen before.
    pub fn come_out(
        &self,
        commands: &mut Commands,
        dice: &mut Dice,
        who: &[String],
        spots: &[Vec2],
        place: Place,
        emerged: &mut MessageWriter<Emerged>,
    ) {
        for (id, at) in who.iter().zip(spots.iter().copied()) {
            let inwards = place.at - at;
            let own = Place {
                at,
                facing: inwards.x.atan2(inwards.y),
                ..place
            };
            let one = spawn(commands, dice, self.ground, id, own);
            let mind = Mind::called(foe_kind(id).1, at, dice);
            commands.entity(one).insert(mind);
            if let Some(by) = self.by {
                commands.entity(one).insert(Minion(by));
            }
            emerged.write(Emerged(self.ground.place(at)));
        }
    }
}

/// How much tougher and stronger a rank is, and how much bigger.
fn stature(rank: Rank) -> (f32, f32, f32) {
    match rank {
        Rank::Common | Rank::Boss => (1.0, 1.0, 1.0),
        Rank::Champion => (5.8, 1.15, 1.08),
        Rank::Elite => (3.3, 1.25, 1.18),
    }
}

/// Puts an enemy into the world.
pub fn spawn(
    commands: &mut Commands,
    dice: &mut Dice,
    ground: &Ground,
    id: &str,
    place: Place,
) -> Entity {
    let (id, kind) = foe_kind(id);
    let Place {
        at,
        level,
        pack,
        facing,
        rank,
    } = place;
    let rank = if kind.role == Role::Boss {
        Rank::Boss
    } else {
        rank
    };
    let (tougher, stronger) = growth(level);
    let (tall, strong, big) = stature(rank);
    let mut body = Body::new(kind.radius * big, kind.weight * big);
    body.facing = facing;
    body.look = facing;
    body.turning = if kind.role == Role::Boss { 5.0 } else { 8.0 };
    let mut vitals = Vitals::new(Side::Foe, kind.life * tougher * tall, kind.poise * tall);
    vitals.armour = kind.armour;
    let mut looks = Looks::new(kind.figure);
    looks.size = big;
    looks.right = kind.right;
    looks.left = kind.left;
    let mut act = Act::default();
    act.posture = kind.rest.map(|clip| Posture { clip, still: None });
    let curses = Curse::draw(dice, rank);
    commands
        .spawn((
            Foe {
                id,
                kind,
                level,
                rank,
                curses,
                pack,
            },
            curse::Bearing::default(),
            Mind::new(kind, at, dice),
            Name::new(id),
            body,
            vitals,
            Power::plain(kind.strength * stronger * strong),
            Swing::default(),
            act,
            looks,
            Marks::default(),
            Transform::from_translation(ground.place(at)),
            Visibility::default(),
            DespawnOnExit(GameState::Playing),
        ))
        .id()
}

/// The groups of the chapter that have not been met yet.
#[derive(Resource, Default)]
pub struct Packs {
    waiting: Vec<(u32, crate::world::Pack)>,
}

impl Packs {
    #[cfg(any(test, feature = "harness"))]
    pub fn dismiss(&mut self) {
        self.waiting.clear();
    }

    /// Whether a group has come into the world already.
    pub fn has_come(&self, number: u32) -> bool {
        self.waiting.iter().all(|(own, _)| *own != number)
    }
}

/// The number of a group of the map in the packs of its foes.
pub fn number_of(chapter: ChapterId, pack: &str) -> u32 {
    let packs = &place(chapter).packs;
    let index = packs.iter().position(|own| own.name() == pack);
    index.unwrap_or_else(|| panic!("no pack is called {pack}")) as u32 + 1
}

/// Those who have been beaten do not come again.
fn draw_up(chapter: Res<ActiveChapter>, journey: Res<Journey>, mut packs: ResMut<Packs>) {
    packs.waiting = (1..)
        .zip(place(chapter.0).packs.iter().cloned())
        .filter(|(_, pack)| !journey.has_cleared(pack.name()))
        .collect();
}

/// A group stands in its place once the hero comes near.
fn muster(
    mut commands: Commands,
    mut packs: ResMut<Packs>,
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    chapter: Res<ActiveChapter>,
    hero: Query<(&Transform, &Growth), With<Hero>>,
) {
    let Ok((hero, growth)) = hero.single() else {
        return;
    };
    let there = hero.translation.xz();
    packs.waiting.retain(|(number, pack)| {
        let middle = pack.at();
        if middle.distance(there) > NEAR || !ground.there(middle) {
            return true;
        }
        let group = Group {
            members: pack.members(),
            middle,
            spread: pack.spread(),
            orders: tale(chapter.0).orders(pack.name()).expect("known"),
            number: *number,
        };
        group.stand(&mut commands, &mut dice, &ground, growth.level);
        false
    });
}

/// Those who haunt the places of the wilderness.
fn haunt(
    mut commands: Commands,
    mut reached: MessageReader<Reached>,
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    chapter: Res<ActiveChapter>,
    journey: Res<Journey>,
    hero: Query<&Growth, With<Hero>>,
) {
    let Ok(growth) = hero.single() else { return };
    for Reached(site) in reached.read() {
        let Some((members, spread)) = site.pack(chapter.0) else {
            continue;
        };
        let named = outposts(chapter.0).find(|own| own.site.square == site.square);
        let fallen = named.is_some_and(|own| journey.has_cleared(own.name));
        if fallen || journey.is_quiet(site.square) {
            continue;
        }
        let tale = tale(chapter.0);
        let luck = dice.roll();
        let group = Group {
            members,
            middle: site.at,
            spread,
            orders: named
                .and_then(|own| tale.orders(own.name))
                .unwrap_or(Orders {
                    level: tale.wilds,
                    champions: (luck < 0.45) as usize,
                    elite: luck > 0.85,
                    patient: false,
                }),
            number: number_in(site.square),
        };
        group.stand(&mut commands, &mut dice, &ground, growth.level);
    }
}

/// Packs of the wilderness are numbered from here, by the square of their place.
const WILD: u32 = 1000;
/// Squares of the wilderness that are told apart in each direction.
const ACROSS: i32 = 1024;
/// Those who belong to nobody.
const ALONE: u32 = u32::MAX;
/// How often a thief with full pockets keeps near a pack.
const THIEF: f32 = 0.09;

/// The number of those who are at home in a square of the wilderness.
pub fn number_in(square: IVec2) -> u32 {
    let own = (square + ACROSS / 2).rem_euclid(IVec2::splat(ACROSS));
    WILD + (own.y * ACROSS + own.x) as u32
}

/// The square of the wilderness in which a pack is at home.
pub fn square_of(pack: u32) -> Option<IVec2> {
    let own = pack.checked_sub(WILD).filter(|_| pack != ALONE)? as i32;
    Some(IVec2::new(own % ACROSS, own / ACROSS) - ACROSS / 2)
}

/// Some who stand together.
struct Group<'a> {
    /// The strongest leads and comes first.
    members: &'a [String],
    middle: Vec2,
    spread: f32,
    orders: Orders,
    number: u32,
}

impl Group<'_> {
    fn stand(&self, commands: &mut Commands, dice: &mut Dice, ground: &Ground, level: u32) {
        let level = meets(self.orders.level, level);
        // Everybody stands where feet lead to the middle, not in a nook nobody gets into.
        let stand = |spot: Vec2, radius: f32| {
            let middle = ground.free_near(self.middle, radius);
            let way = ground.path(middle, spot, radius);
            way.last().copied().unwrap_or(middle)
        };
        for (i, id) in self.members.iter().enumerate() {
            let angle = i as f32 * 2.4 + dice.between(-0.4, 0.4);
            let reach = self.spread * ((i as f32 + 0.35) / self.members.len() as f32).sqrt();
            let (_, kind) = foe_kind(id);
            let spot = self.middle + Vec2::from_angle(angle) * reach;
            let place = Place {
                at: stand(spot, kind.radius),
                level,
                pack: self.number,
                facing: dice.between(0.0, std::f32::consts::TAU),
                rank: match i {
                    0 if self.orders.elite => Rank::Elite,
                    i if i < self.orders.champions => Rank::Champion,
                    _ => Rank::Common,
                },
            };
            let one = spawn(commands, dice, ground, id, place);
            if self.orders.patient {
                commands.entity(one).insert(mind::Patient);
            }
        }
        if dice.chance(THIEF) {
            let way = Vec2::from_angle(dice.between(0.0, std::f32::consts::TAU));
            let place = Place {
                at: stand(self.middle + way * (self.spread + 1.5), 0.5),
                level,
                pack: ALONE,
                facing: dice.between(0.0, std::f32::consts::TAU),
                rank: Rank::Common,
            };
            spawn(commands, dice, ground, "imp", place);
        }
    }
}

fn fall(
    mut commands: Commands,
    mut hurts: MessageReader<Hurt>,
    mut slain: MessageWriter<Slain>,
    foes: Query<(&Foe, &Transform)>,
) {
    for hurt in hurts.read().filter(|hurt| hurt.killed) {
        if let Ok((foe, place)) = foes.get(hurt.to) {
            commands.entity(hurt.to).insert(Corpse(0.0));
            slain.write(Slain {
                body: hurt.to,
                foe: *foe,
                at: place.translation,
            });
        }
    }
}

fn let_go(
    mut slain: MessageReader<Slain>,
    mut blows: MessageWriter<Blow>,
    minions: Query<(Entity, &Minion, &Vitals)>,
) {
    for fallen in slain.read() {
        for (one, minion, vitals) in &minions {
            if minion.0 == fallen.body && !vitals.dead {
                blows.write(Blow {
                    by: None,
                    to: one,
                    damage: (vitals.life + vitals.barrier) * 4.0,
                    kind: Kind::Bone,
                    crit: false,
                    push: Vec2::ZERO,
                    shake: 0.0,
                    gift: default(),
                    source: default(),
                });
            }
        }
    }
}

/// A big one is heard over everybody else, and those it calls come from the edge of the fight.
fn answer(
    mut commands: Commands,
    mut called: MessageReader<Called>,
    mut dice: ResMut<Dice>,
    mut speech: ResMut<Speech>,
    ground: Res<Ground>,
    trail: Res<Trail>,
    mut emerged: MessageWriter<Emerged>,
    callers: Query<(&Foe, &Transform)>,
) {
    for call in called.read() {
        let Ok((caller, place)) = callers.get(call.by) else {
            continue;
        };
        speech.hush();
        speech.say(caller.id, &call.turn.shout);
        let place = Place {
            at: place.translation.xz(),
            level: call.level,
            pack: call.pack,
            facing: 0.0,
            rank: Rank::Common,
        };
        let around = Around {
            ground: &ground,
            trail: &trail,
            reach: 6.5,
            by: Some(call.by),
        };
        around.emerge(
            &mut commands,
            &mut dice,
            &call.turn.call,
            place,
            &mut emerged,
        );
    }
}

fn crumble(
    mut commands: Commands,
    time: Res<Time>,
    mut corpses: Query<(Entity, &mut Corpse, &mut Marks)>,
) {
    for (entity, mut corpse, mut marks) in &mut corpses {
        corpse.0 += time.delta_secs();
        marks.ash = ((corpse.0 - LIE) / CRUMBLE).clamp(0.0, 1.0);
        if corpse.0 > LIE + CRUMBLE {
            commands.entity(entity).despawn();
        }
    }
}
