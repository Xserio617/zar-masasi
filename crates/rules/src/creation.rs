//! The classes and species a new character can have. Everything follows the
//! rules at level 1: the class gives gear, hit points and skills, the species
//! its trait.

use serde::{Deserialize, Serialize};

use crate::{Abilities, Ability, About, Character, Item, ItemKind, Life, Skill, Spent, put_on};

/// Names on record are written as they are here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Class {
    Fighter,
    Rogue,
    Wizard,
    Cleric,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Species {
    Human,
    Elf,
    Dwarf,
    Halfling,
}

impl Class {
    pub const ALL: [Self; 4] = [Self::Fighter, Self::Rogue, Self::Wizard, Self::Cleric];

    pub(crate) fn hit_die(self) -> i32 {
        match self {
            Self::Fighter => 10,
            Self::Rogue | Self::Cleric => 8,
            Self::Wizard => 6,
        }
    }

    /// The levels at which abilities grow.
    pub(crate) fn growth(self) -> &'static [u8] {
        match self {
            Self::Fighter => &[4, 6, 8, 12, 14, 16, 19],
            Self::Rogue => &[4, 8, 10, 12, 16, 19],
            Self::Wizard | Self::Cleric => &[4, 8, 12, 16, 19],
        }
    }

    /// The abilities that grow first.
    pub(crate) fn main_abilities(self) -> [Ability; 2] {
        match self {
            Self::Fighter => [Ability::Str, Ability::Con],
            Self::Rogue => [Ability::Dex, Ability::Con],
            Self::Wizard => [Ability::Int, Ability::Con],
            Self::Cleric => [Ability::Wis, Ability::Con],
        }
    }

    /// Small magic that works as often as they like.
    pub fn cantrips(self) -> &'static [&'static str] {
        match self {
            Self::Fighter | Self::Rogue => &[],
            Self::Wizard => &["Light", "Mage Hand", "Prestidigitation"],
            Self::Cleric => &["Light", "Guidance", "Thaumaturgy"],
        }
    }

    fn abilities(self) -> Abilities {
        let [str, dex, con, int, wis, cha] = match self {
            Self::Fighter => [17, 13, 15, 8, 12, 10],
            Self::Rogue => [8, 17, 15, 13, 12, 10],
            Self::Wizard => [8, 14, 14, 17, 12, 10],
            Self::Cleric => [14, 10, 13, 8, 17, 13],
        };
        Abilities { str, dex, con, int, wis, cha }
    }

    fn skills(self) -> Vec<Skill> {
        use Skill::*;
        match self {
            Self::Fighter => vec![Athletics, Intimidation, Perception, Survival],
            Self::Rogue => vec![Acrobatics, Deception, Investigation, Perception, SleightOfHand, Stealth],
            Self::Wizard => vec![Arcana, History, Insight, Investigation],
            Self::Cleric => vec![Insight, Medicine, Persuasion, Religion],
        }
    }

    /// The bag, and which of it is put on.
    fn gear(self) -> (&'static [(ItemKind, u32)], &'static [ItemKind]) {
        use ItemKind::*;
        match self {
            Self::Fighter => (
                &[(ChainMail, 1), (Greatsword, 1), (Flail, 1), (Javelin, 8), (DungeoneersPack, 1), (Gold, 4)],
                &[ChainMail, Greatsword, DungeoneersPack],
            ),
            Self::Rogue => (
                &[
                    (LeatherArmor, 1),
                    (Shortsword, 1),
                    (Dagger, 2),
                    (Shortbow, 1),
                    (Arrows, 20),
                    (ThievesTools, 1),
                    (BurglarsPack, 1),
                    (Gold, 8),
                ],
                &[LeatherArmor, Shortsword, BurglarsPack, ThievesTools],
            ),
            Self::Wizard => (
                &[(Robe, 1), (Quarterstaff, 1), (Dagger, 2), (Spellbook, 1), (ScholarsPack, 1), (Gold, 5)],
                &[Robe, Quarterstaff, ScholarsPack, Spellbook],
            ),
            Self::Cleric => (
                &[(ChainShirt, 1), (Shield, 1), (Mace, 1), (HolySymbol, 1), (PriestsPack, 1), (Gold, 7)],
                &[ChainShirt, Mace, PriestsPack, Shield, HolySymbol],
            ),
        }
    }

    /// The skill a human of this class knows besides.
    fn spare_skill(self) -> Skill {
        match self {
            Self::Fighter | Self::Rogue => Skill::Insight,
            Self::Wizard => Skill::Medicine,
            Self::Cleric => Skill::History,
        }
    }
}

impl Species {
    pub const ALL: [Self; 4] = [Self::Human, Self::Elf, Self::Dwarf, Self::Halfling];

    /// What the DM should know about them. The rest is worked out by the program.
    pub fn traits(self) -> &'static str {
        match self {
            Self::Human => "",
            Self::Elf => "sees in the dark, cannot be put to sleep by magic",
            Self::Dwarf => "sees in the dark, tough against poison",
            Self::Halfling => "small and nimble, brave, lucky",
        }
    }
}

impl Character {
    pub fn create(name: &str, species: Species, class: Class) -> Self {
        let mut skills = class.skills();
        match species {
            Species::Human => skills.push(class.spare_skill()),
            Species::Elf => {
                let keen = [Skill::Perception, Skill::Insight, Skill::Survival];
                skills.extend(keen.into_iter().find(|s| !skills.contains(s)));
            }
            Species::Dwarf | Species::Halfling => {}
        }
        let (items, worn) = class.gear();
        let mut c = Self {
            name: name.to_owned(),
            about: About::default(),
            species,
            class,
            level: 1,
            xp: 0,
            abilities: class.abilities(),
            skills,
            hp: 0,
            max_hp: 0,
            ac: 10,
            life: Life::Awake,
            items: items.iter().map(|&(kind, count)| Item { kind, count }).collect(),
            story_items: vec![],
            worn: vec![],
            spent: Spent::default(),
        };
        c.max_hp = c.hit_points();
        c.hp = c.max_hp;
        for kind in worn {
            // Whether it all fits is checked by a test.
            let _ = put_on(&mut c, kind.name());
        }
        c
    }

    /// The most hit points at this level.
    pub(crate) fn hit_points(&self) -> i32 {
        let (die, con) = (self.class.hit_die(), self.modifier(Ability::Con));
        let level = i32::from(self.level);
        let tough = if self.species == Species::Dwarf { level } else { 0 };
        die + con + (level - 1) * (die / 2 + 1 + con).max(1) + tough
    }
}
