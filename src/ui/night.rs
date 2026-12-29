//! A short night between two places: who rises, travels or leaves does so while nothing is
//! seen.

use super::press::Stops;
use crate::door::Curtain;
use crate::wish::Wish;
use bevy::prelude::*;

/// Seconds until it is dark, and until it is light again.
const DUSK: f32 = 0.25;
/// Frames it stays dark after the wish, until the world has changed.
const REST: u8 = 4;

pub fn plugin(app: &mut App) {
    app.init_resource::<Night>().add_systems(Update, pass);
}

#[derive(Resource, Default)]
pub struct Night {
    /// What happens as soon as it is dark.
    wish: Option<Wish>,
    dark: f32,
    rest: u8,
}

impl Night {
    /// Whether it has to be dark for this.
    pub fn hides(wish: &Wish) -> bool {
        matches!(wish, Wish::Rise | Wish::Travel(_) | Wish::Leave)
    }

    pub fn fall(&mut self, wish: Wish) {
        self.wish = Some(wish);
    }
}

#[derive(Component)]
struct Sky;

fn pass(
    mut commands: Commands,
    time: Res<Time<Real>>,
    curtain: Option<Res<Curtain>>,
    mut night: ResMut<Night>,
    mut wishes: MessageWriter<Wish>,
    mut skies: Query<(Entity, &mut BackgroundColor), With<Sky>>,
) {
    let step = time.delta_secs().min(0.05) / DUSK;
    if night.wish.is_some() {
        night.dark = (night.dark + step).min(1.0);
        if night.dark == 1.0
            && let Some(wish) = night.wish.take()
        {
            wishes.write(wish);
            night.rest = REST;
        }
    } else if night.dark == 0.0 {
        return;
    } else if night.rest > 0 {
        night.rest -= 1;
    } else if curtain.is_none() {
        night.dark = (night.dark - step).max(0.0);
    }
    let shade = Color::BLACK.with_alpha(night.dark);
    if let Ok((sky, mut colour)) = skies.single_mut() {
        colour.0 = shade;
        if night.dark == 0.0 {
            commands.entity(sky).despawn();
        }
    } else if night.dark > 0.0 {
        commands.spawn((
            Name::new("Night"),
            Sky,
            Stops,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(shade),
            GlobalZIndex(80),
        ));
    }
}
