//! Plays one turn: player text in, narration and a new state out.

mod arena;
mod bonds;
mod chapter;
mod decide;
mod fight;
mod heir;
mod map;
mod party;
mod prompt;
mod records;
mod specs;
mod state;
mod stories;
mod text_en;
mod text_tr;
mod tools;
mod turn;
mod words;

#[cfg(test)]
mod tests;

pub use bonds::{Bond, Tie};
pub use fight::{
    Aid, Choice, Fate, Fight, FightAction, FightError, FightEvent, FightView, Foe, FoeView, FriendView,
    Outcome, Target, fight_act,
};
pub use heir::{Arrival, Fallen, Heir, HeirError, Kinship};
pub use map::{Cell, Ground, Map, MapView, Object, Person, PersonView, Spot};
pub use party::{Companion, CompanionView};
pub use state::{
    Chapter, EditError, Fact, FactKind, GameEvent, GameState, JournalEdit, Lang, Npc, PastTurn, PlayerView,
    Scene, Secret,
};
pub use turn::{LiveEvent, MAX_INPUT_CHARS, TurnError, TurnOutcome, check_input, run_turn};
