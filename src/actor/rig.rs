//! The figure that shows a body: its bones follow what the body does.

use super::act::{Act, Deed, Posture};
use super::body::Body;
use super::cloak::Cloak;
use super::figure::{Clip, Figure, Moves};
use super::pose::{BONES, Bone, Pose, Spot};
use super::skin::{CARRIED, FigureMaterial, Look, Marks, Wardrobe};
use crate::combat::{Word, held};
use crate::data::load_ron;
use crate::door::Needed;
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
    /// `figures/<name>.cloak`
    #[serde(default, deserialize_with = "held")]
    cloak: Option<Word>,
}

impl FigureKind {
    pub fn look(&self) -> Look {
        Look {
            tint: Vec3::from(self.tint).extend(self.rim),
            glow: Vec3::from(self.glow).extend(0.0),
            ember: Vec3::from(self.ember).extend(0.0),
        }
    }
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
fn figure_kind(name: &str) -> (&'static str, &'static FigureKind) {
    static KINDS: OnceLock<HashMap<String, FigureKind>> = OnceLock::new();
    let kinds = KINDS.get_or_init(|| load_ron("figures.ron"));
    let found = kinds.get_key_value(name);
    let (name, kind) = found.unwrap_or_else(|| panic!("no figure is called {name}"));
    (name, kind)
}

/// Where pieces of the kit are worn: on the head, on both shoulders, forearms and shins.
#[derive(Clone, Copy, Debug)]
pub enum Wear {
    Head,
    Shoulders,
    Arms,
    Legs,
}

pub const WEAR: usize = 4;

/// Which figure shows a body, and what it holds.
#[derive(Component, Clone, Copy, Debug)]
pub struct Looks {
    pub name: &'static str,
    pub kind: &'static FigureKind,
    pub right: Option<&'static str>,
    pub left: Option<&'static str>,
    /// Compared with others of its kind.
    pub size: f32,
    /// Pieces of the kit that are worn, by `Wear`.
    pub worn: [Option<&'static str>; WEAR],
    pub cloak: Option<&'static str>,
}

impl Looks {
    /// Compared with a grown person.
    pub fn scale(&self) -> f32 {
        self.kind.size * self.size
    }

    /// Metres from the feet to the crown of the head.
    pub fn tall(&self) -> f32 {
        1.85 * self.scale()
    }

    pub fn new(name: &str) -> Self {
        let (name, kind) = figure_kind(name);
        Self {
            name,
            kind,
            right: None,
            left: None,
            size: 1.0,
            worn: [None; WEAR],
            cloak: kind.cloak,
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
    pub figure: Handle<Figure>,
    /// Bones in the axes of the stand, for everything that hangs on them.
    pub spots: [Spot; BONES],
    held: [Option<Held>; 2],
    worn: [Option<(&'static str, Vec<Entity>)>; WEAR],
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
        let handle = wardrobe.figure(&server, looks.name).clone();
        let Some(figure) = figures.get(&handle) else {
            continue;
        };
        let material = wardrobe
            .materials
            .entry(looks.name)
            .or_insert_with(|| {
                materials.add(FigureMaterial::new(
                    figure.pictures.clone(),
                    looks.kind.look(),
                ))
            })
            .clone();
        let stand = commands
            .spawn((
                Transform::from_scale(Vec3::splat(looks.scale())),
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
            worn: default(),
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
/// Middle of the head above the joint that carries it, as the figure was made.
const BROW: Vec3 = Vec3::new(0.0, 0.125, 0.025);
/// Direction of a blade in the axes of the hand that holds it. As the figure was made, arms
/// stretched out sideways, the thumb points forward, and so does the blade, leaning a
/// little away from the wrist.
fn blade_in_rest(rest: &[Spot; BONES], hand: Bone, forearm: Bone) -> Vec3 {
    let [hand, forearm] = [hand, forearm].map(|bone| rest[bone as usize]);
    let out = (hand.at - forearm.at).normalize_or(Vec3::X);
    hand.turn.inverse() * (Vec3::Z * 0.94 + out * 0.34).normalize()
}

/// How far a shoulder plate follows the arm; the rest of the way it stays with the chest.
const FOLLOW: f32 = 0.42;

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
            let [hand_spot, forearm_spot] = [hand, forearm].map(|bone| figure.rest[bone as usize]);
            let out = (hand_spot.at - forearm_spot.at).normalize_or(Vec3::X);
            let blade = hand_spot.turn * blade_in_rest(&figure.rest, hand, forearm);
            let edge = (out - blade * out.dot(blade)).normalize();
            let turn = Quat::from_mat3(&Mat3::from_cols(edge, blade, edge.cross(blade)));
            let place =
                Transform::from_translation(GRIP).with_rotation(hand_spot.turn.inverse() * turn);
            let item = commands
                .spawn((
                    Mesh3d(forms.form(&rules, name)),
                    MeshMaterial3d(materials.kit.clone()),
                    MeshTag(CARRIED),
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

        for wear in [Wear::Head, Wear::Shoulders, Wear::Arms, Wear::Legs] {
            let wish = looks.worn[wear as usize];
            let old = rig.worn[wear as usize].take_if(|(name, _)| Some(*name) != wish);
            for item in old.into_iter().flat_map(|(_, items)| items) {
                commands.entity(item).despawn();
            }
            let Some(name) = wish.filter(|_| rig.worn[wear as usize].is_none()) else {
                continue;
            };
            let items = fastenings(wear, &rig, figure)
                .into_iter()
                .map(|(place, on)| {
                    let form = Mesh3d(forms.form(&rules, name));
                    let look = MeshMaterial3d(materials.kit.clone());
                    let tag = MeshTag(CARRIED);
                    commands.spawn((form, look, tag, place, ChildOf(on))).id()
                });
            rig.worn[wear as usize] = Some((name, items.collect()));
        }
    }
}

/// How far out the plates of forearms and shins stand as they were made, and how long the
/// limb is they were made for.
const CUFF: (f32, f32) = (0.053, 0.26);
const SHIN: (f32, f32) = (0.062, 0.38);

/// Where the pieces for a place of the body sit, and what they hang on.
fn fastenings(wear: Wear, rig: &Rig, figure: &Figure) -> Vec<(Transform, Entity)> {
    // From the far end of a limb, along `up` toward the near one or away from it.
    let limb = |near: Bone, far: Bone, made: (f32, f32), up: f32, front: Vec3, girth: f32| {
        let [from, to] = [near, far].map(|bone| figure.rest[bone as usize]);
        let way = (to.at - from.at) * up;
        let along = way.normalize_or(Vec3::Y);
        let front = front.reject_from(along).normalize_or(Vec3::Z);
        let turn = Quat::from_mat3(&Mat3::from_cols(along.cross(front), along, front));
        let back = from.turn.inverse();
        let wide = girth / made.0;
        let place = Transform::from_translation(back * (to.at - from.at))
            .with_rotation(back * turn)
            .with_scale(Vec3::new(wide, way.length() / made.1, wide));
        (place, rig.bones[near as usize])
    };
    match wear {
        Wear::Head => {
            let back = figure.rest[Bone::Head as usize].turn.inverse();
            let place = Transform::from_translation(back * BROW).with_rotation(back);
            vec![(place, rig.bones[Bone::Head as usize])]
        }
        // They are moved with the arm in every frame.
        Wear::Shoulders => vec![(Transform::default(), rig.stand); 2],
        // The figure was made with arms stretched out and the backs of the hands up.
        Wear::Arms => [(Bone::ForearmL, Bone::HandL), (Bone::ForearmR, Bone::HandR)]
            .into_iter()
            .zip(figure.wrists)
            .map(|((near, far), girth)| limb(near, far, CUFF, 1.0, Vec3::Y, girth))
            .collect(),
        Wear::Legs => [(Bone::CalfL, Bone::FootL), (Bone::CalfR, Bone::FootR)]
            .into_iter()
            .zip(figure.shins)
            .map(|((near, far), girth)| limb(near, far, SHIN, -1.0, Vec3::Z, girth))
            .collect(),
    }
}

fn wrapped(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (angle + PI).rem_euclid(TAU) - PI
}

/// Tips something upright towards `way`, by as many radians as it is long. It may fade to nothing.
fn leaning(way: Vec2) -> Quat {
    Quat::from_rotation_x(way.y) * Quat::from_rotation_z(-way.x)
}

/// Seconds before a contact that run at the clip's own speed.
const BLOW: f32 = 0.15;

/// Where in its clip a deed is: the moments of contact fall on the rules' ones. The wind-up is
/// stretched while the weapon is raised, the blow keeps its own speed. A deed with more blows
/// than the clip shows raises the weapon the way it came and strikes the same blow again.
fn share_of(clip: &Clip, length: f32, deed: &Deed) -> f32 {
    let hit = |beat: u32| {
        let hit = clip.hits.get(beat as usize).or(clip.hits.last());
        hit.map_or(0.0, |share| share * length)
    };
    let (count, gap) = deed.again;
    let since = deed.time - deed.windup;
    let at = if since < 0.0 {
        // The weapon comes to rest when it is raised, then it strikes.
        let hit = hit(0);
        let blow = BLOW.min(hit * 0.7).min(deed.windup * 0.7);
        let raise = deed.windup - blow;
        if deed.time < raise {
            let t = 1.0 - deed.time / raise.max(1e-4);
            (hit - blow) * (1.0 - t * t)
        } else {
            hit - blow + (deed.time - raise)
        }
    } else if since < count as f32 * gap {
        let beat = (since / gap) as u32;
        let (from, to, t) = (hit(beat), hit(beat + 1), since - beat as f32 * gap);
        if to > from {
            from + (to - from) * t / gap
        } else {
            let past = (gap * 0.3).min(BLOW).min(length - from);
            let (up, down) = ((gap - past) * 0.55, (gap - past) * 0.45);
            let start = (from - (down * 1.6).min(0.35)).max(0.0);
            if t < past {
                from + t
            } else if t < past + up {
                let t = (t - past) / up;
                from + past + (start - from - past) * t * t * (3.0 - 2.0 * t)
            } else {
                let t = (t - past - up) / down;
                start + (from - start) * (0.4 * t + 0.6 * t * t)
            }
        }
    } else {
        let before = hit(count);
        let after = length - before;
        let t = ((deed.time - deed.last_beat()) / deed.recovery.max(1e-4)).min(1.0);
        // Follows through at the clip's speed, then takes the time that is left.
        let start = (deed.recovery / after.max(1e-4)).clamp(0.4, 1.9);
        before + after * (start * t + (1.0 - start) * t * t)
    };
    at / length
}

/// How far from the grip the second hand may hold a weapon, along its length.
fn second_grip(name: &str) -> Option<(f32, f32)> {
    match name {
        "greatsword" | "greatsword_cinder" | "greatsword_saint" => Some((-0.24, -0.13)),
        "ember_staff" | "sun_staff" | "bone_staff" | "lantern_staff" | "ember_crozier"
        | "spear" | "scythe" => Some((-0.55, 0.60)),
        "maul" | "bell_hammer" => Some((-0.40, 0.45)),
        _ => None,
    }
}

/// How much of a shield arm stays before the body whatever the rest of it does.
const GUARD: f32 = 0.8;

/// So near to the weapon the other hand takes hold of it; farther away it is free.
const TAKES: (f32, f32) = (0.26, 0.52);

/// Leads an arm to a place: the elbow keeps its side, the hand takes the wanted turn.
fn reach(arm: &mut [Spot; 3], goal: Vec3, turn: Quat, share: f32) {
    let [shoulder, elbow, wrist] = arm.map(|spot| spot.at);
    let (upper, lower) = (shoulder.distance(elbow), elbow.distance(wrist));
    let goal = wrist.lerp(goal, share);
    let way = (goal - shoulder).normalize_or(Vec3::X);
    let far = shoulder
        .distance(goal)
        .clamp((upper - lower).abs() + 0.01, upper + lower - 0.004);
    let along = (upper * upper - lower * lower + far * far) / (2.0 * far);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    let side = (elbow - shoulder)
        .reject_from(way)
        .normalize_or(Vec3::NEG_Y);
    let new_elbow = shoulder + way * along + side * out;
    let new_wrist = shoulder + way * far;
    let swing = |from: Vec3, to: Vec3| {
        Quat::from_rotation_arc(from.normalize_or(Vec3::X), to.normalize_or(Vec3::X))
    };
    arm[0].turn = swing(elbow - shoulder, new_elbow - shoulder) * arm[0].turn;
    arm[1] = Spot {
        at: new_elbow,
        turn: swing(wrist - elbow, new_wrist - new_elbow) * arm[1].turn,
    };
    arm[2] = Spot {
        at: new_wrist,
        turn: arm[2].turn.slerp(turn, share),
    };
}

/// Stands for a picture: turned this way, breathing though the world stands still.
#[derive(Component, Clone, Copy, Debug)]
pub struct Portrait(pub f32);

/// Turns who stands for a picture to the eye. Afterwards the body's own facing counts again.
pub fn sit(time: Res<Time>, mut sitting: Query<(&Portrait, &mut Transform)>) {
    let share = 1.0 - (-time.delta_secs() * 9.0).exp();
    for (portrait, mut place) in &mut sitting {
        place.rotation = place
            .rotation
            .slerp(Quat::from_rotation_y(portrait.0), share);
    }
}

/// Moves the bones.
pub fn animate(
    time: Res<Time>,
    page: Res<State<crate::Page>>,
    moves: Res<Assets<Moves>>,
    library: Res<Library>,
    figures: Res<Assets<Figure>>,
    mut bodies: Query<(&Body, &mut Act, &Looks, &mut Rig, Has<Portrait>)>,
    mut places: Query<&mut Transform>,
) {
    let Some(moves) = moves.get(&library.0) else {
        return;
    };
    let step = time.delta_secs().min(0.05);
    let stands_still = *page.get() != crate::Page::None;
    for (body, mut act, looks, mut rig, sits) in &mut bodies {
        let Some(figure) = figures.get(&rig.figure) else {
            continue;
        };
        let rig = &mut *rig;
        let dt = if !sits && (stands_still || act.holding()) {
            0.0
        } else {
            step
        };
        let still = Body {
            velocity: Vec2::ZERO,
            ..body.clone()
        };
        let body = if sits { &still } else { body };
        let gait = rig.walk(body, looks.kind, act.posture, moves, dt);
        let (shown, mut pose, change) = if let Some(fall) = &act.fall {
            let clip = moves.clip(fall.clip);
            let share = fall.time / moves.length(clip);
            (Shown::Fall, moves.pose(clip, share), 0.12)
        } else if let Some(deed) = act.deed().filter(|_| !sits) {
            let clip = moves.clip(deed.clip);
            let length = moves.length(clip);
            let share = share_of(clip, length, deed);
            let change = (deed.windup * 0.6).clamp(0.05, 0.14);
            (
                Shown::Deed(act.serial()),
                moves.pose(clip, share.min(0.999)),
                change,
            )
        } else {
            (Shown::Gait, gait, 0.26)
        };
        if act.fall.is_none() && rig.shield_is_free(act.deed()) {
            pose.mix_left_arm(&moves.pose(moves.clip("idle_shield"), 0.0), GUARD);
        }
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
            pose.bend(Bone::Spine2, leaning(sway * 0.5));
            pose.bend(Bone::Chest, leaning(sway * 0.4));
            pose.bend(Bone::Head, leaning(sway * 0.5));
        }

        rig.spots = pose.spots(&figure.joints);
        if act.fall.is_none() {
            rig.take_hold(&figure.rest);
        }
        let mut put = |item: Entity, spot: Spot| {
            if let Ok(mut place) = places.get_mut(item) {
                place.translation = spot.at;
                place.rotation = spot.turn;
            }
        };
        for (bone, spot) in rig.bones.iter().zip(&rig.spots) {
            put(*bone, *spot);
        }
        let shoulders = rig.worn[Wear::Shoulders as usize].iter();
        for (side, item) in shoulders.flat_map(|(_, items)| items).enumerate() {
            put(*item, rig.shoulder(side, &figure.rest));
        }
    }
}

impl Rig {
    /// Everything in the hands and on the body.
    fn carried(&self) -> impl Iterator<Item = Entity> {
        let held = self.held.iter().flatten().map(|held| held.item);
        let worn = self.worn.iter().flatten().flat_map(|(_, items)| items);
        held.chain(worn.copied())
    }

    /// The left arm carries a shield, and the move is none that strikes with it.
    fn shield_is_free(&self, deed: Option<&Deed>) -> bool {
        self.held[1].is_some_and(|held| held.name.ends_with("shield"))
            && !deed.is_some_and(|deed| matches!(deed.clip, "shield_bash" | "charge"))
    }

    /// The left hand goes to a weapon for two hands whenever the move brings it near.
    fn take_hold(&mut self, rest: &[Spot; BONES]) {
        let [Some(held), None] = &self.held else {
            return;
        };
        let Some((low, high)) = second_grip(held.name) else {
            return;
        };
        let hand = self.spots[Bone::HandR as usize];
        let grip = hand.point(held.place.translation);
        let along = (hand.turn * held.place.rotation * Vec3::Y).normalize();
        let own = self.spots[Bone::HandL as usize];
        let fist = own.point(GRIP);
        let at = grip + along * (fist - grip).dot(along).clamp(low, high);
        let gap = fist.distance(at);
        let share = ((TAKES.1 - gap) / (TAKES.1 - TAKES.0)).clamp(0.0, 1.0);
        if share <= 0.0 {
            return;
        }
        let share = share * share * (3.0 - 2.0 * share);
        // The shaft lies in this fist as it does in the other one.
        let shaft = blade_in_rest(rest, Bone::HandL, Bone::ForearmL);
        let now = (own.turn * shaft).normalize();
        let to = if now.dot(along) < 0.0 { -along } else { along };
        let turn = (Quat::from_rotation_arc(now, to) * own.turn).normalize();
        let bones = [Bone::ArmL, Bone::ForearmL, Bone::HandL].map(|bone| bone as usize);
        let mut arm = bones.map(|bone| self.spots[bone]);
        reach(&mut arm, at - turn * GRIP, turn, share);
        for (bone, spot) in bones.into_iter().zip(arm) {
            self.spots[bone] = spot;
        }
    }

    /// Where the plate of a shoulder sits (0 left, 1 right). It is made for an arm that
    /// hangs down, the figure for arms stretched out.
    fn shoulder(&self, side: usize, rest: &[Spot; BONES]) -> Spot {
        use std::f32::consts::{FRAC_PI_2, PI};
        let turned = |bone: Bone| {
            let bone = bone as usize;
            self.spots[bone].turn * rest[bone].turn.inverse()
        };
        let (arm, out, round) = [(Bone::ArmL, 1.0, 0.0), (Bone::ArmR, -1.0, PI)][side];
        let hangs = turned(arm) * Quat::from_rotation_z(out * FRAC_PI_2);
        Spot {
            at: self.spots[arm as usize].at,
            turn: turned(Bone::Chest).slerp(hangs, FOLLOW) * Quat::from_rotation_y(round),
        }
    }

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
        pose.bend(Bone::Spine1, leaning(self.lean));
        pose
    }

    /// Where the legs are in their cycle; a foot touches the ground at every half of it.
    pub fn step(&self) -> f32 {
        self.step
    }

    /// Whether it goes on its feet at all just now.
    pub fn walks(&self) -> bool {
        self.pace.length_squared() > 0.6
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
        let world = |at: Vec3| body.transform_point(self.spots[bone].point(at) * looks.scale());
        Some((world(grip), world(point)))
    }
}

/// The library of moves.
#[derive(Resource)]
pub struct Library(Handle<Moves>);

pub fn open_library(mut commands: Commands, server: Res<AssetServer>, mut needed: ResMut<Needed>) {
    let moves = server.load("figures/moves.bin");
    needed.chapter.push(moves.clone().untyped());
    commands.insert_resource(Library(moves));
}

/// Sends what happened to a body along with its mesh.
pub fn mark(
    time: Res<Time>,
    mut bodies: Query<(&mut Marks, &Rig, Option<&Cloak>)>,
    mut tags: Query<&mut MeshTag>,
) {
    for (mut marks, rig, cloak) in &mut bodies {
        if marks.flash > 0.0 {
            marks.flash = (marks.flash - time.delta_secs() * 13.0).max(0.0);
        }
        let skin = [Some(rig.skin), cloak.map(|cloak| cloak.drawn)];
        let skin = skin.into_iter().flatten().map(|part| (part, 0));
        let carried = rig.carried().map(|part| (part, CARRIED));
        for (part, own) in skin.chain(carried) {
            if let Ok(mut tag) = tags.get_mut(part) {
                tag.set_if_neq(MeshTag(marks.packed() | own));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(hits: &str) -> Clip {
        ron::from_str(&format!(
            "(name:\"x\",first:0,frames:31,hits:[{hits}],stride:0,lead:0,loop:false)"
        ))
        .unwrap()
    }

    fn shares(clip: &Clip, deed: Deed) -> impl Fn(f32) -> f32 {
        move |time| share_of(clip, 1.0, &Deed { time, ..deed })
    }

    #[test]
    fn the_blow_of_a_clip_falls_on_the_moment_of_the_rules() {
        for (hit, windup, recovery) in [(0.4, 0.3, 0.4), (0.4, 1.2, 0.2), (0.7, 0.08, 0.9)] {
            let clip = clip(&hit.to_string());
            let at = shares(&clip, Deed::new("x", windup, recovery));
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
    fn every_blow_of_a_deed_is_seen_to_land() {
        let deed = Deed {
            again: (2, 0.5),
            ..Deed::new("x", 0.4, 0.3)
        };
        for (hits, places) in [("0.5", [0.5, 0.5, 0.5]), ("0.3,0.5,0.7", [0.3, 0.5, 0.7])] {
            let clip = clip(hits);
            let at = shares(&clip, deed);
            for (beat, place) in places.into_iter().enumerate() {
                let moment = 0.4 + beat as f32 * 0.5;
                assert!((at(moment - 1e-4) - place).abs() < 2e-3, "{hits} {beat}");
                assert!((at(moment + 1e-4) - place).abs() < 2e-3, "{hits} {beat}");
            }
            let jumps = (0..1700).map(|i| (at((i + 1) as f32 * 1e-3) - at(i as f32 * 1e-3)).abs());
            assert!(jumps.fold(0.0, f32::max) < 0.005, "{hits} jumps");
        }
        // Shown once: the weapon is raised again in between.
        let clip = clip("0.5");
        assert!(shares(&clip, deed)(0.4 + 0.5 - 0.16) < 0.36);
    }

    #[test]
    fn an_arm_reaches_its_goal_and_keeps_its_length() {
        let spot = |x: f32, y: f32| Spot {
            at: Vec3::new(x, y, 0.0),
            turn: Quat::IDENTITY,
        };
        let start = [spot(0.0, 0.0), spot(0.25, -0.12), spot(0.45, 0.05)];
        let long = [0, 1].map(|i| start[i].at.distance(start[i + 1].at));
        for goal in [Vec3::new(0.3, 0.2, 0.2), Vec3::new(2.0, 0.0, 0.0)] {
            let mut arm = start;
            reach(&mut arm, goal, Quat::from_rotation_y(1.0), 1.0);
            for i in 0..2 {
                assert!((arm[i].at.distance(arm[i + 1].at) - long[i]).abs() < 0.005);
            }
            let most = goal.length().min(long[0] + long[1]);
            assert!((arm[2].at.length() - most).abs() < 0.01, "{:?}", arm[2].at);
        }
        let mut arm = start;
        reach(&mut arm, Vec3::Y, Quat::IDENTITY, 0.0);
        assert!(arm[2].at.distance(start[2].at) < 1e-4);
    }

    #[test]
    fn a_lean_goes_the_right_way_and_may_vanish() {
        let top = leaning(Vec2::new(0.1, 0.2)) * Vec3::Y;
        assert!(
            (top.x - 0.1).abs() < 0.01 && (top.z - 0.2).abs() < 0.01,
            "{top}"
        );
        for small in [0.0, 1e-30, 1e-42] {
            assert!(leaning(Vec2::splat(small)).is_normalized());
        }
    }

    #[test]
    fn angles_wrap_to_the_short_way() {
        assert!((wrapped(6.0) + 0.283_185).abs() < 1e-4);
        assert!((wrapped(-4.0) - 2.283_185).abs() < 1e-4);
    }
}
