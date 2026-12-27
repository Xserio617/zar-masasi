use crate::{Character, Dice, Life, RuleError, check::d20};

fn dying(successes: u8, failures: u8) -> Life {
    if failures >= 3 {
        Life::Dead
    } else if successes >= 3 {
        Life::Stable
    } else {
        Life::Dying { successes, failures }
    }
}

fn check_amount(c: &Character, amount: i32) -> Result<(), RuleError> {
    if amount <= 0 {
        Err(RuleError::AmountOutOfRange)
    } else if c.life == Life::Dead {
        Err(RuleError::Dead)
    } else {
        Ok(())
    }
}

pub fn damage(c: &mut Character, amount: i32) -> Result<(), RuleError> {
    check_amount(c, amount)?;
    let overflow = amount - c.hp;
    if overflow >= c.max_hp {
        c.life = Life::Dead;
    } else {
        c.life = match c.life {
            Life::Awake if overflow >= 0 => dying(0, 0),
            Life::Dying { successes, failures } => dying(successes, failures + 1),
            Life::Stable => dying(0, 1),
            other => other,
        };
    }
    c.hp = (c.hp - amount).max(0);
    Ok(())
}

pub fn heal(c: &mut Character, amount: i32) -> Result<(), RuleError> {
    check_amount(c, amount)?;
    c.hp = c.hp.saturating_add(amount).min(c.max_hp);
    c.life = Life::Awake;
    Ok(())
}

/// Rolls one death save and returns the die.
pub fn death_save(c: &mut Character, d: &mut Dice) -> Result<u32, RuleError> {
    let Life::Dying { successes, failures } = c.life else {
        return Err(RuleError::NotDying);
    };
    let roll = d20(c, d);
    match roll {
        20 => heal(c, 1)?,
        10..=19 => c.life = dying(successes + 1, failures),
        1 => c.life = dying(successes, failures + 2),
        _ => c.life = dying(successes, failures + 1),
    }
    Ok(roll)
}
