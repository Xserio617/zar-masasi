use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{Value, json};
use zar_ai::*;
use zar_rules::{Character, Dice, Life};
use zar_session::*;

type Answer = Result<Reply, AiError>;

struct Scripted {
    answers: Mutex<Vec<Answer>>,
    seen: Mutex<Vec<Request>>,
}
impl Scripted {
    fn new(answers: Vec<Answer>) -> Self {
        Self { answers: Mutex::new(answers), seen: Mutex::default() }
    }
    fn requests(&self) -> Vec<Request> {
        self.seen.lock().unwrap().clone()
    }
}
#[async_trait]
impl Model for Scripted {
    async fn reply(&self, r: &Request, on_text: &(dyn Fn(&str) + Send + Sync)) -> Answer {
        self.seen.lock().unwrap().push(r.clone());
        let a = self.answers.lock().unwrap().remove(0);
        if let Ok(a) = &a {
            on_text(&a.message.text);
        }
        a
    }
}

fn reply(text: &str, tools: Vec<(&str, Value)>, stop: Stop) -> Answer {
    let tool_calls = tools
        .into_iter()
        .enumerate()
        .map(|(i, (n, v))| ToolCall { id: format!("c{i}"), name: n.into(), input: Ok(v) })
        .collect();
    let usage = Some(Usage { input_tokens: 10, output_tokens: 1 });
    Ok(Reply { message: AssistantMessage { text: text.into(), tool_calls, raw: json!([]) }, stop, usage })
}
fn says(text: &str) -> Answer {
    reply(text, vec![], Stop::End)
}
fn calls(tools: Vec<(&str, Value)>) -> Answer {
    reply("", tools, Stop::ToolUse)
}
fn check(dc: u8) -> (&'static str, Value) {
    ("ability_check", json!({"reason":"kapı","ability":"wis","skill":"perception","dc":dc,"mode":"normal"}))
}
fn scene(title: &str) -> (&'static str, Value) {
    ("set_scene", json!({"title":title,"description":""}))
}
fn state() -> GameState {
    GameState::new(Lang::Tr, "Liman", Character::starter("Ada"))
}
fn results(r: &Request) -> Vec<ToolResult> {
    match r.items.last() {
        Some(Item::ToolResults(x)) => x.clone(),
        other => panic!("{other:?}"),
    }
}
async fn play(
    s: &GameState,
    input: &str,
    seed: u64,
    m: &Scripted,
) -> (Result<TurnOutcome, TurnError>, Vec<LiveEvent>) {
    let live = Mutex::new(vec![]);
    let r = run_turn(s, &[], input, seed, m, &|e| live.lock().unwrap().push(e)).await;
    (r, live.into_inner().unwrap())
}
async fn turn(s: &GameState, m: &Scripted) -> Result<TurnOutcome, TurnError> {
    play(s, "Bakıyorum", 42, m).await.0
}

#[tokio::test]
async fn failed_turn_and_retry_keep_the_roll() {
    let s = state();
    let broken = Scripted::new(vec![calls(vec![check(12)]), Err(AiError::Network)]);
    let (e, live) = play(&s, "Dinliyorum", 42, &broken).await;
    assert_eq!(e, Err(TurnError::Ai(AiError::Network)));
    let good = Scripted::new(vec![calls(vec![check(12)]), says("Fısıltı duyuyorsun.")]);
    let ok = play(&s, "Kulağımı dayıyorum", 42, &good).await.0.unwrap();
    let first: Vec<_> =
        live.into_iter().filter_map(|e| if let LiveEvent::Game(g) = e { Some(g) } else { None }).collect();
    assert_eq!(first.len(), 1);
    assert_eq!(first, ok.events);
}

#[tokio::test]
async fn sends_tool_error_back() {
    let m = Scripted::new(vec![calls(vec![check(40)]), says("Tamam.")]);
    let s = state();
    let o = turn(&s, &m).await.unwrap();
    let r = results(&m.requests()[1]);
    assert!(r[0].is_error);
    assert!(o.events.is_empty());
    assert_eq!(o.state.character, s.character);
}

#[tokio::test]
async fn broken_json_is_tool_error() {
    let mut a = calls(vec![check(12)]);
    a.as_mut().unwrap().message.tool_calls[0].input = Err("bad".into());
    let m = Scripted::new(vec![a, says("Tamam.")]);
    assert!(turn(&state(), &m).await.unwrap().events.is_empty());
    assert!(results(&m.requests()[1])[0].is_error);
}

#[tokio::test]
async fn runs_calls_in_order_and_answers_all() {
    let m = Scripted::new(vec![calls(vec![scene("A"), check(99), scene("B")]), says("Tamam.")]);
    let o = turn(&state(), &m).await.unwrap();
    let r = results(&m.requests()[1]);
    assert_eq!(r.iter().map(|r| r.call_id.as_str()).collect::<Vec<_>>(), ["c0", "c1", "c2"]);
    assert_eq!(r.iter().map(|r| r.is_error).collect::<Vec<_>>(), [false, true, false]);
    assert_eq!(o.state.scene.title, "B");
}

#[tokio::test]
async fn cut_reply_runs_no_tools() {
    let m = Scripted::new(vec![reply("yarım", vec![scene("A")], Stop::MaxTokens)]);
    let (r, live) = play(&state(), "x", 1, &m).await;
    assert_eq!(r, Err(TurnError::Truncated));
    assert!(live.iter().all(|e| matches!(e, LiveEvent::Text(_))));
}

#[tokio::test]
async fn limit_is_twelve() {
    let many = |n: usize| calls((0..n).map(|i| scene(&format!("S{i}"))).collect());
    let m = Scripted::new(vec![many(12), many(1), says("Bitti.")]);
    let o = turn(&state(), &m).await.unwrap();
    assert_eq!((o.events.len(), o.state.scene.title.as_str()), (12, "S11"));
    assert!(results(&m.requests()[1]).iter().all(|r| !r.is_error));
    assert!(results(&m.requests()[2])[0].is_error);

    let m = Scripted::new(vec![many(13), many(1)]);
    assert_eq!(turn(&state(), &m).await, Err(TurnError::ToolLimit));
    assert_eq!(m.requests().len(), 2);
}

#[tokio::test]
async fn unusable_replies() {
    for (a, want) in [
        (reply("", vec![], Stop::Refusal), TurnError::Refused),
        (says("  "), TurnError::EmptyReply),
        (reply("a", vec![], Stop::Other("x".into())), TurnError::Ai(AiError::BadResponse)),
    ] {
        assert_eq!(turn(&state(), &Scripted::new(vec![a])).await, Err(want));
    }
}

#[tokio::test]
async fn input_limits() {
    let none = Scripted::new(vec![]);
    assert_eq!(play(&state(), " \n", 1, &none).await.0, Err(TurnError::EmptyInput));
    assert_eq!(play(&state(), &"ı".repeat(4001), 1, &none).await.0, Err(TurnError::InputTooLong));
    assert!(none.requests().is_empty());
    let m = Scripted::new(vec![says("Tamam.")]);
    assert!(play(&state(), &"ı".repeat(4000), 1, &m).await.0.is_ok());
}

#[tokio::test]
async fn dead_character_cannot_act() {
    let mut s = state();
    (s.character.hp, s.character.life) = (0, Life::Dead);
    let m = Scripted::new(vec![]);
    assert_eq!(turn(&s, &m).await, Err(TurnError::CharacterDead));
}

#[tokio::test]
async fn dying_rolls_death_save_first() {
    let mut s = state();
    (s.character.hp, s.character.life) = (0, Life::Dying { successes: 0, failures: 0 });
    let m = Scripted::new(vec![says("Karanlık.")]);
    let o = turn(&s, &m).await.unwrap();
    let roll = Dice::from_seed(42).roll(20);
    assert_eq!(o.events, [GameEvent::DeathSave { roll }]);
    assert_ne!(o.state.character.life, s.character.life);
    assert!(m.requests()[0].system.contains(&format!("rolled {roll}")));
}

#[tokio::test]
async fn stable_wakes_with_one_hp() {
    let mut s = state();
    (s.character.hp, s.character.life) = (0, Life::Stable);
    let o = turn(&s, &Scripted::new(vec![says("Uyanıyorsun.")])).await.unwrap();
    assert_eq!((o.state.character.hp, o.state.character.life), (1, Life::Awake));
}

#[tokio::test]
async fn death_ends_with_narration() {
    let mut s = state();
    (s.character.hp, s.character.life) = (0, Life::Dying { successes: 0, failures: 2 });
    let seed = (0..).find(|s| Dice::from_seed(*s).roll(20) < 10).unwrap();
    let o = play(&s, "x", seed, &Scripted::new(vec![says("Son.")])).await.0.unwrap();
    assert_eq!(o.state.character.life, Life::Dead);
    assert_eq!(o.narration, "Son.");
}

#[tokio::test]
async fn usage_adds_up_and_text_joins() {
    let m = Scripted::new(vec![reply("Eğiliyorsun.", vec![check(12)], Stop::ToolUse), says("Duydun.")]);
    let (o, live) = play(&state(), "x", 1, &m).await;
    let o = o.unwrap();
    assert_eq!(o.state.usage, Usage { input_tokens: 20, output_tokens: 2 });
    assert_eq!(o.narration, "Eğiliyorsun.\n\nDuydun.");
    let streamed: String = live
        .iter()
        .filter_map(|e| if let LiveEvent::Text(t) = e { Some(t.as_str()) } else { None })
        .collect();
    assert_eq!(streamed, o.narration);
}
