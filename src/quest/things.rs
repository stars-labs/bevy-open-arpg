//! What can be used: people, wells, shrines, seals, chests, doors and ways.

use super::Journey;
use super::folk::person;
use super::speech::Speech;
use super::tale::{Gift, Placing, Thing, meets, tale};
use crate::actor::{Act, Body, Deed, Looks, Marks};
use crate::chapter::ActiveChapter;
use crate::combat::Vitals;
use crate::dice::Dice;
use crate::door::Bound;
use crate::foe::{self, Emerged, Rank};
use crate::hero::{Arsenal, Boons, FLASKS, Growth, Hero, Route, Stat, Taught};
use crate::input::Intent;
use crate::lang::{Both, L};
use crate::loot::{Find, Gear, Item, Luck, Rarity, toss};
use crate::record::{Record, WriteDown};
use crate::wish::set_out_for;
use crate::world::{Ground, Reached, Trail, place};
use crate::{GameState, Page};
use bevy::prelude::*;

/// Seconds until the sealed door has rolled far enough to let somebody through, and
/// where it stands then: its middle beside the gate, and half its size.
const OPENS: f32 = 3.3;
const ASIDE: (Vec3, Vec3) = (Vec3::new(-8.2, 0.0, -1.0), Vec3::new(3.6, 0.0, 0.5));
/// Seconds a shrine's gift lasts, and until a well is full again.
const BOON: f32 = 60.0;
const REFILL: f32 = 45.0;
/// Seconds since something was used on an earlier day.
const LONG_AGO: f32 = 1e3;

#[derive(Component, Debug)]
pub struct Usable {
    pub placing: &'static Placing,
    /// The square of the wilderness it stands in, if it is no part of the story.
    square: Option<IVec2>,
    /// Seconds since it was used; none while it waits for somebody.
    pub used: Option<f32>,
    /// The ground under it was not built yet when it was put there.
    floats: bool,
}

/// What stands in the way of using something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    /// Those who guard it still stand.
    Guarded,
    /// Seals that are missing.
    Sealed(usize),
    /// Something else comes first; the words say what.
    Lacks(&'static Both),
    /// Has given what it had.
    Spent,
}

/// The thing the hero could use now.
#[derive(Resource, Default, Debug)]
pub struct Near {
    pub thing: Option<Entity>,
    pub name: String,
    pub verb: Option<L>,
    pub bar: Option<Bar>,
}

/// Something has been used; for pictures and sounds.
#[derive(Message, Clone, Debug)]
pub struct Used {
    pub thing: &'static Thing,
    pub at: Vec3,
    /// For the first time in this chapter.
    pub first: bool,
}

/// A boss has come: its name is shown.
#[derive(Message, Clone, Copy, Debug)]
pub struct Awakened(pub Entity);

impl Usable {
    pub fn bar(&self, journey: &Journey) -> Option<Bar> {
        let guard = match &self.placing.what {
            Thing::Seal { guard, .. } | Thing::Altar { guard, .. } => Some(guard),
            Thing::Chest { guard, .. } => guard.as_ref(),
            Thing::Way { after, .. } if !journey.has_slain(after) => return Some(Bar::Spent),
            _ => None,
        };
        if self.used.is_some() {
            return Some(Bar::Spent);
        }
        if let Thing::Gate { seals } | Thing::Altar { seals, .. } = &self.placing.what
            && journey.seals < *seals
        {
            return Some(Bar::Sealed(seals - journey.seals));
        }
        if let Thing::Altar {
            lacks: Some((first, words)),
            ..
        } = &self.placing.what
            && !first.iter().all(|at| journey.has_used(at))
        {
            return Some(Bar::Lacks(words));
        }
        match guard {
            Some(guard) if !journey.has_overcome(guard) => Some(Bar::Guarded),
            _ => None,
        }
    }
}

impl Gift {
    pub fn name(self) -> L {
        match self {
            Self::Might => L("怒火神龛", "Shrine of Wrath"),
            Self::Haste => L("疾行神龛", "Shrine of Haste"),
            Self::Ward => L("守望神龛", "Shrine of Warding"),
            Self::Plenty => L("丰饶神龛", "Shrine of Plenty"),
        }
    }

    pub fn gives(self) -> &'static [(Stat, f32)] {
        match self {
            Self::Might => &[(Stat::Damage, 0.35), (Stat::Crit, 0.10)],
            Self::Haste => &[(Stat::Speed, 0.20), (Stat::Haste, 0.20)],
            Self::Ward => &[(Stat::Guard, 0.25), (Stat::Bulk, 0.20)],
            Self::Plenty => &[(Stat::Flow, 0.60), (Stat::Cooling, 0.20)],
        }
    }
}

fn label(placing: &'static Placing, chapter: crate::chapter::ChapterId) -> (String, L) {
    if let Some((name, verb)) = &placing.called {
        return (name.get().to_string(), L(&verb.0, &verb.1));
    }
    let (name, verb) = match &placing.what {
        Thing::Folk(id) => {
            let person = person(id).expect("somebody of the camp");
            let verb = if person.trades {
                L("交易", "Trade")
            } else {
                L("交谈", "Talk")
            };
            return (person.name.get().to_string(), verb);
        }
        Thing::Page(number) => {
            let page = &tale(chapter).pages[*number];
            return (page.name.get().to_string(), L("阅读", "Read"));
        }
        Thing::Well => (L("不涸之井", "The Unfailing Well"), L("汲饮", "Drink")),
        Thing::Shrine(gift) => (gift.name(), L("祈祷", "Pray")),
        Thing::Seal { .. } => (L("失窃的封印", "Stolen Seal"), L("取回", "Recover")),
        Thing::Chest { .. } => (L("圣匣宝箱", "Reliquary Chest"), L("打开", "Open")),
        Thing::Gate { .. } => (L("封印圆门", "The Sealed Door"), L("开启", "Open")),
        Thing::Altar { .. } => (L("余烬祭坛", "Ember Altar"), L("熄灭", "Extinguish")),
        Thing::Rift { .. } => (L("余烬裂隙", "Ember Rift"), L("撕开", "Tear open")),
        Thing::Font { .. } => (L("灵魂之泉", "The Soul Font"), L("熄灭", "Extinguish")),
        Thing::Way { .. } => (L("空寂之路", "The Hollow Road"), L("启程", "Set out")),
    };
    (name.get().to_string(), verb)
}

/// Puts everything in its place when a chapter begins.
pub fn set_out(
    mut commands: Commands,
    chapter: Res<ActiveChapter>,
    journey: Res<Journey>,
    mut ground: ResMut<Ground>,
) {
    let map = place(chapter.0);
    for placing in &tale(chapter.0).things {
        let (at, turn) = placing.spot(map);
        let lasts = !matches!(placing.what, Thing::Well | Thing::Folk(_));
        let used = lasts && journey.has_used(placing.at);
        let mut thing = commands.spawn((
            Usable {
                placing,
                square: None,
                used: used.then_some(LONG_AGO),
                floats: true,
            },
            Name::new(placing.at),
            Transform::from_translation(ground.place(at)).with_rotation(turn),
            Visibility::default(),
            DespawnOnExit(GameState::Playing),
        ));
        match &placing.what {
            Thing::Folk(id) => {
                let person = person(id).expect("somebody of the camp");
                let ahead = (turn * Vec3::Z).xz();
                let mut body = Body::new(0.42, 900.0);
                body.facing = ahead.x.atan2(ahead.y);
                body.look = body.facing;
                let free = journey.has_used(id);
                let pose = person.bound.filter(|_| !free).unwrap_or(person.idle);
                thing.insert((
                    body,
                    Act::standing(pose),
                    Looks::new(person.figure),
                    Marks::default(),
                    Transform::from_translation(ground.place(at)),
                ));
            }
            Thing::Gate { .. } if used => stand_aside(&mut ground, at, turn),
            Thing::Gate { .. } => {
                let half = (turn * Vec3::new(4.4, 0.0, 0.5)).xz().abs();
                ground.close(placing.at, at - half, at + half);
            }
            _ => {}
        }
    }
}

/// What stands open to everybody out in the wilderness.
static STRAY: Placing = Placing {
    at: "wild",
    side: (0.0, 0.0),
    called: None,
    reach: None,
    what: Thing::Chest {
        guard: None,
        best: Rarity::Magic,
    },
};

/// Some places of the wilderness hold a chest.
pub fn hide_chests(
    mut commands: Commands,
    ground: Res<Ground>,
    journey: Res<Journey>,
    mut reached: MessageReader<Reached>,
) {
    for Reached(site) in reached.read() {
        let Some((at, turn)) = site.chest() else {
            continue;
        };
        let empty = journey.emptied.contains(&site.square);
        commands.spawn((
            Usable {
                placing: &STRAY,
                square: Some(site.square),
                used: empty.then_some(LONG_AGO),
                floats: true,
            },
            Name::new(STRAY.at),
            Transform::from_translation(ground.place(at)).with_rotation(turn),
            Visibility::default(),
            DespawnOnExit(GameState::Playing),
        ));
    }
}

/// The open door blocks the place it has rolled to.
fn stand_aside(ground: &mut Ground, at: Vec2, turn: Quat) {
    let (middle, half) = ASIDE;
    let (middle, half) = (at + (turn * middle).xz(), (turn * half).xz().abs());
    ground.close("the open door", middle - half, middle + half);
}

/// Finds what the hero could use, and tells its name.
pub fn look_around(
    chapter: Res<ActiveChapter>,
    journey: Res<Journey>,
    mut near: ResMut<Near>,
    hero: Query<(&Transform, &Vitals), With<Hero>>,
    things: Query<(Entity, &Usable, &Transform), Without<Hero>>,
) {
    let Ok((hero, vitals)) = hero.single() else {
        return;
    };
    let at = hero.translation.xz();
    let best = things
        .iter()
        .filter(|(_, thing, _)| {
            // What is used up says nothing any more.
            !vitals.dead && thing.bar(&journey) != Some(Bar::Spent)
        })
        .map(|(entity, thing, there)| (there.translation.xz().distance(at), entity, thing))
        .filter(|(gap, _, thing)| *gap < thing.placing.reach())
        // What can be used goes before what is still barred: a font before the seal in it.
        .min_by(|a, b| {
            let barred = |thing: &Usable| thing.bar(&journey).is_some();
            barred(a.2).cmp(&barred(b.2)).then(a.0.total_cmp(&b.0))
        });
    let now = best.map(|(_, entity, _)| entity);
    let bar = best.and_then(|(_, _, thing)| thing.bar(&journey));
    if near.thing == now && near.bar == bar {
        return;
    }
    *near = match best {
        None => Near::default(),
        Some((_, entity, thing)) => {
            let (name, verb) = label(thing.placing, chapter.0);
            Near {
                thing: Some(entity),
                name,
                verb: Some(verb),
                bar,
            }
        }
    };
}

type Pilgrim<'a> = (
    &'a mut Act,
    &'a mut Body,
    &'a mut Vitals,
    &'a mut Arsenal,
    &'a mut Boons,
    &'a Growth,
    &'a Transform,
    &'a mut Route,
    &'a Gear,
);

/// Everything that using something can change.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Hands<'w, 's> {
    commands: Commands<'w, 's>,
    dice: ResMut<'w, Dice>,
    luck: ResMut<'w, Luck>,
    ground: ResMut<'w, Ground>,
    trail: Res<'w, Trail>,
    record: ResMut<'w, Record>,
    page: ResMut<'w, NextState<Page>>,
    state: ResMut<'w, NextState<GameState>>,
    bound: ResMut<'w, Bound>,
    write: MessageWriter<'w, WriteDown>,
    used: MessageWriter<'w, Used>,
    taught: MessageWriter<'w, Taught>,
}

pub fn make_use(
    intent: Res<Intent>,
    near: Res<Near>,
    chapter: Res<ActiveChapter>,
    mut journey: ResMut<Journey>,
    mut speech: ResMut<Speech>,
    mut world: Hands,
    mut hero: Query<Pilgrim, With<Hero>>,
    mut things: Query<
        (
            Entity,
            &mut Usable,
            &Transform,
            Option<(&mut Body, &mut Act)>,
        ),
        Without<Hero>,
    >,
) {
    // What the player pointed at goes before what happens to be nearer.
    let visited = hero.single_mut().ok().and_then(|mut hero| hero.7.arrive());
    let Some(entity) = visited.or(near.thing.filter(|_| intent.interact)) else {
        return;
    };
    let Ok((entity, mut thing, stand, folk)) = things.get_mut(entity) else {
        return;
    };
    if thing.bar(&journey).is_some() {
        return;
    }
    let Ok((mut act, mut body, mut vitals, mut arsenal, mut boons, growth, hero, _, gear)) =
        hero.single_mut()
    else {
        return;
    };
    if act.fall.is_some() {
        return;
    }
    let way = (stand.translation - hero.translation).xz();
    body.look_along(way);
    let at = stand.translation;
    let placing = thing.placing;
    let what = &placing.what;
    act.begin(if matches!(what, Thing::Chest { .. }) {
        Deed::new("open", 0.0, 0.70)
    } else {
        Deed::new("interact", 0.22, 0.30)
    });
    let class = arsenal.class.id;
    let level = growth.level;
    let first = !journey.has_used(placing.at);
    match what {
        Thing::Folk(id) => {
            let person = person(id).expect("somebody of the camp");
            if let Some((mut folk, mut own)) = folk {
                folk.look_along(-way);
                own.stand(person.idle);
            }
            if journey.wants_to_talk(tale(chapter.0), id) {
                journey.note_use(id);
            } else if speech.current().is_none() {
                let line = &person.greets[world.dice.below(person.greets.len())];
                speech.say(id, line);
            }
            if person.trades {
                world.page.set(Page::Trade);
            }
        }
        Thing::Well => {
            vitals.life = vitals.most;
            vitals.cleanse();
            arsenal.flasks = FLASKS;
            journey.settle(placing.at);
            journey.note_use(placing.at);
            thing.used = Some(0.0);
            world.write.write(WriteDown);
        }
        Thing::Shrine(gift) => {
            boons
                .0
                .retain(|(stat, ..)| gift.gives().iter().all(|(own, _)| own != stat));
            let gives = gift.gives().iter();
            boons
                .0
                .extend(gives.map(|(stat, value)| (*stat, *value, BOON)));
            thing.used = Some(0.0);
            journey.note_use(placing.at);
        }
        Thing::Page(number) => {
            let page = &tale(chapter.0).pages[*number];
            speech.read(page);
            let mark = (chapter.0, *number);
            if !world.record.pages.contains(&mark) {
                world.record.pages.push(mark);
            }
            world.taught.write(Taught(20.0 * level as f32));
            thing.used = Some(0.0);
            journey.note_use(placing.at);
        }
        Thing::Seal { rouses, .. } => {
            if !rouses.is_empty() {
                let around = foe::Around {
                    ground: &world.ground,
                    trail: &world.trail,
                    reach: 5.0,
                    by: None,
                };
                let spots = around.spots(&mut world.dice, at.xz(), rouses.len());
                world.commands.spawn((
                    Roused {
                        who: rouses,
                        spots,
                        left: STIR,
                        level,
                    },
                    Transform::from_translation(at),
                    DespawnOnExit(GameState::Playing),
                ));
            }
            journey.seals += 1;
            journey.settle(placing.at);
            thing.used = Some(0.0);
            journey.note_use(placing.at);
            world.write.write(WriteDown);
        }
        Thing::Chest { best, .. } => {
            let chest = Hoard {
                at: at + Vec3::Y * 0.4,
                level,
                best: *best,
                things: 1,
            };
            chest.spill(&mut world, class);
            thing.used = Some(0.0);
            match thing.square {
                Some(square) => journey.emptied.push(square),
                None => journey.note_use(placing.at),
            }
        }
        Thing::Gate { .. } => {
            journey.settle(placing.at);
            thing.used = Some(0.0);
            journey.note_use(placing.at);
        }
        Thing::Altar {
            boss,
            stands,
            level: range,
            ..
        } => {
            let at = place(chapter.0).anchor(stands).at();
            let toward = (hero.translation.xz() - at).normalize_or(Vec2::Y);
            world.commands.spawn((
                Waking {
                    boss,
                    left: RISE,
                    level: meets(*range, level),
                    facing: toward.x.atan2(toward.y),
                },
                Transform::from_translation(world.ground.place(at)),
                DespawnOnExit(GameState::Playing),
            ));
            thing.used = Some(0.0);
            journey.note_use(placing.at);
        }
        Thing::Rift { call } | Thing::Font { call } => {
            let hurries = matches!(what, Thing::Rift { .. });
            world
                .commands
                .entity(entity)
                .insert(super::rift::Torn::new(call, level, hurries));
            thing.used = Some(0.0);
            journey.note_use(placing.at);
        }
        Thing::Way { to, .. } => {
            let luck = *world.luck;
            world.record.take_down(growth, gear, &arsenal, luck);
            set_out_for(*to, &mut world.record, &mut world.bound, &mut world.state);
        }
    }
    world.used.write(Used {
        thing: what,
        at,
        first,
    });
}

/// What a chest or a won trial gives.
pub struct Hoard {
    pub at: Vec3,
    pub level: u32,
    /// The first thing is at least this good.
    pub best: Rarity,
    pub things: usize,
}

impl Hoard {
    fn spill(self, world: &mut Hands, class: crate::hero::ClassId) {
        let (dice, luck) = (&mut *world.dice, &mut *world.luck);
        self.throw(&mut world.commands, dice, luck, &world.ground, class);
    }

    pub fn throw(
        self,
        commands: &mut Commands,
        dice: &mut Dice,
        luck: &mut Luck,
        ground: &Ground,
        class: crate::hero::ClassId,
    ) {
        let rich = 1.13f32.powf(self.level as f32 - 1.0);
        let mut finds: Vec<Find> = (0..6)
            .map(|_| Find::Gold((dice.between(6.0, 14.0) * rich) as u32))
            .collect();
        for i in 0..self.things {
            let rank = if i == 0 { Rank::Elite } else { Rank::Champion };
            let mut rarity = luck.rarity(dice, self.level, rank);
            if i == 0 {
                rarity = rarity.max(self.best);
            }
            finds.push(Find::Item(Item::make(dice, class, self.level, rarity)));
        }
        for find in finds {
            toss(commands, dice, ground, find, self.at, 2.6);
        }
    }
}

/// Some who are about to come out of the ground.
#[derive(Component)]
pub struct Roused {
    who: &'static [String],
    /// Where each of them comes out; the ground breaks open there before.
    pub spots: Vec<Vec2>,
    left: f32,
    level: u32,
}

impl Roused {
    /// How near their moment is, 0 to 1.
    pub fn nearing(&self) -> f32 {
        1.0 - self.left / STIR
    }
}

/// Seconds from the taking of a seal to those it rouses: the dark comes first, then the ground
/// breaks, and there is time to step out from between the places.
const STIR: f32 = 2.6;
/// They fight together.
pub(super) const ROUSED_PACK: u32 = super::BOSS_PACK + 2;

pub fn rouse(
    mut commands: Commands,
    time: Res<Time>,
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    trail: Res<Trail>,
    mut emerged: MessageWriter<Emerged>,
    mut roused: Query<(Entity, &mut Roused, &Transform)>,
) {
    for (entity, mut roused, place) in &mut roused {
        roused.left -= time.delta_secs();
        if roused.left > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let place = foe::Place {
            at: place.translation.xz(),
            level: roused.level,
            pack: ROUSED_PACK,
            facing: 0.0,
            rank: Rank::Common,
        };
        let around = foe::Around {
            ground: &ground,
            trail: &trail,
            reach: 0.0,
            by: None,
        };
        let (who, spots) = (roused.who, &roused.spots);
        around.come_out(&mut commands, &mut dice, who, spots, place, &mut emerged);
    }
}

/// A boss that is about to rise.
#[derive(Component)]
pub struct Waking {
    boss: &'static str,
    left: f32,
    level: u32,
    facing: f32,
}

/// Seconds from the altar's going out to the boss.
const RISE: f32 = 1.7;

impl Waking {
    /// How near the moment is, 0 to 1.
    pub fn nearing(&self) -> f32 {
        1.0 - (self.left / RISE).clamp(0.0, 1.0)
    }
}

pub fn wake(
    mut commands: Commands,
    time: Res<Time>,
    mut dice: ResMut<Dice>,
    ground: Res<Ground>,
    mut awakened: MessageWriter<Awakened>,
    mut waking: Query<(Entity, &mut Waking, &Transform)>,
) {
    for (entity, mut waking, place) in &mut waking {
        waking.left -= time.delta_secs();
        if waking.left > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let place = foe::Place {
            at: place.translation.xz(),
            level: waking.level,
            pack: super::BOSS_PACK,
            facing: waking.facing,
            rank: Rank::Boss,
        };
        let boss = foe::spawn(&mut commands, &mut dice, &ground, waking.boss, place);
        awakened.write(Awakened(boss));
    }
}

/// Puts things onto the ground once it is there and lets time pass over what was used;
/// wells fill up again.
pub fn settle(
    time: Res<Time>,
    mut ground: ResMut<Ground>,
    mut things: Query<(&mut Usable, &mut Transform)>,
) {
    for (mut thing, mut place) in &mut things {
        let at = place.translation.xz();
        if thing.floats && ground.there(at) {
            place.translation.y = ground.height(at);
            thing.floats = false;
        }
        let name = thing.placing.at;
        let refills = matches!(thing.placing.what, Thing::Well);
        let opens = matches!(thing.placing.what, Thing::Gate { .. });
        let Some(used) = &mut thing.used else {
            continue;
        };
        let before = *used;
        *used += time.delta_secs();
        if opens && before < OPENS && *used >= OPENS {
            ground.open(name);
            stand_aside(&mut ground, at, place.rotation);
        }
        if refills && *used > REFILL {
            thing.used = None;
        }
    }
}
