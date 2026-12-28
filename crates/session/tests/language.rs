//! The model is spoken to in the language of the game, down to the last word.
use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{Value, json};
use zar_ai::*;
use zar_rules::{Character, Class, Dice, Gender, Life, Species, StoryItem};
use zar_session::*;

type Call = (&'static str, Value);

/// Makes these replies in turn, then only talks.
struct Dm {
    script: Mutex<Vec<Vec<Call>>>,
    seen: Mutex<Vec<Request>>,
}
#[async_trait]
impl Model for Dm {
    async fn reply(&self, r: &Request, _: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        self.seen.lock().unwrap().push(r.clone());
        let mut script = self.script.lock().unwrap();
        let calls = if r.tools.is_empty() || script.is_empty() { vec![] } else { script.remove(0) };
        let stop = if calls.is_empty() { Stop::End } else { Stop::ToolUse };
        let call = |(i, (n, v)): (usize, Call)| ToolCall { id: i.to_string(), name: n.into(), input: Ok(v) };
        let tool_calls = calls.into_iter().enumerate().map(call).collect();
        let message = AssistantMessage { text: "Ok.".into(), tool_calls, raw: json!([]) };
        Ok(Reply { message, stop, usage: None })
    }
}

fn act(name: &'static str, mut input: Value) -> Call {
    input["when"] = "always".into();
    (name, input)
}
fn resolve(change: Value) -> Call {
    let mut r = json!({"attempt":"XX","uses_items":true,"relies_on_past":false,"present":[],"items":[],
                       "people":[],"outcome":"XX"});
    r.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
    ("resolve", r)
}
fn check(dc: &str) -> Value {
    json!({"check":{"lead":"XX","reason":"XX","ability":"wis","difficulty":dc,"mode":"normal",
                    "success":"XX","failure":"XX"}})
}

/// A game in which every kind of record exists. All its own words are "XX".
fn game(lang: Lang) -> GameState {
    let mut s = GameState::new(lang, "XX", Character::create("Ada", Species::Elf, Class::Wizard));
    let about = &mut s.character.about;
    (about.gender, about.age) = (Gender::Woman, Some(30));
    (about.personality, about.past) = ("XX".into(), "XX".into());
    s.character.story_items =
        vec![StoryItem { name: "Zed".into(), note: "XX".into(), icon: Default::default() }];
    s.scene = Scene { title: "Inn".into(), description: "XX".into() };
    for (name, place, alive) in [("Garric", "Inn", true), ("Mirena", "Dock", true), ("Bram", "Dock", false)] {
        let (name, place) = (name.into(), place.into());
        s.npcs.push(Npc {
            name,
            place,
            attitude: "XX".into(),
            note: "XX".into(),
            alive,
            adult: None,
            bond: Bond::default(),
        });
    }
    s.facts.push(Fact { id: 1, turn: 1, kind: FactKind::Quest, text: "XX".into(), open: true });
    s.facts.push(Fact { id: 2, turn: 1, kind: FactKind::Clue, text: "XX".into(), open: false });
    s.secrets.push(Secret { id: 1, text: "XX".into(), revealed: false });
    s.secrets.push(Secret { id: 2, text: "XX".into(), revealed: true });
    s
}

/// The descriptions of a schema, without names the program needs as they are.
fn descriptions(v: &Value, out: &mut String) {
    match v {
        Value::Object(o) => {
            for (key, v) in o {
                match v {
                    Value::String(text) if key == "description" => {
                        out.push('\n');
                        out.push_str(text);
                    }
                    v => descriptions(v, out),
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|v| descriptions(v, out)),
        _ => {}
    }
}

/// All the program says to the model over a few turns.
async fn sent(lang: Lang) -> String {
    let map = json!({"name":"Inn","width":6,"height":5,"ground":"wood_floor",
        "areas":[{"texture":"door","x":3,"y":2,"width":1,"height":1}],
        "player":{"x":0,"y":2},"people":[{"name":"Garric","x":0,"y":0}]});
    let topics = [
        ("bag", ""),
        ("character", ""),
        ("map", ""),
        ("person", "Mirena"),
        ("person", "Nobo"),
        ("past", "XX"),
        ("past", "qqq"),
    ];
    let reads = topics.map(|(t, q)| ("read", json!({"topic":t,"query":q}))).to_vec();
    let refused = vec![
        act("damage", json!({"reason":"XX","count":9,"sides":6})),
        act("damage", json!({"reason":"XX","count":4,"sides":12})),
        act("give_item", json!({"item":"gold","count":900})),
        act("give_item", json!({"item":"vorpal","count":1})),
        act("give_story_item", json!({"name":"Zed","note":"","icon":"key"})),
        act("give_story_item", json!({"name":"gold","note":"","icon":"key"})),
        act("take_item", json!({"item":"gold","count":99})),
        act("take_item", json!({"item":"gold","count":0})),
        act("upsert_npc", json!({"name":"Bram","place":"","attitude":"","note":"","alive":true})),
        act("upsert_npc", json!({"name":"Qwerty","place":"","attitude":"","note":"","alive":true})),
        act("reveal_secret", json!({"id":9})),
        act("reveal_secret", json!({"id":2})),
        act("start_fight", json!({"foes":[{"name":"Zug","kind":"wolf"}]})),
        act("start_fight", json!({"foes":[{"name":"Zug","kind":"ogre"}]})),
        act("rest", json!({"long":true})),
    ];
    let more = vec![
        act("settle", json!({"id":9,"achieved":true})),
        act("remember", json!({"kind":"clue","text":" "})),
        act("paint_map", json!({"areas":[]})),
        act("no_such_tool", json!({})),
        ("damage", json!({"reason":"XX","count":1,"sides":4,"when":"never"})),
    ];
    let restarts = |calls: Vec<Call>| calls.into_iter().map(|c| vec![c]).collect::<Vec<_>>();
    let wrong = restarts(vec![
        resolve(json!({"people":["Nobo"]})),
        resolve(json!({"people":["Mirena"],"present":["Mirena"]})),
        resolve(json!({"people":["Mirena"],"present":["Mirena"]})),
        resolve(json!({"items":["vorpal"]})),
        resolve(json!({"outcome":""})),
    ]);
    let done = vec![
        act("draw_map", map.clone()),
        act("give_item", json!({"item":"dagger","count":1})),
        act("give_story_item", json!({"name":"Zod","note":"","icon":"key"})),
        act("take_item", json!({"item":"spellbook","count":1})),
        act("damage", json!({"reason":"XX","count":1,"sides":4})),
        act("heal", json!({"reason":"XX","count":1,"sides":4})),
        act("reveal_secret", json!({"id":1})),
        act("settle", json!({"id":1,"achieved":true})),
        resolve(json!({"people":["Garric"],"present":["Garric"],"moves":[
            {"who":"Ada","to":"door","when":"always"},{"who":"Garric","to":"away","when":"always"}]})),
    ];
    let bad_maps = ["width", "ground", "player"].map(|field| {
        let mut m = map.clone();
        m[field] = [json!(99), json!("lava"), json!({"x":50,"y":0})]
            [["width", "ground", "player"].iter().position(|f| *f == field).unwrap()]
        .clone();
        act("draw_map", m)
    });
    let travel = json!({"title":"Dock","description":"XX","way":"XX","with":["Garric"]});
    let home = json!({"title":"Inn","description":"XX","way":"XX","with":[]});

    let mut out = String::new();
    let mut s = game(lang);
    let mut history = vec![PastTurn { player: "XX".into(), narration: "XX".into() }; 2];
    let all: Vec<Vec<Vec<Call>>> = vec![
        vec![reads, more, vec![], vec![resolve(json!({}))]],
        vec![refused, vec![resolve(json!({}))]],
        vec![vec![("read", json!({"topic":"bag"})); 13], vec![resolve(json!({}))]],
        wrong,
        vec![done],
        vec![bad_maps.to_vec(), vec![act("set_scene", travel), resolve(check("easy"))]],
        vec![vec![act("set_scene", home), resolve(check("very_hard"))]],
        vec![
            vec![
                act("draw_map", map.clone()),
                act("start_fight", json!({"foes":[{"name":"","kind":"wolf"}]})),
                act("start_fight", json!({"foes":[{"name":"Bram","kind":"wolf"}]})),
                act("start_fight", json!({"foes":[{"name":"Zug","kind":"wolf"}]})),
                act("start_fight", json!({"foes":[{"name":"Zug","kind":"wolf"}]})),
                act("rest", json!({"long":true})),
            ],
            vec![resolve(json!({}))],
        ],
        vec![vec![act("rest", json!({"long":false})), resolve(json!({}))]],
        vec![vec![resolve(json!({}))]],
    ];
    for (i, script) in all.into_iter().enumerate() {
        if i == 7 {
            (s.character.hp, s.character.life) = (s.character.max_hp, Life::Awake);
        }
        if i == 8 {
            let mut dice = Dice::from_seed(1);
            fight_act(&mut s, &FightAction::Begin, &mut dice).unwrap();
            while fight_act(&mut s, &FightAction::Flee, &mut dice).is_ok() {}
            assert!(s.player_view().fight.unwrap().result.is_some());
            (s.character.hp, s.character.life) = (1, Life::Awake);
        }
        if i == 9 {
            // A full chapter, and a character who is down.
            history = vec![PastTurn { player: "XX".into(), narration: "XX".into() }; 30];
            (s.character.hp, s.character.life) = (0, Life::Dying { successes: 0, failures: 0 });
        }
        for seed in [1, 2, 3] {
            let dm = Dm { script: Mutex::new(script.clone()), seen: Mutex::default() };
            let played = run_turn(&s, &history, "XX", seed, &dm, &|_| {}).await;
            for r in dm.seen.into_inner().unwrap() {
                out.push_str(&format!("\n{}", r.system));
                for t in &r.tools {
                    out.push_str(&format!("\n{}", t.description));
                    descriptions(&t.input_schema, &mut out);
                }
                for item in &r.items {
                    match item {
                        Item::User(text) => out.push_str(&format!("\n{text}")),
                        Item::ToolResults(all) => {
                            all.iter().for_each(|r| out.push_str(&format!("\n{}", r.content)));
                        }
                        _ => {}
                    }
                }
            }
            if let (3, Ok(o)) = (seed, played) {
                s = o.state;
            }
        }
    }
    let mut lines: Vec<&str> = out.lines().collect();
    lines.sort_unstable();
    lines.dedup();
    lines.join("\n")
}

/// The words of a line, with names in code marks left out.
fn words(line: &str) -> Vec<String> {
    let text: String = line.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    text.split(|c: char| !(c.is_alphanumeric() || c == '_')).map(str::to_lowercase).collect()
}

#[tokio::test]
async fn a_turkish_game_speaks_turkish_to_the_model() {
    const ENGLISH: &[&str] = &[
        "the",
        "and",
        "of",
        "is",
        "are",
        "it",
        "they",
        "this",
        "that",
        "what",
        "for",
        "has",
        "nothing",
        "no",
        "there",
        "you",
        "from",
        "wide",
        "turn",
        "trained",
        "level",
        "woman",
        "elf wizard",
        "success",
        "failure",
        "sees",
        "place",
        "must",
        "may",
        "dead",
        "light",
        "quest",
        "clue",
        "queued",
        "saved",
        "empty",
        "stealth",
        "insight",
        "arcana",
    ];
    let text = sent(Lang::Tr).await;
    let leaks: Vec<&str> =
        text.lines().filter(|l| words(l).iter().any(|w| ENGLISH.contains(&w.as_str()))).collect();
    assert!(leaks.is_empty(), "{} lines:\n{}", leaks.len(), leaks.join("\n"));
    assert!(text.contains("Türkçe") && text.contains("Asa [quarterstaff]"));
}

#[tokio::test]
async fn an_english_game_speaks_english_to_the_model() {
    let text = sent(Lang::En).await;
    let leaks: Vec<&str> = text.lines().filter(|l| l.contains(['ı', 'ş', 'ğ', 'ç', 'ö', 'ü', 'İ'])).collect();
    assert!(leaks.is_empty(), "{leaks:?}");
    assert!(text.contains("Write in English."));
}

async fn play(s: &GameState, calls: Vec<Call>) -> (GameState, Vec<Request>) {
    let dm = Dm { script: Mutex::new(vec![calls]), seen: Mutex::default() };
    let o = run_turn(s, &[], "XX", 1, &dm, &|_| {}).await.unwrap();
    (o.state, dm.seen.into_inner().unwrap())
}

/// The bag is shown with Turkish names, so the model may answer with them.
#[tokio::test]
async fn things_can_be_named_in_turkish() {
    let s = GameState::new(Lang::Tr, "", Character::starter("Ada"));
    for name in ["Cirit", "cirit [javelin]", "javelin"] {
        let (after, seen) =
            play(&s, vec![act("take_item", json!({"item":name,"count":8})), resolve(json!({}))]).await;
        assert_eq!(seen.len(), 2, "{name} was refused");
        assert!(after.character.items.iter().all(|i| i.kind.name() != "javelin"));
    }
    let uses = resolve(json!({"items":["Zincirli topuz"]}));
    let (after, _) = play(&s, vec![uses]).await;
    assert!(after.character.worn.iter().any(|w| w.item == "flail"), "what is used is in the hand");
    let map = json!({"name":"Inn","width":6,"height":1,"ground":"grass",
        "areas":[{"texture":"chest","x":5,"y":0,"width":1,"height":1}],"player":{"x":0,"y":0},"people":[]});
    let walk = json!({"moves":[{"who":"Ada","to":"Sandık","when":"always"}]});
    let (after, seen) = play(&s, vec![act("draw_map", map), resolve(walk)]).await;
    assert_eq!(after.player_view().map.unwrap().player.x, 4);
    let Item::User(told) = &seen[1].items[0] else { panic!() };
    assert!(told.contains("Sandık") && !told.contains("chest"), "{told}");
}

/// A thing of the story keeps its name, even one the rules know in Turkish.
#[tokio::test]
async fn an_old_story_item_with_a_known_name_can_be_taken() {
    let mut s = GameState::new(Lang::Tr, "", Character::starter("Ada"));
    s.character.story_items =
        vec![StoryItem { name: "Kalkan".into(), note: String::new(), icon: Default::default() }];
    let (after, _) =
        play(&s, vec![act("take_item", json!({"item":"Kalkan","count":1})), resolve(json!({}))]).await;
    assert!(after.character.story_items.is_empty());
}

#[tokio::test]
#[ignore = "prints what is sent, to be read by a person"]
async fn show() {
    for lang in [Lang::Tr, Lang::En] {
        let s = game(lang);
        let calls = vec![
            act("give_item", json!({"item":"dagger","count":1})),
            act("set_scene", json!({"title":"Dock","description":"XX","way":"XX","with":["Garric"]})),
            resolve(check("easy")),
        ];
        let (_, seen) = play(&s, calls).await;
        for r in seen {
            let tools: String =
                r.tools.iter().map(|t| format!("{}{}{}", t.name, t.description, t.input_schema)).collect();
            println!("=== {lang:?} system {} tools {}", r.system.chars().count(), tools.chars().count());
            let system = r.system.split("\n\n#").last().unwrap();
            println!("{system}\n--- user");
            for i in &r.items {
                if let Item::User(t) = i {
                    println!("{t}");
                }
            }
        }
    }
}
