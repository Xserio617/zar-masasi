use std::{
    collections::HashMap,
    fs,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use serde_json::json;
use tempfile::TempDir;
use tokio::sync::Notify;
use zar_ai::*;
use zar_app::{keys::*, service::*};
use zar_rules::{About, Class, Gender, Species};
use zar_session::{Arrival, FightAction, FightEvent, GameEvent, Heir, JournalEdit, Kinship, Lang};
use zar_storage::{ProviderKind, Settings, Store};

const FIGHTER: (Species, Class) = (Species::Human, Class::Fighter);
const KEY: &str = "sk-TESTSECRET-0123456789";

#[derive(Clone, Default)]
struct Memory(Arc<Mutex<HashMap<String, String>>>);
impl KeyVault for Memory {
    fn get(&self, account: &str) -> Result<Option<String>, AppError> {
        Ok(self.0.lock().unwrap().get(account).cloned())
    }
    fn set(&self, account: &str, key: &str) -> Result<(), AppError> {
        self.0.lock().unwrap().insert(account.into(), key.into());
        Ok(())
    }
}

struct Fixture {
    dir: TempDir,
    vault: Memory,
    service: Service,
}
fn fixture() -> Fixture {
    let dir = TempDir::new().unwrap();
    let vault = Memory::default();
    let store = Store::open(&dir.path().join("t.db")).unwrap();
    Fixture { service: Service::new(store, Box::new(vault.clone())), dir, vault }
}
fn settings(provider: ProviderKind, base_url: &str) -> Settings {
    Settings { provider, base_url: base_url.into(), model: "m".into(), lang: Lang::Tr }
}
fn anthropic() -> Settings {
    settings(ProviderKind::Anthropic, "")
}
fn deepseek() -> Settings {
    settings(ProviderKind::Deepseek, "")
}
fn router(url: &str) -> Settings {
    settings(ProviderKind::OpenaiCompat, url)
}
fn code<T>(r: Result<T, AppError>) -> &'static str {
    r.err().expect("should fail").code
}

/// Answers from a script; waits for `gate` first when there is one.
#[derive(Default)]
struct Fake {
    answers: Mutex<Vec<Result<Reply, AiError>>>,
    asked: Mutex<usize>,
    entered: Notify,
    gate: Option<Notify>,
}
#[async_trait]
impl Model for Fake {
    async fn reply(&self, _: &Request, on_text: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        *self.asked.lock().unwrap() += 1;
        self.entered.notify_one();
        if let Some(gate) = &self.gate {
            gate.notified().await;
        }
        let a = self.answers.lock().unwrap().remove(0);
        if let Ok(a) = &a {
            on_text(&a.message.text);
        }
        a
    }
}
fn says(text: &str) -> Result<Reply, AiError> {
    let message = AssistantMessage { text: text.into(), tool_calls: vec![], raw: json!([]) };
    Ok(Reply { message, stop: Stop::End, usage: None })
}
fn uses(tools: Vec<(&str, serde_json::Value)>) -> Result<Reply, AiError> {
    let tool_calls = tools
        .into_iter()
        .enumerate()
        .map(|(i, (name, input))| ToolCall { id: i.to_string(), name: name.into(), input: Ok(input) })
        .collect();
    let message = AssistantMessage { text: String::new(), tool_calls, raw: json!([]) };
    Ok(Reply { message, stop: Stop::ToolUse, usage: None })
}
fn decision() -> serde_json::Value {
    json!({"attempt":"x","uses_items":false,"relies_on_past":false,"present":[],"items":[],"people":[],"outcome":"olur"})
}
fn decides() -> Result<Reply, AiError> {
    uses(vec![("resolve", decision())])
}
fn checks() -> Result<Reply, AiError> {
    let mut input = decision();
    input["check"] = json!({"reason":"x","ability":"wis","difficulty":"normal","mode":"normal","success":"a","failure":"b"});
    uses(vec![("resolve", input)])
}
fn fake(answers: Vec<Result<Reply, AiError>>) -> Fake {
    Fake { answers: Mutex::new(answers), ..Default::default() }
}

#[test]
fn account_is_bound_to_origin() {
    assert_eq!(account(&anthropic()).unwrap(), "anthropic:https://api.anthropic.com");
    assert_eq!(
        account(&router("https://openrouter.ai/api/v1")).unwrap(),
        "openai_compat:https://openrouter.ai"
    );
    assert_eq!(
        account(&router("http://localhost:11434/v1")).unwrap(),
        "openai_compat:http://localhost:11434"
    );
    assert_ne!(account(&router("https://a.com")).unwrap(), account(&router("https://b.com")).unwrap());
    assert_eq!(account(&deepseek()).unwrap(), "deepseek:https://api.deepseek.com");
    assert_eq!(code(account(&router("nonsense"))), "insecure_url");
}

#[test]
fn key_stays_in_the_vault() {
    let f = fixture();
    f.service.save_setup(anthropic(), Some(format!(" {KEY}\n"))).unwrap();
    assert_eq!(f.vault.0.lock().unwrap()["anthropic:https://api.anthropic.com"], KEY);
    let setup = f.service.setup().unwrap();
    assert!(setup.has_key);
    assert!(!serde_json::to_string(&setup).unwrap().contains("TESTSECRET"));
    f.service.create("Sis", "Liman", "Ada", FIGHTER, About::default()).unwrap();
    let mut files = 0;
    for file in fs::read_dir(f.dir.path()).unwrap() {
        let bytes = fs::read(file.unwrap().path()).unwrap_or_default();
        assert!(!bytes.windows(10).any(|w| w == &KEY.as_bytes()[..10]));
        files += 1;
    }
    assert!(files >= 2, "the write-ahead log is checked too");
}

#[test]
fn saving_without_a_key_keeps_the_old_one() {
    let f = fixture();
    assert!(f.service.setup().unwrap().settings.is_none());
    f.service.save_setup(anthropic(), Some(KEY.into())).unwrap();
    f.service.save_setup(anthropic(), Some("  ".into())).unwrap();
    f.service.save_setup(anthropic(), None).unwrap();
    assert!(f.service.setup().unwrap().has_key);
    f.service.save_setup(router("https://other.example/v1"), None).unwrap();
    assert!(!f.service.setup().unwrap().has_key, "a new address starts without a key");
}

#[test]
fn setup_problems_have_codes() {
    let f = fixture();
    let model = |s: Settings, k: Option<String>| f.service.model(&s, k).map(|_| ());
    for s in [anthropic(), deepseek()] {
        assert_eq!(code(model(s.clone(), None)), "missing_key");
        assert!(model(s, Some(KEY.into())).is_ok());
    }
    assert!(model(anthropic(), Some(KEY.into())).is_ok());
    assert!(model(router("http://localhost:11434/v1"), None).is_ok());
    assert_eq!(code(model(router("http://example.com"), None)), "insecure_url");
    let mut blank = anthropic();
    blank.model = " ".into();
    assert_eq!(code(f.service.save_setup(blank, None)), "missing_model");
    assert_eq!(code(f.service.saved_model().map(|_| ())), "missing_setup");
}

#[test]
fn new_adventure_uses_the_saved_language() {
    let f = fixture();
    assert_eq!(code(f.service.create("A", "", "Ada", FIGHTER, About::default())), "missing_setup");
    f.service.save_setup(anthropic(), None).unwrap();
    for (title, name) in [(" ", "Ada"), ("A", " ")] {
        assert_eq!(code(f.service.create(title, "", name, FIGHTER, About::default())), "empty_input");
    }
    let id = f.service.create(" Sis ", "", " Ada ", FIGHTER, About::default()).unwrap();
    assert_eq!(f.service.list().unwrap()[0].title, "Sis");
    assert_eq!(f.service.open(id).unwrap().view.character.name, "Ada");
}

fn started() -> (Fixture, i64) {
    let f = fixture();
    f.service.save_setup(anthropic(), None).unwrap();
    let id = f.service.create("Sis", "Liman", "Ada", FIGHTER, About::default()).unwrap();
    (f, id)
}

#[tokio::test]
async fn play_commits() {
    let (f, id) = started();
    let played =
        f.service.play(id, " Bak ", &fake(vec![decides(), says("Sis var.")]), &|_| {}).await.unwrap();
    assert_eq!((played.turn.no, played.turn.player.as_str()), (1, "Bak"));
    let open = f.service.open(id).unwrap();
    assert_eq!(open.turns, [played.turn]);
    assert_eq!(open.pending_text, None);
}

#[tokio::test]
async fn failed_play_keeps_state_and_pending_text() {
    let (f, id) = started();
    let r = f.service.play(id, "Bak", &fake(vec![Err(AiError::Network)]), &|_| {}).await;
    assert_eq!(code(r), "network");
    let open = f.service.open(id).unwrap();
    assert!(open.turns.is_empty());
    assert_eq!(open.pending_text.as_deref(), Some("Bak"));
}

#[tokio::test]
async fn unusable_text_does_not_replace_pending_text() {
    let (f, id) = started();
    let _ = f.service.play(id, "Bak", &fake(vec![Err(AiError::Network)]), &|_| {}).await;
    assert_eq!(code(f.service.play(id, "  ", &fake(vec![]), &|_| {}).await), "empty_input");
    assert_eq!(f.service.open(id).unwrap().pending_text.as_deref(), Some("Bak"));
}

#[tokio::test]
async fn retry_after_failure_rolls_the_same() {
    let (f, id) = started();
    let rolls = Mutex::new(vec![]);
    let keep = |e: LiveMessage| {
        if let LiveMessage::Game { event: GameEvent::Check { result, .. } } = e {
            rolls.lock().unwrap().push(result.kept);
        }
    };
    for _ in 0..5 {
        let _ = f.service.play(id, "a", &fake(vec![checks(), Err(AiError::Network)]), &keep).await;
    }
    f.service.play(id, "b", &fake(vec![checks(), says("Tamam.")]), &keep).await.unwrap();
    let rolls = rolls.into_inner().unwrap();
    assert_eq!(rolls.len(), 6);
    assert!(rolls.iter().all(|r| *r == rolls[0]), "{rolls:?}");
}

#[tokio::test]
async fn second_play_while_running_is_rejected() {
    let (f, id) = started();
    let service = Arc::new(f.service);
    let model = Arc::new(Fake {
        answers: Mutex::new(vec![Err(AiError::Network), decides(), says("Tamam.")]),
        gate: Some(Notify::new()),
        ..Default::default()
    });
    let (s, m) = (service.clone(), model.clone());
    let first = tokio::spawn(async move { s.play(id, "a", &*m, &|_| {}).await });
    model.entered.notified().await;
    assert_eq!(code(service.play(id, "a", &*model, &|_| {}).await), "turn_in_progress");
    assert_eq!(*model.asked.lock().unwrap(), 1);
    model.gate.as_ref().unwrap().notify_one();
    assert_eq!(code(first.await.unwrap()), "network");
    let gate = async {
        for _ in 0..2 {
            model.entered.notified().await;
            model.gate.as_ref().unwrap().notify_one();
        }
    };
    let (again, ()) = tokio::join!(service.play(id, "a", &*model, &|_| {}), gate);
    again.expect("the lock is released after a failure");
}

fn remembers() -> Result<Reply, AiError> {
    uses(vec![
        ("remember", json!({"kind":"promise","text":"Söz verdi","when":"always"})),
        ("resolve", decision()),
    ])
}
fn fact(text: Option<&str>) -> JournalEdit {
    JournalEdit::Fact { id: 1, text: text.map(Into::into) }
}

#[tokio::test]
async fn journal_edits_are_saved() {
    let (f, id) = started();
    f.service.play(id, "a", &fake(vec![remembers(), says("Tamam.")]), &|_| {}).await.unwrap();
    let view = f.service.edit_journal(id, fact(Some("Sözünü tuttu"))).unwrap();
    assert_eq!(view.facts[0].text, "Sözünü tuttu");
    assert_eq!(f.service.open(id).unwrap().view, view);
    assert_eq!(code(f.service.edit_journal(id, fact(Some(" ")))), "empty_input");
    f.service.edit_journal(id, fact(None)).unwrap();
    assert!(f.service.open(id).unwrap().view.facts.is_empty());
    assert_eq!(code(f.service.edit_journal(id, fact(None))), "no_record");
}

#[tokio::test]
async fn no_journal_edits_while_a_turn_runs() {
    let (f, id) = started();
    let service = Arc::new(f.service);
    let model = Arc::new(Fake {
        answers: Mutex::new(vec![Err(AiError::Network)]),
        gate: Some(Notify::new()),
        ..Default::default()
    });
    let (s, m) = (service.clone(), model.clone());
    let turn = tokio::spawn(async move { s.play(id, "a", &*m, &|_| {}).await });
    model.entered.notified().await;
    assert_eq!(code(service.edit_journal(id, fact(None))), "turn_in_progress");
    model.gate.as_ref().unwrap().notify_one();
    let _ = turn.await.unwrap();
}

#[tokio::test]
async fn a_running_turn_is_reported_when_reopened() {
    let (f, id) = started();
    let service = Arc::new(f.service);
    let model = Arc::new(Fake {
        answers: Mutex::new(vec![Err(AiError::Network)]),
        gate: Some(Notify::new()),
        ..Default::default()
    });
    assert!(!service.open(id).unwrap().running);
    let (s, m) = (service.clone(), model.clone());
    let turn = tokio::spawn(async move { s.play(id, "a", &*m, &|_| {}).await });
    model.entered.notified().await;
    let open = service.open(id).unwrap();
    assert_eq!((open.running, open.pending_text.as_deref()), (true, Some("a")));
    model.gate.as_ref().unwrap().notify_one();
    let _ = turn.await.unwrap();
    assert!(!service.open(id).unwrap().running);
}

#[test]
fn the_character_is_who_the_player_describes() {
    let (f, _) = started();
    let about =
        About { gender: Gender::Woman, age: Some(34), personality: " Alaycı ".into(), past: "".into() };
    let id = f.service.create("Sis", "", "Ada", FIGHTER, about).unwrap();
    let got = f.service.open(id).unwrap().view.character.about;
    assert_eq!((got.gender, got.age, got.personality.as_str()), (Gender::Woman, Some(34), "Alaycı"));
    let long = About { past: "a".repeat(4001), ..About::default() };
    assert_eq!(code(f.service.create("Sis", "", "Ada", FIGHTER, long)), "input_too_long");
}

/// The provider charges for a turn that fails halfway as well.
#[tokio::test]
async fn tokens_of_a_failed_turn_count() {
    let (f, id) = started();
    let costs = |r: Result<Reply, AiError>| {
        r.map(|r| Reply { usage: Some(Usage { input_tokens: 10, output_tokens: 1, cached_tokens: 4 }), ..r })
    };
    let _ = f.service.play(id, "a", &fake(vec![costs(decides()), Err(AiError::Network)]), &|_| {}).await;
    let open = f.service.open(id).unwrap();
    assert_eq!(open.view.usage, Usage { input_tokens: 10, output_tokens: 1, cached_tokens: 4 });
    assert_eq!(open.pending_text.as_deref(), Some("a"));
    let done = f.service.play(id, "a", &fake(vec![costs(decides()), costs(says("Tamam."))]), &|_| {}).await;
    let done = done.unwrap();
    assert_eq!(done.turn.usage.unwrap().input_tokens, 20);
    assert_eq!(done.view.usage.input_tokens, 30);
}

#[test]
fn dressing_is_saved() {
    let (f, id) = started();
    assert_eq!(f.service.wear(id, "chain_mail", false).unwrap().character.ac, 11);
    assert_eq!(f.service.open(id).unwrap().view.character.ac, 11);
    assert_eq!(f.service.wear(id, "chain_mail", true).unwrap().character.ac, 16);
    assert_eq!(code(f.service.wear(id, "gold", true)), "not_wearable");
    assert_eq!(code(f.service.wear(id, "crown", true)), "no_record");
}

#[tokio::test]
async fn a_fight_is_saved_after_every_choice() {
    let (f, id) = started();
    assert_eq!(code(f.service.fight(id, &FightAction::Begin)), "not_now");
    let map = json!({"name":"Avlu","width":12,"height":8,"ground":"grass","areas":[],"player":{"x":2,"y":4},"people":[],"when":"always"});
    let foes = json!({"foes":[{"name":"Kurt","kind":"wolf"}],"when":"always"});
    let starts = uses(vec![("draw_map", map), ("start_fight", foes), ("resolve", decision())]);
    f.service.play(id, "a", &fake(vec![starts, says("Tamam.")]), &|_| {}).await.unwrap();
    assert_eq!(code(f.service.play(id, "b", &fake(vec![]), &|_| {}).await), "fight_in_progress");
    let done = f.service.fight(id, &FightAction::Begin).unwrap();
    assert!(matches!(done.events[0], FightEvent::Initiative { .. }));
    assert_eq!(f.service.open(id).unwrap().view, done.view);
}

#[test]
fn names_for_the_character_come_from_the_program() {
    for gender in [Gender::Woman, Gender::Man, Gender::Open] {
        let name = random_name(gender);
        assert!(name.len() > 3 && name.is_ascii(), "{name}");
    }
}

#[test]
fn a_new_character_is_what_the_player_chose() {
    let f = fixture();
    f.service.save_setup(anthropic(), None).unwrap();
    let id = f.service.create("Sis", "", "Ada", (Species::Dwarf, Class::Cleric), About::default()).unwrap();
    let c = f.service.open(id).unwrap().view.character;
    assert_eq!((c.species, c.class, c.max_hp, c.ac), (Species::Dwarf, Class::Cleric, 10, 15));
}

#[tokio::test]
async fn somebody_else_can_take_over_only_after_a_death() {
    let (f, id) = started();
    let heir = Heir::Companion { name: "Osric".into() };
    assert_eq!(code(f.service.succeed(id, heir.clone())), "not_now");
    // Dead, with one companion left.
    f.service.play(id, "Bak", &fake(vec![decides(), says("Sis var.")]), &|_| {}).await.unwrap();
    let mut store = Store::open(&f.dir.path().join("t.db")).unwrap();
    let (state, ..) = store.load(id).unwrap();
    let mut v = serde_json::to_value(&state).unwrap();
    v["character"]["life"] = "dead".into();
    let mut friend = v["character"].clone();
    (friend["name"], friend["life"]) = ("Osric".into(), "awake".into());
    v["party"] = json!([{"c":friend,"manner":"huysuz","story":{"parts":["a","b","c"],"quest":"d"},"told":0,"since":0}]);
    store.save_state(id, &serde_json::from_value(v).unwrap()).unwrap();
    let long = About { past: "x".repeat(5000), ..About::default() };
    let new = |name: &str, about| Heir::New {
        name: name.into(),
        species: Species::Elf,
        class: Class::Bard,
        about,
        arrival: Arrival::Road,
        kinship: Kinship::Family,
    };
    assert_eq!(code(f.service.succeed(id, new("Lyra", long))), "input_too_long");
    assert_eq!(code(f.service.succeed(id, new("osric", About::default()))), "name_taken");
    let view = f.service.succeed(id, new("Lyra", About::default())).unwrap();
    assert_eq!((view.character.name.as_str(), view.fallen[0].last_turn), ("Lyra", 1));
    assert_eq!(f.service.open(id).unwrap().view, view);
}
