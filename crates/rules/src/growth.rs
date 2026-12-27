//! Experience and levels.

use serde::Serialize;

use crate::{Ability, Character, Life};

/// The experience each level starts at.
const LEVELS: [u32; 20] = [
    0, 300, 900, 2700, 6500, 14000, 23000, 34000, 48000, 64000, 85000, 100_000, 120_000, 140_000, 165_000,
    195_000, 225_000, 265_000, 305_000, 355_000,
];
/// The levels at which a fighter's abilities grow.
const GROWTH: [u8; 7] = [4, 6, 8, 12, 14, 16, 19];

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
    let a = &mut c.abilities;
    let odd = |score: u8| score < 20 && score % 2 == 1;
    let score = if odd(a.str) {
        &mut a.str
    } else if odd(a.con) {
        &mut a.con
    } else if a.str < 20 {
        &mut a.str
    } else if a.con < 20 {
        &mut a.con
    } else {
        &mut a.dex
    };
    *score = (*score + 1).min(20);
}

/// Adds experience and returns how many levels it brought.
pub fn gain(c: &mut Character, xp: u32) -> u8 {
    c.xp = c.xp.saturating_add(xp);
    let before = c.level;
    while LEVELS.get(usize::from(c.level)).is_some_and(|&needed| c.xp >= needed) {
        c.level += 1;
        if GROWTH.contains(&c.level) {
            raise_ability(c);
            raise_ability(c);
        }
    }
    if c.level > before {
        let con = c.modifier(Ability::Con);
        let max = 10 + con + (i32::from(c.level) - 1) * (6 + con).max(1);
        if c.life == Life::Awake {
            c.hp += (max - c.max_hp).max(0);
        }
        c.max_hp = c.max_hp.max(max);
        c.check_gear();
    }
    c.level - before
}
