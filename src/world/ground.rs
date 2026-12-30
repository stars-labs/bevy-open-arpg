//! The ground as the rules know it: height, and what stops feet, sight and shots.
//!
//! Every chunk holds a lattice of heights (the same one the terrain mesh is
//! drawn from) and a grid of quarter-metre cells filled from the ground plans
//! of the pieces that stand there. All movement, sight and path finding asks
//! this one structure, so the rules cannot disagree with the picture.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Side of a chunk in metres.
pub const CHUNK: f32 = 32.0;
/// Distance between height samples.
pub const STEP: f32 = 0.5;
/// Height samples per chunk side, both borders included.
pub const SAMPLES: usize = (CHUNK / STEP) as usize + 1;
/// Side of a cell in metres.
pub const CELL: f32 = 0.25;
/// Cells per chunk side.
pub const CELLS: usize = (CHUNK / CELL) as usize;

/// Stops feet, not sight: rubble, parapets, tombs.
pub const LOW: u8 = 1;
/// Stops feet, sight and shots: walls, piers, big rocks.
pub const TALL: u8 = 2;
/// Too steep to climb.
pub const STEEP: u8 = 4;
/// Deep water.
pub const WATER: u8 = 8;
/// A drop.
pub const DROP: u8 = 16;

pub struct GroundChunk {
    pub heights: Box<[f32]>,
    pub cells: Box<[u8]>,
}

impl GroundChunk {
    #[cfg(any(test, feature = "harness"))]
    pub fn flat() -> Self {
        Self {
            heights: vec![0.0; SAMPLES * SAMPLES].into(),
            cells: vec![0; CELLS * CELLS].into(),
        }
    }
}

#[derive(Resource, Default)]
pub struct Ground {
    chunks: HashMap<IVec2, GroundChunk>,
    /// Doors that are closed: their names and the cells from corner to corner.
    doors: Vec<(&'static str, IVec2, IVec2)>,
}

pub fn chunk_of(at: Vec2) -> IVec2 {
    (at / CHUNK).floor().as_ivec2()
}

fn cell_of(at: Vec2) -> IVec2 {
    (at / CELL).floor().as_ivec2()
}

fn cell_middle(cell: IVec2) -> Vec2 {
    (cell.as_vec2() + 0.5) * CELL
}

impl Ground {
    pub fn insert(&mut self, chunk: IVec2, data: GroundChunk) {
        self.chunks.insert(chunk, data);
    }

    pub fn remove(&mut self, chunk: IVec2) {
        self.chunks.remove(&chunk);
    }

    pub fn clear(&mut self) {
        self.chunks.clear();
        self.doors.clear();
    }

    /// Closes a way: nobody passes or sees through until it is opened.
    pub fn close(&mut self, door: &'static str, low: Vec2, high: Vec2) {
        self.doors.push((door, cell_of(low), cell_of(high)));
    }

    pub fn open(&mut self, door: &str) {
        self.doors.retain(|(name, ..)| *name != door);
    }

    /// Level ground, `half` squares to every side of the middle.
    #[cfg(any(test, feature = "harness"))]
    pub fn flat(half: i32) -> Self {
        let mut ground = Self::default();
        for z in -half..half {
            for x in -half..half {
                ground.insert(IVec2::new(x, z), GroundChunk::flat());
            }
        }
        ground
    }

    /// A piece of ground that rises towards the south: so many metres for every one.
    #[cfg(test)]
    pub fn slope(rise: f32) -> Self {
        let mut chunk = GroundChunk::flat();
        for (i, height) in chunk.heights.iter_mut().enumerate() {
            *height = (i / SAMPLES) as f32 * STEP * rise;
        }
        let mut ground = Self::default();
        ground.insert(IVec2::ZERO, chunk);
        ground
    }

    /// Fills a rectangle with something that stands in the way.
    #[cfg(test)]
    pub fn block(&mut self, low: Vec2, high: Vec2, kind: u8) {
        let side = CELLS as i32;
        let (low, high) = (cell_of(low), cell_of(high));
        for z in low.y..high.y {
            for x in low.x..high.x {
                let cell = IVec2::new(x, z);
                let chunk = cell.div_euclid(IVec2::splat(side));
                if let Some(data) = self.chunks.get_mut(&chunk) {
                    let local = cell - chunk * side;
                    data.cells[(local.y * side + local.x) as usize] = kind;
                }
            }
        }
    }

    /// Whether the square around a point is built.
    pub fn there(&self, at: Vec2) -> bool {
        self.chunks.contains_key(&chunk_of(at))
    }

    /// Height of the drawn surface: the two triangles of a lattice square.
    pub fn height(&self, at: Vec2) -> f32 {
        let chunk = chunk_of(at);
        let Some(data) = self.chunks.get(&chunk) else {
            return 0.0;
        };
        let local = (at - chunk.as_vec2() * CHUNK) / STEP;
        let last = (SAMPLES - 2) as f32;
        let corner = local.floor().clamp(Vec2::ZERO, Vec2::splat(last));
        let part = (local - corner).clamp(Vec2::ZERO, Vec2::ONE);
        let (x, z) = (corner.x as usize, corner.y as usize);
        let h = |x: usize, z: usize| data.heights[z * SAMPLES + x];
        let (a, b, c, d) = (h(x, z), h(x + 1, z), h(x, z + 1), h(x + 1, z + 1));
        if part.x + part.y <= 1.0 {
            a + (b - a) * part.x + (c - a) * part.y
        } else {
            d + (c - d) * (1.0 - part.x) + (b - d) * (1.0 - part.y)
        }
    }

    /// Puts a point of the plan onto the ground.
    pub fn place(&self, at: Vec2) -> Vec3 {
        Vec3::new(at.x, self.height(at), at.y)
    }

    fn cell(&self, cell: IVec2) -> u8 {
        for (_, low, high) in &self.doors {
            if cell.cmpge(*low).all() && cell.cmple(*high).all() {
                return TALL;
            }
        }
        let side = CELLS as i32;
        let chunk = cell.div_euclid(IVec2::splat(side));
        self.chunks.get(&chunk).map_or(0, |data| {
            let local = cell - chunk * side;
            data.cells[(local.y * side + local.x) as usize]
        })
    }

    /// Whether a body of this radius fits here.
    pub fn fits(&self, at: Vec2, radius: f32) -> bool {
        let (low, high) = (cell_of(at - radius), cell_of(at + radius));
        for z in low.y..=high.y {
            for x in low.x..=high.x {
                let cell = IVec2::new(x, z);
                if self.cell(cell) != 0 && nearest_in_cell(cell, at).distance(at) < radius {
                    return false;
                }
            }
        }
        true
    }

    /// Walks a body along `delta`; it slides along what it touches.
    pub fn walk(&self, from: Vec2, delta: Vec2, radius: f32) -> Vec2 {
        let length = delta.length();
        if length < 1e-6 {
            return self.push_out(from, radius);
        }
        let steps = (length / (radius * 0.4).min(0.12)).ceil().max(1.0);
        let step = delta / steps;
        let mut at = from;
        for _ in 0..steps as usize {
            let next = self.push_out(at + step, radius);
            // Never let the push carry a body through a wall.
            if next.distance(at) > step.length() * 2.5 + 0.02 && self.fits(at, radius * 0.98) {
                break;
            }
            // Nor squeeze it into a gap that is narrower than itself.
            let slim = radius * 0.9;
            if !self.fits(next, slim) && self.fits(at, slim) {
                break;
            }
            at = next;
        }
        at
    }

    /// The way on for feet that run straight against something: around its nearer corner,
    /// if that is no more than a step aside. Before a wall they just stop.
    pub fn around(&self, at: Vec2, ahead: Vec2, radius: f32) -> Vec2 {
        let on = self.walk(at, ahead * 0.2, radius).distance(at);
        if on > 0.08 {
            return ahead;
        }
        let asides = [0.3, 0.6, 0.9, 1.2].into_iter().flat_map(|far| [far, -far]);
        let leads_on = |aside: &f32| {
            let corner = at + ahead.perp() * *aside;
            self.clear_way(at, corner, radius)
                && self.clear_way(corner, corner + ahead * 0.9, radius)
        };
        let aside = asides.into_iter().find(leads_on);
        aside.map_or(ahead, |aside| ahead.perp() * aside.signum())
    }

    fn push_out(&self, mut at: Vec2, radius: f32) -> Vec2 {
        for _ in 0..4 {
            let (low, high) = (cell_of(at - radius), cell_of(at + radius));
            let mut worst: Option<(f32, Vec2)> = None;
            for z in low.y..=high.y {
                for x in low.x..=high.x {
                    let cell = IVec2::new(x, z);
                    if self.cell(cell) == 0 {
                        continue;
                    }
                    let near = nearest_in_cell(cell, at);
                    let away = at - near;
                    let distance = away.length();
                    let (depth, direction) = if distance > 1e-4 {
                        (radius - distance, away / distance)
                    } else {
                        let out = at - cell_middle(cell);
                        (radius, self.way_out(cell, out))
                    };
                    if depth > 1e-4 && worst.is_none_or(|(most, _)| depth > most) {
                        worst = Some((depth, direction));
                    }
                }
            }
            let Some((depth, direction)) = worst else {
                break;
            };
            at += direction * depth;
        }
        at
    }

    /// For a body whose middle is inside a blocked cell: the open side next to it.
    fn way_out(&self, cell: IVec2, lean: Vec2) -> Vec2 {
        [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
            .into_iter()
            .filter(|side| self.cell(cell + *side) == 0)
            .map(|side| side.as_vec2())
            .max_by(|a, b| a.dot(lean).total_cmp(&b.dot(lean)))
            .unwrap_or_else(|| lean.normalize_or(Vec2::X))
    }

    /// The first point on the way where something of the given kinds stands.
    pub fn first_hit(&self, from: Vec2, to: Vec2, kinds: u8) -> Option<Vec2> {
        let line = to - from;
        let length = line.length();
        if length < 1e-6 {
            return None;
        }
        let way = line / length;
        let mut cell = cell_of(from);
        let sign = IVec2::new(
            if way.x > 0.0 { 1 } else { -1 },
            if way.y > 0.0 { 1 } else { -1 },
        );
        let edge = |axis: usize, cell: IVec2| {
            let border = (cell[axis] + (sign[axis] > 0) as i32) as f32 * CELL;
            if way[axis].abs() < 1e-8 {
                f32::INFINITY
            } else {
                (border - from[axis]) / way[axis]
            }
        };
        let mut travelled = 0.0;
        while travelled <= length {
            if self.cell(cell) & kinds != 0 {
                return Some(from + way * travelled);
            }
            let (x, y) = (edge(0, cell), edge(1, cell));
            if x < y {
                travelled = x;
                cell.x += sign.x;
            } else {
                travelled = y;
                cell.y += sign.y;
            }
        }
        None
    }

    pub fn sees(&self, from: Vec2, to: Vec2) -> bool {
        self.first_hit(from, to, TALL).is_none()
    }

    /// The closest place where a body fits, looking up to eight metres around.
    pub fn free_near(&self, at: Vec2, radius: f32) -> Vec2 {
        closest(at, |spot| self.fits(*spot, radius)).unwrap_or(at)
    }

    /// Whether a body can walk the straight line.
    pub fn clear_way(&self, from: Vec2, to: Vec2, radius: f32) -> bool {
        self.clear_past(from, to, radius, &[])
    }

    fn clear_past(&self, from: Vec2, to: Vec2, radius: f32, others: &Others) -> bool {
        let line = to - from;
        let count = (line.length() / CELL).ceil().max(1.0);
        (1..=count as usize)
            .all(|i| self.fits_among(from + line * (i as f32 / count), radius, others))
    }

    /// Whether a body fits between others, who give way a little.
    fn fits_among(&self, at: Vec2, radius: f32, others: &Others) -> bool {
        let clear = |(spot, wide): &(Vec2, f32)| spot.distance(at) > (wide + radius) * 0.9;
        self.fits(at, radius) && others.iter().all(clear)
    }

    /// Way around obstacles as corner points, the goal last. Goes to the
    /// closest reachable place when the goal itself cannot be reached.
    pub fn path(&self, from: Vec2, to: Vec2, radius: f32) -> Vec<Vec2> {
        self.path_past(from, to, radius, &[])
    }

    /// The same around others who stand there.
    pub fn path_past(&self, from: Vec2, to: Vec2, radius: f32, others: &Others) -> Vec<Vec2> {
        let (way, shut_in) = self.search(from, to, radius, others, false);
        if !shut_in {
            return way;
        }
        // Feet slide through gaps in which no spot of the grid leaves room for the body, and
        // so get behind an altar where the grid knows no way out.
        let (slid, _) = self.search(from, to, radius, others, true);
        let gap = |way: &[Vec2]| way.last().unwrap_or(&from).distance(to);
        if gap(&slid) < gap(&way) { slid } else { way }
    }

    /// The way over a grid, and whether it ends early because all sides are shut. With
    /// `slide` feet try how far they get where a spot leaves too little room.
    fn search(
        &self,
        from: Vec2,
        to: Vec2,
        radius: f32,
        others: &Others,
        slide: bool,
    ) -> (Vec<Vec2>, bool) {
        const LIMIT: usize = 9_000;
        let fits = |at: Vec2, radius: f32| self.fits_among(at, radius, others);
        let goal = closest(to, |spot| fits(*spot, radius)).unwrap_or(to);
        if self.clear_past(from, goal, radius, others) {
            return (vec![goal], false);
        }
        let guess = |at: Vec2| {
            let d = (at - goal).abs() / GRAIN;
            (d.max_element() * 10.0 + d.min_element() * 4.14) as i32
        };
        let start = (from / GRAIN).round().as_ivec2();
        let mut open = BinaryHeap::new();
        // What it costs to get to a spot, from which one, and where the body stands there.
        let mut best: HashMap<IVec2, (i32, IVec2, Vec2)> = HashMap::default();
        // Feet begin where they are. The grid is asked from the spot beside them, so that its
        // answer does not change with every step they take.
        let begin = if slide { from } else { start.as_vec2() * GRAIN };
        best.insert(start, (0, start, begin));
        open.push(Reverse((guess(begin), start.x, start.y)));
        // Measured to what is wanted: the room beside it may be shut on all sides.
        let (mut nearest, mut gap) = (start, begin.distance_squared(to));
        let mut arrived = false;
        let mut seen = 0;
        while let Some(Reverse((_, x, y))) = open.pop() {
            let here = IVec2::new(x, y);
            let (cost, _, at) = best[&here];
            arrived = guess(at) <= 10;
            if arrived || at.distance_squared(to) < gap {
                (nearest, gap) = (here, at.distance_squared(to));
            }
            if arrived {
                break;
            }
            seen += 1;
            if seen > LIMIT {
                break;
            }
            for (dx, dy, price) in STEPS {
                let next = here + IVec2::new(dx, dy);
                let total = cost + price as i32;
                if best.get(&next).is_some_and(|(known, ..)| *known <= total) {
                    continue;
                }
                let mut there = next.as_vec2() * GRAIN;
                if !fits(there, radius) || !fits((at + there) / 2.0, radius) {
                    let aside = GRAIN / 2.0;
                    if !slide || !fits(there, radius - aside) {
                        continue;
                    }
                    let end = self.walk(at, there - at, radius);
                    if end.distance(there) > aside {
                        continue;
                    }
                    there = end;
                }
                best.insert(next, (total, here, there));
                open.push(Reverse((total + guess(there), next.x, next.y)));
            }
        }
        let mut corners = Vec::new();
        let mut here = nearest;
        while here != start {
            let (_, before, at) = best[&here];
            corners.push(at);
            here = before;
        }
        corners.reverse();
        if arrived {
            corners.push(goal);
        }
        let way = self.straighten(from, corners, radius, others);
        (way, !arrived && seen <= LIMIT)
    }

    /// Drops every corner that can be skipped in a straight line.
    fn straighten(
        &self,
        from: Vec2,
        corners: Vec<Vec2>,
        radius: f32,
        others: &Others,
    ) -> Vec<Vec2> {
        let mut way = Vec::new();
        let (mut here, mut next) = (from, 0);
        while next < corners.len() {
            let mut far = next;
            let mut probe = corners.len() - 1;
            while probe > next {
                if self.clear_past(here, corners[probe], radius, others) {
                    far = probe;
                    break;
                }
                probe = next + (probe - next) / 2;
            }
            here = corners[far];
            way.push(here);
            next = far + 1;
        }
        way
    }
}

fn nearest_in_cell(cell: IVec2, at: Vec2) -> Vec2 {
    let low = cell.as_vec2() * CELL;
    at.clamp(low, low + CELL)
}

/// Others who stand on the ground: where, and half their width.
pub type Others = [(Vec2, f32)];

/// Metres between the spots a way is searched over.
const GRAIN: f32 = 0.5;
/// The steps from one spot to the next, and what each costs.
const STEPS: [(i32, i32, u16); 8] = [
    (1, 0, 10),
    (-1, 0, 10),
    (0, 1, 10),
    (0, -1, 10),
    (1, 1, 14),
    (1, -1, 14),
    (-1, 1, 14),
    (-1, -1, 14),
];
/// So many spots are no room but a gap between stones.
const GAP: usize = 100;

/// The first place of which that is true, in rings up to eight metres around one.
fn closest(at: Vec2, good: impl Fn(&Vec2) -> bool) -> Option<Vec2> {
    let rings = (1..=32).flat_map(|ring| {
        let count = 6 + ring * 4;
        (0..count).map(move |i| {
            let angle = i as f32 / count as f32 * std::f32::consts::TAU;
            at + Vec2::from_angle(angle) * (ring as f32 * CELL)
        })
    });
    std::iter::once(at).chain(rings).find(good)
}

/// Walking distance to the hero for every half metre around, so that a pack
/// can come through doors without a path search for each body.
#[derive(Resource)]
pub struct Trail {
    corner: IVec2,
    steps: Box<[u16]>,
    /// The hero stands where no feet lead out.
    shut_in: bool,
}

impl Trail {
    const GRAIN: f32 = 0.5;
    const SIDE: i32 = 120;
    const FAR: u16 = u16::MAX;
    /// Metres the hero may have gone since the steps were counted.
    const STALE: f32 = 2.5;
    /// Half the width of whoever goes there; [`Room`] knows it too.
    pub const BODY: f32 = 0.42;

    pub fn refresh(&mut self, ground: &Ground, target: Vec2) {
        let middle = (target / Self::GRAIN).round().as_ivec2();
        self.corner = middle - Self::SIDE / 2;
        self.steps.fill(Self::FAR);
        let room = Room::around(ground, self.corner * 2, Self::SIDE * 2);
        let mut front = BinaryHeap::new();
        let index = |local: IVec2| (local.y * Self::SIDE + local.x) as usize;
        let start = middle - self.corner;
        self.steps[index(start)] = 0;
        front.push(Reverse((0u16, start.x, start.y)));
        while let Some(Reverse((cost, x, y))) = front.pop() {
            let here = IVec2::new(x, y);
            if self.steps[index(here)] < cost || cost > 1_400 {
                continue;
            }
            for (dx, dy, price) in STEPS {
                let next = here + IVec2::new(dx, dy);
                if next.min_element() < 0 || next.max_element() >= Self::SIDE {
                    continue;
                }
                let total = cost + price;
                if self.steps[index(next)] <= total {
                    continue;
                }
                // A gap between two spots with room can still be too narrow. The hero may
                // stand closer to a wall than the spot next to them.
                let (from, to) = (self.corner + here, self.corner + next);
                if !room.fits(to * 2) || (here != start && !room.fits(from + to)) {
                    continue;
                }
                self.steps[index(next)] = total;
                front.push(Reverse((total, next.x, next.y)));
            }
        }
        let reached = self.steps.iter().filter(|steps| **steps != Self::FAR);
        self.shut_in = reached.take(GAP).count() < GAP;
    }

    /// Where the hero stood when it was last renewed.
    pub fn target(&self) -> Vec2 {
        (self.corner + Self::SIDE / 2).as_vec2() * Self::GRAIN
    }

    fn cost(&self, node: IVec2) -> u16 {
        let local = node - self.corner;
        if local.min_element() < 0 || local.max_element() >= Self::SIDE {
            return Self::FAR;
        }
        self.steps[(local.y * Self::SIDE + local.x) as usize]
    }

    /// Metres to walk to the hero, if there is a way.
    pub fn distance(&self, at: Vec2) -> Option<f32> {
        let cost = self.cost((at / Self::GRAIN).round().as_ivec2());
        (cost != Self::FAR).then_some(cost as f32 / 10.0 * Self::GRAIN)
    }

    /// Whether feet find a way between the hero and a place. To somebody who is shut in
    /// every place is as good.
    pub fn leads_to(&self, ground: &Ground, at: Vec2) -> bool {
        let corner = (at / Self::GRAIN).floor().as_ivec2();
        let mut nodes = [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE]
            .into_iter()
            .map(|side| corner + side);
        let joined = |node: IVec2| {
            let spot = node.as_vec2() * Self::GRAIN;
            self.cost(node) != Self::FAR && ground.clear_way(at, spot, Self::BODY * 0.95)
        };
        self.shut_in || nodes.any(joined)
    }

    /// The way the hero has to go to a place, as corner points: the same steps read
    /// backwards. Where no feet get to, it ends beside it, on the side with the shorter way.
    pub fn lead(&self, ground: &Ground, from: Vec2, to: Vec2) -> Vec<Vec2> {
        if ground.clear_way(from, to, Self::BODY) {
            return vec![to];
        }
        let goal = (to / Self::GRAIN).round().as_ivec2();
        let local = goal - self.corner;
        let outside = local.min_element() < 1 || local.max_element() >= Self::SIDE - 1;
        // Behind an altar into which feet have slid these steps know no way out.
        if self.shut_in || outside || self.target().distance(from) > Self::STALE {
            return ground.path(from, to, Self::BODY);
        }
        let spot = |node: IVec2| node.as_vec2() * Self::GRAIN;
        let beside = (-1..=1).flat_map(|y| (-1..=1).map(move |x| goal + IVec2::new(x, y)));
        let joined = beside
            .filter(|node| self.cost(*node) != Self::FAR)
            .filter(|node| ground.clear_way(spot(*node), to, Self::BODY))
            .min_by_key(|node| self.cost(*node));
        let mut way = Vec::new();
        way.extend(joined.map(|_| to));
        let mut here = joined.unwrap_or_else(|| self.beside(to));
        let start = self.corner + Self::SIDE / 2;
        while here != start {
            way.push(spot(here));
            let before = STEPS.into_iter().map(|(x, y, price)| {
                let other = here + IVec2::new(x, y);
                (other, self.cost(other).saturating_add(price))
            });
            // The step that led here: a gap between two spots with room can be too narrow.
            let led = before
                .filter(|(_, cost)| *cost == self.cost(here))
                .map(|(other, _)| other)
                .find(|other| {
                    let middle = (spot(here) + spot(*other)) / 2.0;
                    *other == start || ground.fits(middle, Self::BODY)
                });
            let Some(before) = led else { break };
            here = before;
        }
        way.reverse();
        ground.straighten(from, way, Self::BODY, &[])
    }

    /// Of the spots that feet get to and that lie about as close to a place as the closest, the
    /// one with the shortest way.
    fn beside(&self, at: Vec2) -> IVec2 {
        let nodes = || {
            let all = self.steps.iter().enumerate();
            all.filter(|(_, cost)| **cost != Self::FAR)
                .map(|(i, cost)| {
                    let node =
                        self.corner + IVec2::new(i as i32 % Self::SIDE, i as i32 / Self::SIDE);
                    ((node.as_vec2() * Self::GRAIN).distance(at), *cost, node)
                })
        };
        let least = nodes().map(|(gap, ..)| gap).fold(f32::INFINITY, f32::min);
        nodes()
            .filter(|(gap, ..)| *gap <= least + Self::GRAIN)
            .min_by_key(|(_, cost, _)| *cost)
            .map_or(self.corner + Self::SIDE / 2, |(.., node)| node)
    }

    /// The closest place where a body fits and from which feet lead to the hero: whoever
    /// joins a fight does not come out behind a wall.
    pub fn free_near(&self, ground: &Ground, at: Vec2, radius: f32) -> Vec2 {
        let open = |spot: &Vec2| ground.fits(*spot, radius) && self.leads_to(ground, *spot);
        closest(at, open).unwrap_or_else(|| ground.free_near(at, radius))
    }

    /// Direction of the next step towards the hero.
    pub fn way(&self, at: Vec2) -> Option<Vec2> {
        let node = (at / Self::GRAIN).round().as_ivec2();
        let mut best = (self.cost(node), IVec2::ZERO);
        for x in -2..=2 {
            for y in -2..=2 {
                let side = IVec2::new(x, y);
                let cost = self.cost(node + side);
                if cost < best.0 {
                    best = (cost, side);
                }
            }
        }
        if best.0 == Self::FAR || best.1 == IVec2::ZERO {
            return None;
        }
        ((node + best.1).as_vec2() * Self::GRAIN - at).try_normalize()
    }
}

/// Where the body of a [`Trail`] fits, for all corners between the cells of a square at once.
struct Room {
    low: IVec2,
    side: i32,
    /// For every corner the number of blocked cells to its left and above.
    sums: Vec<u32>,
}

impl Room {
    /// Cells to each side that a body on a corner touches: the next two, for every width
    /// between 0.36 and 0.5 metres.
    const REACH: i32 = 2;

    /// For the corners from `low` on, in cells.
    fn around(ground: &Ground, low: IVec2, count: i32) -> Self {
        let low = low - Self::REACH;
        let side = count + 2 * Self::REACH + 1;
        let mut sums = vec![0; (side * side) as usize];
        for y in 1..side {
            let mut row = 0;
            for x in 1..side {
                row += u32::from(ground.cell(low + IVec2::new(x, y) - 1) != 0);
                sums[(y * side + x) as usize] = sums[((y - 1) * side + x) as usize] + row;
            }
        }
        Self { low, side, sums }
    }

    fn fits(&self, corner: IVec2) -> bool {
        let sum = |at: IVec2| self.sums[(at.y * self.side + at.x) as usize];
        let low = corner - self.low - Self::REACH;
        let high = low + 2 * Self::REACH;
        sum(high) + sum(low) == sum(IVec2::new(low.x, high.y)) + sum(IVec2::new(high.x, low.y))
    }
}

impl Default for Trail {
    fn default() -> Self {
        Self {
            corner: IVec2::MAX / 2,
            steps: vec![Self::FAR; (Self::SIDE * Self::SIDE) as usize].into(),
            shut_in: false,
        }
    }
}

/// Direction of the next step on the way to a goal; the trail knows the way to the hero.
pub fn way_to(ground: &Ground, trail: Option<&Trail>, at: Vec2, goal: Vec2, radius: f32) -> Vec2 {
    if at.distance(goal) < 12.0 && ground.clear_way(at, goal, radius * 0.9) {
        return (goal - at).normalize_or_zero();
    }
    match trail {
        Some(trail) => trail.way(at).unwrap_or((goal - at).normalize_or_zero()),
        None => ground
            .path(at, goal, radius)
            .first()
            .map_or(Vec2::ZERO, |corner| (*corner - at).normalize_or_zero()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chunk drawn with letters: `#` tall, `o` low, one letter per half metre.
    fn drawn(rows: &[&str]) -> Ground {
        let mut chunk = GroundChunk::flat();
        for (z, row) in rows.iter().enumerate() {
            for (x, letter) in row.chars().enumerate() {
                let flag = match letter {
                    '#' => TALL,
                    'o' => LOW,
                    _ => continue,
                };
                for dz in 0..2 {
                    for dx in 0..2 {
                        chunk.cells[(z * 2 + dz) * CELLS + x * 2 + dx] = flag;
                    }
                }
            }
        }
        let mut ground = Ground::default();
        ground.insert(IVec2::ZERO, chunk);
        ground
    }

    fn room() -> Ground {
        drawn(&[
            "####################",
            "#..................#",
            "#..................#",
            "#.........#........#",
            "#.........#........#",
            "#.........#........#",
            "#.........#........#",
            "#.........#...ooo..#",
            "#.........#........#",
            "####################",
        ])
    }

    #[test]
    fn a_body_stops_at_a_wall_and_slides_along_it() {
        let ground = room();
        let start = Vec2::new(3.0, 3.0);
        let end = ground.walk(start, Vec2::new(6.0, 0.6), 0.4);
        assert!((end.x - 4.6).abs() < 0.03, "stopped at {end}");
        assert!(end.y > 3.4, "slid to {end}");
    }

    #[test]
    fn feet_go_around_a_narrow_thing_and_stop_before_a_wall() {
        let mut ground = Ground::flat(1);
        ground.block(Vec2::new(-0.75, 2.0), Vec2::new(0.75, 2.5), LOW);
        ground.block(Vec2::new(-14.0, 6.0), Vec2::new(14.0, 7.0), TALL);
        let mut at = Vec2::new(0.1, 0.0);
        for _ in 0..240 {
            let way = ground.around(at, Vec2::Y, 0.42);
            at = ground.walk(at, way * 0.05, 0.42);
        }
        assert!(at.y > 5.4, "stands before the low thing at {at}");
        assert!(
            at.y < 5.7 && at.x.abs() < 1.6,
            "went along the wall to {at}"
        );
    }

    #[test]
    fn a_fast_body_does_not_jump_through_a_wall() {
        let ground = room();
        let end = ground.walk(Vec2::new(3.0, 3.0), Vec2::new(9.0, 0.0), 0.3);
        assert!(end.x < 5.0, "ended at {end}");
    }

    #[test]
    fn low_things_stop_feet_but_not_sight() {
        let ground = room();
        let (a, b) = (Vec2::new(6.0, 3.75), Vec2::new(9.0, 3.75));
        assert!(ground.sees(a, b));
        assert!(!ground.clear_way(a, b, 0.3));
        assert!(!ground.sees(Vec2::new(3.0, 3.0), Vec2::new(8.0, 3.0)));
    }

    #[test]
    fn a_shot_ends_on_the_face_of_the_wall() {
        let ground = room();
        let hit = ground.first_hit(Vec2::new(2.0, 2.5), Vec2::new(9.0, 2.5), TALL);
        assert!((hit.unwrap().x - 5.0).abs() < 1e-3, "{hit:?}");
    }

    #[test]
    fn a_path_leads_around_the_wall() {
        let ground = room();
        let (from, to) = (Vec2::new(3.0, 4.0), Vec2::new(7.0, 2.5));
        let way = ground.path(from, to, 0.35);
        assert_eq!(way.last(), Some(&to));
        let mut here = from;
        for corner in &way {
            assert!(ground.clear_way(here, *corner, 0.3), "{way:?}");
            here = *corner;
        }
        assert!(way.iter().any(|p| p.y < 1.5), "through the gap: {way:?}");
    }

    #[test]
    fn a_path_to_a_closed_place_ends_beside_it() {
        let ground = room();
        let way = ground.path(Vec2::new(3.0, 3.0), Vec2::new(5.25, 3.0), 0.35);
        let end = *way.last().unwrap();
        assert!(ground.fits(end, 0.34), "{end}");
        assert!(end.distance(Vec2::new(5.25, 3.0)) < 1.2, "{end}");
    }

    /// The nook is closer to the chest than the hall is, but nobody gets in.
    #[test]
    fn a_path_to_a_chest_beside_a_closed_nook_ends_in_reach_of_it() {
        let ground = drawn(&[
            "####################",
            "#.......########...#",
            "#.......########...#",
            "#.......##....##...#",
            "#.......##....##...#",
            "#........o....##...#",
            "#.......########...#",
            "#..................#",
            "#..................#",
            "####################",
        ]);
        let chest = Vec2::new(4.75, 2.75);
        for from in [Vec2::new(1.5, 1.5), Vec2::new(9.0, 1.0)] {
            let end = *ground.path(from, chest, 0.42).last().unwrap();
            assert!(end.distance(chest) < 1.35, "from {from} to {end}");
        }
    }

    /// A room behind a wall with a gap a metre wide, in which no spot of the grid has room.
    #[test]
    fn a_path_leads_out_of_a_nook_that_feet_slid_into() {
        let mut ground = Ground::flat(1);
        for (low, high) in [
            ((-1.0, -1.0), (5.0, 0.0)),
            ((-1.0, 0.0), (0.0, 2.5)),
            ((4.0, 0.0), (5.0, 2.5)),
            ((0.0, 2.0), (1.75, 2.5)),
            ((2.75, 2.0), (4.0, 2.5)),
        ] {
            ground.block(Vec2::from(low), Vec2::from(high), TALL);
        }
        let goal = Vec2::new(-3.0, -3.0);
        for from in [Vec2::new(0.6, 0.6), Vec2::new(3.4, 1.2)] {
            let mut at = from;
            for corner in ground.path(from, goal, 0.42) {
                for _ in 0..200 {
                    let gap = corner - at;
                    at = ground.walk(at, gap.clamp_length_max(0.1), 0.42);
                }
            }
            assert!(at.distance(goal) < 0.3, "from {from} to {at}");
        }
    }

    #[test]
    fn the_trail_leads_every_body_to_the_hero() {
        let ground = room();
        let hero = Vec2::new(8.0, 2.5);
        let mut trail = Trail::default();
        trail.refresh(&ground, hero);
        let mut at = Vec2::new(2.0, 4.0);
        for _ in 0..200 {
            let Some(way) = trail.way(at) else { break };
            at = ground.walk(at, way * 0.12, 0.35);
        }
        assert!(at.distance(hero) < 0.6, "ended at {at}");
    }

    /// Two halls with a gap half a metre wide between them.
    fn slit() -> Ground {
        let (wall, hall) = ("####################", "#..................#");
        let mut rows = vec![hall; 14];
        (rows[0], rows[13]) = (wall, wall);
        rows[9] = "##########.#########";
        drawn(&rows)
    }

    #[test]
    fn nobody_is_pressed_through_a_gap_narrower_than_himself() {
        let ground = slit();
        for x in 0..12 {
            for lean in [-0.6, -0.2, 0.0, 0.2, 0.6] {
                let from = Vec2::new(4.7 + x as f32 * 0.1, 3.8);
                let end = ground.walk(from, Vec2::new(lean, 2.5), 0.42);
                assert!(end.y < 4.5, "from {from} by {lean} to {end}");
            }
        }
    }

    #[test]
    fn the_trail_does_not_lead_through_a_gap_that_is_too_narrow() {
        let mut trail = Trail::default();
        for (ground, there, open) in [
            (slit(), Vec2::new(7.0, 6.0), false),
            (room(), Vec2::new(7.0, 2.5), true),
        ] {
            trail.refresh(&ground, Vec2::new(3.0, 1.5));
            assert_eq!(trail.distance(there).is_some(), open);
            assert_eq!(trail.leads_to(&ground, there), open);
        }
    }

    #[test]
    fn the_trail_knows_where_its_body_fits() {
        let ground = room();
        let room = Room::around(&ground, IVec2::ZERO, 40);
        for y in 0..40 {
            for x in 0..40 {
                let corner = IVec2::new(x, y);
                let spot = corner.as_vec2() * CELL;
                assert_eq!(room.fits(corner), ground.fits(spot, Trail::BODY), "{spot}");
            }
        }
    }

    #[test]
    fn a_body_put_inside_a_wall_is_set_free() {
        let ground = room();
        let spot = ground.free_near(Vec2::new(5.25, 2.6), 0.4);
        assert!(ground.fits(spot, 0.4));
    }

    #[test]
    fn height_follows_the_drawn_triangles() {
        let mut chunk = GroundChunk::flat();
        chunk.heights[SAMPLES + 1] = 1.0;
        let mut ground = Ground::default();
        ground.insert(IVec2::ZERO, chunk);
        assert!((ground.height(Vec2::new(0.5, 0.5)) - 1.0).abs() < 1e-5);
        assert!((ground.height(Vec2::new(0.25, 0.25))).abs() < 1e-5);
        assert!((ground.height(Vec2::new(0.375, 0.375)) - 0.5).abs() < 1e-5);
    }

    #[test]
    fn a_door_stops_feet_and_eyes_until_it_opens() {
        let mut ground = Ground::flat(1);
        let (here, there) = (Vec2::new(0.0, 3.0), Vec2::new(0.0, -3.0));
        ground.close("gate", Vec2::new(-20.0, -0.3), Vec2::new(20.0, 0.3));
        assert!(!ground.sees(here, there));
        assert!(!ground.clear_way(here, there, 0.4));
        ground.open("gate");
        assert!(ground.sees(here, there) && ground.clear_way(here, there, 0.4));
    }
}
