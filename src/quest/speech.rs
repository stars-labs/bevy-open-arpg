//! What is said: one line after the other, while the world goes on.

use super::tale::{Line, Page};
use crate::combat::Vitals;
use crate::foe::Mind;
use crate::lang::Both;
use bevy::prelude::*;
use std::collections::VecDeque;

/// Who is heard: somebody, or a page that is read.
#[derive(Clone, Debug, PartialEq)]
pub enum Voice {
    Of(String),
    Page(Both),
}

/// Lines that wait, and the one that is being said.
#[derive(Resource, Default, Debug)]
pub struct Speech {
    lines: VecDeque<(Voice, Both)>,
    /// Seconds the first line has been standing.
    pub time: f32,
}

impl Speech {
    pub fn say(&mut self, who: &str, text: &Both) {
        self.lines
            .push_back((Voice::Of(who.to_string()), text.clone()));
    }

    /// A page is read at once; whoever is speaking waits.
    pub fn read(&mut self, page: &Page) {
        let line = (Voice::Page(page.name.clone()), page.text.clone());
        self.lines.push_front(line);
        self.time = 0.0;
    }

    pub fn tell(&mut self, lines: &[Line]) {
        for (who, text) in lines {
            self.say(who, text);
        }
    }

    pub fn current(&self) -> Option<(&Voice, &str)> {
        self.lines.front().map(|(who, text)| (who, text.get()))
    }

    /// Goes on to the next line.
    pub fn skip(&mut self) {
        self.lines.pop_front();
        self.time = 0.0;
    }

    pub fn hush(&mut self) {
        self.lines.clear();
        self.time = 0.0;
    }
}

/// Seconds it takes to read a text without haste.
fn needed(text: &str) -> f32 {
    let signs = text.chars().count() as f32;
    let wide = text.chars().filter(|sign| *sign as u32 > 0x2E80).count() as f32;
    1.6 + wide * 0.155 + (signs - wide) * 0.052
}

/// Seconds after which a page is put away when somebody attacks: it lies in the journal, and
/// the hero needs both eyes.
const GLANCE: f32 = 0.3;

pub fn talk(time: Res<Time>, mut speech: ResMut<Speech>, foes: Query<(&Mind, &Vitals)>) {
    let Some((voice, text)) = speech.current() else {
        return;
    };
    let reads = matches!(voice, Voice::Page(_));
    let long = if reads && foes.iter().any(|(mind, own)| mind.fights() && !own.dead) {
        GLANCE
    } else {
        needed(text)
    };
    speech.time += time.delta_secs();
    if speech.time > long {
        speech.skip();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_line_stands_longer_in_both_languages() {
        let short = Both("走。".into(), "Go.".into());
        let long = Both(
            "三道封印、一柄剑，还有一只凡人的手。".into(),
            "Three seals, one blade, and a mortal hand.".into(),
        );
        for text in [|b: &Both| b.0.clone(), |b: &Both| b.1.clone()] {
            assert!(needed(&text(&long)) > needed(&text(&short)) + 1.0);
        }
        let ratio = needed(&long.0) / needed(&long.1);
        assert!((0.7..1.5).contains(&ratio), "{ratio}");
    }
}
