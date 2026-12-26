//! Closes a chapter: a summary takes the place of turns that are no longer
//! sent, so that every chapter starts with a fresh model.

use zar_ai::Model;

use crate::{Chapter, GameState, PastTurn, prompt, turn::usable};

const CHAPTER_TURNS: usize = 30;

/// Writes the summary when a chapter is full. If that fails, everything stays
/// as it is and the next turn tries again.
pub(crate) async fn close(state: &mut GameState, history: &[PastTurn], model: &dyn Model) {
    let from = (state.summarized as usize).min(history.len());
    if history.len() - from < CHAPTER_TURNS {
        return;
    }
    let request = prompt::summarize(state, &history[from..], from + 1);
    let Ok(reply) = model.reply(&request, &|_| {}).await else { return };
    state.usage += reply.usage.unwrap_or_default();
    let text = reply.message.text.trim();
    if usable(&reply).is_err() || text.is_empty() {
        return;
    }
    state.summarized = history.len() as u32;
    state.chapters.push(Chapter { last_turn: state.summarized, text: text.to_owned() });
}
