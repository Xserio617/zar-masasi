use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ability {
    Str,
    Dex,
    Con,
    Int,
    Wis,
    Cha,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Skill {
    Acrobatics,
    AnimalHandling,
    Arcana,
    Athletics,
    Deception,
    History,
    Insight,
    Intimidation,
    Investigation,
    Medicine,
    Nature,
    Perception,
    Performance,
    Persuasion,
    Religion,
    SleightOfHand,
    Stealth,
    Survival,
}

impl Skill {
    pub fn ability(self) -> Ability {
        use Skill::*;
        match self {
            Athletics => Ability::Str,
            Acrobatics | SleightOfHand | Stealth => Ability::Dex,
            Arcana | History | Investigation | Nature | Religion => Ability::Int,
            AnimalHandling | Insight | Medicine | Perception | Survival => Ability::Wis,
            Deception | Intimidation | Performance | Persuasion => Ability::Cha,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Abilities {
    pub str: u8,
    pub dex: u8,
    pub con: u8,
    pub int: u8,
    pub wis: u8,
    pub cha: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Life {
    Awake,
    Dying { successes: u8, failures: u8 },
    Stable,
    Dead,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    pub species: String,
    pub class: String,
    pub level: u8,
    pub abilities: Abilities,
    pub skills: Vec<Skill>,
    pub hp: i32,
    pub max_hp: i32,
    pub ac: u8,
    pub life: Life,
}

impl Character {
    /// Ready-made level 1 fighter, used until character creation exists.
    pub fn starter(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            species: "Human".to_owned(),
            class: "Fighter".to_owned(),
            level: 1,
            abilities: Abilities { str: 17, dex: 13, con: 15, int: 8, wis: 12, cha: 10 },
            skills: vec![Skill::Athletics, Skill::Intimidation, Skill::Perception, Skill::Survival],
            hp: 12,
            max_hp: 12,
            ac: 16,
            life: Life::Awake,
        }
    }

    pub fn proficiency(&self) -> i32 {
        2 + (i32::from(self.level) - 1) / 4
    }

    pub fn modifier(&self, ability: Ability) -> i32 {
        let a = &self.abilities;
        let score = match ability {
            Ability::Str => a.str,
            Ability::Dex => a.dex,
            Ability::Con => a.con,
            Ability::Int => a.int,
            Ability::Wis => a.wis,
            Ability::Cha => a.cha,
        };
        (i32::from(score) - 10).div_euclid(2)
    }
}
