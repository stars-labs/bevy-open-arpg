//! What is said: by people, by old pages, by the hero's own tired arms; and what was found.

use crate::foe::Alarm;
use crate::hero::{Class, Refused};
use crate::lang::{L, Lang};
use crate::loot::{Find, Looted};
use crate::quest::{Speech, Voice, speaker};
use crate::ui::hud::bar::SHARE;
use crate::ui::hud::{Hud, Shown};
use crate::ui::look::{BONE, COLD, Form, GOLD, Ink, Look, column, haze, middle, row, spot};
use crate::ui::motion::{Comes, Goes};
use crate::ui::press::Act;
use crate::ui::tip::{Tip, colour_of, number, picture, shows};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_message::<Whisper>().add_systems(
        Update,
        (speak, whisper, find, fade_out)
            .after(Shown)
            .run_if(any_with_component::<Hud>),
    );
}

/// A few words about something that did not work.
#[derive(Message, Clone, Debug)]
pub struct Whisper(pub String, pub Color);

impl Whisper {
    /// What a class lacks is called by its own name.
    pub fn why(refused: Refused, class: &Class) -> Self {
        let words = match refused {
            Refused::NoResource(_) => return Self(lacking(class), COLD),
            Refused::NotReady(_) => L("尚未就绪", "Not ready yet"),
            Refused::NoFlask => L("药瓶已空", "The flasks are empty"),
            Refused::NotKnown(_) => L("尚未领悟", "Not learned yet"),
        };
        Self(words.get().to_string(), BONE)
    }
}

fn lacking(class: &Class) -> String {
    let name = class.resource.name.get();
    match Lang::current() {
        Lang::Chinese => format!("{name}不足"),
        Lang::English => format!("Not enough {name}"),
    }
}

/// Goes when its time is over.
#[derive(Component)]
struct Lasts(f32);

fn fade_out(
    mut commands: Commands,
    time: Res<Time>,
    mut lasting: Query<(Entity, &mut Lasts), Without<Goes>>,
) {
    for (entity, mut lasts) in &mut lasting {
        lasts.0 -= time.delta_secs();
        if lasts.0 <= 0.0 {
            commands
                .entity(entity)
                .try_remove::<Comes>()
                .try_insert(Goes::to(0.0, -8.0).within(0.3));
        }
    }
}

#[derive(Component)]
struct Whispered(String);

/// Short and right above the bar; the same words are not said twice at once.
fn whisper(
    mut commands: Commands,
    look: Res<Look>,
    form: Res<Form>,
    hud: Single<Entity, With<Hud>>,
    mut whispers: MessageReader<Whisper>,
    mut old: Query<(Entity, &Whispered, &mut Lasts), Without<Goes>>,
) {
    let Some(Whisper(words, colour)) = whispers.read().last() else {
        return;
    };
    for (entity, said, mut lasts) in &mut old {
        if said.0 == *words {
            lasts.0 = 1.1;
            return;
        }
        commands.entity(entity).try_despawn();
    }
    let (wide, up, size) = if form.touch {
        // Over the arc of the buttons, or beside it.
        (260.0, if form.tall() { 312.0 } else { 96.0 }, 14.0)
    } else {
        (420.0, 172.0, 18.0)
    };
    let place = commands
        .spawn((
            Node {
                justify_content: JustifyContent::Center,
                ..spot((form.size.x - wide) / 2.0, form.size.y - up, wide, 28.0)
            },
            Whispered(words.clone()),
            Lasts(1.1),
            Comes::from(0.0, 8.0).within(0.12),
        ))
        .with_child(look.write(Ink::text(size).of(*colour).lit().one_line(), words))
        .id();
    commands.entity(*hud).add_child(place);
}

/// What is being said now; in a fight it steps aside.
#[derive(Component, PartialEq)]
struct Said(Voice, String, bool);

/// Subtitles with a face; an old page lies open at the side.
fn speak(
    mut commands: Commands,
    look: Res<Look>,
    form: Res<Form>,
    hud: Single<Entity, With<Hud>>,
    speech: Res<Speech>,
    alarm: Res<Alarm>,
    old: Query<(Entity, &Said), Without<Goes>>,
    mut whispers: MessageWriter<Whisper>,
) {
    let now = speech
        .current()
        .map(|(voice, words)| Said(voice.clone(), words.to_string(), alarm.rings()));
    let mut stands = false;
    for (entity, said) in &old {
        if now.as_ref() == Some(said) {
            stands = true;
        } else {
            commands
                .entity(entity)
                .try_remove::<Comes>()
                .try_insert(Goes::to(0.0, 0.0).within(0.14));
            let other = now.as_ref().is_none_or(|now| now.0 != said.0);
            if other && matches!(said.0, Voice::Page(_)) {
                let words = L("残页已收入日志", "The page is in your journal");
                whispers.write(Whisper(words.get().to_string(), BONE));
            }
        }
    }
    let Some(said) = now.filter(|_| !stands) else {
        return;
    };
    let place = match &said.0 {
        Voice::Of(who) => subtitles(&mut commands, &look, &form, who, &said.1, said.2),
        Voice::Page(name) => parchment(&mut commands, &look, &form, name.get(), &said.1),
    };
    commands.entity(place).insert(said);
    commands.entity(*hud).add_child(place);
}

/// Width in which some words fill their lines evenly, so that none is left over with a single
/// sign.
fn even(words: &str, size: f32, wide: f32) -> f32 {
    let long: f32 = words
        .chars()
        .map(|sign| if sign as u32 > 0x2E80 { 1.0 } else { 0.52 })
        .sum();
    let lines = (long * size / wide).ceil().max(1.0);
    (long * size / lines * 1.04 + size).min(wide)
}

fn subtitles(
    commands: &mut Commands,
    look: &Look,
    form: &Form,
    who: &str,
    words: &str,
    fight: bool,
) -> Entity {
    let (left, wide, up, face, size) = if form.touch && form.tall() {
        // Over the arc of the buttons.
        (25.0, form.size.x - 50.0, 322.0, 58.0, 14.0)
    } else if form.touch {
        // Between the stick and the buttons.
        (164.0, (form.size.x - 434.0).max(240.0), 12.0, 58.0, 14.0)
    } else if fight {
        // In the corner, beside the bar.
        let bar = look.known("bar").size.x * SHARE;
        let room = (form.size.x - bar) / 2.0 - 48.0;
        (24.0, room.min(440.0), 44.0, 74.0, 16.0)
    } else {
        ((form.size.x - 820.0) / 2.0, 820.0, 222.0, 116.0, 21.0)
    };
    let niche = look.known("niche").size;
    let room = wide - face * (0.78 + niche.x / niche.y);
    let small = (size * 0.82_f32).max(size.min(14.0));
    let name = speaker(who);
    let mut place = commands.spawn((
        Name::new("Speech"),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            bottom: Val::Px(up),
            width: Val::Px(wide),
            padding: UiRect::axes(Val::Px(face * 0.3), Val::Px(face * 0.09)),
            ..row(face * 0.18)
        },
        haze(0.74, face * 0.2),
        Comes::from(0.0, 10.0),
    ));
    place.with_children(|p| {
        portrait(p, look, who, face);
        // Its width is told, not found: only then the box knows how many lines there will be.
        p.spawn(Node {
            flex_shrink: 0.0,
            width: Val::Px(even(words, size, room).max(even(name, small, room))),
            ..column(2.0)
        })
        .with_children(|c| {
            c.spawn(look.write(Ink::strong(small).of(GOLD).lit().one_line(), name));
            c.spawn(look.write(Ink::text(size).lit(), words));
        });
    });
    place.id()
}

/// Somebody's face in a pointed niche; it is pressed to go on.
fn portrait(parent: &mut ChildSpawnerCommands, look: &Look, who: &str, high: f32) {
    let niche = look.known("niche");
    let k = high / niche.size.y;
    parent
        .spawn((
            Node {
                width: Val::Px(niche.size.x * k),
                height: Val::Px(high),
                flex_shrink: 0.0,
                ..default()
            },
            Act::Skip,
            Tip::Words(L("继续", "Go on"), None),
        ))
        .with_children(|n| {
            if let Some(face) = look.face(who) {
                n.spawn((
                    spot(
                        19.0 * k,
                        20.0 * k,
                        (niche.size.x - 38.0) * k,
                        (niche.size.y - 42.0) * k,
                    ),
                    ImageNode::new(face),
                ));
            }
            let pad = niche.pad * k;
            let (_, material, feed) = look.frame("niche");
            n.spawn((
                spot(-pad, -pad, niche.size.x * k + 2.0 * pad, high + 2.0 * pad),
                material,
                feed,
            ));
        });
}

fn parchment(commands: &mut Commands, look: &Look, form: &Form, name: &str, words: &str) -> Entity {
    const INK: Color = Color::srgb(0.13, 0.085, 0.050);
    let (wide, left, top, size) = if form.touch && form.tall() {
        let left = (form.size.x - 300.0) / 2.0;
        (300.0, left, Val::Px(form.sky() + 10.0), 13.0)
    } else if form.touch {
        (300.0, 170.0, Val::Percent(16.0), 13.0)
    } else {
        (430.0, 86.0, Val::Percent(26.0), 19.0)
    };
    let mut place = commands.spawn((
        Name::new("Page"),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top,
            width: Val::Px(wide),
            padding: UiRect::axes(Val::Px(wide * 0.115), Val::Px(wide * 0.12)),
            ..column(10.0)
        },
        Act::Skip,
        Tip::Words(L("收起", "Put away"), None),
        Comes::from(-26.0, 0.0).within(0.22),
    ));
    place.with_children(|p| {
        let paper = ImageNode::new(look.leaf.clone()).with_mode(NodeImageMode::Stretch);
        p.spawn((middle(), paper));
        p.spawn(look.write(Ink::title(size * 1.25).of(INK).centred(), name));
        p.spawn(look.write(Ink::text(size).of(INK), words));
    });
    place.id()
}

// ---- what was found

/// The list of what was picked up, newest below.
#[derive(Component)]
struct Finds;

/// Gold adds up while its line stands.
#[derive(Component)]
struct GoldLine(u32);

fn find(
    mut commands: Commands,
    look: Res<Look>,
    form: Res<Form>,
    hud: Single<Entity, With<Hud>>,
    mut looted: MessageReader<Looted>,
    lists: Query<(Entity, Option<&Children>), With<Finds>>,
    mut gold: Query<(&mut GoldLine, &mut Lasts, &Children), Without<Goes>>,
    mut texts: Query<&mut Text>,
    mut whispers: MessageWriter<Whisper>,
) {
    let most = if form.touch { 3 } else { 5 };
    for news in looted.read() {
        let find = match news {
            Looted::Taken { find, .. } => find,
            Looted::NoRoom => {
                let words = L("行囊已满", "Your bag is full").get().to_string();
                whispers.write(Whisper(words, crate::ui::look::BLOOD));
                continue;
            }
            Looted::Fell { .. } => continue,
        };
        let (list, lines) = match lists.single() {
            Ok((list, lines)) => (list, lines.map_or(0, |lines| lines.len())),
            Err(_) => {
                let place = if form.touch {
                    Node {
                        left: Val::Px(14.0),
                        top: Val::Px(form.size.y * 0.42),
                        ..column(3.0)
                    }
                } else {
                    // Over the signs of the pages, away from the fight.
                    Node {
                        right: Val::Px(24.0),
                        bottom: Val::Px(96.0),
                        align_items: AlignItems::FlexEnd,
                        ..column(5.0)
                    }
                };
                let list = commands
                    .spawn((
                        Name::new("Finds"),
                        Finds,
                        Node {
                            position_type: PositionType::Absolute,
                            ..place
                        },
                    ))
                    .id();
                commands.entity(*hud).add_child(list);
                (list, 0)
            }
        };
        if lines >= most
            && let Ok((_, Some(lines))) = lists.single()
        {
            commands.entity(lines[0]).try_despawn();
        }
        let (side, size) = if form.touch {
            (24.0, 13.0)
        } else {
            (36.0, 18.0)
        };
        let mut line = match find {
            Find::Gold(some) => {
                if let Ok((mut sum, mut lasts, children)) = gold.single_mut() {
                    sum.0 += some;
                    lasts.0 = 3.0;
                    for child in children {
                        if let Ok(mut text) = texts.get_mut(*child) {
                            text.0 = format!("+{}", number(sum.0 as f32));
                        }
                    }
                    continue;
                }
                let mut line = commands.spawn((row(9.0), GoldLine(*some)));
                line.with_children(|l| {
                    l.spawn(look.sign("gold", side, GOLD));
                    let words = format!("+{}", number(*some as f32));
                    l.spawn(look.write(Ink::strong(size).of(GOLD).lit().one_line(), words));
                });
                line
            }
            Find::Item(item) => {
                let mut line = commands.spawn(row(9.0));
                line.with_children(|l| {
                    l.spawn(Node {
                        width: Val::Px(side),
                        height: Val::Px(side),
                        ..default()
                    })
                    .with_children(|p| {
                        p.spawn(look.frame("slot"));
                        p.spawn(picture(&look, &shows(item), side, 0.0));
                    });
                    let ink = Ink::strong(size)
                        .of(colour_of(item.rarity))
                        .lit()
                        .one_line();
                    l.spawn(look.write(ink, item.name()));
                });
                line
            }
            // Life is seen in its orb.
            Find::Life => continue,
        };
        let side = if form.touch { -16.0 } else { 16.0 };
        line.insert((Lasts(3.4), Comes::from(side, 0.0)));
        let line = line.id();
        commands.entity(list).add_child(line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_sign_is_left_alone_on_the_last_line() {
        // 36 signs, where 35 fit into a line.
        let words = "三".repeat(36);
        let wide = even(&words, 20.0, 700.0);
        assert!((360.0..420.0).contains(&wide), "{wide}");
        assert!(even("三道封印。", 20.0, 700.0) < 130.0);
    }
}
