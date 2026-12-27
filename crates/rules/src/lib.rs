//! Pure rules engine. Knows nothing about the AI, files or the interface.

mod character;
mod check;
mod dice;
mod names;
mod vitals;

pub use character::{
    Abilities, Ability, About, Character, Gender, Item, ItemIcon, ItemKind, Life, Skill, StoryItem,
};
pub use check::{CheckRequest, CheckResult, RollMode, ability_check};
pub use dice::Dice;
pub use names::Names;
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
}
