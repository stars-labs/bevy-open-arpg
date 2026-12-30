//! What is pressed for what: for the page of the options and for the first steps.

use super::hud::world::key_cap;
use super::look::{BONE, DIM, GOLD, Ink, Look, row};
use super::parts::Kit;
use super::press::key_name;
use crate::input::key;
use crate::lang::L;
use crate::settings::Lesson;
use bevy::prelude::*;

/// What a hand takes: a key, or something that has a sign.
#[derive(Clone, Copy, Debug)]
pub enum Cap {
    Key(&'static str),
    Sign(&'static str),
    /// Between two ways to do the same, or beside a sign.
    Word(L),
}

use Cap::{Key, Sign, Word};

type Way = (&'static [Cap], L);

const WALK: &[Cap] = &[
    Sign("mouse_left"),
    Word(L("或", "or")),
    Key("W"),
    Key("A"),
    Key("S"),
    Key("D"),
];
const STRIKE: &[Cap] = &[Sign("mouse_left")];
const EVADE: &[Cap] = &[Key(key_name(key::EVADE))];
const DRINK: &[Cap] = &[Key(key_name(key::FLASK))];
const USE: &[Cap] = &[Key(key_name(key::USE))];

/// With keys and a mouse.
const DESK: [Way; 11] = [
    (WALK, L("行走", "Walk")),
    (
        &[Word(L("左键", "Left")), Sign("mouse_left")],
        L("攻击敌人", "Strike a foe"),
    ),
    (
        &[Word(L("右键", "Right")), Sign("mouse_right")],
        L("原地攻击", "Strike where you stand"),
    ),
    (
        &[
            Key(key_name(key::SKILLS[0])),
            Key(key_name(key::SKILLS[1])),
            Key(key_name(key::SKILLS[2])),
            Key(key_name(key::GREAT)),
        ],
        L("技能", "Skills"),
    ),
    (EVADE, L("闪避", "Dodge")),
    (DRINK, L("喝药", "Drink a flask")),
    (USE, L("交谈、开启、阅读", "Talk, open, read")),
    (
        &[Word(L("滚轮", "Wheel")), Sign("mouse_wheel")],
        L("拉近、拉远", "Zoom"),
    ),
    (
        &[
            Key(key_name(key::HERO)),
            Key(key_name(key::LEARN)),
            Key(key_name(key::JOURNAL)),
        ],
        L("英雄、技能、日志", "Hero, skills, journal"),
    ),
    (
        &[Key(key_name(key::HOME))],
        L("返回营地", "Back to the camp"),
    ),
    (&[Key(key_name(key::BACK))], L("暂停、返回", "Pause, back")),
];

/// With fingers.
const HAND: [Way; 8] = [
    (
        &[Sign("stick")],
        L("左侧拖动：行走", "Drag on the left: walk"),
    ),
    (
        &[Sign("three_waves")],
        L("大圆钮：攻击", "Large button: strike"),
    ),
    (
        &[Sign("skills")],
        L("四周圆钮：技能", "Buttons around it: skills"),
    ),
    (&[Sign("evade")], L("闪避", "Dodge")),
    (&[Sign("flask")], L("喝药", "Drink a flask")),
    (
        &[Sign("finger")],
        L("点按名字：交谈、开启", "Tap a name: talk, open"),
    ),
    (&[Sign("pinch")], L("双指：拉近、拉远", "Two fingers: zoom")),
    (
        &[Sign("hourglass")],
        L("长按任何东西：查看说明", "Hold anything: see what it does"),
    ),
];

/// How something is done that has never been done yet.
pub fn lesson(lesson: Lesson, touch: bool) -> Way {
    match (lesson, touch) {
        (Lesson::Walk, false) => (WALK, L("行走", "Walk")),
        (Lesson::Walk, true) => (HAND[0].0, L("在左侧拖动行走", "Drag on the left to walk")),
        (Lesson::Use, false) => (USE, DESK[6].1),
        (Lesson::Use, true) => (
            HAND[5].0,
            L("点按名字，交谈或开启", "Tap the name to talk or open"),
        ),
        (Lesson::Strike, false) => (STRIKE, L("点击敌人攻击", "Click a foe to strike")),
        (Lesson::Strike, true) => (
            HAND[1].0,
            L("点按大圆钮攻击", "Tap the large button to strike"),
        ),
        (Lesson::Evade, false) => (EVADE, L("闪避，可连用两次", "Dodge, up to twice in a row")),
        (Lesson::Evade, true) => (
            HAND[3].0,
            L("点按闪避，可连用两次", "Tap to dodge, up to twice in a row"),
        ),
        (Lesson::Flask, false) => (DRINK, L("喝药，恢复生命", "Drink to recover life")),
        (Lesson::Flask, true) => (
            HAND[4].0,
            L("点按喝药，恢复生命", "Tap to drink and recover life"),
        ),
    }
}

/// Draws them side by side, `high` pixels high.
pub fn caps(parent: &mut ChildSpawnerCommands, look: &Look, caps: &[Cap], high: f32) {
    let k = high / look.known("key").size.y;
    parent
        .spawn(Node {
            flex_shrink: 0.0,
            ..row(5.0 * k)
        })
        .with_children(|r| {
            for cap in caps {
                match cap {
                    Key(name) => key_cap(r, look, name, k),
                    Sign(name) => {
                        r.spawn(look.sign(name, high * 0.86, GOLD));
                    }
                    Word(words) => {
                        let ink = Ink::text((17.0 * k).max(14.0)).of(DIM).lit().one_line();
                        r.spawn(look.write(ink, words.get()));
                    }
                }
            }
        });
}

/// The list of everything that can be done, for the page of the options.
pub fn list(parent: &mut ChildSpawnerCommands, kit: &Kit, ways: std::ops::Range<usize>) {
    let touch = kit.form.touch;
    let all: &[Way] = if touch { &HAND } else { &DESK };
    for (with, what) in &all[ways] {
        parent
            .spawn(Node {
                justify_content: if touch {
                    JustifyContent::FlexStart
                } else {
                    JustifyContent::SpaceBetween
                },
                min_height: Val::Px(kit.of(40.0, 32.0)),
                flex_shrink: 0.0,
                ..row(12.0)
            })
            .with_children(|r| {
                let words = kit.write(kit.text(17.0).of(BONE).one_line(), what.get());
                if touch {
                    caps(r, kit.look, with, 28.0);
                    r.spawn(words);
                } else {
                    r.spawn(words);
                    caps(r, kit.look, with, 30.0);
                }
            });
    }
}

/// How many lines the list has.
pub fn count(touch: bool) -> usize {
    if touch { HAND.len() } else { DESK.len() }
}
