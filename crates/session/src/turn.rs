use std::sync::atomic::{AtomicBool, Ordering};

use zar_ai::{AiError, Item, Model, Stop, ToolResult};
use zar_rules::{Dice, Life, death_save, heal};

use crate::{GameEvent, GameState, PastTurn, prompt, tools};

pub const MAX_INPUT_CHARS: usize = 4000;
const MAX_TOOL_CALLS: usize = 12;

/// Sent while the turn is still running. A failed turn takes all of it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveEvent {
    Text(String),
    Game(GameEvent),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnOutcome {
    pub state: GameState,
    pub narration: String,
    pub events: Vec<GameEvent>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TurnError {
    #[error("the text is empty")]
    EmptyInput,
    #[error("the text is too long")]
    InputTooLong,
    #[error("the character is dead")]
    CharacterDead,
    #[error(transparent)]
    Ai(#[from] AiError),
    #[error("the model kept calling tools")]
    ToolLimit,
    #[error("the reply was cut off")]
    Truncated,
    #[error("the model refused")]
    Refused,
    #[error("the reply was empty")]
    EmptyReply,
}

/// What the engine settles before the model speaks.
fn open_turn(state: &mut GameState, dice: &mut Dice) -> (Option<String>, Option<GameEvent>) {
    let c = &mut state.character;
    match c.life {
        Life::Dying { .. } => {
            let Ok(roll) = death_save(c, dice) else { return (None, None) };
            let result = match c.life {
                Life::Awake => "They wake with 1 HP and can act.",
                Life::Stable => "They are stable but still unconscious.",
                Life::Dead => "They die. Narrate their end; the story finishes here.",
                Life::Dying { .. } => "They are still dying and cannot act.",
            };
            let note = format!("The character was dying and rolled {roll} on a death save. {result}");
            (Some(note), Some(GameEvent::DeathSave { roll }))
        }
        Life::Stable => {
            let _ = heal(c, 1);
            (Some("Hours have passed. The character wakes up with 1 HP.".to_owned()), None)
        }
        Life::Awake | Life::Dead => (None, None),
    }
}

/// Checks that a turn can start and returns the text to play.
pub fn check_input<'a>(state: &GameState, input: &'a str) -> Result<&'a str, TurnError> {
    let input = input.trim();
    if input.is_empty() {
        Err(TurnError::EmptyInput)
    } else if input.chars().count() > MAX_INPUT_CHARS {
        Err(TurnError::InputTooLong)
    } else if state.character.life == Life::Dead {
        Err(TurnError::CharacterDead)
    } else {
        Ok(input)
    }
}

/// Plays a turn on a copy of the state. The same seed gives the same dice, so
/// a retry after a failure cannot improve a roll.
pub async fn run_turn(
    state: &GameState,
    history: &[PastTurn],
    input: &str,
    seed: u64,
    model: &dyn Model,
    on_event: &(dyn Fn(LiveEvent) + Send + Sync),
) -> Result<TurnOutcome, TurnError> {
    let input = check_input(state, input)?;
    let mut state = state.clone();
    let mut dice = Dice::from_seed(seed);
    let mut events = vec![];
    let (note, opening) = open_turn(&mut state, &mut dice);
    if let Some(event) = opening {
        on_event(LiveEvent::Game(event.clone()));
        events.push(event);
    }
    let mut request = prompt::build(&state, history, input, note.as_deref());
    let mut parts: Vec<String> = vec![];
    let (mut used, mut warned) = (0, false);

    loop {
        // Separates this reply's text from the text before the last tools.
        let gap = AtomicBool::new(!parts.is_empty());
        let reply = model
            .reply(&request, &|text| {
                if text.is_empty() {
                    return;
                }
                if gap.swap(false, Ordering::Relaxed) {
                    on_event(LiveEvent::Text("\n\n".to_owned()));
                }
                on_event(LiveEvent::Text(text.to_owned()));
            })
            .await?;
        state.usage += reply.usage.unwrap_or_default();
        if !reply.message.text.trim().is_empty() {
            parts.push(reply.message.text.trim().to_owned());
        }
        match reply.stop {
            Stop::ToolUse if !reply.message.tool_calls.is_empty() => {}
            Stop::ToolUse | Stop::End => break,
            Stop::MaxTokens => return Err(TurnError::Truncated),
            Stop::Refusal => return Err(TurnError::Refused),
            Stop::Other(_) => return Err(AiError::BadResponse.into()),
        }
        if warned {
            return Err(TurnError::ToolLimit);
        }

        let mut results = vec![];
        for call in &reply.message.tool_calls {
            let done = if used == MAX_TOOL_CALLS {
                warned = true;
                Err("tool limit reached for this turn; finish the narration without tools".to_owned())
            } else {
                used += 1;
                tools::apply(&mut state, call, &mut dice, history.len() as u32 + 1)
            };
            let (content, is_error) = match done {
                Ok((text, event)) => {
                    if let Some(event) = event {
                        on_event(LiveEvent::Game(event.clone()));
                        events.push(event);
                    }
                    (text, false)
                }
                Err(text) => (text, true),
            };
            results.push(ToolResult { call_id: call.id.clone(), content, is_error });
        }
        request.items.push(Item::Assistant(reply.message));
        request.items.push(Item::ToolResults(results));
    }

    let narration = parts.join("\n\n");
    if narration.is_empty() {
        return Err(TurnError::EmptyReply);
    }
    Ok(TurnOutcome { state, narration, events })
}
