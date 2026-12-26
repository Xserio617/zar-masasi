use rand_chacha::{
    ChaCha8Rng,
    rand_core::{Rng, SeedableRng},
};

/// Seeded dice. Every die uses exactly one draw, so the nth die of a turn is
/// the same on a retry whatever dice came before it.
pub struct Dice(ChaCha8Rng);

impl Dice {
    pub fn from_seed(seed: u64) -> Self {
        Self(ChaCha8Rng::seed_from_u64(seed))
    }

    pub fn roll(&mut self, sides: u32) -> u32 {
        ((u128::from(self.0.next_u64()) * u128::from(sides)) >> 64) as u32 + 1
    }
}
