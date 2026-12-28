use zar_ai::{AiError, Item, Model, Reply, Stop, ToolResult, Usage};
use zar_rules::{Dice, Life, Names, death_save, heal};

use crate::{
    GameEvent, GameState, PastTurn, PlayerView, bonds, chapter,
    decide::{Deciding, Decision, Step},
    fight, party, prompt,
    words::say,
};

pub const MAX_INPUT_CHARS: usize = 4000;
const MAX_TOOL_CALLS: usize = 12;
/// How many refused decisions a turn survives. Each one brings a new budget.
const MAX_RESTARTS: usize = 5;

/// Sent while the turn is still running. A failed turn takes all of it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveEvent {
    Text(String),
    Game(GameEvent),
    /// Everything has happened, but nothing is told yet.
    View(Box<PlayerView>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnOutcome {
    pub state: GameState,
    pub narration: String,
    pub events: Vec<GameEvent>,
    /// What this turn alone took.
    pub usage: Usage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TurnError {
    #[error("the text is empty")]
    EmptyInput,
    #[error("the text is too long")]
    InputTooLong,
    #[error("the character is dead")]
    CharacterDead,
    #[error("a fight has to be fought first")]
    Fighting,
    #[error(transparent)]
    Ai(#[from] AiError),
    #[error("the model kept calling tools")]
    ToolLimit,
    #[error("the model did not decide what happens")]
    NoDecision,
    #[error("the reply was cut off")]
    Truncated,
    #[error("the model refused")]
    Refused,
    #[error("the reply was empty")]
    EmptyReply,
}

/// What the engine settles before the model speaks.
fn open_turn(state: &mut GameState, dice: &mut Dice) -> (Option<String>, Option<GameEvent>) {
    let (lang, alone) = (state.lang, state.party.is_empty());
    let c = &mut state.character;
    match c.life {
        Life::Dying { .. } => {
            let Ok(roll) = death_save(c, dice) else { return (None, None) };
            let result = match c.life {
                Life::Awake => lang
                    .pick("1 canla uyanıyor, artık harekete geçebilir.", "They wake with 1 HP and can act."),
                Life::Stable => {
                    lang.pick("Artık ölmüyor ama hâlâ baygın.", "They are stable but still unconscious.")
                }
                Life::Dead if !alone => lang.pick(
                    "Ölüyor. Sonunu ve yanındaki yoldaşlarını anlat; hikâye onlarla sürecek.",
                    "They die. Narrate their end and the companions beside them; the story goes on with those.",
                ),
                Life::Dead => lang.pick(
                    "Ölüyor. Sonunu anlat; hikâye burada bitiyor.",
                    "They die. Narrate their end; the story finishes here.",
                ),
                Life::Dying { .. } => {
                    lang.pick("Hâlâ ölüyor ve hiçbir şey yapamaz.", "They are still dying and cannot act.")
                }
            };
            let note = say!(
                lang,
                "Karakter ölüyordu, ölüm kalım zarında {roll} attı. {result}",
                "The character was dying and rolled {roll} on a death save. {result}"
            );
            (Some(note), Some(GameEvent::DeathSave { roll }))
        }
        Life::Stable => {
            let _ = heal(c, 1);
            let en = "Hours have passed. The character wakes up with 1 HP.";
            (Some(lang.pick("Saatler geçti. Karakter 1 canla uyanıyor.", en).to_owned()), None)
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
    } else if state.fight.as_ref().is_some_and(|f| f.result.is_none()) {
        Err(TurnError::Fighting)
    } else {
        Ok(input)
    }
}

/// Names for whoever appears in this turn. They have dice of their own, so that
/// they do not change the rolls of the turn.
fn new_names(state: &GameState, seed: u64) -> Names {
    let taken = state.all_names();
    Names::draw(&mut Dice::from_seed(!seed), &taken.iter().map(String::as_str).collect::<Vec<_>>())
}

/// Turns the ways a reply can be unusable into errors.
pub(crate) fn usable(reply: &Reply) -> Result<(), TurnError> {
    match reply.stop {
        Stop::ToolUse | Stop::End => Ok(()),
        Stop::MaxTokens => Err(TurnError::Truncated),
        Stop::Refusal => Err(TurnError::Refused),
        Stop::Other(_) => Err(AiError::BadResponse.into()),
    }
}

/// Lets the model read and queue effects until it calls resolve. Only the
/// token count of the state changes here.
async fn decide(
    state: &mut GameState,
    history: &[PastTurn],
    input: &str,
    note: Option<&str>,
    names: &Names,
    model: &dyn Model,
) -> Result<Decision, TurnError> {
    let start = state.clone();
    let mut deciding = Deciding::new(&start, history, input, names);
    let mut request = prompt::decide(&start, history, input, note, &deciding.read_in_advance(), names);
    let (mut used, mut restarts, mut warned, mut reminded) = (0, 0, false, false);
    loop {
        let reply = model.reply(&request, &|_| {}).await?;
        state.usage += reply.usage.unwrap_or_default();
        usable(&reply)?;
        let calls = &reply.message.tool_calls;
        if calls.is_empty() {
            if reminded {
                return Err(TurnError::NoDecision);
            }
            reminded = true;
            if !reply.message.text.trim().is_empty() {
                request.items.push(Item::Assistant(reply.message));
            }
            let text = start.lang.pick(
                "Bu adımda düz metin geçersizdir. Etkileri sıraya koy ve `resolve` çağır.",
                "Text does not count in this step. Queue the effects and call resolve.",
            );
            request.items.push(Item::User(text.to_owned()));
            continue;
        }

        let last_chance = warned;
        let mut started_over = false;
        let mut results: Vec<Option<ToolResult>> = vec![None; calls.len()];
        // A decision counts only once everything next to it is known.
        let (last, first): (Vec<usize>, Vec<usize>) =
            (0..calls.len()).partition(|&i| calls[i].name == "resolve");
        let mut held = false;
        for i in first.into_iter().chain(last) {
            let call = &calls[i];
            let step = if used >= MAX_TOOL_CALLS && call.name != "resolve" {
                warned = true;
                let en = "tool limit reached for this turn; call resolve now";
                Step::Refused(
                    start.lang.pick("bu turun araç sınırı doldu; şimdi `resolve` çağır", en).to_owned(),
                )
            } else {
                used += 1;
                deciding.handle(call, held)
            };
            let (content, is_error) = match step {
                Step::Done(decision) => return Ok(*decision),
                Step::Answer(text) => (text, false),
                Step::Refused(text) => (text, true),
                Step::StartOver(text) => {
                    restarts += 1;
                    if restarts > MAX_RESTARTS {
                        return Err(TurnError::ToolLimit);
                    }
                    (used, warned, started_over) = (0, false, true);
                    (text, true)
                }
            };
            held |= is_error;
            results[i] = Some(ToolResult { call_id: call.id.clone(), content, is_error });
        }
        if last_chance && !started_over {
            return Err(TurnError::ToolLimit);
        }
        deciding.next_reply();
        request.items.push(Item::Assistant(reply.message));
        request.items.push(Item::ToolResults(results.into_iter().flatten().collect()));
    }
}

/// Plays a turn on a copy of the state: the model decides, the program carries
/// it out, the model tells it. The same seed gives the same dice, so a retry
/// after a failure cannot improve a roll.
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
    let before = std::mem::take(&mut state.usage);
    chapter::close(&mut state, history, model).await;
    let mut dice = Dice::from_seed(seed);
    let mut events = vec![];
    let mut happened = |event: GameEvent| {
        on_event(LiveEvent::Game(event.clone()));
        events.push(event);
    };
    party::welcome(&mut state, seed);
    bonds::time_passes(&mut state);
    let entry = state.opening.take();
    let ended = fight::wrap_up(&mut state);
    let (note, opening) = open_turn(&mut state, &mut dice);
    opening.into_iter().for_each(&mut happened);
    let note = entry.into_iter().chain(ended).chain(note).reduce(|a, b| format!("{a}\n{b}"));
    let note = note.as_deref();

    let mut decision = None;
    let mut results = vec![];
    if state.character.life != Life::Dead {
        let names = new_names(&state, seed);
        let decided = decide(&mut state, history, input, note, &names, model).await?;
        results = decided.carry_out(&mut state, &mut dice, history.len() as u32 + 1, &mut happened);
        decision = Some(decided);
    }

    let mut view = state.player_view();
    view.usage += before;
    on_event(LiveEvent::View(Box::new(view)));

    let request = prompt::narrate(&state, history, input, note, decision.as_ref(), &results, &events);
    let reply = model
        .reply(&request, &|text| {
            if !text.is_empty() {
                on_event(LiveEvent::Text(text.to_owned()));
            }
        })
        .await?;
    state.usage += reply.usage.unwrap_or_default();
    usable(&reply)?;
    let narration = reply.message.text.trim().to_owned();
    if narration.is_empty() {
        return Err(TurnError::EmptyReply);
    }
    let usage = state.usage;
    state.usage += before;
    Ok(TurnOutcome { state, narration, events, usage })
}
