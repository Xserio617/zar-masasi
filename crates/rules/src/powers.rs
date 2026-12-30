//! What a character can do only so often, and how rest brings it back.

use serde::{Deserialize, Serialize};

use crate::{Ability, Character, Class, Dice, Life, RuleError, Species, combat::pool, heal};

/// What was used up since the last rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spent {
    pub second_wind: u8,
    pub surge: u8,
    pub slots: u8,
    pub hit_dice: u8,
    pub rage: u8,
    pub inspiration: u8,
    /// Points of the pool, not times.
    pub lay_on_hands: u8,
    pub focus: u8,
    pub sorcery: u8,
    /// Marks a ranger sets without a slot.
    pub mark: u8,
    pub smite: u8,
    pub breath: u8,
    pub endurance: u8,
    pub rush: u8,
    pub relentless: u8,
    /// What a paladin and a druid call upon.
    pub channel: u8,
    pub rune: u8,
    pub eye: u8,
    pub brace: u8,
}

impl Character {
    fn times(&self, able: bool, times: i32, spent: u8) -> u8 {
        let times = if able { times.clamp(0, 250) as u8 } else { 0 };
        times.saturating_sub(spent)
    }

    pub fn slots_left(&self) -> u8 {
        use Class::*;
        let at = usize::from(self.level.clamp(1, 5)) - 1;
        let all = match self.class {
            Fighter | Rogue | Barbarian | Monk | Runeblade | Shieldbearer => 0,
            Paladin | Ranger => [2, 2, 3, 3, 6][at],
            Warlock => [1, 2, 2, 2, 2][at],
            Wizard | Cleric | Bard | Druid | Sorcerer | Alchemist | Witch => [2, 3, 6, 7, 9][at],
        };
        self.times(true, all, self.spent.slots)
    }

    pub fn second_winds_left(&self) -> u8 {
        let all = 2 + i32::from(self.level > 3);
        self.times(self.class == Class::Fighter, all, self.spent.second_wind)
    }

    pub fn surges_left(&self) -> u8 {
        self.times(self.class == Class::Fighter && self.level > 1, 1, self.spent.surge)
    }

    pub fn rages_left(&self) -> u8 {
        let all = 2 + i32::from(self.level > 2) + i32::from(self.level > 5);
        self.times(self.class == Class::Barbarian, all, self.spent.rage)
    }

    pub fn inspirations_left(&self) -> u8 {
        self.times(self.class == Class::Bard, self.modifier(Ability::Cha).max(1), self.spent.inspiration)
    }

    /// The sides of the die a bard gives away.
    pub fn inspiration(&self) -> u32 {
        if self.level > 4 { 8 } else { 6 }
    }

    pub fn lay_on_hands_left(&self) -> u8 {
        self.times(self.class == Class::Paladin, 5 * i32::from(self.level), self.spent.lay_on_hands)
    }

    pub fn focus_left(&self) -> u8 {
        self.times(self.class == Class::Monk && self.level > 1, self.level.into(), self.spent.focus)
    }

    pub fn sorceries_left(&self) -> u8 {
        self.times(self.class == Class::Sorcerer, 2, self.spent.sorcery)
    }

    /// How often a paladin can bless a weapon and a druid call on the land.
    pub fn channels_left(&self) -> u8 {
        let able = self.on_path(Class::Paladin) || self.on_path(Class::Druid);
        self.times(able, 2, self.spent.channel)
    }

    pub fn runes_left(&self) -> u8 {
        self.times(self.class == Class::Runeblade, 2 + i32::from(self.level > 4), self.spent.rune)
    }

    /// Evil eyes of a witch.
    pub fn eyes_left(&self) -> u8 {
        self.times(self.class == Class::Witch, self.modifier(Ability::Wis).max(1), self.spent.eye)
    }

    pub fn braces_left(&self) -> u8 {
        self.times(self.class == Class::Shieldbearer, self.proficiency(), self.spent.brace)
    }

    /// Whether they can take a moment to aim.
    pub fn aims(&self) -> bool {
        self.on_path(Class::Rogue)
    }

    /// Marks without a slot.
    fn free_marks(&self) -> u8 {
        self.times(self.class == Class::Ranger, 2 + i32::from(self.level > 4), self.spent.mark)
    }

    /// Whether they can mark a foe, as a ranger does, or curse one like a warlock.
    pub fn can_mark(&self) -> bool {
        self.free_marks() > 0
            || (matches!(self.class, Class::Ranger | Class::Warlock) && self.slots_left() > 0)
    }

    pub fn spend_mark(&mut self) {
        if self.free_marks() > 0 { self.spent.mark += 1 } else { self.spent.slots += 1 }
    }

    fn free_smites(&self) -> u8 {
        self.times(self.class == Class::Paladin && self.level > 1, 1, self.spent.smite)
    }

    pub fn can_smite(&self) -> bool {
        self.class == Class::Paladin && (self.free_smites() > 0 || self.slots_left() > 0)
    }

    pub fn spend_smite(&mut self) {
        if self.free_smites() > 0 { self.spent.smite += 1 } else { self.spent.slots += 1 }
    }

    pub fn breaths_left(&self) -> u8 {
        self.times(self.species == Species::Dragonborn, self.proficiency(), self.spent.breath)
    }

    pub fn endurances_left(&self) -> u8 {
        self.times(self.species == Species::Goliath, self.proficiency(), self.spent.endurance)
    }

    pub fn rushes_left(&self) -> u8 {
        self.times(self.species == Species::Orc, self.proficiency(), self.spent.rush)
    }

    /// Whether they get up once more instead of falling.
    pub fn relentless(&self) -> bool {
        self.species == Species::Orc && self.spent.relentless == 0
    }

    pub fn cures(&self) -> bool {
        use Class::*;
        matches!(self.class, Cleric | Bard | Druid | Paladin | Ranger | Alchemist) && self.slots_left() > 0
    }

    pub fn has_healing_word(&self) -> bool {
        matches!(self.class, Class::Cleric | Class::Bard | Class::Druid) && self.slots_left() > 0
    }

    /// Gets away from foes and runs as a bonus action.
    pub fn nimble(&self) -> bool {
        matches!(self.class, Class::Rogue | Class::Monk) && self.level > 1
    }
}

fn awake(c: &Character) -> Result<(), RuleError> {
    if c.life == Life::Awake { Ok(()) } else { Err(RuleError::NotAwake) }
}

/// A fighter catches their breath.
pub fn second_wind(c: &mut Character, d: &mut Dice) -> Result<(Vec<u32>, i32), RuleError> {
    awake(c)?;
    if c.second_winds_left() == 0 {
        return Err(RuleError::NothingLeft);
    }
    let roll = d.roll(10);
    let total = roll as i32 + i32::from(c.level);
    heal(c, total)?;
    c.spent.second_wind += 1;
    Ok((vec![roll], total))
}

fn heals(c: &mut Character, able: bool, sides: u32, d: &mut Dice) -> Result<(Vec<u32>, i32), RuleError> {
    awake(c)?;
    if !able {
        return Err(RuleError::NothingLeft);
    }
    let rolls = pool(d, (2, sides), false);
    let life = if c.on_path(Class::Cleric) { 3 } else { 0 };
    let total = (rolls.iter().sum::<u32>() as i32 + c.casting() + life).max(1);
    c.spent.slots += 1;
    Ok((rolls, total))
}

/// Closes wounds by touch. It is for the caller to heal whoever it is meant for.
pub fn cure(c: &mut Character, d: &mut Dice) -> Result<(Vec<u32>, i32), RuleError> {
    heals(c, c.cures(), 8, d)
}

/// Heals less than `cure`, but from afar and in passing.
pub fn healing_word(c: &mut Character, d: &mut Dice) -> Result<(Vec<u32>, i32), RuleError> {
    heals(c, c.has_healing_word(), 4, d)
}

/// Takes what somebody is missing from a paladin's pool, as far as it goes.
pub fn lay_on_hands(c: &mut Character, missing: i32) -> Result<i32, RuleError> {
    awake(c)?;
    let gives = missing.clamp(0, c.lay_on_hands_left().into());
    if gives == 0 {
        return Err(RuleError::NothingLeft);
    }
    c.spent.lay_on_hands += gives as u8;
    Ok(gives)
}

/// An hour, or a whole night. Returns the hit points that came back.
pub fn rest(c: &mut Character, long: bool, d: &mut Dice) -> Result<i32, RuleError> {
    awake(c)?;
    let before = c.hp;
    if long {
        c.hp = c.max_hp;
        c.spent = Spent::default();
        return Ok(c.hp - before);
    }
    let gain = c.modifier(Ability::Con);
    while c.hp < c.max_hp && c.spent.hit_dice < c.level {
        c.spent.hit_dice += 1;
        heal(c, (d.roll(c.class.hit_die() as u32) as i32 + gain).max(1))?;
    }
    let s = &mut c.spent;
    s.second_wind = s.second_wind.saturating_sub(1);
    s.rage = s.rage.saturating_sub(1);
    s.channel = s.channel.saturating_sub(1);
    (s.surge, s.focus, s.rush, s.rune, s.brace) = (0, 0, 0, 0, 0);
    if c.class == Class::Warlock {
        s.slots = 0;
    }
    if c.level > 4 {
        s.inspiration = 0;
    }
    Ok(c.hp - before)
}
