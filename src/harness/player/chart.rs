//! What the player knows of the land: the map page shows how the walls of a chapter's own
//! place run, so a far goal is approached by the road and not along the straight line.

use crate::chapter::ChapterId;
use crate::world::{Ground, ground_of, place};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};

/// Metres between two spots of the map, and the room a body needs there.
const GRAIN: f32 = 0.5;
const BODY: f32 = 0.45;
const FAR: u16 = u16::MAX;

/// Where one can stand in a chapter's place.
struct Lay {
    corner: IVec2,
    size: IVec2,
    free: Vec<bool>,
    /// Whether there is room on the way from a spot to the next one along both axes.
    open: [Vec<bool>; 2],
}

impl Lay {
    fn of(chapter: ChapterId) -> &'static Self {
        static LAYS: [OnceLock<Lay>; 2] = [const { OnceLock::new() }; 2];
        LAYS[chapter as usize].get_or_init(|| {
            let map = place(chapter);
            let spots = map.packs.iter().map(|pack| pack.at());
            let spots = spots.chain([map.anchor("spawn").at()]);
            let (low, high) = spots.fold((Vec2::MAX, Vec2::MIN), |(low, high), at| {
                (low.min(at), high.max(at))
            });
            let (low, high) = (low - 36.0, high + 36.0);
            let ground = ground_of(chapter, low, high);
            let corner = (low / GRAIN).ceil().as_ivec2();
            let size = (high / GRAIN).floor().as_ivec2() - corner;
            // The spots themselves, or as far beside all of them.
            let fits = |aside: Vec2| -> Vec<bool> {
                let nodes = (0..size.y).flat_map(|y| (0..size.x).map(move |x| IVec2::new(x, y)));
                let spots = nodes.map(|node| ((corner + node).as_vec2() + aside) * GRAIN);
                spots.map(|spot| ground.fits(spot, BODY)).collect()
            };
            Self {
                corner,
                size,
                free: fits(Vec2::ZERO),
                open: [fits(Vec2::X / 2.0), fits(Vec2::Y / 2.0)],
            }
        })
    }

    fn index(&self, node: IVec2) -> Option<usize> {
        let local = node - self.corner;
        let inside = local.min_element() >= 0 && local.cmplt(self.size).all();
        inside.then(|| (local.y * self.size.x + local.x) as usize)
    }

    fn is_free(&self, node: IVec2) -> bool {
        self.index(node).is_some_and(|index| self.free[index])
    }

    /// Whether a body gets from a spot to the one beside it: there may be a gap between them
    /// that is too narrow.
    fn joined(&self, a: IVec2, b: IVec2) -> bool {
        let axis = (a.x == b.x) as usize;
        let way = self
            .index(a.min(b))
            .is_some_and(|index| self.open[axis][index]);
        way && self.is_free(a) && self.is_free(b)
    }
}

/// The way to one goal from everywhere.
pub struct Chart {
    lay: &'static Lay,
    /// Steps on foot to the goal.
    steps: Vec<u16>,
}

fn node_of(at: Vec2) -> IVec2 {
    (at / GRAIN).round().as_ivec2()
}

fn around(node: IVec2, reach: i32) -> impl Iterator<Item = IVec2> {
    (-reach..=reach).flat_map(move |x| (-reach..=reach).map(move |y| node + IVec2::new(x, y)))
}

const SIDES: [IVec2; 4] = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];

impl Chart {
    /// The ways to a goal; those to the places of the story are only looked up once.
    pub fn to(chapter: ChapterId, goal: Vec2) -> Arc<Self> {
        type Known = HashMap<(ChapterId, IVec2), Arc<Chart>>;
        static KNOWN: OnceLock<Mutex<Known>> = OnceLock::new();
        let known = KNOWN.get_or_init(Mutex::default);
        let key = (chapter, node_of(goal));
        if let Some(chart) = known.lock().expect("the charts").get(&key) {
            return chart.clone();
        }
        let chart = Arc::new(Self::draw(Lay::of(chapter), key.1));
        let mut known = known.lock().expect("the charts");
        if known.len() > 200 {
            known.clear();
        }
        known.insert(key, chart.clone());
        chart
    }

    fn draw(lay: &'static Lay, goal: IVec2) -> Self {
        let mut steps = vec![FAR; lay.free.len()];
        // What stands on the goal itself is walked up to as close as it goes.
        let far = |node: &IVec2| node.as_vec2().distance(goal.as_vec2());
        let near: Vec<IVec2> = around(goal, 9).filter(|node| lay.is_free(*node)).collect();
        let least = near.iter().map(far).fold(f32::INFINITY, f32::min);
        let ends = near.into_iter().filter(|node| far(node) < least + 0.6);
        let mut open: VecDeque<IVec2> = ends.collect();
        for node in &open {
            steps[lay.index(*node).expect("a free spot")] = 0;
        }
        while let Some(here) = open.pop_front() {
            let next = steps[lay.index(here).expect("a free spot")] + 1;
            for node in SIDES.map(|side| here + side) {
                if let Some(index) = lay.index(node)
                    && steps[index] == FAR
                    && lay.joined(here, node)
                {
                    steps[index] = next;
                    open.push_back(node);
                }
            }
        }
        Self { lay, steps }
    }

    fn left(&self, node: IVec2) -> u16 {
        self.lay.index(node).map_or(FAR, |index| self.steps[index])
    }

    /// The spot some metres farther along the way.
    pub fn ahead(&self, at: Vec2, metres: f32) -> Option<Vec2> {
        // The nearest spot with a way: one from where it is shorter may lie behind a wall.
        let aside = |node: &IVec2| (node.as_vec2() * GRAIN).distance(at);
        let mut here = around(node_of(at), 3)
            .filter(|node| self.left(*node) != FAR)
            .min_by(|a, b| aside(a).total_cmp(&aside(b)))?;
        let mut gone = 0.0;
        while gone < metres {
            let next = around(here, 1).min_by_key(|node| self.left(*node))?;
            if self.left(next) >= self.left(here) {
                break;
            }
            gone += next.as_vec2().distance(here.as_vec2()) * GRAIN;
            here = next;
        }
        Some(here.as_vec2() * GRAIN)
    }
}

/// Follows a way around what stands there.
#[derive(Default)]
pub struct Feet {
    corners: Vec<Vec2>,
    goal: Vec2,
    planned: f32,
    chart: Option<(Vec2, Arc<Chart>)>,
}

impl Feet {
    /// The direction to walk now in order to get somewhere.
    pub fn toward(
        &mut self,
        ground: &Ground,
        chapter: ChapterId,
        at: Vec2,
        goal: Vec2,
        now: f32,
    ) -> Vec2 {
        let moved = self.goal.distance(goal) > 0.8;
        if self.corners.is_empty() || moved || now - self.planned > 0.5 {
            self.goal = goal;
            self.planned = now;
            let near = at.distance(goal) < 12.0;
            let mut next = goal;
            self.corners = if near && ground.clear_way(at, goal, BODY) {
                vec![goal]
            } else {
                // From afar it does not matter that somebody has moved a little.
                let slack = (at.distance(goal) * 0.2).max(0.3);
                let known = self.chart.as_ref();
                if known.is_none_or(|(own, _)| own.distance(goal) > slack) {
                    self.chart = Some((goal, Chart::to(chapter, goal)));
                }
                let (_, chart) = self.chart.as_ref().expect("a chart");
                next = chart.ahead(at, 9.0).unwrap_or(goal);
                ground.path(at, next, BODY - 0.01)
            };
            if self.corners.is_empty() {
                let out = out_of_gap(ground, at, next);
                self.corners
                    .push(out.unwrap_or_else(|| ground.free_near(at, BODY - 0.01)));
            }
        }
        while self.corners.first().is_some_and(|c| c.distance(at) < 0.25) {
            self.corners.remove(0);
        }
        let next = self.corners.first().copied();
        next.map_or(Vec2::ZERO, |corner| (corner - at).normalize_or_zero())
    }
}

/// Where to walk in a gap between stones, which is too narrow for the search of a way: in some
/// direction a few steps lead to where one begins. None where there is room for a step: then
/// it is the closest place to a goal that nobody can reach.
fn out_of_gap(ground: &Ground, at: Vec2, goal: Vec2) -> Option<Vec2> {
    let here = node_of(at);
    let mut sides = around(here, 1).filter(|node| *node != here);
    if sides.any(|node| ground.clear_way(at, node.as_vec2() * GRAIN, BODY - 0.01)) {
        return None;
    }
    let steps = (0..16).map(|i| {
        let there = at + Vec2::from_angle(i as f32 / 16.0 * std::f32::consts::TAU) * 3.0;
        (ground.walk(at, there - at, BODY - 0.03), there)
    });
    let mut steps: Vec<(Vec2, Vec2)> = steps.collect();
    steps.sort_by(|a, b| b.0.distance(at).total_cmp(&a.0.distance(at)));
    let out = steps
        .iter()
        .find(|(end, _)| !ground.path(*end, goal, BODY - 0.01).is_empty());
    out.map(|(_, there)| *there)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_to_the_sealed_door_leads_up_the_stairs() {
        let map = place(ChapterId::AshenReliquary);
        let chart = Chart::to(ChapterId::AshenReliquary, map.anchor("gate").at());
        // Behind the wall beside the door it is near as the crow flies, but not on foot.
        let mut at = map.anchor("fortune").at();
        let mut stairs = false;
        for _ in 0..60 {
            at = chart.ahead(at, 3.0).expect("a way");
            stairs |= at.distance(Vec2::new(0.0, -12.0)) < 4.0;
        }
        assert!(stairs, "not over the stairs");
        assert!(at.distance(map.anchor("gate").at()) < 5.0, "ends at {at}");
    }

    #[test]
    fn feet_go_round_a_tent_on_one_side_of_it() {
        let (chapter, bell) = (ChapterId::HollowBastion, Vec2::new(40.6, -44.0));
        let ground = ground_of(chapter, Vec2::new(-60.0, -10.0), Vec2::new(50.0, 70.0));
        for from in [(-9.2, 30.4), (-8.6, 29.2), (-10.0, 31.7), (-10.4, 31.9)] {
            for pace in [5.8, 6.4, 6.8, 7.4] {
                let from = Vec2::from(from);
                let (mut feet, mut at) = (Feet::default(), from);
                for step in 0..480 {
                    let way = feet.toward(&ground, chapter, at, bell, step as f32 / 60.0);
                    at = ground.walk(at, way * pace / 60.0, 0.42);
                }
                assert!(
                    at.distance(from) > 15.0,
                    "from {from} at {pace} m/s only to {at}"
                );
            }
        }
    }

    #[test]
    fn feet_get_out_of_a_gap_between_stones() {
        let (one, two) = (ChapterId::AshenReliquary, ChapterId::HollowBastion);
        let mut gaps = 0;
        for (chapter, x, z) in [
            (one, -36.8, -11.6),
            (two, -209.0, 121.0),
            (two, -159.0, 202.0),
        ] {
            let middle = Vec2::new(x, z);
            let ground = ground_of(chapter, middle - 24.0, middle + 24.0);
            let goal = ground.free_near(middle + Vec2::X * 9.0, 0.6);
            for i in 0..225 {
                let from = middle + Vec2::new((i % 15 - 7) as f32, (i / 15 - 7) as f32) * 0.15;
                if !ground.fits(from, 0.42) || out_of_gap(&ground, from, goal).is_none() {
                    continue;
                }
                gaps += 1;
                let (mut feet, mut at) = (Feet::default(), from);
                for step in 0..240 {
                    let way = feet.toward(&ground, chapter, at, goal, step as f32 / 60.0);
                    at = ground.walk(at, way * 0.1, 0.42);
                }
                assert!(at.distance(from) > 3.0, "from {from} only to {at}");
            }
        }
        assert!(gaps > 0, "there is none");
    }
}
