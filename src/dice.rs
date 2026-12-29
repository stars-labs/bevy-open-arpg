//! Chance, from one seed: a simulated run with the same seed ends the same way.

use bevy::prelude::*;

#[derive(Resource, Clone, Debug)]
pub struct Dice(u64);

impl Default for Dice {
    fn default() -> Self {
        Self::new(0x5EED)
    }
}

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// From 0 up to, but not including, 1.
    pub fn roll(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }

    pub fn chance(&mut self, share: f32) -> bool {
        self.roll() < share
    }

    /// An index below `count`.
    pub fn below(&mut self, count: usize) -> usize {
        ((self.roll() * count as f32) as usize).min(count - 1)
    }

    /// An index, each as likely as its weight.
    pub fn weighted(&mut self, weights: impl Iterator<Item = f32> + Clone) -> Option<usize> {
        let total: f32 = weights.clone().sum();
        if total <= 0.0 {
            return None;
        }
        let mut left = self.roll() * total;
        let mut last = None;
        for (i, weight) in weights.enumerate() {
            if weight <= 0.0 {
                continue;
            }
            last = Some(i);
            left -= weight;
            if left < 0.0 {
                break;
            }
        }
        last
    }

    /// A point in a circle, all places alike.
    pub fn spot(&mut self, radius: f32) -> Vec2 {
        Vec2::from_angle(self.between(0.0, std::f32::consts::TAU)) * radius * self.roll().sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_gives_the_same_rolls() {
        let mut a = Dice::new(7);
        let mut b = Dice::new(7);
        assert!((0..100).all(|_| a.roll() == b.roll()));
        assert_ne!(Dice::new(8).roll(), Dice::new(7).roll());
    }

    #[test]
    fn weights_decide_how_often_something_comes() {
        let mut dice = Dice::new(1);
        let mut count = [0; 3];
        for _ in 0..4000 {
            count[dice.weighted([1.0, 0.0, 3.0].into_iter()).unwrap()] += 1;
        }
        assert_eq!(count[1], 0);
        assert!((2700..3300).contains(&count[2]), "{count:?}");
        assert_eq!(dice.weighted([0.0].into_iter()), None);
    }
}
