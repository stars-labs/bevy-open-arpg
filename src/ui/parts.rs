//! What the pages are put together from: buttons, tabs, sliders, places for things.

use super::look::{
    BONE, DIM, EMBER, FAINT, Fill, Form, GOLD, Ink, Look, around, column, middle, row, spot,
};
use super::paint::{Feed, Gilt};
use super::press::{Act, Choice, Faces, Glows, Off, Stops};
use super::tip::{Shows, Tip, picture};
use crate::lang::{L, Lang};
use bevy::prelude::*;

/// Look and size together: everything on a page is made with it.
#[derive(Clone, Copy)]
pub struct Kit<'a> {
    pub look: &'a Look,
    pub form: Form,
}

impl std::ops::Deref for Kit<'_> {
    type Target = Look;

    fn deref(&self) -> &Look {
        self.look
    }
}

/// What the slanted ends of a tab and of a button take from the words in them, on each side
/// and in pixels of the piece.
const TAB_END: f32 = 27.0;
const BUTTON_END: f32 = 33.0;

/// Leaf gold from top to bottom.
pub fn gilded() -> Gilt {
    let of = |r, g, b| Color::srgb(r, g, b).to_linear();
    Gilt {
        top: of(1.0, 0.93, 0.74),
        middle: of(0.93, 0.72, 0.39),
        bottom: of(0.62, 0.38, 0.17),
    }
}

impl Kit<'_> {
    /// One of two values: for a desk, for a hand.
    pub fn of<T>(&self, desk: T, hand: T) -> T {
        if self.form.touch { hand } else { desk }
    }

    /// Letters of a size; on a phone they are smaller, but never too small to read.
    pub fn small(&self, size: f32) -> f32 {
        self.of(size, (size * 0.86).max(12.0))
    }

    pub fn text(&self, size: f32) -> Ink {
        Ink::text(self.small(size))
    }

    pub fn strong(&self, size: f32) -> Ink {
        Ink::strong(self.small(size))
    }

    pub fn title(&self, size: f32) -> Ink {
        Ink::title(self.small(size))
    }

    /// The size at which great words stay within a narrow window.
    pub fn fitting(&self, size: f32, words: &str) -> f32 {
        // This wide is a letter for its height.
        let letter = match Lang::current() {
            Lang::Chinese => 1.05,
            Lang::English => 0.64,
        };
        size.min((self.form.size.x - 40.0) / (words.chars().count() as f32 * letter))
    }

    /// A button of bronze, at least that wide, with words on it; one that may not be pressed is
    /// dull.
    pub fn button<'c>(
        &self,
        parent: &'c mut ChildSpawnerCommands,
        words: impl Into<String>,
        act: Act,
        wide: f32,
        may: bool,
    ) -> EntityCommands<'c> {
        let high = self.of(56.0, 46.0);
        let end = BUTTON_END * high / self.known("button_idle").size.y;
        let mut button = parent.spawn((
            Node {
                min_width: Val::Px(wide),
                height: Val::Px(high),
                padding: UiRect::horizontal(Val::Px(end)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            act,
        ));
        button.with_children(|b| {
            if may {
                b.spawn((self.plate("button_idle", high), self.faces("button")));
            } else {
                b.spawn(self.plate("button_off", high));
            }
            let colour = if may { BONE } else { FAINT };
            b.spawn(self.write(self.strong(19.0).of(colour).centred().one_line(), words));
        });
        if !may {
            button.insert(Off);
        }
        button
    }

    /// The three looks of a piece that is pressed.
    pub fn faces(&self, of: &str) -> Faces {
        Faces {
            idle: self.index(&format!("{of}_idle")),
            over: self.index(&format!("{of}_over")),
            down: self.index(&format!("{of}_down")),
        }
    }

    /// A round button with a sign, as large as a finger needs it.
    pub fn round<'c>(
        &self,
        parent: &'c mut ChildSpawnerCommands,
        sign: &str,
        node: Node,
        size: f32,
        act: Act,
        words: L,
        key: Option<&'static str>,
    ) -> EntityCommands<'c> {
        let mut button = parent.spawn((node, act, Tip::Words(words, key)));
        button.with_children(|b| {
            let at = Vec2::splat(size / 2.0);
            let k = size / self.known("round_m").size.x;
            b.spawn((self.scaled("round_m", at, k), LIGHT));
            b.spawn((around(at, size * 0.26), self.sign_image(sign, BONE)));
        });
        button
    }

    /// Gilded words over a page or a part of it, with a fine line under them.
    pub fn heading(&self, parent: &mut ChildSpawnerCommands, words: impl Into<String>) {
        self.heading_with(parent, words, |_| {});
    }

    /// The same with something at the other end of the line.
    pub fn heading_with(
        &self,
        parent: &mut ChildSpawnerCommands,
        words: impl Into<String>,
        more: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        parent
            .spawn(Node {
                flex_shrink: 0.0,
                // The corners of the border reach in here.
                padding: UiRect::horizontal(Val::Px(self.of(18.0, 2.0))),
                ..column(self.of(4.0, 2.0))
            })
            .with_children(|h| {
                h.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(10.0)
                })
                .with_children(|line| {
                    line.spawn((
                        self.write(self.title(24.0).of(GOLD).one_line(), words),
                        gilded(),
                    ));
                    more(line);
                });
                self.rule(h);
            });
    }

    /// The picture of a skill in its ring.
    pub fn medallion(
        &self,
        parent: &mut ChildSpawnerCommands,
        id: &str,
        size: f32,
        dim: f32,
        lit: bool,
    ) {
        parent
            .spawn(Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|m| {
                let ring = self.known("round_m");
                let k = size / ring.size.x;
                let half = ring.spot("glass").z * k + 1.0;
                m.spawn((
                    Node {
                        border_radius: BorderRadius::MAX,
                        ..around(Vec2::splat(size / 2.0), half)
                    },
                    MaterialNode(self.skills.clone()),
                    Feed([1.0, self.skill_index(id), 0.0, 1.0, 0.0, 0.0, 0.0, dim]),
                ));
                let (node, material, mut feed) = self.scaled("round_m", Vec2::splat(size / 2.0), k);
                if lit {
                    [feed.0[4], feed.0[5], feed.0[6]] = [1.9, 1.35, 0.85];
                } else if dim > 0.0 {
                    feed.0[3] = 0.6;
                }
                m.spawn((node, material, feed));
            });
    }

    /// The sign of a gift, in the same ring as the picture of a skill.
    pub fn emblem(&self, parent: &mut ChildSpawnerCommands, sign: &str, size: f32) {
        let ember = |light: f32| Color::srgb(0.42 * light, 0.15 * light, 0.045 * light);
        parent
            .spawn(Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|m| {
                let ring = self.known("round_m");
                let k = size / ring.size.x;
                let half = ring.spot("glass").z * k + 1.0;
                let middle = Vec2::splat(size / 2.0);
                m.spawn((
                    Node {
                        border_radius: BorderRadius::MAX,
                        ..around(middle, half)
                    },
                    BackgroundGradient::from(RadialGradient {
                        shape: RadialGradientShape::ClosestSide,
                        stops: vec![
                            ColorStop::percent(ember(1.0), 0.0),
                            ColorStop::percent(ember(0.12), 100.0),
                        ],
                        ..default()
                    }),
                ));
                m.spawn((
                    around(middle, half * 0.74),
                    self.sign_image(sign, Color::srgb(1.0, 0.80, 0.50)),
                ));
                let (node, material, mut feed) = self.scaled("round_m", middle, k);
                [feed.0[4], feed.0[5], feed.0[6]] = [1.9, 1.35, 0.85];
                m.spawn((node, material, feed));
            });
    }

    /// A fine line of bronze from side to side.
    pub fn rule(&self, parent: &mut ChildSpawnerCommands) {
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Px(self.of(14.0, 9.0)),
                flex_shrink: 0.0,
                ..default()
            })
            .with_child(self.frame("rule"));
    }

    /// A small name with its value at the other end of the line.
    pub fn value(
        &self,
        parent: &mut ChildSpawnerCommands,
        name: impl Into<String>,
        value: impl Into<String>,
        colour: Color,
        more: impl Bundle,
    ) {
        parent
            .spawn((
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    min_height: Val::Px(self.of(27.0, 23.0)),
                    flex_shrink: 0.0,
                    ..row(12.0)
                },
                more,
            ))
            .with_children(|r| {
                r.spawn(self.write(self.text(16.0).of(DIM).one_line(), name));
                r.spawn(self.write(self.strong(17.0).of(colour).one_line(), value));
            });
    }

    /// A groove with a knob in it.
    pub fn slider(&self, parent: &mut ChildSpawnerCommands, choice: Choice, share: f32, wide: f32) {
        let high = self.of(40.0, 44.0);
        parent
            .spawn((
                Node {
                    width: Val::Px(wide),
                    height: Val::Px(high),
                    flex_shrink: 0.0,
                    // The knob reaches out at both ends.
                    margin: UiRect::horizontal(Val::Px(12.0)),
                    ..default()
                },
                Act::Set(choice),
            ))
            .with_children(|s| {
                s.spawn(spot(0.0, high / 2.0 - 13.0, wide, 26.0))
                    .with_children(|groove| {
                        groove.spawn(self.frame("track"));
                        groove
                            .spawn(Node {
                                overflow: Overflow::clip(),
                                ..spot(12.0, 9.0, wide - 24.0, 8.0)
                            })
                            .with_child((
                                Node {
                                    width: Val::Percent(share * 100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                self.gauge(Fill::Learning),
                                Feed([1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                                Slides(choice, 0.0),
                            ));
                    });
                s.spawn((
                    Node {
                        left: Val::Percent(share * 100.0),
                        ..spot(0.0, 0.0, 0.0, high)
                    },
                    Slides(choice, 1.0),
                ))
                .with_children(|knob| {
                    knob.spawn((
                        self.scaled("knob", Vec2::new(0.0, high / 2.0), self.of(0.72, 0.84)),
                        LIGHT,
                    ));
                });
            });
    }

    /// A box that is ticked or not.
    pub fn check(&self, parent: &mut ChildSpawnerCommands, on: bool, act: Act) {
        let size = self.of(40.0, 44.0);
        parent
            .spawn((
                Node {
                    width: Val::Px(size),
                    height: Val::Px(size),
                    flex_shrink: 0.0,
                    ..default()
                },
                act,
            ))
            .with_children(|c| {
                let name = if on { "check_on" } else { "check_off" };
                let at = Vec2::splat(size / 2.0);
                c.spawn((self.scaled(name, at, size / 52.0), LIGHT));
            });
    }

    /// Some words side by side, each at least that wide, one of which holds.
    pub fn choice(&self, parent: &mut ChildSpawnerCommands, all: &[(L, bool, Act)], wide: f32) {
        parent
            .spawn(Node {
                flex_shrink: 0.0,
                ..row(self.of(6.0, 4.0))
            })
            .with_children(|r| {
                for (words, lit, act) in all {
                    self.tab(r, None, words.get(), *lit, act.clone(), wide);
                }
            });
    }

    /// A tab, at least that wide; the open one glows.
    pub fn tab(
        &self,
        parent: &mut ChildSpawnerCommands,
        sign: Option<&str>,
        words: &str,
        lit: bool,
        act: Act,
        wide: f32,
    ) {
        let high = self.of(50.0, 44.0);
        let end = TAB_END * high / self.known("tab_idle").size.y;
        let mut tab = parent.spawn((
            Node {
                min_width: Val::Px(wide),
                height: Val::Px(high),
                padding: UiRect::horizontal(Val::Px(end)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(self.of(9.0, 5.0)),
                flex_shrink: 0.0,
                ..default()
            },
            Stops,
        ));
        if !lit {
            tab.insert(act);
        }
        tab.with_children(|t| {
            let light = if lit {
                Glows { to: 1.0, ..LIGHT }
            } else {
                LIGHT
            };
            let name = if lit { "tab_lit" } else { "tab_idle" };
            t.spawn((self.plate(name, high), light));
            let colour = if lit { BONE } else { DIM };
            if let Some(sign) = sign {
                let colour = if lit { EMBER } else { DIM };
                t.spawn(self.sign(sign, self.of(21.0, 20.0), colour));
            }
            if !words.is_empty() {
                t.spawn(self.write(self.strong(18.0).of(colour).one_line(), words));
            }
        });
    }

    /// A place for a thing: what lies in it glows under the pointer.
    pub fn place<'c>(
        &self,
        parent: &'c mut ChildSpawnerCommands,
        shows: Option<&Shows>,
        size: f32,
        dim: f32,
        more: impl Bundle,
    ) -> EntityCommands<'c> {
        let mut place = parent.spawn((
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            more,
        ));
        place.with_children(|p| {
            let frame = if size > 80.0 { "place" } else { "slot" };
            p.spawn((self.frame(frame), LIGHT));
            if let Some(shows) = shows {
                p.spawn(picture(self.look, shows, size, dim));
            }
        });
        place
    }

    /// A mark of ember: something here waits to be looked at.
    pub fn fresh(&self, parent: &mut ChildSpawnerCommands, at: Vec2, size: f32) {
        parent.spawn((around(at, size / 2.0), self.sign_image("diamond", EMBER)));
    }

    /// Says over everything else what is about to happen, and asks.
    pub fn ask(&self, root: &mut ChildSpawnerCommands, words: &str, yes: Act) {
        self.over(root, 60, Act::Back, |kit, p| {
            let wide = kit.of(520.0, 340.0f32).min(kit.form.size.x - 24.0);
            p.spawn((
                Node {
                    width: Val::Px(wide),
                    padding: UiRect::axes(Val::Px(kit.of(40.0, 24.0)), Val::Px(kit.of(36.0, 26.0))),
                    align_items: AlignItems::Center,
                    ..column(kit.of(26.0, 18.0))
                },
                Stops,
            ))
            .with_children(|sheet| {
                sheet.spawn(kit.glass("card", 1.0));
                sheet.spawn(kit.write(kit.text(19.0).centred(), words));
                sheet.spawn(row(kit.of(18.0, 12.0))).with_children(|r| {
                    let wide = kit.of(180.0, 128.0);
                    kit.button(r, L("算了", "Not now").get(), Act::Back, wide, true);
                    kit.button(r, L("就这样", "Do it").get(), yes, wide, true);
                });
            });
        });
    }

    /// Night over everything below, and something in the middle; a press beside it is `away`.
    pub fn over(
        &self,
        root: &mut ChildSpawnerCommands,
        height: i32,
        away: Act,
        inside: impl FnOnce(&Self, &mut ChildSpawnerCommands),
    ) {
        root.spawn((
            middle(),
            BackgroundColor(Color::srgba(0.004, 0.005, 0.008, 0.72)),
            GlobalZIndex(height),
            away,
        ))
        .with_children(|p| inside(self, p));
    }
}

/// Bronze that answers the pointer with light.
pub const LIGHT: Glows = Glows {
    number: 3,
    from: 1.0,
    to: 1.65,
};

/// A part of a slider that follows the setting: the light in the groove (0) or the knob (1).
#[derive(Component, Clone, Copy)]
pub struct Slides(pub Choice, pub f32);
