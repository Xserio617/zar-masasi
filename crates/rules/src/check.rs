use serde::{Deserialize, Serialize};

use crate::{Ability, Character, Dice, Life, RuleError, Skill, Species};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollMode {
    Normal,
    Advantage,
    Disadvantage,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckRequest {
    pub ability: Ability,
    pub skill: Option<Skill>,
    pub dc: u8,
    pub mode: RollMode,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckResult {
    pub rolls: Vec<u32>,
    pub kept: u32,
    pub modifier: i32,
    pub total: i32,
    pub dc: u8,
    pub success: bool,
}

/// Halflings are lucky: a one is rolled again, and the new roll counts.
pub(crate) fn d20(c: &Character, d: &mut Dice) -> u32 {
    match d.roll(20) {
        1 if c.species == Species::Halfling => d.roll(20),
        roll => roll,
    }
}

pub fn ability_check(c: &Character, r: &CheckRequest, d: &mut Dice) -> Result<CheckResult, RuleError> {
    if !(5..=30).contains(&r.dc) {
        return Err(RuleError::DcOutOfRange);
    }
    if c.life != Life::Awake {
        return Err(RuleError::NotAwake);
    }
    let first = d20(c, d);
    let (rolls, kept) = match r.mode {
        RollMode::Normal => (vec![first], first),
        RollMode::Advantage => {
            let second = d20(c, d);
            (vec![first, second], first.max(second))
        }
        RollMode::Disadvantage => {
            let second = d20(c, d);
            (vec![first, second], first.min(second))
        }
    };
    let proficient = r.skill.is_some_and(|s| c.skills.contains(&s));
    let modifier = c.modifier(r.ability) + if proficient { c.proficiency() } else { 0 };
    let total = kept as i32 + modifier;
    Ok(CheckResult { rolls, kept, modifier, total, dc: r.dc, success: total >= i32::from(r.dc) })
}
