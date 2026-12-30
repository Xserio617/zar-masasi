//! What the character wears and holds.

use serde::{Deserialize, Serialize};

use crate::{Ability, Character, Class, ItemIcon, ItemKind, Mastery, RollMode, RuleError, Skill};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Head,
    Neck,
    Back,
    Body,
    MainHand,
    OffHand,
    Ring,
    Belt,
}

/// Something in its place on the body. It stays in the bag's lists as well.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worn {
    pub slot: Slot,
    /// The name of the kind, or of the story item.
    pub item: String,
}

pub(crate) fn starting_gear() -> Vec<Worn> {
    [(Slot::Body, "chain_mail"), (Slot::MainHand, "greatsword"), (Slot::Back, "dungeoneers_pack")]
        .map(|(slot, item)| Worn { slot, item: item.to_owned() })
        .into()
}

/// What a weapon is by itself, whoever holds it.
#[derive(Clone, Copy)]
pub(crate) struct Weapon {
    pub dice: (u32, u32),
    /// The sides of the die when the other hand is free to help. Zero if it
    /// makes no difference.
    pub both_hands: u32,
    pub two_handed: bool,
    pub range: Option<(usize, usize)>,
    pub bow: bool,
    pub fine: bool,
    pub light: bool,
    pub simple: bool,
    pub mastery: Option<Mastery>,
}

fn same(a: &str, b: &str) -> bool {
    let fold = |text: &str| text.replace(['ı', 'İ', 'I'], "i").to_lowercase();
    fold(a) == fold(b)
}

impl ItemKind {
    pub fn slot(self) -> Option<Slot> {
        match self {
            Self::ChainMail | Self::LeatherArmor | Self::StuddedLeather | Self::ChainShirt | Self::Robe => {
                Some(Slot::Body)
            }
            Self::Shield => Some(Slot::OffHand),
            Self::DungeoneersPack
            | Self::BurglarsPack
            | Self::ScholarsPack
            | Self::PriestsPack
            | Self::ExplorersPack
            | Self::EntertainersPack => Some(Slot::Back),
            Self::HolySymbol | Self::Crystal | Self::Mistletoe => Some(Slot::Neck),
            Self::ThievesTools
            | Self::Spellbook
            | Self::Instrument
            | Self::HerbalismKit
            | Self::Orb
            | Self::OccultBook => Some(Slot::Belt),
            Self::Arrows | Self::Gold => None,
            _ => self.weapon().map(|_| Slot::MainHand),
        }
    }

    fn two_handed(self) -> bool {
        self.weapon().is_some_and(|w| w.two_handed)
    }

    pub(crate) fn weapon(self) -> Option<Weapon> {
        let (thrown, hurled) = (Some((4, 12)), Some((6, 24)));
        let blade = |count, sides, mastery| Weapon {
            dice: (count, sides),
            both_hands: 0,
            two_handed: false,
            range: None,
            bow: false,
            fine: false,
            light: false,
            simple: false,
            mastery: Some(mastery),
        };
        let bow = |sides, range, mastery| Weapon {
            range: Some(range),
            bow: true,
            two_handed: true,
            ..blade(1, sides, mastery)
        };
        let simple = |sides, mastery| Weapon { simple: true, ..blade(1, sides, mastery) };
        Some(match self {
            Self::Greatsword => Weapon { two_handed: true, ..blade(2, 6, Mastery::Graze) },
            Self::Greataxe => Weapon { two_handed: true, ..blade(1, 12, Mastery::Cleave) },
            Self::Longsword => Weapon { both_hands: 10, ..blade(1, 8, Mastery::Sap) },
            Self::Flail => blade(1, 8, Mastery::Sap),
            Self::Shortsword => Weapon { fine: true, light: true, ..blade(1, 6, Mastery::Vex) },
            Self::Scimitar => Weapon { fine: true, light: true, ..blade(1, 6, Mastery::Nick) },
            Self::Mace => simple(6, Mastery::Sap),
            // Nobody who starts with one has mastered it.
            Self::Quarterstaff => Weapon { both_hands: 8, mastery: None, ..simple(6, Mastery::Sap) },
            Self::Spear => Weapon { both_hands: 8, range: thrown, ..simple(6, Mastery::Sap) },
            Self::Sickle => Weapon { light: true, ..simple(4, Mastery::Nick) },
            Self::Handaxe => Weapon { light: true, range: thrown, ..simple(6, Mastery::Vex) },
            Self::Dagger => Weapon { fine: true, light: true, range: thrown, ..simple(4, Mastery::Nick) },
            Self::Javelin => Weapon { range: hurled, ..simple(6, Mastery::Slow) },
            Self::Shortbow => Weapon { simple: true, ..bow(6, (16, 64), Mastery::Vex) },
            Self::Longbow => bow(8, (30, 120), Mastery::Slow),
            _ => return None,
        })
    }
}

impl ItemIcon {
    /// Story items go where their picture belongs. It changes nothing else.
    pub fn slot(self) -> Option<Slot> {
        match self {
            Self::Mask => Some(Slot::Head),
            Self::Amulet => Some(Slot::Neck),
            Self::Cloth => Some(Slot::Back),
            Self::Blade => Some(Slot::MainHand),
            Self::Shield | Self::Torch => Some(Slot::OffHand),
            Self::Ring => Some(Slot::Ring),
            Self::Pouch | Self::Potion | Self::Rope | Self::Tool | Self::Key | Self::Herb | Self::Drink => {
                Some(Slot::Belt)
            }
            _ => None,
        }
    }
}

impl Character {
    pub(crate) fn wears(&self, kind: ItemKind) -> bool {
        self.worn.iter().any(|w| w.item == kind.name())
    }

    /// The name on record and the place of something in the bag.
    fn find(&self, item: &str) -> Option<(String, Option<Slot>)> {
        let kind = self.items.iter().map(|i| i.kind).find(|k| same(k.name(), item));
        let story = || self.story_items.iter().find(|i| same(&i.name, item));
        kind.map(|k| (k.name().to_owned(), k.slot()))
            .or_else(|| story().map(|i| (i.name.clone(), i.icon.slot())))
    }

    /// Where something in the bag would go on the body.
    pub fn slot_of(&self, item: &str) -> Option<Slot> {
        self.find(item.trim())?.1
    }

    /// Takes off what is no longer in the bag and works out the armour class.
    pub fn check_gear(&mut self) {
        let worn = std::mem::take(&mut self.worn);
        self.worn = worn.into_iter().filter(|w| self.find(&w.item).is_some()).collect();
        let dex = self.modifier(Ability::Dex);
        let body = if self.wears(ItemKind::ChainMail) {
            16
        } else if self.wears(ItemKind::ChainShirt) {
            13 + dex.min(2)
        } else if self.wears(ItemKind::StuddedLeather) {
            12 + dex
        } else if self.wears(ItemKind::LeatherArmor) {
            11 + dex
        } else {
            // Some learn to do without armour.
            let bare = match self.class {
                Class::Barbarian => self.modifier(Ability::Con),
                Class::Monk if !self.wears(ItemKind::Shield) => self.modifier(Ability::Wis),
                Class::Sorcerer if self.on_path(Class::Sorcerer) => self.modifier(Ability::Cha),
                _ => 0,
            };
            10 + dex + bare.max(0)
        };
        let shield = if self.wears(ItemKind::Shield) { 2 } else { 0 };
        self.ac = (body + shield).clamp(0, 30) as u8;
    }

    /// Chain mail is loud, which costs one step on the way from advantage to
    /// disadvantage.
    pub fn roll_mode(&self, skill: Option<Skill>, mode: RollMode) -> RollMode {
        if skill != Some(Skill::Stealth) || !self.wears(ItemKind::ChainMail) {
            return mode;
        }
        if mode == RollMode::Advantage { RollMode::Normal } else { RollMode::Disadvantage }
    }
}

/// Puts something from the bag in its place. What was there goes back.
pub fn put_on(c: &mut Character, item: &str) -> Result<(), RuleError> {
    let (item, slot) = c.find(item.trim()).ok_or(RuleError::NotInBag)?;
    let slot = slot.ok_or(RuleError::NotWearable)?;
    let big = |name: &str| ItemKind::ALL.iter().any(|k| k.two_handed() && k.name() == name);
    let hands = big(&item) || (slot == Slot::OffHand && c.worn.iter().any(|w| big(&w.item)));
    c.worn.retain(|w| w.slot != slot && !(hands && matches!(w.slot, Slot::MainHand | Slot::OffHand)));
    c.worn.push(Worn { slot, item });
    c.check_gear();
    Ok(())
}

pub fn take_off(c: &mut Character, slot: Slot) {
    c.worn.retain(|w| w.slot != slot);
    c.check_gear();
}
