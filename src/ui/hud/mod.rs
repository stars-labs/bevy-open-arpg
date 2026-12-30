//! What is seen while the game runs.

pub mod bar;
pub mod edge;
pub mod hint;
pub mod map;
pub mod say;
pub mod top;
pub mod touch;
pub mod world;

use super::look::{Form, Look};
use super::paint::Fade;
use crate::hero::{Arsenal, ClassId, Hero};
use crate::lang::Lang;
use crate::world::ViewRig;
use crate::{GameState, Page};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_plugins((
        bar::plugin,
        edge::plugin,
        hint::plugin,
        map::plugin,
        say::plugin,
        top::plugin,
        touch::plugin,
        world::plugin,
    ))
    .add_systems(
        Update,
        (raise, make_way)
            .chain()
            .in_set(Shown)
            .run_if(in_state(GameState::Playing)),
    );
}

/// Everything here is up to date after this set.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Shown;

/// Holds everything of the play.
#[derive(Component)]
pub struct Hud;

/// For whom the interface was built, and in which language.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Built(Form, Lang, ClassId);

/// Puts everything up once the story has opened, and again when the window, the language or
/// the hero is another.
fn raise(
    mut commands: Commands,
    rig: Res<ViewRig>,
    look: Res<Look>,
    form: Res<Form>,
    atlas: Res<map::Atlas>,
    hero: Query<&Arsenal, With<Hero>>,
    old: Query<Entity, With<Hud>>,
    mut built: Local<Option<Built>>,
) {
    let Ok(arsenal) = hero.single() else {
        return;
    };
    if rig.opening() {
        return;
    }
    let now = Built(*form, Lang::current(), arsenal.class.id);
    if *built == Some(now) && !old.is_empty() {
        return;
    }
    *built = Some(now);
    for old in &old {
        commands.entity(old).despawn();
    }
    commands
        .spawn((
            Name::new("Hud"),
            Hud,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Fade(1.0),
            DespawnOnExit(GameState::Playing),
        ))
        .with_children(|root| {
            world::build(root, &look, &form);
            if form.touch {
                touch::build(root, &look, &form, arsenal.class);
            } else {
                bar::build(root, &look, &form, arsenal.class);
            }
            map::build(root, &look, &form, &atlas);
            edge::build(root, &look, &form);
        });
}

/// Steps aside while a page is open.
fn make_way(
    time: Res<Time<Real>>,
    page: Res<State<Page>>,
    mut hud: Query<(&mut Fade, &mut Visibility), With<Hud>>,
) {
    let goal = if *page.get() == Page::None { 1.0 } else { 0.0 };
    for (mut fade, mut shown) in &mut hud {
        if fade.0 != goal {
            let step = time.delta_secs() / 0.16;
            fade.0 = if fade.0 < goal {
                (fade.0 + step).min(goal)
            } else {
                (fade.0 - step).max(goal)
            };
        }
        let want = if fade.0 > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *shown != want {
            *shown = want;
        }
    }
}
