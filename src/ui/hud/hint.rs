//! The first lessons: in a few words and signs how to walk, strike, dodge, drink and use
//! something. Each stands there until it has been done once, and never again.

use super::Hud;
use crate::combat::{Source, Swing, Vitals};
use crate::foe::Alarm;
use crate::hero::{Arsenal, FLASKS, Hero};
use crate::quest::{Near, Speech, Used};
use crate::settings::{Lesson, Settings};
use crate::ui::keys;
use crate::ui::look::{BONE, Form, GOLD, Ink, Look, haze, row};
use crate::ui::motion::{Beckons, Comes, Goes};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (learn, teach)
            .chain()
            .after(super::Shown)
            .run_if(any_with_component::<Hud>),
    );
}

/// Metres after which walking is no secret any more. Who gets farther than a leap in one
/// frame was put there.
const STEPS: f32 = 2.5;
const LEAP: f32 = 2.0;
/// Share of life under which it is time to drink.
const LOW: f32 = 0.5;

/// What is taught now.
#[derive(Component)]
struct Hint(Lesson);

/// This is pressed for it: it beckons as long as that is taught.
#[derive(Component)]
pub struct Teaches(pub Lesson);

/// Whatever has been done once is known.
fn learn(
    mut used: MessageReader<Used>,
    hero: Query<(&Arsenal, &Swing, &Transform), With<Hero>>,
    mut settings: ResMut<Settings>,
    mut last: Local<Vec3>,
    mut walked: Local<f32>,
) {
    let Ok((arsenal, swing, place)) = hero.single() else {
        return;
    };
    let step = place.translation.distance(*last);
    *last = place.translation;
    if step < LEAP {
        *walked += step;
    }
    let walks = *walked > STEPS;
    if walks {
        *walked = 0.0;
    }
    let deed = swing.active().map(|active| &active.attack);
    let evades = deed.is_some_and(|deed| deed.look == "evade");
    let strikes = deed.is_some_and(|deed| deed.source == Source::Basic) && !evades;
    for (lesson, done) in [
        (Lesson::Walk, walks),
        (Lesson::Use, used.read().count() > 0),
        (Lesson::Strike, strikes),
        (Lesson::Evade, evades),
        (Lesson::Flask, arsenal.flasks < FLASKS),
    ] {
        if done && !settings.learnt.contains(&lesson) {
            settings.learnt.push(lesson);
        }
    }
}

/// One lesson at a time, the most urgent first, and only while nobody speaks in its place.
fn teach(
    mut commands: Commands,
    look: Res<Look>,
    form: Res<Form>,
    settings: Res<Settings>,
    speech: Res<Speech>,
    alarm: Res<Alarm>,
    near: Res<Near>,
    hud: Single<Entity, With<Hud>>,
    hero: Query<(&Vitals, &Arsenal), With<Hero>>,
    old: Query<(Entity, &Hint), Without<Goes>>,
    teachers: Query<(Entity, &Teaches)>,
    beckoning: Query<Entity, With<Beckons>>,
) {
    let Ok((vitals, arsenal)) = hero.single() else {
        return;
    };
    let fight = alarm.rings();
    let known = |lesson: Lesson| settings.learnt.contains(&lesson);
    let next = [
        (Lesson::Flask, vitals.share() < LOW && arsenal.flasks >= 1.0),
        (Lesson::Strike, fight),
        (Lesson::Evade, fight),
        (Lesson::Walk, true),
        (Lesson::Use, near.thing.is_some() && near.bar.is_none()),
    ]
    .into_iter()
    .find(|(lesson, due)| *due && !known(*lesson));
    // On a desk those who speak step aside in a fight.
    let free = speech.current().is_none() || fight && !form.touch;
    let next = next
        .filter(|_| free && !vitals.dead)
        .map(|(lesson, _)| lesson);
    let mut stands = false;
    for (entity, hint) in &old {
        if next == Some(hint.0) {
            stands = true;
            continue;
        }
        commands
            .entity(entity)
            .try_remove::<Comes>()
            .try_insert(Goes::to(0.0, 8.0).within(0.2));
        for ring in &beckoning {
            commands.entity(ring).try_despawn();
        }
    }
    let Some(lesson) = next.filter(|_| !stands) else {
        return;
    };
    let place = hint(&mut commands, &look, &form, lesson);
    commands.entity(*hud).add_child(place);
    for (teacher, own) in &teachers {
        if own.0 == lesson {
            commands.entity(teacher).with_child((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    border: UiRect::all(Val::Px(2.5)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BorderColor::all(GOLD),
                Beckons::default(),
            ));
        }
    }
}

/// Where somebody who speaks has their place, between the hero and the bar.
fn hint(commands: &mut Commands, look: &Look, form: &Form, lesson: Lesson) -> Entity {
    let (side, up, high, size) = if form.touch && form.tall() {
        // Over the arc of the buttons.
        (12.0, 330.0, 28.0, 15.0)
    } else if form.touch {
        // Between the stick and the buttons.
        (164.0, 20.0, 28.0, 15.0)
    } else {
        (20.0, 228.0, 36.0, 21.0)
    };
    let (with, words) = keys::lesson(lesson, form.touch);
    commands
        .spawn((
            Name::new("Hint"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(side),
                right: Val::Px(if form.touch && !form.tall() {
                    270.0
                } else {
                    side
                }),
                bottom: Val::Px(up),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Hint(lesson),
            Comes::from(0.0, 10.0).within(0.3),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(size * 1.2), Val::Px(size * 0.35)),
                    ..row(size * 0.7)
                },
                haze(0.82, size * 0.7),
            ))
            .with_children(|line| {
                keys::caps(line, look, with, high);
                let ink = Ink::strong(size).of(BONE).lit().one_line();
                line.spawn(look.write(ink, words.get()));
            });
        })
        .id()
}
