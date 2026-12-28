//! Experience and levels.

use serde::Serialize;

use crate::{Ability, Character, Class, Life, Species};

/// The experience each level starts at.
const LEVELS: [u32; 20] = [
    0, 300, 900, 2700, 6500, 14000, 23000, 34000, 48000, 64000, 85000, 100_000, 120_000, 140_000, 165_000,
    195_000, 225_000, 265_000, 305_000, 355_000,
];

/// How far the character is on the way to the next level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub have: u32,
    /// Zero at the highest level.
    pub need: u32,
    pub part: u8,
}

pub fn progress(c: &Character) -> Progress {
    let at = usize::from(c.level.clamp(1, 20));
    let (from, to) = (LEVELS[at - 1], LEVELS.get(at).copied().unwrap_or(LEVELS[at - 1]));
    let (have, need) = (c.xp.saturating_sub(from).min(to - from), to - from);
    let part = (u64::from(have) * 100).checked_div(u64::from(need)).unwrap_or(100) as u8;
    Progress { have: if need == 0 { 0 } else { have }, need, part }
}

fn raise_ability(c: &mut Character) {
    let [first, second] = c.class.main_abilities();
    let odd = |score: u8| score < 20 && score % 2 == 1;
    let (a, b) = (*c.abilities.score_mut(first), *c.abilities.score_mut(second));
    let grows = if odd(a) || (a < 20 && !odd(b)) {
        first
    } else if b < 20 {
        second
    } else {
        // Strength and Dexterity serve everybody.
        if first == Ability::Dex { Ability::Str } else { Ability::Dex }
    };
    let score = c.abilities.score_mut(grows);
    *score = (*score + 1).min(20);
}

impl Character {
    /// Somebody new who is already so far.
    pub fn at_level(name: &str, species: Species, class: Class, level: u8) -> Self {
        let mut c = Self::create(name, species, class);
        gain(&mut c, LEVELS[usize::from(level.clamp(1, 20)) - 1]);
        c
    }
}

/// Adds experience and returns how many levels it brought.
pub fn gain(c: &mut Character, xp: u32) -> u8 {
    c.xp = c.xp.saturating_add(xp);
    let before = c.level;
    while LEVELS.get(usize::from(c.level)).is_some_and(|&needed| c.xp >= needed) {
        c.level += 1;
        if c.class.growth().contains(&c.level) {
            raise_ability(c);
            raise_ability(c);
        }
    }
    if c.level > before {
        let max = c.hit_points();
        if c.life == Life::Awake {
            c.hp += (max - c.max_hp).max(0);
        }
        c.max_hp = c.max_hp.max(max);
        c.check_gear();
    }
    c.level - before
}
