//! Poses of the one skeleton that all figures share.

use bevy::prelude::*;

pub const BONES: usize = 22;

/// The bones in the order of the files (`tools/cast/pack.py`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Bone {
    Hips = 0,
    Spine1 = 1,
    Spine2 = 2,
    Chest = 3,
    Head = 5,
    ArmL = 7,
    ForearmL = 8,
    HandL = 9,
    ThighL = 10,
    CalfL = 11,
    FootL = 12,
    ToesL = 13,
    ArmR = 15,
    ForearmR = 16,
    HandR = 17,
    ThighR = 18,
    CalfR = 19,
    FootR = 20,
    ToesR = 21,
}

/// The bone each bone hangs on; the hips hang on themselves.
pub const PARENT: [usize; BONES] = [
    0, 0, 1, 2, 3, 4, // hips, spine, neck, head
    3, 6, 7, 8, 0, 10, 11, 12, // left: collar, arm, forearm, hand, thigh, calf, foot, toes
    3, 14, 15, 16, 0, 18, 19, 20, // right
];

/// Place and turn of something in the axes of the figure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Vec3,
    pub turn: Quat,
}

impl Spot {
    pub fn then(self, at: Vec3, turn: Quat) -> Self {
        Self {
            at: self.at + self.turn * at,
            turn: self.turn * turn,
        }
    }

    pub fn point(self, at: Vec3) -> Vec3 {
        self.at + self.turn * at
    }
}

/// Where the hips are and how every bone is turned against its parent.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub hips: Vec3,
    pub turns: [Quat; BONES],
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            hips: Vec3::ZERO,
            turns: [Quat::IDENTITY; BONES],
        }
    }
}

impl Pose {
    pub fn mix(&mut self, other: &Self, share: f32) {
        if share <= 0.0 {
            return;
        }
        self.hips = self.hips.lerp(other.hips, share);
        for (turn, other) in self.turns.iter_mut().zip(&other.turns) {
            *turn = turn.lerp(*other, share);
        }
    }

    /// Only the arm on the left, from the collar to the hand.
    pub fn mix_left_arm(&mut self, other: &Self, share: f32) {
        for bone in Bone::ArmL as usize - 1..=Bone::HandL as usize {
            self.turns[bone] = self.turns[bone].lerp(other.turns[bone], share);
        }
    }

    /// What has to be added to this pose to look like the other.
    pub fn gap_to(&self, other: &Self) -> Self {
        Self {
            hips: other.hips - self.hips,
            turns: std::array::from_fn(|i| (self.turns[i].inverse() * other.turns[i]).normalize()),
        }
    }

    pub fn add(&mut self, gap: &Self, share: f32) {
        if share <= 0.0 {
            return;
        }
        self.hips += gap.hips * share;
        for (turn, gap) in self.turns.iter_mut().zip(&gap.turns) {
            *turn = (*turn * Quat::IDENTITY.slerp(*gap, share)).normalize();
        }
    }

    /// The bones in the axes of the figure. `joints` says where each begins in its parent's axes.
    pub fn spots(&self, joints: &[Vec3; BONES]) -> [Spot; BONES] {
        let mut out = [Spot {
            at: self.hips,
            turn: self.turns[0],
        }; BONES];
        for i in 1..BONES {
            out[i] = out[PARENT[i]].then(joints[i], self.turns[i]);
        }
        out
    }

    /// Turns a bone and all that hangs on it about an axis of the figure.
    pub fn bend(&mut self, bone: Bone, turn: Quat) {
        // The turn of the bone's parent in the figure's axes.
        let mut above = Quat::IDENTITY;
        let mut chain = [0; BONES];
        let mut count = 0;
        let mut at = bone as usize;
        while at != 0 {
            at = PARENT[at];
            chain[count] = at;
            count += 1;
        }
        for i in chain[..count].iter().rev() {
            above *= self.turns[*i];
        }
        let own = &mut self.turns[bone as usize];
        *own = (above.inverse() * turn * above * *own).normalize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joints() -> [Vec3; BONES] {
        std::array::from_fn(|i| Vec3::new(0.0, 0.1 + i as f32 * 0.01, 0.0))
    }

    #[test]
    fn a_gap_added_in_full_gives_the_other_pose() {
        let mut a = Pose::default();
        let mut b = Pose {
            hips: Vec3::new(0.1, 1.0, 0.2),
            ..default()
        };
        b.turns[3] = Quat::from_rotation_x(0.8);
        b.turns[7] = Quat::from_rotation_z(-1.2);
        let gap = a.gap_to(&b);
        a.add(&gap, 1.0);
        assert!(a.hips.distance(b.hips) < 1e-5);
        for (a, b) in a.turns.iter().zip(&b.turns) {
            assert!(a.dot(*b).abs() > 0.99999);
        }
    }

    #[test]
    fn bending_a_bone_turns_what_hangs_on_it() {
        let mut pose = Pose {
            hips: Vec3::Y,
            ..default()
        };
        pose.turns[0] = Quat::from_rotation_y(1.0);
        pose.turns[1] = Quat::from_rotation_z(0.4);
        let before = pose.spots(&joints());
        let turn = Quat::from_rotation_x(0.5);
        pose.bend(Bone::Chest, turn);
        let after = pose.spots(&joints());
        let chest = Bone::Chest as usize;
        let head = Bone::Head as usize;
        assert!(before[chest].at.distance(after[chest].at) < 1e-5);
        let expected = after[chest].at + turn * (before[head].at - before[chest].at);
        assert!(expected.distance(after[head].at) < 1e-4);
    }
}
