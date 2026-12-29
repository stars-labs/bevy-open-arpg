//! The outlines of blows. The ground marking and the effect are drawn from the same
//! numbers that decide who is hit.

use bevy::prelude::*;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum Shape {
    /// In front of the body: metres from its middle, degrees from edge to edge.
    Sweep { reach: f32, arc: f32 },
    /// All around.
    Ring { radius: f32 },
    /// Straight ahead.
    Lane { length: f32, width: f32 },
}

impl Shape {
    /// Circles that cover the outline, for ground that stays harmful: their middles and
    /// their radius.
    pub fn cover(self, from: Vec2, way: Vec2) -> (Vec<Vec2>, f32) {
        match self {
            Self::Ring { radius } => (vec![from], radius),
            Self::Sweep { reach, .. } => (vec![from + way * reach * 0.5], reach * 0.5),
            Self::Lane { length, width } => {
                let radius = width * 0.6;
                let count = (length / (radius * 1.5)).ceil().max(1.0) as usize;
                let step = length / count as f32;
                let middles = (0..count).map(|i| from + way * step * (i as f32 + 0.5));
                (middles.collect(), radius)
            }
        }
    }

    /// Whether a blow from `from` along `way` touches a round body at `to`.
    pub fn touches(self, from: Vec2, way: Vec2, to: Vec2, radius: f32) -> bool {
        let gap = to - from;
        let distance = gap.length();
        match self {
            Self::Sweep { reach, arc } => {
                if distance - radius > reach {
                    return false;
                }
                // Body to body there is no beside.
                if distance < radius + 0.35 {
                    return true;
                }
                let off = way.angle_to(gap).abs();
                let share = (radius / distance).min(1.0).asin();
                off <= arc.to_radians() / 2.0 + share
            }
            Self::Ring { radius: reach } => distance - radius <= reach,
            Self::Lane { length, width } => {
                let along = gap.dot(way);
                let aside = gap.perp_dot(way).abs();
                along >= -radius && along - radius <= length && aside - radius <= width / 2.0
            }
        }
    }

    /// How far it reaches from the middle of the body.
    pub fn reach(self) -> f32 {
        match self {
            Self::Sweep { reach, .. } => reach,
            Self::Ring { radius } => radius,
            Self::Lane { length, .. } => length,
        }
    }

    /// The same outline, larger.
    pub fn grown(self, by: f32) -> Self {
        match self {
            Self::Sweep { reach, arc } => Self::Sweep {
                reach: reach * by,
                arc,
            },
            Self::Ring { radius } => Self::Ring {
                radius: radius * by,
            },
            Self::Lane { length, width } => Self::Lane {
                length: length * by,
                width: width * by,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Vec2 = Vec2::ZERO;
    const AHEAD: Vec2 = Vec2::Y;

    #[test]
    fn a_sweep_reaches_ahead_and_not_behind() {
        let sweep = Shape::Sweep {
            reach: 2.5,
            arc: 120.0,
        };
        let hit = |x: f32, z: f32| sweep.touches(HERE, AHEAD, Vec2::new(x, z), 0.4);
        assert!(hit(0.0, 2.8));
        assert!(!hit(0.0, 3.0));
        assert!(!hit(0.0, -1.5));
        assert!(hit(1.6, 1.2));
        assert!(!hit(1.8, -0.6));
    }

    #[test]
    fn a_lane_is_as_wide_as_it_is_drawn() {
        let lane = Shape::Lane {
            length: 6.0,
            width: 1.6,
        };
        let hit = |x: f32, z: f32| lane.touches(HERE, AHEAD, Vec2::new(x, z), 0.4);
        assert!(hit(0.0, 6.3) && hit(1.1, 3.0) && hit(-1.1, 3.0));
        assert!(!hit(1.3, 3.0) && !hit(0.0, 6.5) && !hit(0.0, -0.6));
    }

    #[test]
    fn a_ring_reaches_everywhere_alike() {
        let ring = Shape::Ring { radius: 3.0 };
        for i in 0..8 {
            let way = Vec2::from_angle(i as f32);
            assert!(ring.touches(HERE, AHEAD, way * 3.3, 0.4));
            assert!(!ring.touches(HERE, AHEAD, way * 3.5, 0.4));
        }
    }
}
