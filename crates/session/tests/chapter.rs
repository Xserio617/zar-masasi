//! Memory: a fresh start every thirty turns, and what survives it.
use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{Value, json};
use zar_ai::*;
use zar_rules::Character;
use zar_session::*;

/// Answers each kind of request in its own way and keeps what it was sent.
struct Dm {
    summary: Result<&'static str, AiError>,
    look_for: Option<&'static str>,
    seen: Mutex<Vec<Request>>,
}
impl Dm {
    fn new(summary: Result<&'static str, AiError>) -> Self {
        Self { summary, look_for: None, seen: Mutex::default() }
    }
    fn seen(&self) -> Vec<Request> {
        self.seen.lock().unwrap().clone()
    }
}
fn text(r: &Request) -> String {
    format!("{}\n{:?}", r.system, r.items)
}
fn says(text: &str) -> Reply {
    let message = AssistantMessage { text: text.into(), tool_calls: vec![], raw: json!([]) };
    Reply {
        message,
        stop: Stop::End,
        usage: Some(Usage { input_tokens: 10, output_tokens: 1, cached_tokens: 0 }),
    }
}
fn calls(name: &str, input: Value) -> Reply {
    let mut r = says("");
    r.message.tool_calls = vec![ToolCall { id: "1".into(), name: name.into(), input: Ok(input) }];
    r.stop = Stop::ToolUse;
    r
}
#[async_trait]
impl Model for Dm {
    async fn reply(&self, r: &Request, on_text: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        self.seen.lock().unwrap().push(r.clone());
        if !r.tools.is_empty() {
            if let (Some(words), 1) = (self.look_for, r.items.len()) {
                return Ok(calls("read", json!({"topic":"past","query":words})));
            }
            return Ok(calls(
                "resolve",
                json!({"attempt":"x","uses_items":false,"relies_on_past":false,"present":[],"people":[],"outcome":"olur"}),
            ));
        }
        if text(r).contains("# The player wrote") {
            on_text("Tamam.");
            return Ok(says("Tamam."));
        }
        on_text("ÖZET SIZDI");
        self.summary.map(says)
    }
}

fn history(n: usize) -> Vec<PastTurn> {
    (1..=n).map(|i| PastTurn { player: format!("hamle-{i}."), narration: format!("anlatı-{i}.") }).collect()
}
fn state() -> GameState {
    let mut s = GameState::new(Lang::En, "Liman", Character::starter("Ada"));
    let promise = "Rıza'ya yardım sözü verdi".to_owned();
    s.facts.push(Fact { id: 1, turn: 5, kind: FactKind::Promise, text: promise, open: true });
    s.secrets.push(Secret { id: 1, text: "Kaptan hain".into(), revealed: false });
    s
}
async fn play(s: &GameState, turns: usize, m: &Dm) -> (GameState, Vec<LiveEvent>) {
    let live = Mutex::new(vec![]);
    let o = run_turn(s, &history(turns), "Bakıyorum", 1, m, &|e| live.lock().unwrap().push(e)).await.unwrap();
    (o.state, live.into_inner().unwrap())
}

#[tokio::test]
async fn thirty_turns_are_sent_whole() {
    let m = Dm::new(Ok("ÖZET"));
    let (s, _) = play(&state(), 29, &m).await;
    let seen = m.seen();
    assert_eq!(seen.len(), 2, "no summary yet");
    for r in &seen {
        assert!(text(r).contains("hamle-1.") && text(r).contains("anlatı-29."));
    }
    assert!(s.chapters.is_empty());
}

#[tokio::test]
async fn turn_31_starts_fresh() {
    let m = Dm::new(Ok(" ÖZET "));
    let (s, live) = play(&state(), 30, &m).await;
    let seen = m.seen();
    assert_eq!(seen.len(), 3);
    let asked = text(&seen[0]);
    assert!(asked.contains("hamle-1.") && asked.contains("anlatı-30.") && !asked.contains("Bakıyorum"));
    for r in &seen[1..] {
        let sent = text(r);
        assert!(sent.contains("ÖZET") && sent.contains("Rıza'ya yardım sözü verdi"));
        assert!(sent.contains("hamle-29.") && sent.contains("anlatı-30."));
        assert!(!sent.contains("hamle-28.") && !sent.contains("anlatı-1."));
    }
    assert_eq!(s.chapters, [Chapter { last_turn: 30, text: "ÖZET".into() }]);
    assert_eq!(s.summarized, 30);
    assert_eq!(s.usage.input_tokens, 30, "the summary is counted");
    assert_eq!(live[1..], [LiveEvent::Text("Tamam.".into())], "the summary is not told to the player");

    let m = Dm::new(Ok("İKİNCİ"));
    let (s, _) = play(&s, 59, &m).await;
    assert_eq!((s.chapters.len(), m.seen().len()), (1, 2));
    let m = Dm::new(Ok("İKİNCİ"));
    let (s, _) = play(&s, 60, &m).await;
    assert_eq!(s.chapters.iter().map(|c| c.last_turn).collect::<Vec<_>>(), [30, 60]);
    let asked = text(&m.seen()[0]);
    assert!(asked.contains("ÖZET") && asked.contains("hamle-31.") && !asked.contains("hamle-30."));
}

#[tokio::test]
async fn failed_summary_does_not_stop_the_game() {
    for bad in [Err(AiError::Overloaded), Ok("  ")] {
        let m = Dm::new(bad);
        let (s, _) = play(&state(), 30, &m).await;
        assert!(s.chapters.is_empty());
        assert_eq!(s.summarized, 0);
        assert!(text(&m.seen()[1]).contains("hamle-1."), "nothing is forgotten without a summary");
        let m = Dm::new(Ok("ÖZET"));
        let (s, _) = play(&s, 31, &m).await;
        assert_eq!(s.chapters[0].last_turn, 31);
    }
}

#[tokio::test]
async fn summary_never_sees_secrets() {
    let m = Dm::new(Ok("ÖZET"));
    play(&state(), 30, &m).await;
    let seen = m.seen();
    assert!(!text(&seen[0]).contains("hain"));
    assert!(text(&seen[1]).contains("hain"), "the deciding step still knows");
}

#[tokio::test]
async fn deleting_a_chapter_does_not_bring_turns_back() {
    let (mut s, _) = play(&state(), 30, &Dm::new(Ok("ÖZET"))).await;
    s.chapters.clear();
    s.facts.clear();
    let m = Dm::new(Ok("YENİ"));
    let (s, _) = play(&s, 31, &m).await;
    assert!(s.chapters.is_empty());
    for r in m.seen() {
        assert!(!text(&r).contains("ÖZET") && !text(&r).contains("sözü") && !text(&r).contains("hamle-5."));
    }
}

#[tokio::test]
async fn past_can_be_searched() {
    let (s, _) = play(&state(), 30, &Dm::new(Ok("ÖZET"))).await;
    let mut past = history(31);
    past[6].narration = "İskelede paslı bir sandık buldun.".into();
    for (words, found) in [("PASLI SANDIĞI", true), ("ejderha", false)] {
        let m = Dm { look_for: Some(words), ..Dm::new(Ok("ÖZET")) };
        run_turn(&s, &past, "x", 1, &m, &|_| {}).await.unwrap();
        let sent = text(&m.seen()[1]);
        assert_eq!(sent.contains("Turn 7. Player: hamle-7."), found);
        assert_eq!(sent.contains("Nothing in the past matches"), !found);
    }
}
