//! A turn: the model decides, the program carries out, the model narrates.
use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{Value, json};
use zar_ai::*;
use zar_rules::{About, Character, Dice, Gender, Life};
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
    let usage = Some(Usage { input_tokens: 10, output_tokens: 1, cached_tokens: 0 });
    Ok(Reply { message: AssistantMessage { text: text.into(), tool_calls, raw: json!([]) }, stop, usage })
}
fn says(text: &str) -> Answer {
    reply(text, vec![], Stop::End)
}
fn calls(tools: Vec<(&str, Value)>) -> Answer {
    reply("", tools, Stop::ToolUse)
}
/// An effect tool call.
fn act(name: &'static str, when: &str, mut input: Value) -> (&'static str, Value) {
    input["when"] = when.into();
    (name, input)
}
fn scene(title: &str) -> (&'static str, Value) {
    act("set_scene", "always", json!({"title":title,"description":""}))
}
fn gold(when: &str) -> (&'static str, Value) {
    act("give_item", when, json!({"item":"gold","count":5}))
}
fn hurt(when: &str) -> (&'static str, Value) {
    act("damage", when, json!({"reason":"tuzak","count":1,"sides":4}))
}
fn read(topic: &str) -> (&'static str, Value) {
    ("read", json!({"topic":topic}))
}
fn resolve(change: Value) -> (&'static str, Value) {
    let mut r = json!({"attempt":"Bakmak","uses_items":false,"relies_on_past":false,"present":[],"items":[],"people":[],"outcome":"Sis var"});
    r.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
    ("resolve", r)
}
fn plain() -> (&'static str, Value) {
    resolve(json!({}))
}
fn check(difficulty: &str) -> (&'static str, Value) {
    resolve(
        json!({"check":{"reason":"kapı","ability":"wis","skill":"perception","difficulty":difficulty,"mode":"normal",
                            "success":"FISILTI DUYULUR","failure":"DAL KIRILIR"}}),
    )
}
fn state() -> GameState {
    GameState::new(Lang::En, "Liman", Character::starter("Ada"))
}
fn npc(name: &str) -> Npc {
    Npc {
        name: name.into(),
        place: "Rıhtım".into(),
        attitude: "gergin".into(),
        note: "topallar".into(),
        alive: true,
        adult: None,
        bond: Bond::default(),
    }
}
fn results(r: &Request) -> Vec<ToolResult> {
    match r.items.last() {
        Some(Item::ToolResults(x)) => x.clone(),
        other => panic!("{other:?}"),
    }
}
/// Everything written in a request, whoever said it.
fn whole(r: &Request) -> String {
    format!("{}\n{:?}", r.system, r.items)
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
fn game(live: Vec<LiveEvent>) -> Vec<GameEvent> {
    live.into_iter().filter_map(|e| if let LiveEvent::Game(g) = e { Some(g) } else { None }).collect()
}
/// A seed whose first d20 beats, or misses, DC 13 with the starter's +3.
fn seed(success: bool) -> u64 {
    (0..).find(|s| (Dice::from_seed(*s).roll(20) >= 7) == success).unwrap()
}
fn has_gold(s: &GameState) -> u32 {
    s.character.items.iter().find(|i| i.kind.name() == "gold").map_or(0, |i| i.count)
}

#[tokio::test]
async fn failed_turn_and_retry_keep_the_roll() {
    let s = state();
    let broken = Scripted::new(vec![calls(vec![check("normal")]), Err(AiError::Network)]);
    let (e, live) = play(&s, "Dinliyorum", 42, &broken).await;
    assert_eq!(e, Err(TurnError::Ai(AiError::Network)));
    let good = Scripted::new(vec![calls(vec![check("normal")]), says("Fısıltı duyuyorsun.")]);
    let ok = play(&s, "Kulağımı dayıyorum", 42, &good).await.0.unwrap();
    let first = game(live);
    assert!(matches!(first[0], GameEvent::Check { .. }));
    assert_eq!(first, ok.events);
}

#[tokio::test]
async fn only_the_rolled_branch_happens() {
    for success in [true, false] {
        let m = Scripted::new(vec![
            calls(vec![read("bag"), read("character")]),
            calls(vec![gold("success"), hurt("failure"), scene("Avlu"), check_with("athletics")]),
            says("Tamam."),
        ]);
        let (o, live) = play(&state(), "x", seed(success), &m).await;
        let o = o.unwrap();
        assert_eq!(o.state.scene.title, "Avlu");
        assert_eq!(has_gold(&o.state), if success { 9 } else { 4 });
        assert_eq!(o.state.character.hp == 12, success);
        assert!(matches!(&o.events[0], GameEvent::Check { result, .. } if result.success == success));
        // A success brings experience as well.
        assert_eq!(o.events.len(), if success { 4 } else { 3 });
        assert_eq!(game(live), o.events);
    }
}

#[tokio::test]
async fn narrator_does_not_see_the_other_branch() {
    for success in [true, false] {
        let m = Scripted::new(vec![calls(vec![check("normal")]), says("Tamam.")]);
        play(&state(), "x", seed(success), &m).await.0.unwrap();
        let told = whole(&m.requests()[1]);
        assert_eq!(told.contains("FISILTI"), success);
        assert_eq!(told.contains("DAL"), !success);
        assert!(told.contains(if success { "SUCCESS" } else { "FAILURE" }));
    }
}

#[tokio::test]
async fn branch_effects_need_a_check() {
    let m = Scripted::new(vec![
        calls(vec![act("set_scene", "success", json!({"title":"A","description":""})), plain()]),
        calls(vec![check("normal")]),
        says("Tamam."),
    ]);
    turn(&state(), &m).await.unwrap();
    let r = results(&m.requests()[1]);
    assert_eq!((r[0].is_error, r[1].is_error), (false, true));
    assert!(r[1].content.contains("check"));
}

#[tokio::test]
async fn the_narrator_gets_the_bag_only_when_it_plays_a_part() {
    for (effects, shown) in [(vec![gold("always"), plain()], true), (vec![plain()], false)] {
        let m = Scripted::new(vec![calls(effects), says("Tamam.")]);
        turn(&state(), &m).await.unwrap();
        assert_eq!(whole(&m.requests()[1]).contains("greatsword"), shown);
    }
}

#[tokio::test]
async fn reading_counts_from_the_next_reply() {
    let mut s = state();
    s.npcs.push(npc("Rıza"));
    let look = ("read", json!({"topic":"person","query":"Rıza"}));
    let change =
        act("upsert_npc", "always", json!({"name":"Rıza","place":"","attitude":"","note":"","alive":false}));
    let m = Scripted::new(vec![calls(vec![look, change, plain()]), calls(vec![plain()]), says("Tamam.")]);
    let o = turn(&s, &m).await.unwrap();
    let errors: Vec<_> = results(&m.requests()[1]).iter().map(|r| r.is_error).collect();
    assert_eq!(errors, [false, true, true]);
    assert!(o.state.npcs[0].alive);
}

#[tokio::test]
async fn maps_and_people_must_be_read_first() {
    let mut s = state();
    s.premise = "Kardeşim Selma kayıp".into();
    s.npcs.push(npc("Rıza"));
    let person = json!({"name":"rıza","place":"","attitude":"","note":"","alive":true});
    let m = Scripted::new(vec![
        calls(vec![
            hurt("always"),
            act("paint_map", "always", json!({"areas":[]})),
            act("upsert_npc", "always", person.clone()),
            act(
                "upsert_npc",
                "always",
                json!({"name":"Selma","place":"","attitude":"","note":"","alive":true}),
            ),
        ]),
        calls(vec![hurt("always"), act("upsert_npc", "always", person), plain()]),
        says("Tamam."),
    ]);
    let o = turn(&s, &m).await.unwrap();
    let r = results(&m.requests()[1]);
    assert_eq!(r.iter().map(|r| r.is_error).collect::<Vec<_>>(), [false, true, true, false]);
    assert!(r[2].content.contains("topallar"));
    assert_eq!(o.state.npcs.len(), 2);
}

#[tokio::test]
async fn people_the_player_names_are_read_in_advance() {
    let mut s = state();
    s.npcs = vec![npc("Rıza"), npc("Selma")];
    s.npcs[1].note = "GÖZLÜKLÜ".into();
    let named = || resolve(json!({"people":["Rıza"]}));
    let m = Scripted::new(vec![calls(vec![named()]), says("Tamam.")]);
    play(&s, "RIZA'ya sesleniyorum", 1, &m).await.0.unwrap();
    let first = whole(&m.requests()[0]);
    assert!(first.contains("topallar") && !first.contains("GÖZLÜKLÜ"));
    assert!(first.contains("Selma"), "names are known, details are not");
    assert!(whole(&m.requests()[1]).contains("topallar"), "the narrator gets the person as well");

    let m = Scripted::new(vec![calls(vec![scene("A"), named()]), calls(vec![named()]), says("Tamam.")]);
    let o = play(&s, "Adama sesleniyorum", 1, &m).await.0.unwrap();
    let r = results(&m.requests()[1]);
    assert!(r[1].is_error && r[1].content.contains("topallar"));
    assert_eq!(o.state.scene.title, "", "what was queued before reading is dropped");
}

#[tokio::test]
async fn people_who_take_part_must_be_on_record() {
    let m = Scripted::new(vec![
        calls(vec![resolve(json!({"people":["Ada", "Hayalet"]}))]),
        calls(vec![resolve(json!({"people":["Ada"]}))]),
        says("Tamam."),
    ]);
    turn(&state(), &m).await.unwrap();
    let r = results(&m.requests()[1]);
    assert!(r[0].is_error && r[0].content.contains("Hayalet"));
}

#[tokio::test]
async fn missing_item_cannot_be_used() {
    let uses = |item: &str| resolve(json!({"uses_items":true,"items":[item]}));
    let m = Scripted::new(vec![calls(vec![uses("yay")]), calls(vec![uses("greatsword")]), says("Tamam.")]);
    turn(&state(), &m).await.unwrap();
    let seen = m.requests();
    let first = results(&seen[1]);
    assert!(first[0].is_error && first[0].content.contains("yay"));
    assert!(whole(&seen[2]).contains("greatsword"), "the narrator gets the bag when it matters");
}

#[tokio::test]
async fn an_item_can_be_found_and_used_at_once() {
    let key = act("give_story_item", "always", json!({"name":"Anahtar","note":""}));
    let m = Scripted::new(vec![
        calls(vec![read("bag")]),
        calls(vec![key, resolve(json!({"uses_items":true,"items":["anahtar"]}))]),
        says("Tamam."),
    ]);
    assert_eq!(turn(&state(), &m).await.unwrap().state.character.story_items.len(), 1);
}

#[tokio::test]
async fn narrator_has_no_tools_and_no_secrets() {
    let mut s = state();
    s.secrets.push(Secret { id: 1, text: "Kaptan hain".into(), revealed: false });
    let secret = act("record_secret", "always", json!({"text":"Depo boş"}));
    let m = Scripted::new(vec![calls(vec![secret, plain()]), says("Tamam.")]);
    let o = turn(&s, &m).await.unwrap();
    assert_eq!(o.state.secrets.len(), 2);
    let seen = m.requests();
    assert!(whole(&seen[0]).contains("Kaptan hain") && !seen[0].tools.is_empty() && seen[0].think);
    let told = whole(&seen[1]);
    assert!(!told.contains("hain") && !told.contains("Depo boş"));
    assert!(seen[1].tools.is_empty() && !seen[1].think);
    assert!(told.contains("Sis var") && told.contains("Write in English"));
}

#[tokio::test]
async fn deciding_text_is_not_shown() {
    let m = Scripted::new(vec![reply("GİZLİ PLAN", vec![plain()], Stop::ToolUse), says("Sis dağılıyor.")]);
    let (o, live) = play(&state(), "x", 1, &m).await;
    let o = o.unwrap();
    assert_eq!(o.narration, "Sis dağılıyor.");
    assert_eq!(live[1..], [LiveEvent::Text("Sis dağılıyor.".into())]);
    assert_eq!(o.state.usage, Usage { input_tokens: 20, output_tokens: 2, cached_tokens: 0 });
}

#[tokio::test]
async fn asks_once_for_a_missing_decision() {
    let m = Scripted::new(vec![says("Sis var."), calls(vec![plain()]), says("Tamam.")]);
    assert_eq!(turn(&state(), &m).await.unwrap().narration, "Tamam.");
    assert!(matches!(m.requests()[1].items.last(), Some(Item::User(t)) if t.contains("resolve")));
    let m = Scripted::new(vec![says("Sis var."), says("  ")]);
    assert_eq!(turn(&state(), &m).await, Err(TurnError::NoDecision));
}

#[tokio::test]
async fn an_effect_that_became_impossible_is_reported() {
    let mut s = state();
    (s.character.hp, s.character.max_hp) = (1, 1);
    let heal = act("heal", "always", json!({"reason":"iksir","count":1,"sides":4}));
    let big = act("damage", "always", json!({"reason":"kaya","count":1,"sides":4}));
    let m =
        Scripted::new(vec![calls(vec![read("character")]), calls(vec![big, heal, plain()]), says("Tamam.")]);
    let seed = (0..).find(|s| Dice::from_seed(*s).roll(4) >= 2).unwrap();
    let o = play(&s, "x", seed, &m).await.0.unwrap();
    assert_eq!(o.state.character.life, Life::Dead);
    assert_eq!(o.events.len(), 1);
    assert!(whole(&m.requests()[2]).contains("did not happen"));
}

#[tokio::test]
async fn sends_tool_error_back() {
    for bad in
        [check("impossible"), check("17"), resolve(json!({"outcome":" "})), resolve(json!({"roll":20}))]
    {
        let m = Scripted::new(vec![calls(vec![bad]), calls(vec![plain()]), says("Tamam.")]);
        let o = turn(&state(), &m).await.unwrap();
        assert!(results(&m.requests()[1])[0].is_error);
        assert!(o.events.is_empty());
    }
}

#[tokio::test]
async fn broken_json_is_tool_error() {
    let mut a = calls(vec![check("normal")]);
    a.as_mut().unwrap().message.tool_calls[0].input = Err("bad".into());
    let m = Scripted::new(vec![a, calls(vec![plain()]), says("Tamam.")]);
    assert!(turn(&state(), &m).await.unwrap().events.is_empty());
    assert!(results(&m.requests()[1])[0].is_error);
}

#[tokio::test]
async fn a_refused_effect_holds_the_decision_back() {
    let bad = act("set_scene", "always", json!({"title":" ","description":""}));
    let untimed = ("set_scene", json!({"title":"B","description":""}));
    let m = Scripted::new(vec![
        calls(vec![plain(), scene("A"), bad, untimed]),
        calls(vec![plain()]),
        says("Tamam."),
    ]);
    let o = turn(&state(), &m).await.unwrap();
    let r = results(&m.requests()[1]);
    assert_eq!(r.iter().map(|r| r.call_id.as_str()).collect::<Vec<_>>(), ["c0", "c1", "c2", "c3"]);
    assert_eq!(r.iter().map(|r| r.is_error).collect::<Vec<_>>(), [true, false, true, true]);
    assert_eq!(o.state.scene.title, "", "a refused decision takes its effects along");
}

#[tokio::test]
async fn cut_reply_runs_no_tools() {
    let m = Scripted::new(vec![reply("yarım", vec![scene("A"), plain()], Stop::MaxTokens)]);
    let (r, live) = play(&state(), "x", 1, &m).await;
    assert_eq!(r, Err(TurnError::Truncated));
    assert!(live.is_empty());
}

#[tokio::test]
async fn limit_is_twelve() {
    let many = |n: usize| (0..n).map(|i| scene(&format!("S{i}"))).collect::<Vec<_>>();
    let m = Scripted::new(vec![calls(many(12)), calls(many(1)), calls(vec![plain()]), says("Bitti.")]);
    let o = turn(&state(), &m).await.unwrap();
    assert_eq!((o.events.len(), o.state.scene.title.as_str()), (12, "S11"));
    assert!(results(&m.requests()[1]).iter().all(|r| !r.is_error));
    assert!(results(&m.requests()[2])[0].is_error);

    let m = Scripted::new(vec![calls(many(13)), calls(many(1))]);
    assert_eq!(turn(&state(), &m).await, Err(TurnError::ToolLimit));
    assert_eq!(m.requests().len(), 2);
}

#[tokio::test]
async fn unusable_replies() {
    for (a, want) in [
        (reply("", vec![], Stop::Refusal), TurnError::Refused),
        (reply("a", vec![], Stop::MaxTokens), TurnError::Truncated),
        (reply("a", vec![], Stop::Other("x".into())), TurnError::Ai(AiError::BadResponse)),
    ] {
        assert_eq!(turn(&state(), &Scripted::new(vec![a.clone()])).await, Err(want));
        assert_eq!(turn(&state(), &Scripted::new(vec![calls(vec![plain()]), a])).await, Err(want));
    }
    let silent = Scripted::new(vec![calls(vec![plain()]), says("  ")]);
    assert_eq!(turn(&state(), &silent).await, Err(TurnError::EmptyReply));
}

#[tokio::test]
async fn input_limits() {
    let none = Scripted::new(vec![]);
    assert_eq!(play(&state(), " \n", 1, &none).await.0, Err(TurnError::EmptyInput));
    assert_eq!(play(&state(), &"ı".repeat(4001), 1, &none).await.0, Err(TurnError::InputTooLong));
    assert!(none.requests().is_empty());
    let m = Scripted::new(vec![calls(vec![plain()]), says("Tamam.")]);
    assert!(play(&state(), &"ı".repeat(4000), 1, &m).await.0.is_ok());
}

#[tokio::test]
async fn dead_character_cannot_act() {
    let mut s = state();
    (s.character.hp, s.character.life) = (0, Life::Dead);
    assert_eq!(turn(&s, &Scripted::new(vec![])).await, Err(TurnError::CharacterDead));
}

#[tokio::test]
async fn dying_rolls_death_save_first() {
    let mut s = state();
    (s.character.hp, s.character.life) = (0, Life::Dying { successes: 0, failures: 0 });
    let m = Scripted::new(vec![calls(vec![plain()]), says("Karanlık.")]);
    let o = turn(&s, &m).await.unwrap();
    let roll = Dice::from_seed(42).roll(20);
    assert_eq!(o.events, [GameEvent::DeathSave { roll }]);
    assert_ne!(o.state.character.life, s.character.life);
    assert!(m.requests().iter().all(|r| whole(r).contains(&format!("rolled {roll}"))));
}

#[tokio::test]
async fn stable_wakes_with_one_hp() {
    let mut s = state();
    (s.character.hp, s.character.life) = (0, Life::Stable);
    let o = turn(&s, &Scripted::new(vec![calls(vec![plain()]), says("Uyanıyorsun.")])).await.unwrap();
    assert_eq!((o.state.character.hp, o.state.character.life), (1, Life::Awake));
}

#[tokio::test]
async fn death_goes_straight_to_the_narration() {
    let mut s = state();
    (s.character.hp, s.character.life) = (0, Life::Dying { successes: 0, failures: 2 });
    let seed = (0..).find(|s| Dice::from_seed(*s).roll(20) < 10).unwrap();
    let m = Scripted::new(vec![says("Son.")]);
    let o = play(&s, "x", seed, &m).await.0.unwrap();
    assert_eq!((o.state.character.life, o.narration.as_str()), (Life::Dead, "Son."));
    assert!(m.requests()[0].tools.is_empty());
}

#[tokio::test]
async fn leaning_on_the_past_needs_a_look_at_it() {
    let s = GameState { summarized: 5, ..state() };
    let past = [PastTurn { player: "Selam".into(), narration: "Rıza sandığı kuyuya attı.".into() }];
    let leans = || resolve(json!({"attempt":"Sandığı kuyudan çıkarmak","relies_on_past":true}));
    let m = Scripted::new(vec![calls(vec![leans()]), calls(vec![leans()]), says("Tamam.")]);
    run_turn(&s, &past, "x", 1, &m, &|_| {}).await.unwrap();
    let r = results(&m.requests()[1]);
    assert!(r[0].is_error && r[0].content.contains("Turn 1. Player: Selam"), "{}", r[0].content);

    let look = ("read", json!({"topic":"past","query":"kuyu"}));
    let m = Scripted::new(vec![calls(vec![look]), calls(vec![leans()]), says("Tamam.")]);
    run_turn(&s, &past, "x", 1, &m, &|_| {}).await.unwrap();
}

#[tokio::test]
async fn the_decision_must_say_who_and_what_is_involved() {
    for field in ["people", "present", "uses_items", "relies_on_past"] {
        let (name, mut input) = plain();
        input.as_object_mut().unwrap().remove(field);
        let m = Scripted::new(vec![calls(vec![(name, input)]), calls(vec![plain()]), says("Tamam.")]);
        turn(&state(), &m).await.unwrap();
        let r = results(&m.requests()[1]);
        assert!(r[0].is_error && r[0].content.contains(field), "{field}");
    }
}

#[tokio::test]
async fn a_withdrawn_decision_leaves_nothing_behind() {
    let death = |when| act("remember", when, json!({"kind":"death","text":"Muhafız öldü"}));
    let bow = || resolve(json!({"uses_items":true,"items":["yay"]}));
    for when in ["always", "success"] {
        let m = Scripted::new(vec![
            calls(vec![read("bag")]),
            calls(vec![death(when), bow()]),
            calls(vec![plain()]),
            says("Yayın yok."),
        ]);
        let o = turn(&state(), &m).await.unwrap();
        assert!(o.state.facts.is_empty(), "{when}");
        assert!(results(&m.requests()[2])[1].content.contains("Nothing is queued"));
    }
}

#[tokio::test]
async fn a_repeated_decision_counts_once() {
    let m = Scripted::new(vec![
        calls(vec![read("bag")]),
        calls(vec![gold("always"), check("impossible")]),
        calls(vec![gold("always"), plain()]),
        says("Tamam."),
    ]);
    assert_eq!(has_gold(&turn(&state(), &m).await.unwrap().state), 9);
}

#[tokio::test]
async fn starting_over_brings_the_whole_budget_back() {
    let mut s = state();
    s.npcs.push(npc("Rıza"));
    let mut many: Vec<_> = (0..13).map(|i| scene(&format!("S{i}"))).collect();
    many.push(resolve(json!({"people":["Rıza"]})));
    let m =
        Scripted::new(vec![calls(many), calls(vec![scene("Kuyu")]), calls(vec![plain()]), says("Tamam.")]);
    assert_eq!(turn(&s, &m).await.unwrap().state.scene.title, "Kuyu");
}

#[tokio::test]
async fn endless_bad_decisions_end_the_turn() {
    let m = Scripted::new((0..50).map(|_| calls(vec![check("impossible")])).collect());
    assert_eq!(turn(&state(), &m).await, Err(TurnError::ToolLimit));
    assert_eq!(m.requests().len(), 6);
}

#[tokio::test]
async fn the_past_is_shown_in_full() {
    let narration = format!("{} Rıza gemiyi sana söz verdi.", "Sis var. ".repeat(200));
    let past = [PastTurn { player: "Selam".into(), narration }];
    let look = ("read", json!({"topic":"past","query":"gemi sözü"}));
    let m = Scripted::new(vec![calls(vec![look]), calls(vec![plain()]), says("Tamam.")]);
    run_turn(&state(), &past, "x", 1, &m, &|_| {}).await.unwrap();
    assert!(results(&m.requests()[1])[0].content.contains("söz verdi"));
}

#[tokio::test]
async fn reading_the_same_again_does_not_hold_the_decision_back() {
    let mut s = state();
    s.npcs.push(npc("Rıza"));
    let look = || ("read", json!({"topic":"person","query":"Rıza"}));
    let again = || calls(vec![look(), saves("Rıza"), plain()]);
    let m = Scripted::new(vec![again(), again(), says("Tamam.")]);
    let r = turn(&s, &m).await.unwrap();
    assert_eq!(r.state.npcs[0].note, "");
    assert_eq!(m.requests().len(), 3);
}

#[tokio::test]
async fn another_look_at_the_past_does_not_hold_the_decision_back() {
    let look = |query: &str| {
        let past = ("read", json!({"topic":"past","query":query}));
        calls(vec![past, resolve(json!({"relies_on_past":true}))])
    };
    let m = Scripted::new(vec![look("gemi sözü"), look("anahtar"), says("Tamam.")]);
    turn(&state(), &m).await.unwrap();
    assert_eq!(m.requests().len(), 3);
}

fn with_riza() -> GameState {
    let mut s = state();
    s.scene.title = "Depo".into();
    s.npcs.push(npc("Rıza"));
    s
}
fn riza_is_here() -> (&'static str, Value) {
    resolve(json!({"people":["Rıza"],"present":["Rıza"]}))
}
fn map_with_riza(name: &str) -> (&'static str, Value) {
    let people = json!([{"name":"Rıza","x":2,"y":1}]);
    let map = json!({"name":name,"width":5,"height":5,"ground":"dirt","areas":[],
                     "player":{"x":1,"y":1},"people":people});
    act("draw_map", "always", map)
}

#[tokio::test]
async fn nobody_takes_part_from_another_place() {
    let m = Scripted::new(vec![
        calls(vec![riza_is_here()]),
        calls(vec![scene("Rıhtım"), riza_is_here()]),
        says("Tamam."),
    ]);
    let (o, _) = play(&with_riza(), "Rıza'ya soruyorum", 1, &m).await;
    assert_eq!(o.unwrap().state.scene.title, "Rıhtım");
    let r = results(&m.requests()[1]);
    assert!(r[0].is_error && r[0].content.contains("Rıhtım") && r[0].content.contains("Depo"));
}

#[tokio::test]
async fn someone_elsewhere_can_be_spoken_about() {
    let about = resolve(json!({"people":["Rıza"],"present":[]}));
    let m = Scripted::new(vec![calls(vec![about]), says("Tamam.")]);
    play(&with_riza(), "Rıza nerede?", 1, &m).await.0.unwrap();
}

#[tokio::test]
async fn a_companion_moves_along() {
    let mut s = with_riza();
    s.scene.title = "Rıhtım".into();
    let m = Scripted::new(vec![
        calls(vec![scene("Orman yolu"), map_with_riza("Yol"), riza_is_here()]),
        says("Tamam."),
    ]);
    let o = play(&s, "Rıza ile yola çıkıyoruz", 1, &m).await.0.unwrap();
    assert_eq!(o.state.npcs[0].place, "Orman yolu");
}

#[tokio::test]
async fn someone_who_leaves_is_not_pulled_back() {
    let mut s = with_riza();
    s.scene.title = "Rıhtım".into();
    let leaves = json!({"name":"Rıza","place":"Ev","attitude":"kızgın","note":"","alive":true});
    let m = Scripted::new(vec![
        calls(vec![map_with_riza("Rıhtım"), act("upsert_npc", "always", leaves), riza_is_here()]),
        says("Tamam."),
    ]);
    let o = play(&s, "Rıza'yı eve yolluyorum", 1, &m).await.0.unwrap();
    assert_eq!(o.state.npcs[0].place, "Ev");
}

#[tokio::test]
async fn the_narrator_gets_the_bag_that_was_read() {
    let m = Scripted::new(vec![calls(vec![read("bag")]), calls(vec![plain()]), says("Tamam.")]);
    turn(&state(), &m).await.unwrap();
    assert!(whole(&m.requests()[2]).contains("holds exactly this"));
}

#[tokio::test]
async fn the_narrator_is_told_what_a_failure_denies() {
    for success in [true, false] {
        let m = Scripted::new(vec![calls(vec![check("normal")]), says("Tamam.")]);
        play(&state(), "x", seed(success), &m).await.0.unwrap();
        assert_eq!(whole(&m.requests()[1]).contains("did not get what they tried for: kapı"), !success);
    }
}

#[tokio::test]
async fn the_same_thing_is_recorded_once() {
    let secret = |text: &str| act("record_secret", "always", json!({"text":text}));
    let fact = |text: &str| act("remember", "always", json!({"kind":"clue","text":text}));
    let m = Scripted::new(vec![
        calls(vec![
            secret("Rıza, anahtarı taşıyor."),
            secret("Rıza anahtarı taşıyor"),
            secret("Rıza kılıcı taşıyor"),
            fact("Kapı kilitli."),
            fact("kapı kilitli"),
            plain(),
        ]),
        says("Tamam."),
    ]);
    let s = turn(&state(), &m).await.unwrap().state;
    assert_eq!((s.secrets.len(), s.facts.len()), (2, 1));
}

#[tokio::test]
async fn asking_again_for_someone_unknown_does_not_hold_the_decision_back() {
    let ask = || calls(vec![("read", json!({"topic":"person","query":"Sefra"})), scene("Han"), plain()]);
    let m = Scripted::new(vec![ask(), ask(), says("Tamam.")]);
    assert_eq!(turn(&state(), &m).await.unwrap().state.scene.title, "Han");
    let r = results(&m.requests()[1]);
    assert!(r[0].content.contains("Sefra is not on record") && r[2].is_error);
}

fn offered(r: &Request) -> Vec<String> {
    let text = whole(r);
    let list = text.split("# Names for new people and places").nth(1).expect("names are offered");
    let list = list.split("# The player writes").next().unwrap();
    let words = list.split(|c: char| !c.is_alphabetic());
    words
        .filter(|w| w.len() > 3 && w.starts_with(char::is_uppercase) && !["Women", "Places"].contains(w))
        .map(str::to_owned)
        .collect()
}
fn saves(name: &str) -> (&'static str, Value) {
    act("upsert_npc", "always", json!({"name":name,"place":"Rıhtım","attitude":"","note":"","alive":true}))
}

#[tokio::test]
async fn new_people_take_a_name_from_the_program() {
    let look = Scripted::new(vec![calls(vec![plain()]), says("Tamam.")]);
    turn(&state(), &look).await.unwrap();
    let names = offered(&look.requests()[0]);
    assert_eq!(names.len(), 6, "{names:?}");
    assert!(!whole(&look.requests()[1]).contains(&names[0]), "the narrator does not need them");

    let good = format!("Kaptan {}", names[0]);
    let m = Scripted::new(vec![
        calls(vec![saves("Feride"), plain()]),
        calls(vec![saves(&good), plain()]),
        says("Tamam."),
    ]);
    let o = turn(&state(), &m).await.unwrap();
    assert_eq!(o.state.npcs.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), [good.as_str()]);
    let told = &results(&m.requests()[1])[0];
    assert!(told.is_error && told.content.contains(&names[0]), "{told:?}");
}

#[tokio::test]
async fn names_from_the_player_or_the_story_are_kept() {
    for (premise, input) in [("Dostum Kemal kayıp", "Bakıyorum"), ("", "Kardeşim Kemal'i arıyorum")] {
        let s = GameState::new(Lang::En, premise, Character::starter("Ada"));
        let m = Scripted::new(vec![calls(vec![saves("Kemal"), plain()]), says("Tamam.")]);
        assert_eq!(play(&s, input, 42, &m).await.0.unwrap().state.npcs.len(), 1);
    }
    let mut s = state();
    s.npcs.push(npc("Feride"));
    s.scene.title = "Rıhtım".into();
    let m = Scripted::new(vec![calls(vec![saves("Feride"), plain()]), says("Tamam.")]);
    assert_eq!(turn(&s, &m).await.unwrap().state.npcs.len(), 1, "people on record stay who they are");
}

/// Sending the small records costs less than one refused decision.
#[tokio::test]
async fn small_records_are_read_in_advance() {
    let mut s = state();
    s.scene.title = "Rıhtım".into();
    s.npcs.push(npc("Rıza"));
    s.npcs.push(Npc { place: "Kale".into(), note: "kel".into(), ..npc("Murat") });
    let m = Scripted::new(vec![
        calls(vec![gold("always"), hurt("always"), saves("Rıza"), plain()]),
        says("Tamam."),
    ]);
    let o = turn(&s, &m).await.unwrap();
    assert_eq!(has_gold(&o.state), 9);
    let asked = whole(&m.requests()[0]);
    assert!(asked.contains("javelin x8") && asked.contains("topallar"));
    assert!(!asked.contains("kel"), "people elsewhere are read when needed");
}

#[tokio::test]
async fn a_turn_knows_its_own_tokens() {
    let mut s = state();
    s.usage = Usage { input_tokens: 100, output_tokens: 10, cached_tokens: 50 };
    let m = Scripted::new(vec![calls(vec![plain()]), says("Tamam.")]);
    let o = turn(&s, &m).await.unwrap();
    assert_eq!(o.usage, Usage { input_tokens: 20, output_tokens: 2, cached_tokens: 0 });
    assert_eq!(o.state.usage, Usage { input_tokens: 120, output_tokens: 12, cached_tokens: 50 });
}

#[tokio::test]
async fn both_steps_know_who_the_character_is() {
    let mut s = state();
    s.character.about = About {
        gender: Gender::Woman,
        age: Some(34),
        personality: "Alaycı ama sadık".into(),
        past: "Kardeşi Kemal denizde kayboldu".into(),
    };
    let m = Scripted::new(vec![calls(vec![saves("Kemal"), plain()]), says("Tamam.")]);
    turn(&s, &m).await.unwrap();
    for r in m.requests() {
        for part in ["a woman", "34 years old", "Alaycı ama sadık", "Kardeşi Kemal"] {
            assert!(r.system.contains(part), "{part}");
        }
    }
    let m = Scripted::new(vec![calls(vec![plain()]), says("Tamam.")]);
    turn(&state(), &m).await.unwrap();
    assert!(!whole(&m.requests()[0]).contains("years old"), "what the player left open is not made up");
}

/// The marks for a new place and for a blow are explained only when there was one.
#[tokio::test]
async fn marks_belong_to_what_happened() {
    let told = |m: &Scripted| m.requests().last().unwrap().system.clone();
    for (effects, place, blow) in [
        (vec![plain()], false, false),
        (vec![scene("Kuyu"), plain()], true, false),
        (vec![hurt("always"), plain()], false, true),
        (vec![check("very_hard")], false, true),
    ] {
        let m = Scripted::new(vec![calls(effects), says("Tamam.")]);
        play(&state(), "x", seed(false), &m).await.0.unwrap();
        let system = told(&m);
        assert!(system.contains("*...*") && system.contains("(...)"));
        assert_eq!(system.contains("[...]"), place);
        assert_eq!(system.contains("**...**"), blow);
    }
}

/// While every turn is still in front of the model there is nothing to look up.
#[tokio::test]
async fn the_past_in_view_need_not_be_read() {
    let past = [PastTurn { player: "Selam".into(), narration: "Rıza söz verdi.".into() }];
    let m = Scripted::new(vec![calls(vec![resolve(json!({"relies_on_past":true}))]), says("Tamam.")]);
    run_turn(&state(), &past, "x", 1, &m, &|_| {}).await.unwrap();
    assert_eq!(m.requests().len(), 2);
}

/// The model only says how hard it is. The program sets the number, and goes
/// easy on a story that has just begun.
#[tokio::test]
async fn the_program_sets_the_number_to_beat() {
    let turns = |n| vec![PastTurn { player: "Selam".into(), narration: "Sis var.".into() }; n];
    for (difficulty, early, later) in
        [("easy", 8, 8), ("normal", 10, 10), ("hard", 12, 15), ("very_hard", 12, 20)]
    {
        for (played, dc) in [(0, early), (9, early), (10, later)] {
            let m = Scripted::new(vec![calls(vec![check(difficulty)]), says("Tamam.")]);
            let o = run_turn(&state(), &turns(played), "x", 1, &m, &|_| {}).await.unwrap();
            let GameEvent::Check { request, .. } = &o.events[0] else { panic!("{:?}", o.events) };
            assert_eq!(request.dc, dc, "{difficulty} after {played} turns");
        }
    }
}

fn check_with(skill: &str) -> (&'static str, Value) {
    let mut r = check("normal");
    r.1["check"]["skill"] = skill.into();
    r
}

/// A lie that fails or a noise in the dark costs no blood.
#[tokio::test]
async fn failing_with_words_or_wits_does_not_hurt() {
    for skill in ["deception", "persuasion", "history", "insight", "perception", "stealth"] {
        let m = Scripted::new(vec![
            calls(vec![hurt("failure"), check_with(skill)]),
            calls(vec![check_with(skill)]),
            says("Tamam."),
        ]);
        let o = play(&state(), "x", seed(false), &m).await.0.unwrap();
        assert_eq!(o.state.character.hp, 12, "{skill}");
        assert!(results(&m.requests()[1]).iter().any(|r| r.is_error));
    }
    for skill in ["athletics", "acrobatics", "survival", "sleight_of_hand"] {
        let m = Scripted::new(vec![calls(vec![hurt("failure"), check_with(skill)]), says("Tamam.")]);
        assert!(play(&state(), "x", 1, &m).await.0.is_ok(), "{skill}");
    }
}

#[tokio::test]
async fn a_turn_hurts_once() {
    for (first, second) in [("always", "always"), ("always", "failure"), ("success", "failure")] {
        let m = Scripted::new(vec![
            calls(vec![hurt(first), hurt(second), check_with("athletics")]),
            says("Tamam."),
        ]);
        let o = play(&state(), "x", seed(false), &m).await.0.unwrap();
        let wounds = o.events.iter().filter(|e| matches!(e, GameEvent::Damage { .. })).count();
        assert_eq!(wounds, 1, "{first} {second}");
    }
}
