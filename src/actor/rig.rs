//! The figure that shows a body: its bones follow what the body does.

use super::act::{Act, Posture};
use super::body::Body;
use super::figure::{Clip, Figure, Moves};
use super::pose::{BONES, Bone, Pose, Spot};
use super::skin::{FigureMaterial, Look, Marks, Wardrobe};
use crate::data::load_ron;
use crate::world::{KitMeshes, KitRules, WorldMaterials};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::NoAutoAabb;
use bevy::mesh::{MeshTag, skinning::SkinnedMesh};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use serde::Deserialize;
use std::sync::OnceLock;

/// How one kind of figure looks and carries itself: `assets/data/figures.ron`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FigureKind {
    /// Compared with a grown person.
    pub size: f32,
    pub idle: String,
    pub walk: String,
    pub run: String,
    /// Colour laid over the pictures; above 1 it lightens them.
    #[serde(default = "plain")]
    tint: (f32, f32, f32),
    #[serde(default = "rim")]
    rim: f32,
    #[serde(default)]
    glow: (f32, f32, f32),
    #[serde(default = "ember")]
    ember: (f32, f32, f32),
}

fn plain() -> (f32, f32, f32) {
    (1.0, 1.0, 1.0)
}

fn rim() -> f32 {
    2.4
}

fn ember() -> (f32, f32, f32) {
    (3.0, 0.75, 0.12)
}

/// The kind of that name. A missing one is a mistake in the data files.
pub fn figure_kind(name: &str) -> (&'static str, &'static FigureKind) {
    static KINDS: OnceLock<HashMap<String, FigureKind>> = OnceLock::new();
    let kinds = KINDS.get_or_init(|| load_ron("figures.ron"));
    let found = kinds.get_key_value(name);
    let (name, kind) = found.unwrap_or_else(|| panic!("no figure is called {name}"));
    (name, kind)
}

/// Which figure shows a body, and what it holds.
#[derive(Component, Clone, Copy, Debug)]
pub struct Looks {
    pub name: &'static str,
    pub kind: &'static FigureKind,
    pub right: Option<&'static str>,
    pub left: Option<&'static str>,
}

impl Looks {
    pub fn new(name: &str) -> Self {
        let (name, kind) = figure_kind(name);
        Self {
            name,
            kind,
            right: None,
            left: None,
        }
    }
}

/// The bones of a figure in the world and how they got there.
#[derive(Component)]
pub struct Rig {
    /// Carries the bones; its axes are those of the figure.
    stand: Entity,
    skin: Entity,
    pub bones: [Entity; BONES],
    figure: Handle<Figure>,
    /// Bones in the axes of the stand, for everything that hangs on them.
    pub spots: [Spot; BONES],
    held: [Option<Held>; 2],
    last: Pose,
    shown: Shown,
    gap: Pose,
    /// Seconds a change of move takes, and how many have passed.
    change: (f32, f32),
    /// Where the legs are in their cycle, in turns.
    step: f32,
    clock: f32,
    pace: Vec2,
    twist: f32,
    lean: Vec2,
    sway: Vec2,
    sway_speed: Vec2,
}

/// A thing in a hand.
#[derive(Clone, Copy)]
struct Held {
    name: &'static str,
    item: Entity,
    /// Where it sits in the hand, and how long it is from the grip.
    place: Transform,
    length: f32,
}

/// Which move is on the screen.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Gait,
    Deed(u32),
    Fall,
}

/// Fetches the figures of everyone who has none yet and puts the bones in place.
pub fn dress(
    mut commands: Commands,
    server: Res<AssetServer>,
    figures: Res<Assets<Figure>>,
    mut materials: ResMut<Assets<FigureMaterial>>,
    mut wardrobe: ResMut<Wardrobe>,
    bare: Query<(Entity, &Looks), Without<Rig>>,
) {
    for (body, looks) in &bare {
        let handle = wardrobe
            .figures
            .entry(looks.name)
            .or_insert_with(|| server.load(format!("figures/{}.fig", looks.name)))
            .clone();
        let Some(figure) = figures.get(&handle) else {
            continue;
        };
        let kind = looks.kind;
        let vec = |(x, y, z): (f32, f32, f32)| Vec3::new(x, y, z);
        let material = wardrobe
            .materials
            .entry(looks.name)
            .or_insert_with(|| {
                materials.add(FigureMaterial::new(
                    figure,
                    Look {
                        tint: vec(kind.tint).extend(kind.rim),
                        glow: vec(kind.glow).extend(0.0),
                        ember: vec(kind.ember).extend(0.0),
                    },
                ))
            })
            .clone();
        let stand = commands
            .spawn((
                Transform::from_scale(Vec3::splat(kind.size)),
                Visibility::default(),
                ChildOf(body),
            ))
            .id();
        let bones = figure.rest.map(|spot| {
            commands
                .spawn((
                    Transform::from_translation(spot.at).with_rotation(spot.turn),
                    Visibility::default(),
                    ChildOf(stand),
                ))
                .id()
        });
        let skin = commands
            .spawn((
                Mesh3d(figure.mesh.clone()),
                MeshMaterial3d(material),
                MeshTag(0),
                SkinnedMesh {
                    inverse_bindposes: figure.bind.clone(),
                    joints: bones.to_vec(),
                },
                // Room for every move: the bones are not asked where they are.
                Aabb {
                    center: Vec3::new(0.0, 1.0, 0.0).into(),
                    half_extents: Vec3::splat(1.7).into(),
                },
                NoAutoAabb,
                ChildOf(stand),
            ))
            .id();
        commands.entity(body).insert(Rig {
            stand,
            skin,
            bones,
            figure: handle,
            spots: figure.rest,
            held: [None; 2],
            last: Pose::default(),
            shown: Shown::Gait,
            gap: Pose::default(),
            change: (1.0, 1.0),
            step: 0.0,
            clock: body.to_bits() as f32 * 0.37 % 7.0,
            pace: Vec2::ZERO,
            twist: 0.0,
            lean: Vec2::ZERO,
            sway: Vec2::ZERO,
            sway_speed: Vec2::ZERO,
        });
    }
}

/// Middle of the closed fist in the axes of the hand.
const GRIP: Vec3 = Vec3::new(-0.030, 0.082, 0.0);

/// Puts things into hands, and takes them away again. A piece is modelled with its
/// grip at the origin, its length along y and its edge along x.
pub fn hand_over(
    mut commands: Commands,
    figures: Res<Assets<Figure>>,
    rules: Res<KitRules>,
    forms: Option<Res<KitMeshes>>,
    materials: Option<Res<WorldMaterials>>,
    mut bodies: Query<(&Looks, &mut Rig), Or<(Changed<Looks>, Added<Rig>)>>,
) {
    let (Some(forms), Some(materials)) = (forms, materials) else {
        return;
    };
    for (looks, mut rig) in &mut bodies {
        let Some(figure) = figures.get(&rig.figure) else {
            continue;
        };
        let wanted = [
            (looks.right, Bone::HandR, Bone::ForearmR),
            (looks.left, Bone::HandL, Bone::ForearmL),
        ];
        for (side, (wish, hand, forearm)) in wanted.into_iter().enumerate() {
            if rig.held[side].map(|held| held.name) == wish {
                continue;
            }
            if let Some(old) = rig.held[side].take() {
                commands.entity(old.item).despawn();
            }
            let Some(name) = wish else { continue };
            // As the figure was made, arms stretched out sideways: the thumb points
            // forward, and so does the blade, leaning a little away from the wrist.
            let [hand_spot, forearm_spot] = [hand, forearm].map(|bone| figure.rest[bone as usize]);
            let out = (hand_spot.at - forearm_spot.at).normalize_or(Vec3::X);
            let blade = (Vec3::Z * 0.94 + out * 0.34).normalize();
            let edge = (out - blade * out.dot(blade)).normalize();
            let turn = Quat::from_mat3(&Mat3::from_cols(edge, blade, edge.cross(blade)));
            let place =
                Transform::from_translation(GRIP).with_rotation(hand_spot.turn.inverse() * turn);
            let item = commands
                .spawn((
                    Mesh3d(forms.form(&rules, name)),
                    MeshMaterial3d(materials.kit.clone()),
                    place,
                    ChildOf(rig.bones[hand as usize]),
                ))
                .id();
            rig.held[side] = Some(Held {
                name,
                item,
                place,
                length: rules.height(name),
            });
        }
    }
}

fn wrapped(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (angle + PI).rem_euclid(TAU) - PI
}

/// Where in its clip a deed is: the clip's moment of contact falls on the rules' one.
/// The wind-up is stretched while the weapon is raised, the blow keeps its own speed.
fn share_of(clip: &Clip, length: f32, time: f32, windup: f32, recovery: f32) -> f32 {
    let before = clip.hit * length;
    if time < windup {
        let blow = 0.15f32.min(before * 0.7).min(windup * 0.7);
        let raise = windup - blow;
        let at = if time < raise {
            let t = time / raise.max(1e-4);
            (before - blow) * (1.0 - (1.0 - t) * (1.0 - t))
        } else {
            before - blow + (time - raise)
        };
        at / length
    } else {
        let after = length - before;
        let t = ((time - windup) / recovery.max(1e-4)).min(1.0);
        // Follows through at the clip's speed, then takes the time that is left.
        let start = (recovery / after.max(1e-4)).clamp(0.4, 1.9);
        (before + after * (start * t + (1.0 - start) * t * t)) / length
    }
}

/// Moves the bones.
pub fn animate(
    time: Res<Time>,
    page: Res<State<crate::Page>>,
    moves: Res<Assets<Moves>>,
    library: Res<Library>,
    figures: Res<Assets<Figure>>,
    mut bodies: Query<(&Body, &mut Act, &Looks, &mut Rig)>,
    mut places: Query<&mut Transform>,
) {
    let Some(moves) = moves.get(&library.0) else {
        return;
    };
    let dt = if *page.get() == crate::Page::None {
        time.delta_secs().min(0.05)
    } else {
        0.0
    };
    for (body, mut act, looks, mut rig) in &mut bodies {
        let Some(figure) = figures.get(&rig.figure) else {
            continue;
        };
        let rig = &mut *rig;
        let dt = if act.holding() { 0.0 } else { dt };
        let gait = rig.walk(body, looks.kind, act.posture, moves, dt);
        let (shown, mut pose, change) = if let Some(fall) = &act.fall {
            let clip = moves.clip(fall.clip);
            let share = fall.time / moves.length(clip);
            (Shown::Fall, moves.pose(clip, share), 0.12)
        } else if let Some(deed) = act.deed() {
            let clip = moves.clip(deed.clip);
            let length = moves.length(clip);
            let share = share_of(clip, length, deed.time, deed.windup, deed.recovery);
            let change = (deed.windup * 0.6).clamp(0.05, 0.14);
            (
                Shown::Deed(act.serial()),
                moves.pose(clip, share.min(0.999)),
                change,
            )
        } else {
            (Shown::Gait, gait, 0.20)
        };
        if shown != rig.shown {
            rig.gap = pose.gap_to(&rig.last);
            rig.change = (change, 0.0);
            rig.shown = shown;
        }
        rig.change.1 += dt;
        let t = (rig.change.1 / rig.change.0).min(1.0);
        pose.add(&rig.gap, 1.0 - t * t * (3.0 - 2.0 * t));
        rig.last = pose;

        // A blow shoves the upper body the way it came; it swings back.
        let jolt = std::mem::take(&mut act.bypass_change_detection().jolt);
        let own = Vec2::from_angle(body.facing).rotate(jolt);
        rig.sway_speed += own;
        let pull = -rig.sway * 210.0 - rig.sway_speed * 17.0;
        rig.sway_speed += pull * dt;
        rig.sway += rig.sway_speed * dt;
        let sway = rig.sway.clamp_length_max(0.5);
        if act.fall.is_none() && sway.length_squared() > 1e-6 {
            let turn = |share: f32| Quat::from_scaled_axis(Vec3::new(sway.y, 0.0, -sway.x) * share);
            pose.bend(Bone::Spine2, turn(0.5));
            pose.bend(Bone::Chest, turn(0.4));
            pose.bend(Bone::Head, turn(0.5));
        }

        rig.spots = pose.spots(&figure.joints);
        for (bone, spot) in rig.bones.iter().zip(&rig.spots) {
            if let Ok(mut place) = places.get_mut(*bone) {
                place.translation = spot.at;
                place.rotation = spot.turn;
            }
        }
    }
}

impl Rig {
    /// Standing, walking and running, in step with the ground.
    fn walk(
        &mut self,
        body: &Body,
        kind: &FigureKind,
        posture: Option<Posture>,
        moves: &Moves,
        dt: f32,
    ) -> Pose {
        self.clock += dt;
        let quick = 1.0 - (-14.0 * dt).exp();
        let before = self.pace;
        self.pace += (body.velocity - self.pace) * quick;
        let speed = self.pace.length();
        let idle = moves.clip(posture.map_or(&kind.idle, |posture| posture.clip));
        let mut pose = match posture.and_then(|posture| posture.still) {
            Some(share) => moves.pose(idle, share),
            None => moves.pose(idle, (self.clock / moves.length(idle)).fract()),
        };
        let moving = ((speed - 0.08) / 0.7).clamp(0.0, 1.0);
        if moving <= 0.0 {
            self.lean = Vec2::ZERO;
            return pose;
        }

        let (walk, run) = (moves.clip(&kind.walk), moves.clip(&kind.run));
        let (slow, fast) = (walk.stride * kind.size, run.stride * kind.size);
        let hurry = ((speed - slow) / (fast - slow).max(0.1)).clamp(0.0, 1.0);
        let cycle = (slow * moves.length(walk)).lerp((fast * moves.length(run)).max(0.1), hurry);

        // Sideways and backwards the hips turn into the way, the chest stays.
        let mut off = wrapped(self.pace.x.atan2(self.pace.y) - body.facing);
        let mut ahead = 1.0;
        if off.abs() > 1.9 {
            off = wrapped(off + std::f32::consts::PI);
            ahead = -1.0;
        }
        self.twist += wrapped(off.clamp(-1.1, 1.1) - self.twist) * quick;
        self.step = (self.step + ahead * speed * dt / cycle).rem_euclid(1.0);

        let mut going = moves.pose(walk, self.step + walk.lead);
        going.mix(&moves.pose(run, self.step + run.lead), hurry);
        pose.mix(&going, moving);

        let turn = Quat::from_rotation_y(self.twist * moving);
        pose.bend(Bone::Hips, turn);
        let back = Quat::from_rotation_y(-self.twist * moving / 3.0);
        for bone in [Bone::Spine1, Bone::Spine2, Bone::Chest] {
            pose.bend(bone, back);
        }

        // Leans into every change of pace.
        if dt > 0.0 {
            let push = Vec2::from_angle(body.facing).rotate((self.pace - before) / dt);
            let slowly = 1.0 - (-9.0 * dt).exp();
            self.lean += ((push * 0.010).clamp_length_max(0.22) - self.lean) * slowly;
        }
        let lean = Quat::from_scaled_axis(Vec3::new(self.lean.y, 0.0, -self.lean.x));
        pose.bend(Bone::Spine1, lean);
        pose
    }

    /// Grip and point of the weapon in a hand (0 right, 1 left), in the world. Those who
    /// hold nothing at all strike with their hands.
    pub fn blade(&self, hand: usize, looks: &Looks, body: &Transform) -> Option<(Vec3, Vec3)> {
        let bone = [Bone::HandR, Bone::HandL][hand] as usize;
        let (grip, point) = match &self.held[hand] {
            // A shield cuts nothing, and neither does a bow.
            Some(held) if hand == 0 => (
                held.place.translation,
                held.place.transform_point(Vec3::Y * held.length),
            ),
            None if self.held.iter().all(Option::is_none) => (Vec3::Y * -0.10, Vec3::Y * 0.34),
            _ => return None,
        };
        let world = |at: Vec3| body.transform_point(self.spots[bone].point(at) * looks.kind.size);
        Some((world(grip), world(point)))
    }
}

/// The library of moves.
#[derive(Resource)]
pub struct Library(Handle<Moves>);

pub fn open_library(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Library(server.load("figures/moves.bin")));
}

/// Sends what happened to a body along with its mesh.
pub fn mark(time: Res<Time>, mut bodies: Query<(&mut Marks, &Rig)>, mut tags: Query<&mut MeshTag>) {
    for (mut marks, rig) in &mut bodies {
        if marks.flash > 0.0 {
            marks.flash = (marks.flash - time.delta_secs() * 9.0).max(0.0);
        }
        if let Ok(mut tag) = tags.get_mut(rig.skin) {
            tag.set_if_neq(MeshTag(marks.packed()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(hit: f32) -> Clip {
        ron::from_str(&format!(
            "(name:\"x\",first:0,frames:31,hit:{hit},stride:0,lead:0,loop:false)"
        ))
        .unwrap()
    }

    #[test]
    fn the_blow_of_a_clip_falls_on_the_moment_of_the_rules() {
        for (hit, windup, recovery) in [(0.4, 0.3, 0.4), (0.4, 1.2, 0.2), (0.7, 0.08, 0.9)] {
            let clip = clip(hit);
            let at = |time| share_of(&clip, 1.0, time, windup, recovery);
            assert!((at(windup) - hit).abs() < 1e-3);
            assert!((at(windup - 1e-4) - hit).abs() < 1e-3);
            assert!((at(windup + recovery) - 1.0).abs() < 1e-3);
            let steps: Vec<f32> = (0..=100)
                .map(|i| at((windup + recovery) * i as f32 / 100.0))
                .collect();
            assert!(steps.windows(2).all(|pair| pair[0] <= pair[1] + 1e-5));
        }
    }

    #[test]
    fn angles_wrap_to_the_short_way() {
        assert!((wrapped(6.0) + 0.283_185).abs() < 1e-4);
        assert!((wrapped(-4.0) - 2.283_185).abs() < 1e-4);
    }
}
