//! Fighting: attacks, what flies and falls, and what a blow does.

mod attack;
mod blow;
mod shape;
mod shot;
#[cfg(test)]
mod trials;
mod wave;
mod zone;

#[cfg(test)]
pub use attack::FEET;
pub use attack::{
    Attack, Blast, Payload, Performed, Power, Source, Swing, Volley, What, Word, held, landing,
    name, start,
};
pub use blow::{Blow, Gift, Hurt, Kind, Side, Vitals};
pub use shape::Shape;
pub use shot::{Landed, Shot};
pub use wave::{Warded, Wave};
pub use zone::{Fallen, Zone};

use crate::actor::{ActSet, BodySet};
use crate::running;
use bevy::prelude::*;

/// Blows have landed; whoever counts them runs after this.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlowSet;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::dice::Dice>()
            .add_message::<Blow>()
            .add_message::<Hurt>()
            .add_message::<Performed>()
            .add_message::<Landed>()
            .add_message::<Fallen>()
            .add_message::<Warded>()
            // Whoever decides runs before the deeds move on; then the bodies are carried
            // and walk, the blows of this moment fall, and at last they land.
            .configure_sets(Update, (ActSet, BodySet, BlowSet).chain())
            .add_systems(
                Update,
                (
                    attack::carry.after(ActSet).before(BodySet),
                    (
                        attack::perform,
                        attack::cut_through,
                        shot::fly,
                        zone::fall,
                        wave::spread,
                        wave::ward,
                        blow::land,
                        blow::endure,
                    )
                        .chain()
                        .in_set(BlowSet),
                )
                    .run_if(running),
            );
    }
}
