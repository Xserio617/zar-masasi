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
    Barbarian,
    Bard,
    Druid,
    Monk,
    Paladin,
    Ranger,
    Sorcerer,
    Warlock,
    // Our own, not from the rules document.
    Alchemist,
    Runeblade,
    Witch,
    Shieldbearer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Species {
    Human,
    Elf,
    Dwarf,
    Halfling,
    Dragonborn,
    Gnome,
    Goliath,
    Orc,
    Tiefling,
}

impl Class {
    pub const ALL: [Self; 16] = [
        Self::Fighter,
        Self::Rogue,
        Self::Wizard,
        Self::Cleric,
        Self::Barbarian,
        Self::Bard,
        Self::Druid,
        Self::Monk,
        Self::Paladin,
        Self::Ranger,
        Self::Sorcerer,
        Self::Warlock,
        Self::Alchemist,
        Self::Runeblade,
        Self::Witch,
        Self::Shieldbearer,
    ];

    pub(crate) fn hit_die(self) -> i32 {
        match self {
            Self::Barbarian => 12,
            Self::Fighter | Self::Paladin | Self::Ranger | Self::Runeblade | Self::Shieldbearer => 10,
            Self::Wizard | Self::Sorcerer => 6,
            _ => 8,
        }
    }

    /// The levels at which abilities grow.
    pub(crate) fn growth(self) -> &'static [u8] {
        match self {
            Self::Fighter => &[4, 6, 8, 12, 14, 16, 19],
            Self::Rogue => &[4, 8, 10, 12, 16, 19],
            _ => &[4, 8, 12, 16, 19],
        }
    }

    /// The abilities that grow first.
    pub(crate) fn main_abilities(self) -> [Ability; 2] {
        match self {
            Self::Fighter | Self::Barbarian | Self::Shieldbearer => [Ability::Str, Ability::Con],
            Self::Paladin => [Ability::Str, Ability::Cha],
            Self::Monk | Self::Ranger => [Ability::Dex, Ability::Wis],
            Self::Rogue => [Ability::Dex, Ability::Con],
            Self::Runeblade => [Ability::Str, Ability::Int],
            Self::Wizard | Self::Alchemist => [Ability::Int, Ability::Con],
            Self::Cleric | Self::Druid | Self::Witch => [Ability::Wis, Ability::Con],
            Self::Bard | Self::Sorcerer | Self::Warlock => [Ability::Cha, Ability::Con],
        }
    }

    /// Small magic that works as often as they like.
    pub fn cantrips(self) -> &'static [&'static str] {
        match self {
            Self::Wizard | Self::Sorcerer => &["Light", "Mage Hand", "Prestidigitation"],
            Self::Bard => &["Dancing Lights"],
            Self::Druid => &["Druidcraft"],
            Self::Warlock | Self::Witch => &["Prestidigitation"],
            Self::Alchemist => &["Mending"],
            Self::Runeblade => &["Light"],
            Self::Cleric => &["Light", "Guidance", "Thaumaturgy"],
            _ => &[],
        }
    }

    fn abilities(self) -> Abilities {
        let [str, dex, con, int, wis, cha] = match self {
            Self::Fighter => [17, 13, 15, 8, 12, 10],
            Self::Rogue => [8, 17, 15, 13, 12, 10],
            Self::Wizard => [8, 14, 14, 17, 12, 10],
            Self::Cleric => [14, 10, 13, 8, 17, 13],
            Self::Barbarian => [17, 14, 14, 8, 12, 10],
            Self::Bard | Self::Warlock => [8, 14, 14, 12, 10, 17],
            Self::Druid | Self::Witch => [8, 14, 14, 12, 17, 10],
            Self::Monk => [12, 17, 13, 10, 15, 8],
            Self::Paladin => [17, 10, 14, 8, 12, 14],
            Self::Ranger => [12, 17, 14, 8, 14, 10],
            Self::Sorcerer => [10, 14, 14, 8, 12, 17],
            Self::Alchemist => [8, 14, 14, 17, 12, 10],
            Self::Runeblade => [17, 12, 14, 14, 10, 8],
            Self::Shieldbearer => [17, 12, 15, 8, 13, 10],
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
            Self::Barbarian => vec![Athletics, Intimidation, Nature, Survival],
            Self::Bard => vec![Deception, Performance, Persuasion, SleightOfHand, Stealth],
            Self::Druid => vec![Insight, Nature, Perception, Religion],
            Self::Monk => vec![Acrobatics, Insight, Religion, Stealth],
            Self::Paladin => vec![Athletics, Intimidation, Medicine, Persuasion],
            Self::Ranger => vec![Nature, Perception, SleightOfHand, Stealth, Survival],
            Self::Sorcerer => vec![Arcana, Deception, History, Persuasion],
            Self::Warlock => vec![Arcana, Deception, History, Intimidation],
            Self::Alchemist => vec![Arcana, Investigation, Medicine, Nature],
            Self::Runeblade => vec![Arcana, Athletics, History, Perception],
            Self::Witch => vec![Deception, Insight, Medicine, Nature],
            Self::Shieldbearer => vec![Athletics, Insight, Intimidation, Perception],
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
            Self::Barbarian => {
                (&[(Greataxe, 1), (Handaxe, 4), (ExplorersPack, 1), (Gold, 15)], &[Greataxe, ExplorersPack])
            }
            Self::Bard => (
                &[(LeatherArmor, 1), (Dagger, 2), (Instrument, 1), (EntertainersPack, 1), (Gold, 19)],
                &[LeatherArmor, Dagger, Instrument, EntertainersPack],
            ),
            Self::Druid => (
                &[
                    (LeatherArmor, 1),
                    (Shield, 1),
                    (Sickle, 1),
                    (Quarterstaff, 1),
                    (HerbalismKit, 1),
                    (ExplorersPack, 1),
                    (Gold, 9),
                ],
                &[LeatherArmor, Shield, Quarterstaff, HerbalismKit, ExplorersPack],
            ),
            Self::Monk => (
                &[(Spear, 1), (Dagger, 5), (Instrument, 1), (ExplorersPack, 1), (Gold, 11)],
                &[Spear, Instrument, ExplorersPack],
            ),
            Self::Paladin => (
                &[
                    (ChainMail, 1),
                    (Shield, 1),
                    (Longsword, 1),
                    (Javelin, 6),
                    (HolySymbol, 1),
                    (PriestsPack, 1),
                    (Gold, 9),
                ],
                &[ChainMail, Shield, Longsword, HolySymbol, PriestsPack],
            ),
            Self::Ranger => (
                &[
                    (StuddedLeather, 1),
                    (Scimitar, 1),
                    (Shortsword, 1),
                    (Longbow, 1),
                    (Arrows, 20),
                    (Mistletoe, 1),
                    (ExplorersPack, 1),
                    (Gold, 7),
                ],
                &[StuddedLeather, Longbow, Mistletoe, ExplorersPack],
            ),
            Self::Sorcerer => (
                &[(Spear, 1), (Dagger, 2), (Crystal, 1), (DungeoneersPack, 1), (Gold, 28)],
                &[Spear, Crystal, DungeoneersPack],
            ),
            Self::Warlock => (
                &[
                    (LeatherArmor, 1),
                    (Sickle, 1),
                    (Dagger, 2),
                    (Orb, 1),
                    (OccultBook, 1),
                    (ScholarsPack, 1),
                    (Gold, 15),
                ],
                &[LeatherArmor, Sickle, Orb, ScholarsPack],
            ),
            Self::Alchemist => (
                &[(LeatherArmor, 1), (Dagger, 2), (HerbalismKit, 1), (ScholarsPack, 1), (Gold, 12)],
                &[LeatherArmor, Dagger, HerbalismKit, ScholarsPack],
            ),
            Self::Runeblade => (
                &[(ChainShirt, 1), (Longsword, 1), (Handaxe, 2), (Crystal, 1), (ExplorersPack, 1), (Gold, 6)],
                &[ChainShirt, Longsword, Crystal, ExplorersPack],
            ),
            Self::Witch => (
                &[
                    (Robe, 1),
                    (Quarterstaff, 1),
                    (Sickle, 1),
                    (Mistletoe, 1),
                    (OccultBook, 1),
                    (ExplorersPack, 1),
                    (Gold, 10),
                ],
                &[Robe, Quarterstaff, Mistletoe, OccultBook, ExplorersPack],
            ),
            Self::Shieldbearer => (
                &[(ChainMail, 1), (Shield, 1), (Mace, 1), (Javelin, 4), (DungeoneersPack, 1), (Gold, 5)],
                &[ChainMail, Shield, Mace, DungeoneersPack],
            ),
        }
    }

    /// The skill a human of this class knows besides.
    fn spare_skill(self) -> Skill {
        match self {
            Self::Barbarian | Self::Monk | Self::Witch => Skill::Perception,
            Self::Shieldbearer => Skill::Survival,
            Self::Wizard | Self::Druid => Skill::Medicine,
            Self::Warlock => Skill::Investigation,
            Self::Cleric => Skill::History,
            _ => Skill::Insight,
        }
    }
}

impl Species {
    pub const ALL: [Self; 9] = [
        Self::Human,
        Self::Elf,
        Self::Dwarf,
        Self::Halfling,
        Self::Dragonborn,
        Self::Gnome,
        Self::Goliath,
        Self::Orc,
        Self::Tiefling,
    ];

    /// What the DM should know about them. The rest is worked out by the program.
    pub fn traits(self) -> &'static str {
        match self {
            Self::Human => "",
            Self::Elf => "sees in the dark, cannot be put to sleep by magic",
            Self::Dwarf => "sees in the dark, tough against poison",
            Self::Halfling => "small and nimble, brave, lucky",
            Self::Dragonborn => "scales and the head of a dragon, breathes fire, fire harms them less",
            Self::Gnome => {
                "small, sees in the dark, hard to fool with magic, makes small illusions, speaks with small animals"
            }
            Self::Goliath => "taller than any human, carries twice as much, hard to hold on to",
            Self::Orc => "tusks, sees in the dark, does not stay down",
            Self::Tiefling => "horns and a tail, sees in the dark, fire harms them less, works small wonders",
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
            _ => {}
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

    /// Whether they are of this class and have found their path, which each
    /// class does at level 3.
    pub fn on_path(&self, class: Class) -> bool {
        self.class == class && self.level > 2
    }

    /// The most hit points at this level.
    pub(crate) fn hit_points(&self) -> i32 {
        let (die, con) = (self.class.hit_die(), self.modifier(Ability::Con));
        let level = i32::from(self.level);
        let tough = if self.species == Species::Dwarf { level } else { 0 };
        let dragon = if self.on_path(Class::Sorcerer) { level } else { 0 };
        die + con + (level - 1) * (die / 2 + 1 + con).max(1) + tough + dragon
    }
}
