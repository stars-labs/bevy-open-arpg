//! The kit of pieces every place is built from: their sizes and ground plans.
//!
//! `tools/blender/kit` makes the meshes and measures the plans from them.

use super::ground::{LOW, TALL};
use crate::data::asset_bytes;
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

/// Side of a plan cell in metres.
const GRAIN: f32 = 0.125;

/// Which part of its surroundings a piece fills, seen from above.
#[derive(Debug)]
pub struct Plan {
    corner: IVec2,
    size: IVec2,
    cells: Box<[u8]>,
}

impl Plan {
    /// What stands at a point of the piece's own axes: `LOW`, `TALL` or nothing.
    pub fn at(&self, local: Vec2) -> u8 {
        let cell = (local / GRAIN).floor().as_ivec2() - self.corner;
        if cell.min_element() < 0 || cell.cmpge(self.size).any() {
            return 0;
        }
        self.cells[(cell.y * self.size.x + cell.x) as usize]
    }
}

/// What becomes of a piece that hides the hero.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum Gives {
    /// It is too slender or too low to hide anybody.
    Stays,
    /// It is taken away above this height, where a surface in its mesh closes it.
    Cut(f32),
    /// It hangs, or nothing would close it: it goes as a whole.
    Goes,
}

#[derive(Debug)]
pub struct Piece {
    pub name: String,
    pub height: f32,
    pub gives: Gives,
    /// How much of its width hides somebody: the crown of a tree is mostly air.
    pub wide: f32,
    /// Farthest point from the middle, seen from above.
    pub reach: f32,
    pub fire: Option<Vec3>,
    /// The piece that holds its flames, if they can go out.
    pub flames: Option<u16>,
    pub plan: Option<Plan>,
}

#[derive(Debug)]
pub struct Kit {
    pieces: Vec<Piece>,
    names: HashMap<String, u16>,
}

#[derive(Deserialize)]
struct PieceRow {
    mesh: usize,
    height: f32,
    reach: f32,
    fire: Option<(f32, f32, f32)>,
    gives: Gives,
    wide: f32,
    plan: Option<PlanRow>,
}

#[derive(Deserialize)]
struct PlanRow {
    x: i32,
    z: i32,
    w: i32,
    h: i32,
    low: String,
    tall: String,
}

impl Kit {
    pub fn load() -> Self {
        let rows: HashMap<String, PieceRow> =
            ron::de::from_bytes(&asset_bytes("models/kit.ron")).expect("kit.ron parses");
        let mut rows: Vec<_> = rows.into_iter().collect();
        rows.sort_by_key(|(_, row)| row.mesh);
        let names: HashMap<String, u16> = rows
            .iter()
            .map(|(name, row)| (name.clone(), row.mesh as u16))
            .collect();
        let pieces = rows
            .into_iter()
            .map(|(name, row)| Piece {
                flames: names.get(&format!("{name}_flames")).copied(),
                name,
                height: row.height,
                gives: row.gives,
                wide: row.wide,
                reach: row.reach,
                fire: row.fire.map(Vec3::from),
                plan: row.plan.map(PlanRow::read),
            })
            .collect();
        Self { pieces, names }
    }

    pub fn len(&self) -> usize {
        self.pieces.len()
    }

    pub fn piece(&self, index: u16) -> &Piece {
        &self.pieces[index as usize]
    }

    pub fn index(&self, name: &str) -> u16 {
        *self
            .names
            .get(name)
            .unwrap_or_else(|| panic!("the kit has no piece {name}"))
    }

    /// All variants of a piece: `rock` gives `rock_1`, `rock_2` and so on.
    pub fn family(&self, name: &str) -> Vec<u16> {
        let mut found: Vec<u16> = self
            .names
            .iter()
            .filter(|(full, _)| {
                full.strip_prefix(name).is_some_and(|rest| {
                    rest.is_empty()
                        || rest
                            .strip_prefix('_')
                            .is_some_and(|n| n.parse::<u8>().is_ok())
                })
            })
            .map(|(_, index)| *index)
            .collect();
        assert!(!found.is_empty(), "the kit has no family {name}");
        found.sort_unstable();
        found
    }
}

impl PlanRow {
    fn read(self) -> Plan {
        let size = IVec2::new(self.w, self.h);
        let mut cells = vec![0; (self.w * self.h) as usize];
        for (rows, flag) in [(&self.low, LOW), (&self.tall, TALL)] {
            for (z, row) in rows.split('/').enumerate() {
                for (x, sign) in row.bytes().enumerate() {
                    if sign == b'#' {
                        cells[z * self.w as usize + x] |= flag;
                    }
                }
            }
        }
        Plan {
            corner: IVec2::new(self.x, self.z),
            size,
            cells: cells.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_stops_sight_and_a_low_wall_only_feet() {
        let kit = Kit::load();
        let plan = |name: &str| kit.piece(kit.index(name)).plan.as_ref().unwrap();
        assert_eq!(plan("wall_1").at(Vec2::ZERO), LOW | TALL);
        assert_eq!(plan("wall_1").at(Vec2::new(0.0, 0.8)), 0);
        let low = plan("parapet_1");
        assert_eq!(low.at(Vec2::ZERO), LOW);
    }

    #[test]
    fn a_door_can_be_walked_through() {
        let kit = Kit::load();
        let door = kit.piece(kit.index("wall_door")).plan.as_ref().unwrap();
        for x in -5..=5 {
            assert_eq!(door.at(Vec2::new(x as f32 * 0.1, 0.0)), 0);
        }
        assert_ne!(door.at(Vec2::new(1.7, 0.0)), 0);
    }

    #[test]
    fn whatever_could_hide_somebody_gives_way_down_to_the_knee() {
        let kit = Kit::load();
        let tall = kit
            .pieces
            .iter()
            .filter(|piece| piece.plan.is_some() && piece.height > 1.7);
        let mut stays: Vec<&str> = tall
            .filter(|piece| piece.gives == Gives::Stays)
            .map(|piece| &*piece.name)
            .collect();
        stays.sort_unstable();
        // Posts, pickets and frames that one sees past, and a well with its thin arch.
        let slender = [
            "candle_tree",
            "fence_2",
            "fence_post",
            "lamp_post",
            "rack",
            "tree_5",
            "well",
        ];
        assert_eq!(stays, slender);
        for piece in &kit.pieces {
            if let Gives::Cut(high) = piece.gives {
                assert!((0.35..0.65).contains(&high), "{}: {high}", piece.name);
            }
        }
    }

    #[test]
    fn families_hold_all_variants_and_nothing_else() {
        let kit = Kit::load();
        assert_eq!(kit.family("wall").len(), 2);
        assert_eq!(kit.family("rock").len(), 6);
        assert_eq!(kit.family("well").len(), 1);
    }
}
