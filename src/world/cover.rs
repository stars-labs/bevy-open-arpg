//! What stands between the eye and the hero, or the boss that fights them, gives way as long
//! as it hides them: its upper part sinks down to a foot that is closed above, and what hangs
//! on it goes with it. How each piece does that is measured by `tools/blender/kit/build.py`.
//! Where only a flame is in the way, only that sinks.

use super::kit::Gives;
use super::view::{Rival, ViewRig, from_screen, rival};
use crate::foe::Alarm;
use crate::hero::Hero;
use bevy::camera::primitives::Aabb;
use bevy::math::Vec3A;
use bevy::mesh::MeshTag;
use bevy::prelude::*;

/// A piece that stands in the world by itself.
#[derive(Component)]
pub struct Cover {
    gives: Gives,
    /// It hangs on something else, or stands on it.
    hangs: bool,
    /// How much of its width hides somebody: the crown of a tree is mostly air.
    wide: f32,
    /// The room of the flame that burns on it.
    flame: Option<Aabb>,
    /// The height over its origin up to which it is drawn, in metres; all of it if none.
    cut: Option<f32>,
    /// Seconds until it comes back.
    rests: f32,
}

/// What burns on a piece and goes out of sight with it.
#[derive(Component, Clone, Copy)]
pub enum Aflame {
    /// The flames of candles, each as high as the candle under it.
    Candles,
    /// A fire on top of the piece.
    Fire,
}

impl Aflame {
    pub fn burn(self) -> (Self, MeshTag) {
        (self, tag(None))
    }

    /// Its tag while a piece as high as `top` is drawn up to `cut`. A fire is gone as soon as
    /// nothing is left over its bed (`shown` in `assets/shaders/fire.wgsl`).
    fn mark(self, cut: Option<f32>, top: f32) -> MeshTag {
        match self {
            Self::Candles => tag(cut),
            Self::Fire => tag(cut.map(|cut| cut - top)),
        }
    }
}

/// Metres a piece has to rise to hide anybody.
const HIGH: f32 = 1.9;
/// Farther from somebody nothing is in the way.
const NEAR: f32 = 18.0;
/// Whatever comes so close to the eye itself is in the way as well.
const BEFORE_THE_EYE: f32 = 5.5;
/// Pieces whose boxes come so close to each other hang together.
const TOUCH: f32 = 0.08;
/// Seconds a piece takes to sink and to come back, and how long it waits before that.
const SINKS: f32 = 0.30;
const RISES: f32 = 0.55;
const WAITS: f32 = 0.6;

/// Points of a hero's body, right and up from the feet: what hides two of them is in the way.
const BODY: [(f32, f32); 5] = [(0.0, 0.3), (0.0, 1.0), (0.0, 1.7), (-0.4, 1.1), (0.4, 1.1)];
/// So far around a hero one wants to see who comes, in metres, and farther in a fight. What
/// hides three points of that ring is in the way.
const RING: usize = 10;
const ROOM: f32 = 1.3;
const WARY: f32 = 2.6;
/// On their own page nothing at all stands before a hero: half its width and its height.
const PAGE: Vec2 = Vec2::new(1.5, 2.3);

/// Tags of a mesh of the world: 0 for what never gives way, else the height over its origin up
/// to which it is drawn, in millimetres from 8 m below it (`cut` in `assets/shaders/world.wgsl`).
/// Greater tags belong to what somebody carries.
const WHOLE: u32 = crate::actor::CARRIED - 1;

fn tag(cut: Option<f32>) -> MeshTag {
    MeshTag(cut.map_or(WHOLE, |high| {
        (((high + 8.0) * 1000.0).max(1.0) as u32).min(WHOLE)
    }))
}

impl Cover {
    pub fn new(gives: Gives, wide: f32, hangs: bool, flame: Option<Aabb>) -> (Self, MeshTag) {
        let cover = Self {
            gives,
            hangs: hangs || gives == Gives::Goes,
            wide,
            flame,
            cut: None,
            rests: 0.0,
        };
        (cover, tag(None))
    }

    /// The height over its origin to which it is taken away.
    fn foot(&self, bottom: f32, size: f32, page: bool) -> f32 {
        match self.gives {
            Gives::Cut(high) if !page && !self.hangs => high * size + 0.002,
            _ => bottom - 0.1,
        }
    }

    /// Goes on by a moment, down to `foot` if it has to, between the bottom and the top of the
    /// piece and its flame.
    fn follow(&mut self, foot: Option<f32>, (bottom, top): (f32, f32), dt: f32) {
        self.rests = if foot.is_some() {
            WAITS
        } else {
            (self.rests - dt).max(0.0)
        };
        if let Some(foot) = foot {
            let now = self.cut.unwrap_or(top);
            let step = (top - bottom) / SINKS * dt;
            self.cut = Some(if now > foot {
                (now - step).max(foot)
            } else {
                now
            });
        } else if self.rests == 0.0
            && let Some(now) = self.cut
        {
            let now = now + (top - bottom) / RISES * dt;
            self.cut = Some(now).filter(|now| *now < top);
        }
    }
}

/// Somebody who has to be seen: what hides this many of these points is in the way.
struct Wish {
    points: Vec<Vec3>,
    enough: usize,
}

type Pieces<'w, 's> = Query<
    'w,
    's,
    (
        &'static Aabb,
        &'static GlobalTransform,
        &'static mut Cover,
        &'static mut MeshTag,
        Option<&'static Children>,
    ),
    Without<Aflame>,
>;

/// A piece near the hero: its box in the world, whether it is in the way, and whether at
/// least its flame is.
struct Close {
    low: Vec3,
    high: Vec3,
    wanted: bool,
    flame: bool,
    hangs: bool,
}

pub fn give_way(
    time: Res<Time>,
    rig: Res<ViewRig>,
    alarm: Res<Alarm>,
    hero: Query<&Transform, With<Hero>>,
    foes: Query<Rival>,
    mut pieces: Pieces,
    mut flames: Query<(&Aflame, &mut MeshTag), Without<Cover>>,
) {
    let (dt, eye) = (time.delta_secs(), rig.eye());
    let page = rig.nearness() > 0.0;
    // Nobody has to be seen while the eye shows another place: the walls there stay whole.
    let wishes = if rig.away() > 0.3 {
        Vec::new()
    } else {
        wishes(&hero, &foes, alarm.rings(), page)
    };
    let feet = hero.single().map_or(rig.hero(), |hero| hero.translation);
    let mut close = Vec::new();
    for (bounds, place, cover, ..) in &pieces {
        let (low, high) = boxed(bounds, place);
        let off = (feet.xz() - feet.xz().clamp(low.xz(), high.xz())).length();
        let tall = high.y - low.y > HIGH && cover.gives != Gives::Stays;
        let near = off < NEAR;
        let wanted = near
            && (tall || page)
            && (is_in_the_way(bounds, place, cover.wide, eye, &wishes)
                || tall && eye.distance(eye.clamp(low, high)) < BEFORE_THE_EYE);
        let flame = cover.flame.filter(|_| near && !wanted);
        close.push(Close {
            low,
            high,
            wanted,
            flame: flame.is_some_and(|room| is_in_the_way(&room, place, 1.0, eye, &wishes)),
            hangs: cover.hangs,
        });
    }
    spread(&mut close);
    for (close, (_, place, mut cover, mut mark, children)) in close.iter().zip(&mut pieces) {
        if !close.wanted && !close.flame && cover.cut.is_none() {
            continue;
        }
        let (origin, size) = (place.translation().y, place.scale().y);
        let (bottom, top) = (close.low.y - origin, close.high.y - origin);
        let foot = if close.wanted {
            Some(cover.foot(bottom, size, page))
        } else {
            close.flame.then_some(top)
        };
        let flame = cover.flame.map_or(top, |room| room.max().y * size);
        cover.follow(foot, (bottom, top.max(flame)), dt);
        mark.set_if_neq(tag(cover.cut));
        for child in children.into_iter().flatten() {
            if let Ok((flame, mut mark)) = flames.get_mut(*child) {
                mark.set_if_neq(flame.mark(cover.cut, top));
            }
        }
    }
}

/// What hangs on a piece that gives way gives way with it, and so does what hangs on that.
fn spread(close: &mut [Close]) {
    let mut last: Vec<usize> = (0..close.len()).filter(|i| close[*i].wanted).collect();
    while !last.is_empty() {
        let mut next = Vec::new();
        for i in 0..close.len() {
            let one = &close[i];
            if one.hangs && !one.wanted && last.iter().any(|on| touch(one, &close[*on])) {
                next.push(i);
            }
        }
        for i in &next {
            close[*i].wanted = true;
        }
        last = next;
    }
}

fn touch(a: &Close, b: &Close) -> bool {
    (a.low - TOUCH).cmple(b.high).all() && (b.low - TOUCH).cmple(a.high).all()
}

fn wishes(
    hero: &Query<&Transform, With<Hero>>,
    foes: &Query<Rival>,
    fight: bool,
    page: bool,
) -> Vec<Wish> {
    let across = from_screen(Vec3::X);
    let body = |feet: Vec3, size: f32| Wish {
        points: BODY
            .iter()
            .map(|(right, up)| feet + (across * *right + Vec3::Y * *up) * size)
            .collect(),
        enough: 2,
    };
    let mut wishes = Vec::new();
    if let Ok(hero) = hero.single() {
        let feet = hero.translation;
        if page {
            let rows = [0.0, 0.25, 0.5, 0.75, 1.0].map(|up| up * PAGE.y);
            let columns = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|right| right * PAGE.x);
            let points = rows
                .iter()
                .flat_map(|up| columns.map(|right| feet + across * right + Vec3::Y * (up + 0.05)))
                .collect();
            return vec![Wish { points, enough: 1 }];
        }
        let room = if fight { WARY } else { ROOM };
        let ring = |i: usize| {
            let way = Vec2::from_angle(i as f32 / RING as f32 * std::f32::consts::TAU) * room;
            feet + Vec3::new(way.x, 0.9, way.y)
        };
        wishes.push(body(feet, 1.0));
        wishes.push(Wish {
            points: (0..RING).map(ring).collect(),
            enough: 3,
        });
    }
    if let Some((place, looks)) = rival(foes) {
        wishes.push(body(place.translation, looks.scale()));
    }
    wishes
}

fn is_in_the_way(
    bounds: &Aabb,
    place: &GlobalTransform,
    wide: f32,
    eye: Vec3,
    wishes: &[Wish],
) -> bool {
    let into = place.affine().inverse();
    let from = into.transform_point3(eye);
    let solid = Aabb {
        half_extents: bounds.half_extents * Vec3A::new(wide, 1.0, wide),
        ..*bounds
    };
    wishes.iter().any(|wish| {
        let hidden = |point: &&Vec3| crosses(&solid, from, into.transform_point3(**point));
        wish.points.iter().filter(hidden).count() >= wish.enough
    })
}

/// The box of a piece in the axes of the world.
fn boxed(bounds: &Aabb, place: &GlobalTransform) -> (Vec3, Vec3) {
    let place = place.affine();
    let middle = place.transform_point3a(bounds.center);
    let axes = place.matrix3;
    let half = axes.x_axis.abs() * bounds.half_extents.x
        + axes.y_axis.abs() * bounds.half_extents.y
        + axes.z_axis.abs() * bounds.half_extents.z;
    ((middle - half).into(), (middle + half).into())
}

/// Whether the way from one point to another leads through a box.
fn crosses(bounds: &Aabb, from: Vec3, to: Vec3) -> bool {
    let way = to - from;
    let (a, b) = (
        (Vec3::from(bounds.min()) - from) / way,
        (Vec3::from(bounds.max()) - from) / way,
    );
    let first = a.min(b).max_element().max(0.0);
    let last = a.max(b).min_element().min(1.0);
    first < last
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_stands_on_the_way_is_crossed() {
        let wall = Aabb::from_min_max(Vec3::new(-4.0, 0.0, -0.5), Vec3::new(4.0, 5.0, 0.5));
        let eye = Vec3::new(0.0, 10.0, 11.0);
        let behind = |far: f32| crosses(&wall, eye, Vec3::new(0.3, 1.0, -far));
        assert!(behind(2.0) && behind(4.0));
        assert!(!behind(12.0), "it is seen over the wall");
        assert!(!crosses(&wall, eye, Vec3::new(0.3, 1.0, 3.0)), "before it");
        assert!(!crosses(&wall, eye, Vec3::new(9.0, 1.0, -2.0)), "beside it");
    }

    fn close(low: Vec3, high: Vec3, hangs: bool) -> Close {
        Close {
            low,
            high,
            wanted: false,
            flame: false,
            hangs,
        }
    }

    #[test]
    fn what_hangs_on_a_piece_goes_with_it_and_its_neighbour_stays() {
        // Two pillars, a beam over both, a banner on the beam, and a wall beside a pillar.
        let mut gate = [
            close(Vec3::ZERO, Vec3::new(1.0, 4.0, 1.0), false),
            close(Vec3::new(4.0, 0.0, 0.0), Vec3::new(5.0, 4.0, 1.0), false),
            close(Vec3::new(0.0, 4.05, 0.0), Vec3::new(5.0, 4.5, 1.0), true),
            close(Vec3::new(2.0, 2.0, 1.0), Vec3::new(3.0, 4.3, 1.1), true),
            close(Vec3::new(5.0, 0.0, 0.0), Vec3::new(9.0, 4.0, 1.0), false),
        ];
        gate[0].wanted = true;
        spread(&mut gate);
        assert_eq!(gate.map(|one| one.wanted), [true, false, true, true, false]);
    }

    fn cover(hangs: bool) -> Cover {
        Cover::new(Gives::Cut(0.5), 1.0, hangs, None).0
    }

    #[test]
    fn a_piece_sinks_to_its_foot_and_comes_back_whole() {
        let mut wall = cover(false);
        let (foot, ends) = (wall.foot(0.0, 2.0, false), (0.0, 5.0));
        for _ in 0..60 {
            wall.follow(Some(foot), ends, 0.016);
        }
        assert!((wall.cut.unwrap() - 1.0).abs() < 0.01, "{:?}", wall.cut);
        wall.follow(None, ends, 0.016);
        assert!(wall.cut.unwrap() < 1.01, "it waits a little");
        for _ in 0..90 {
            wall.follow(None, ends, 0.016);
        }
        assert_eq!(wall.cut, None);
        assert!(
            cover(true).foot(3.0, 1.0, false) < 3.0,
            "nothing is left hanging"
        );
    }

    #[test]
    fn a_flame_sinks_to_the_top_of_what_it_burns_on() {
        let kit = crate::world::KitRules::default();
        let bowl = kit.0.piece(kit.0.index("firebowl"));
        let mut cover = Cover::new(bowl.gives, 1.0, false, crate::world::fire::room(bowl)).0;
        let flame = cover.flame.unwrap().max().y;
        assert!(
            flame > HIGH && bowl.height < HIGH,
            "only the flame hides somebody"
        );
        let shown = |cut| Aflame::Fire.mark(cut, bowl.height).0 > tag(Some(0.0)).0;
        assert!(shown(None) && shown(Some(flame)));
        for _ in 0..60 {
            cover.follow(Some(bowl.height), (0.0, flame), 0.016);
        }
        assert_eq!(cover.cut, Some(bowl.height), "the bowl stays");
        assert!(!shown(cover.cut), "the fire is out of sight");
    }

    #[test]
    fn a_tag_tells_a_height_to_the_millimetre_and_is_never_that_of_a_carried_thing() {
        assert_eq!(tag(None).0, crate::actor::CARRIED - 1);
        assert_eq!(tag(Some(0.52)).0, 8_520);
        assert_eq!(tag(Some(-90.0)).0, 1);
    }
}
