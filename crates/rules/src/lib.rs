//! Pure rules engine. Knows nothing about the AI, files or the interface.

mod character;
mod check;
mod combat;
mod creation;
mod dice;
mod gear;
mod growth;
mod monsters;
mod names;
mod powers;
mod vitals;

pub use character::{
    Abilities, Ability, About, Character, Gender, Item, ItemIcon, ItemKind, Life, Skill, StoryItem,
};
pub use check::{CheckRequest, CheckResult, RollMode, ability_check};
pub use combat::{Attack, Mastery, Strike, inspired, roll_attack, roll_spell};
pub use creation::{Class, Species};
pub use dice::Dice;
pub use gear::{Slot, Worn, put_on, take_off};
pub use growth::{Progress, gain, progress};
pub use monsters::{Monster, Stats, fair, foes_allowed};
pub use names::Names;
pub use powers::{Spent, cure, healing_word, lay_on_hands, rest, second_wind};
pub use vitals::{damage, death_save, heal};

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    #[error("dc must be between 5 and 30")]
    DcOutOfRange,
    #[error("the character is not conscious")]
    NotAwake,
    #[error("the character is not making death saves")]
    NotDying,
    #[error("the character is dead")]
    Dead,
    #[error("the amount must be positive")]
    AmountOutOfRange,
    #[error("the bag does not hold that")]
    NotInBag,
    #[error("that cannot be worn or held")]
    NotWearable,
    #[error("nothing of that is left until the next rest")]
    NothingLeft,
}
