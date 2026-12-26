//! Plays one turn: player text in, narration and a new state out.

mod chapter;
mod decide;
mod map;
mod prompt;
mod records;
mod state;
mod tools;
mod turn;

#[cfg(test)]
mod tests;

pub use map::{Cell, Ground, Map, MapView, MoveError, Object, Person, PersonView, Spot};
pub use state::{
    Chapter, EditError, Fact, FactKind, GameEvent, GameState, JournalEdit, Lang, Npc, PastTurn, PlayerView,
    Scene, Secret,
};
pub use turn::{LiveEvent, MAX_INPUT_CHARS, TurnError, TurnOutcome, check_input, run_turn};
