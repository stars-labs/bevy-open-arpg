//! Above the middle: the boss, the enemy that is meant, the rift's clock, and great news.

use crate::chapter::ActiveChapter;
use crate::combat::Vitals;
use crate::foe::{Alarm, Curse, Foe, Mind, Rank};
use crate::hero::{Focus, Risen, Skill};
use crate::lang::{L, Lang};
use crate::quest::{Advanced, Journey, Near, RiftNews, Speech, Thing, Torn, Used, Voice, tale};
use crate::ui::hud::bar::Tide;
use crate::ui::hud::map::{Atlas, name_of};
use crate::ui::hud::say::Whisper;
use crate::ui::hud::world::key_cap;
use crate::ui::hud::{Hud, Shown};
use crate::ui::look::{
    BLOOD, BONE, COLD, DIM, EMBER, Fill, Form, GOLD, Ink, Look, TEAL, around, column, haze, middle,
    row, spot,
};
use crate::ui::motion::{Comes, Goes, settle};
use crate::ui::paint::{Fade, Feed};
use crate::ui::parts::{Kit, gilded};
use crate::ui::tip::{Tip, slot_key, slot_name};
use crate::world::{ViewRig, place};
use bevy::prelude::*;
use std::collections::VecDeque;

pub fn plugin(app: &mut App) {
    app.init_resource::<Heralds>()
        .add_message::<News>()
        .add_systems(OnEnter(crate::GameState::Playing), set_out)
        .add_systems(
            Update,
            (
                listen.before(Shown),
                (bosses, aimed, rift)
                    .after(Shown)
                    .run_if(any_with_component::<Hud>),
                herald
                    .after(Shown)
                    .run_if(not(resource_exists::<crate::door::Curtain>)),
            )
                .run_if(in_state(crate::GameState::Playing)),
        );
}

/// The colour of a name.
pub fn colour_of(rank: Rank) -> Color {
    match rank {
        Rank::Common => BONE,
        Rank::Champion => COLD,
        Rank::Elite => GOLD,
        Rank::Boss => EMBER,
    }
}

fn colour_of_curse(curse: Curse) -> Color {
    let light = curse.light();
    let most = light.max_element();
    let soft = (light / most).lerp(Vec3::splat(0.9), 0.32);
    Color::srgb(soft.x, soft.y, soft.z)
}

// ---- the boss

/// The bar of a boss, and how long it stays after the end.
#[derive(Component)]
struct BossBar {
    of: Entity,
    stays: f32,
}

#[derive(Component)]
struct BossFill;

fn bosses(
    mut commands: Commands,
    time: Res<Time>,
    look: Res<Look>,
    form: Res<Form>,
    hud: Single<Entity, With<Hud>>,
    foes: Query<(Entity, &Foe, &Vitals, &Mind)>,
    mut bars: Query<(Entity, &mut BossBar), Without<Goes>>,
    mut fills: Query<(&mut Tide, &mut Feed), With<BossFill>>,
) {
    for (entity, mut bar) in &mut bars {
        let foe = foes.get(bar.of);
        let (share, barrier) = match &foe {
            Ok((_, _, vitals, _)) if !vitals.dead => (vitals.share(), vitals.barrier / vitals.most),
            _ => (0.0, 0.0),
        };
        for (mut tide, mut feed) in &mut fills {
            tide.follow(share.clamp(0.0, 1.0), time.delta_secs());
            *feed = tide.bar(barrier.clamp(0.0, 1.0), 0.0, 0.0, 0.92);
        }
        if share <= 0.0 {
            bar.stays -= time.delta_secs();
            if bar.stays <= 0.0 {
                commands
                    .entity(entity)
                    .try_remove::<Comes>()
                    .try_insert(Goes::to(0.0, -14.0).within(0.5));
            }
        }
    }
    if !bars.is_empty() {
        return;
    }
    let awake = foes
        .iter()
        .find(|(_, foe, vitals, mind)| foe.rank == Rank::Boss && !vitals.dead && mind.fights());
    let Some((boss, foe, ..)) = awake else {
        return;
    };
    let piece = look.known("boss");
    let fill = piece.spot("fill");
    let most = piece.size.x * if form.touch { 0.5 } else { 1.0 };
    let (left, wide) = form.above(most);
    let k = wide / piece.size.x;
    let size = piece.size * k;
    let name_size = if form.touch { 15.0 } else { 25.0 };
    let bar = commands
        .spawn((
            Name::new("Boss"),
            Node {
                align_items: AlignItems::Center,
                ..spot(
                    left,
                    if form.touch { 8.0 + form.sky() } else { 14.0 },
                    size.x,
                    size.y,
                )
            },
            BossBar {
                of: boss,
                stays: 1.6,
            },
            Comes::from(0.0, -30.0).within(0.4),
        ))
        .with_children(|b| {
            // Its channel is closed at the back: what fills it lies on it.
            b.spawn(look.scaled("boss", size / 2.0, k));
            b.spawn((
                spot(
                    (fill.x - fill.z) * k,
                    fill.y * k - 8.0 * k,
                    fill.z * 2.0 * k,
                    16.0 * k,
                ),
                look.gauge(Fill::Life),
                Feed::default(),
                Tide::default(),
                BossFill,
            ));
            for turn in &foe.kind.turns {
                let at = Vec2::new(fill.x - fill.z + fill.z * 2.0 * turn.below, fill.y) * k;
                b.spawn((
                    look.scaled("notch", at, k),
                    Tip::Words(L("它在此时变招", "Here it changes its ways"), None),
                ));
            }
            b.spawn(Node {
                justify_content: JustifyContent::Center,
                ..spot(-60.0, size.y - 10.0 * k, size.x + 120.0, name_size * 1.4)
            })
            .with_child((
                look.write(
                    Ink::title(name_size).of(GOLD).lit().one_line(),
                    foe.kind.name.get(),
                ),
                gilded(),
            ));
        })
        .id();
    commands.entity(*hud).add_child(bar);
}

// ---- the enemy that is meant

#[derive(Component)]
struct Aimed {
    of: Entity,
    idle: f32,
}

#[derive(Component)]
struct AimedFill;

/// Seconds the bar of an enemy stays after the player has turned away.
const LINGERS: f32 = 0.9;

/// How far everything at the upper edge makes room for what an open rift asks for.
fn room_for_rift(form: &Form, torn: &Query<&Torn>) -> f32 {
    match torn.is_empty() {
        true => 0.0,
        false if form.touch => 56.0,
        false => 84.0,
    }
}

fn aimed(
    mut commands: Commands,
    time: Res<Time>,
    look: Res<Look>,
    form: Res<Form>,
    focus: Res<Focus>,
    hud: Single<Entity, With<Hud>>,
    foes: Query<(&Foe, &Vitals)>,
    bosses: Query<(), With<BossBar>>,
    torn: Query<&Torn>,
    mut old: Query<(Entity, &mut Aimed, &mut Fade, &mut Node), Without<Goes>>,
    mut fills: Query<(&mut Tide, &mut Feed), With<AimedFill>>,
) {
    let meant = focus
        .foe
        .filter(|foe| bosses.is_empty() && foes.get(*foe).is_ok_and(|(_, v)| !v.dead));
    let mut stands = false;
    let room = room_for_rift(&form, &torn);
    let top = room + if form.touch { 6.0 + form.sky() } else { 24.0 };
    for (entity, mut aimed, mut fade, mut node) in &mut old {
        if node.top != Val::Px(top) {
            node.top = Val::Px(top);
        }
        aimed.idle = if meant == Some(aimed.of) {
            0.0
        } else {
            aimed.idle + time.delta_secs()
        };
        let other = meant.is_some_and(|foe| foe != aimed.of) || !bosses.is_empty();
        let share = foes.get(aimed.of).map_or(
            0.0,
            |(_, vitals)| {
                if vitals.dead { 0.0 } else { vitals.share() }
            },
        );
        for (mut tide, mut feed) in &mut fills {
            tide.follow(share.clamp(0.0, 1.0), time.delta_secs());
            *feed = tide.bar(0.0, 0.0, 0.0, 0.85);
        }
        if other {
            commands.entity(entity).try_despawn();
            continue;
        }
        stands = true;
        // Comes at once, goes softly.
        let step = time.delta_secs() / if aimed.idle == 0.0 { 0.12 } else { 0.35 };
        fade.0 = if aimed.idle < LINGERS {
            (fade.0 + step).min(1.0)
        } else {
            fade.0 - step
        };
        if fade.0 <= 0.0 {
            commands.entity(entity).try_despawn();
        }
    }
    let Some(of) = meant.filter(|_| !stands) else {
        return;
    };
    let Ok((foe, _)) = foes.get(of) else {
        return;
    };
    let (long, high, size) = if form.touch {
        (190.0, 9.0, 13.0)
    } else {
        (300.0, 12.0, 20.0)
    };
    let (left, wide) = form.above(520.0);
    let place = commands
        .spawn((
            Name::new("Aimed"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(left),
                top: Val::Px(top),
                width: Val::Px(wide),
                align_items: AlignItems::Center,
                ..column(size * 0.22)
            },
            Aimed { of, idle: 0.0 },
            Fade(if old.is_empty() { 0.0 } else { 1.0 }),
        ))
        .with_children(|a| {
            a.spawn(row(size * 0.4)).with_children(|n| {
                let name = foe.kind.name.get();
                let ink = Ink::strong(size).of(colour_of(foe.rank)).lit().one_line();
                n.spawn(look.write(ink, name));
                let ink = Ink::text(size * 0.82).of(DIM).lit().one_line();
                n.spawn(look.write(ink, foe.level.to_string()));
            });
            a.spawn(Node {
                width: Val::Px(long),
                height: Val::Px(high),
                ..default()
            })
            .with_children(|g| {
                g.spawn((
                    middle(),
                    look.gauge(Fill::Life),
                    Feed::default(),
                    Tide::default(),
                    AimedFill,
                ));
                g.spawn(look.rim("gauge", Vec2::new(8.0, 9.0)));
            });
            let curses: Vec<Curse> = foe.curses.iter().flatten().copied().collect();
            if !curses.is_empty() {
                a.spawn(row(size * 0.7)).with_children(|c| {
                    for curse in curses {
                        let ink = Ink::text(size * 0.80).of(colour_of_curse(curse));
                        c.spawn(look.write(ink.lit().one_line(), curse.word().get()));
                    }
                });
            }
        })
        .id();
    commands.entity(*hud).add_child(place);
}

// ---- the rift

#[derive(Component)]
struct RiftClock(u32);

#[derive(Component)]
struct RiftFill;

#[derive(Component)]
struct RiftTime;

/// How much time is left before the rift closes by itself.
fn rift(
    mut commands: Commands,
    look: Res<Look>,
    form: Res<Form>,
    hud: Single<Entity, With<Hud>>,
    torn: Query<&Torn>,
    old: Query<(Entity, &RiftClock), Without<Goes>>,
    mut fills: Query<&mut Feed, With<RiftFill>>,
    mut words: Query<&mut Text, With<RiftTime>>,
    mut most: Local<f32>,
) {
    let Ok(torn) = torn.single() else {
        for (entity, _) in &old {
            commands
                .entity(entity)
                .try_remove::<Comes>()
                .try_insert(Goes::to(0.0, -14.0).within(0.3));
        }
        *most = 0.0;
        return;
    };
    // What a font calls up has no hour.
    let timed = torn.left.is_finite();
    *most = most.max(torn.left);
    for mut feed in &mut fills {
        let share = (torn.left / *most).clamp(0.0, 1.0);
        feed.set_if_neq(Feed([1.0, share, share, 0.0, 0.0, 1.0, 0.0, 0.85]));
    }
    for mut text in &mut words {
        let left = torn.left.ceil();
        let say = match Lang::current() {
            Lang::Chinese => format!("{left:.0} 秒后合上"),
            Lang::English => format!("closes in {left:.0} s"),
        };
        if text.0 != say {
            text.0 = say;
        }
    }
    let mut stands = false;
    for (entity, clock) in &old {
        if clock.0 == torn.wave {
            stands = true;
        } else {
            commands.entity(entity).try_despawn();
        }
    }
    if stands {
        return;
    }
    let (long, size, top) = if form.touch {
        (100.0, 13.0, 4.0 + form.sky())
    } else {
        (220.0, 18.0, 18.0)
    };
    let (left, wide) = form.above(520.0);
    let task = if timed {
        L(
            "在裂隙合上之前击败三波猎手",
            "Defeat three waves before the rift closes",
        )
    } else {
        L(
            "击败泉水唤来的三波亡魂",
            "Defeat the three waves that the font calls",
        )
    };
    let clock = commands
        .spawn((
            Name::new("Rift"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(left),
                top: Val::Px(top),
                width: Val::Px(wide),
                align_items: AlignItems::Center,
                ..column(size * 0.1)
            },
            RiftClock(torn.wave),
            Comes::from(0.0, -14.0),
        ))
        .with_children(|c| {
            let ink = Ink::strong(size).of(BONE).lit().centred();
            c.spawn(look.write(ink, task.get()));
            c.spawn(row(size * 0.7)).with_children(|r| {
                r.spawn(look.sign("rift", size * 1.7, EMBER));
                let (wave, all) = (torn.wave.max(1), Torn::waves());
                let words = match Lang::current() {
                    Lang::Chinese => format!("第 {wave}/{all} 波"),
                    Lang::English => format!("Wave {wave}/{all}"),
                };
                r.spawn(look.write(Ink::strong(size).of(GOLD).lit().one_line(), words));
                if !timed {
                    return;
                }
                r.spawn((
                    Node {
                        width: Val::Px(long),
                        height: Val::Px(size * 0.5),
                        ..default()
                    },
                    look.gauge(Fill::Learning),
                    Feed::default(),
                    RiftFill,
                ));
                r.spawn((
                    look.write(Ink::strong(size).of(GOLD).lit().one_line(), ""),
                    RiftTime,
                ));
            });
        })
        .id();
    commands.entity(*hud).add_child(clock);
}

// ---- news

/// Something the player hears of in large letters.
#[derive(Message, Clone, Debug)]
pub enum News {
    /// A chapter begins.
    Chapter,
    Place(String),
    /// The well of a place is lit: the hero can come back to it.
    Lit(String),
    Level {
        level: u32,
        skill: Option<&'static Skill>,
        point: bool,
    },
    /// A step of the story is done; what comes next.
    Step(String),
    Wave(u32),
    Closed(bool),
}

/// What is still to be told.
#[derive(Resource, Default)]
struct Heralds(VecDeque<News>);

/// A story begins with its title; a hero who comes back or travels reads only the place.
fn set_out(journey: Res<Journey>, mut heralds: ResMut<Heralds>) {
    heralds.0.clear();
    if !journey.has_begun() {
        heralds.0.push_back(News::Chapter);
    }
}

fn listen(
    chapter: Res<ActiveChapter>,
    journey: Res<Journey>,
    mut news: MessageReader<News>,
    mut risen: MessageReader<Risen>,
    mut advanced: MessageReader<Advanced>,
    mut rifts: MessageReader<RiftNews>,
    mut used: MessageReader<Used>,
    atlas: Res<Atlas>,
    mut whispers: MessageWriter<Whisper>,
    mut heralds: ResMut<Heralds>,
) {
    for risen in risen.read() {
        // Several levels at once are one piece of news.
        heralds.0.retain(|news| !matches!(news, News::Level { .. }));
        heralds.0.push_back(News::Level {
            level: risen.level,
            skill: risen.skill,
            point: risen.point,
        });
    }
    for used in used.read() {
        match used.thing {
            Thing::Well if used.first => {
                let map = place(chapter.0);
                let name = name_of(chapter.0, map, used.at.xz(), &atlas.sites);
                heralds.0.push_back(News::Lit(name.get().to_string()));
            }
            Thing::Seal { rouses, .. } if !rouses.is_empty() => {
                let words = L(
                    "封印之下，亡者正在醒来",
                    "The dead under the seal are waking",
                );
                whispers.write(Whisper(words.get().to_string(), BLOOD));
            }
            _ => {}
        }
    }
    for _ in advanced.read() {
        heralds.0.retain(|news| !matches!(news, News::Step(_)));
        let next = tale(chapter.0).steps.get(journey.step);
        let next = next.map_or("", |step| step.goal.get());
        heralds.0.push_back(News::Step(next.to_string()));
    }
    for news in rifts.read() {
        heralds.0.push_back(match news {
            RiftNews::Wave(wave) => News::Wave(*wave),
            RiftNews::Won => News::Closed(true),
            RiftNews::Lost => News::Closed(false),
        });
    }
    for news in news.read() {
        // A place is not worth waiting for.
        if !matches!(news, News::Place(_)) || heralds.0.is_empty() {
            heralds.0.push_back(news.clone());
        }
    }
}

impl News {
    /// Belongs to the fight and is told in the middle of it, in smaller letters.
    fn urgent(&self) -> bool {
        matches!(self, Self::Wave(_) | Self::Closed(_))
    }
}

/// A banner, how old it is and how long it stays.
#[derive(Component)]
pub struct Banner {
    age: f32,
    stays: f32,
    urgent: bool,
    /// Only says where the hero is.
    name: bool,
}

fn herald(
    mut commands: Commands,
    time: Res<Time>,
    look: Res<Look>,
    form: Res<Form>,
    chapter: Res<ActiveChapter>,
    page: Res<State<crate::Page>>,
    alarm: Res<Alarm>,
    rig: Res<ViewRig>,
    near: Res<Near>,
    torn: Query<&Torn>,
    speech: Res<Speech>,
    aims: Query<(), With<Aimed>>,
    hud: Query<Entity, With<Hud>>,
    mut heralds: ResMut<Heralds>,
    mut old: Query<(Entity, &mut Banner, &mut Fade, &mut UiTransform)>,
) {
    // The middle of the picture belongs to the fight, and so does the name of the foe who is
    // aimed at: what can wait is told after it. Nor is anything written over a place the eye has
    // gone to see.
    let fight = alarm.rings() || !aims.is_empty();
    let away = rig.away() > 0.02 || *page.get() != crate::Page::None;
    // On a phone an open leaf lies where it would be written.
    let leaf = form.touch && matches!(speech.current(), Some((Voice::Page(_), _)));
    let hushed = fight || away || leaf;
    // The words over what the hero can use need the place where names are written.
    let used = near.thing.is_some();
    let mut busy = false;
    if fight || used {
        heralds.0.retain(|news| !matches!(news, News::Place(_)));
    }
    for (entity, mut banner, mut fade, mut place) in &mut old {
        banner.age += time.delta_secs();
        if hushed && !(fight && banner.urgent) || used && banner.name {
            banner.stays = banner.stays.min(banner.age + 0.35);
        }
        // Something else waits: what has been read makes room.
        let stays = if heralds.0.is_empty() {
            banner.stays
        } else {
            banner.stays.min(1.7)
        };
        let come = settle(banner.age / 0.30);
        let go = ((stays - banner.age) / 0.35).clamp(0.0, 1.0);
        fade.0 = come * go;
        place.scale = Vec2::splat(1.05 - 0.05 * come);
        if banner.age >= stays {
            commands.entity(entity).try_despawn();
        } else {
            busy = true;
        }
    }
    if busy {
        return;
    }
    let hud = hud.single().ok();
    let next = heralds.0.iter().position(|news| match news {
        News::Chapter => !hushed && !used,
        _ => hud.is_some() && (!hushed || fight && news.urgent()),
    });
    let Some(news) = next.and_then(|next| heralds.0.remove(next)) else {
        return;
    };
    let k: f32 = match news {
        _ if form.touch => 0.50,
        News::Wave(_) | News::Closed(_) => 0.62,
        News::Chapter => 1.0,
        _ => 0.74,
    };
    let stays = match news {
        News::Chapter => 5.0,
        News::Place(_) | News::Wave(_) => 2.4,
        _ => 3.4,
    };
    // Everything stands over the head of the hero, what is told in a fight under the clock of
    // the rift.
    let top = match news {
        News::Wave(_) | News::Closed(_) if form.touch => 72.0 + form.sky(),
        _ if form.touch => 2.0 + form.sky(),
        News::Wave(_) | News::Closed(_) => 148.0,
        _ => 64.0,
    } + room_for_rift(&form, &torn);
    let wide = (980.0 * k).min(form.size.x - 12.0);
    let kit = Kit {
        look: &look,
        form: *form,
    };
    let place = commands
        .spawn((
            Name::new("Banner"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((form.size.x - wide) / 2.0),
                top: Val::Px(top),
                width: Val::Px(wide),
                padding: UiRect::axes(Val::Px(60.0 * k), Val::Px(30.0 * k)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::MAX,
                ..column(6.0 * k)
            },
            haze(0.46, 46.0 * k),
            Banner {
                age: 0.0,
                stays,
                urgent: news.urgent(),
                name: matches!(news, News::Chapter | News::Place(_)),
            },
            Fade(0.0),
            UiTransform::default(),
        ))
        .with_children(|b| {
            let small = |words: &str, colour| {
                look.write(
                    Ink::text(21.0 * k.max(0.62)).of(colour).lit().centred(),
                    words,
                )
            };
            let large = |words: &str, size: f32| {
                let ink = Ink::title(kit.fitting(size * k, words)).of(GOLD);
                (look.write(ink.lit().one_line(), words), gilded())
            };
            match &news {
                News::Chapter => {
                    b.spawn(small(chapter.0.number().get(), DIM));
                    b.spawn(large(tale(chapter.0).title.get(), 62.0));
                    flourish(b, &look, k);
                }
                News::Place(name) => {
                    b.spawn(large(name, 46.0));
                    flourish(b, &look, k);
                }
                News::Lit(name) => {
                    b.spawn(small(L("灰井已点亮", "Ash well lit").get(), TEAL));
                    b.spawn(large(name, 46.0));
                    flourish(b, &look, k);
                    let words = L(
                        "从日志里随时可以回到这里",
                        "Your journal brings you back here at any time",
                    );
                    b.spawn(small(words.get(), BONE));
                }
                News::Level {
                    level,
                    skill,
                    point,
                } => {
                    let words = match Lang::current() {
                        Lang::Chinese => format!("{level} 级"),
                        Lang::English => format!("Level {level}"),
                    };
                    b.spawn(large(&words, 52.0));
                    flourish(b, &look, k);
                    if let Some(skill) = skill {
                        gained(b, &kit, k, skill);
                    } else if *point {
                        let words = L("获得一点天赋", "One talent point to spend");
                        b.spawn(row(10.0 * k)).with_children(|r| {
                            r.spawn(look.sign("skills", 30.0 * k, GOLD));
                            r.spawn(small(words.get(), BONE));
                        });
                    }
                }
                News::Step(next) => {
                    let words = if next.is_empty() {
                        L("已达成", "It is done")
                    } else {
                        L("新的目标", "New goal")
                    };
                    b.spawn(small(words.get(), GOLD));
                    flourish(b, &look, k);
                    if !next.is_empty() {
                        b.spawn(look.write(
                            Ink::strong(29.0 * k.max(0.6)).of(BONE).lit().centred(),
                            next.clone(),
                        ));
                    }
                }
                News::Wave(wave) => {
                    let words = match Lang::current() {
                        Lang::Chinese => format!("第 {wave} 波"),
                        Lang::English => format!("Wave {wave}"),
                    };
                    b.spawn(large(&words, 44.0));
                    flourish(b, &look, k);
                }
                News::Closed(won) => {
                    let (words, colour) = if *won {
                        (L("裂隙已合上", "The rift is closed"), GOLD)
                    } else {
                        (L("裂隙吞没了一切", "The rift has swallowed it all"), BLOOD)
                    };
                    let size = kit.fitting(44.0 * k, words.get());
                    let ink = Ink::title(size).of(colour).lit().one_line();
                    b.spawn(look.write(ink, words.get()));
                    flourish(b, &look, k);
                }
            }
        })
        .id();
    // A chapter is named before the rest of the interface comes in.
    match hud {
        Some(hud) => commands.entity(hud).add_child(place),
        None => commands
            .entity(place)
            .insert(DespawnOnExit(crate::GameState::Playing)),
    };
}

fn flourish(parent: &mut ChildSpawnerCommands, look: &Look, k: f32) {
    let piece = look.known("flourish");
    let size = piece.size * k * 0.72;
    parent
        .spawn(Node {
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            flex_shrink: 0.0,
            ..default()
        })
        .with_child(look.scaled("flourish", size / 2.0, k * 0.72));
}

/// The skill a level has opened, with its key where there are keys.
fn gained(parent: &mut ChildSpawnerCommands, kit: &Kit, k: f32, skill: &'static Skill) {
    parent.spawn(row(16.0 * k)).with_children(|r| {
        let side = 76.0 * k;
        r.spawn(Node {
            width: Val::Px(side),
            height: Val::Px(side),
            ..default()
        })
        .with_children(|s| {
            let half = kit.known("round_m").spot("glass").z * k + 1.0;
            s.spawn((
                around(Vec2::splat(side / 2.0), half),
                MaterialNode(kit.skills.clone()),
                Feed([1.0, kit.skill_index(skill.id), 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]),
            ));
            s.spawn(kit.scaled("round_m", Vec2::splat(side / 2.0), k));
        });
        r.spawn(column(2.0)).with_children(|c| {
            let ink = Ink::strong(25.0 * k.max(0.6)).of(BONE).lit().one_line();
            c.spawn(kit.write(ink, skill.name.get()));
            c.spawn(row(9.0)).with_children(|under| {
                let ink = Ink::text(18.0 * k.max(0.66)).of(DIM).lit().one_line();
                under.spawn(kit.write(ink, slot_name(skill.slot).get()));
                if !kit.form.touch {
                    key_cap(under, kit, slot_key(skill.slot), 0.72);
                }
            });
        });
    });
}
