//! Travellers join the hero, tell their stories and fight along.
use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{Value, json};
use zar_ai::*;
use zar_rules::{Character, Class, Dice, Life, Species};
use zar_session::*;

struct Dm {
    script: Mutex<Vec<Vec<(&'static str, Value)>>>,
    seen: Mutex<Vec<Request>>,
}
#[async_trait]
impl Model for Dm {
    async fn reply(&self, r: &Request, _: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        self.seen.lock().unwrap().push(r.clone());
        let mut script = self.script.lock().unwrap();
        let calls = if script.is_empty() { vec![] } else { script.remove(0) };
        let done = calls.is_empty();
        let tool_calls = calls
            .into_iter()
            .enumerate()
            .map(|(i, (n, v))| ToolCall { id: format!("c{i}"), name: n.into(), input: Ok(v) })
            .collect();
        let text = if done { "Tamam.".into() } else { String::new() };
        let stop = if done { Stop::End } else { Stop::ToolUse };
        Ok(Reply { message: AssistantMessage { text, tool_calls, raw: json!([]) }, stop, usage: None })
    }
}
/// Plays a turn after `played` others.
async fn turn(
    s: &GameState,
    played: usize,
    input: &str,
    mut calls: Vec<(&'static str, Value)>,
) -> (Result<TurnOutcome, TurnError>, Vec<Request>) {
    calls.iter_mut().for_each(|(_, v)| v["when"] = "always".into());
    calls.push((
        "resolve",
        json!({"attempt":"x","uses_items":false,"relies_on_past":false,"present":[],"items":[],"people":[],"outcome":"x"}),
    ));
    let m = Dm { script: Mutex::new(vec![calls]), seen: Mutex::default() };
    let past = vec![PastTurn { player: "a".into(), narration: "b".into() }; played];
    let o = run_turn(s, &past, input, 1, &m, &|_| {}).await;
    (o, m.seen.into_inner().unwrap())
}
fn asked(r: &Request) -> &str {
    let Item::User(text) = &r.items[0] else { panic!() };
    text
}
fn tavern() -> (&'static str, Value) {
    ("set_scene", json!({"title":"Kırık Kupa Meyhanesi","description":"Gürültülü","way":"","with":[]}))
}
fn room(name: &'static str) -> (&'static str, Value) {
    (
        "draw_map",
        json!({"name":name,"width":14,"height":10,"ground":"wood_floor","areas":[],"player":{"x":2,"y":5},"people":[]}),
    )
}
fn meet(name: &str) -> (&'static str, Value) {
    (
        "upsert_npc",
        json!({"name":name,"place":"Kırık Kupa Meyhanesi","attitude":"dostça","note":"","alive":true}),
    )
}
fn named(tool: &'static str, name: &str) -> (&'static str, Value) {
    (tool, json!({"name": name}))
}
fn hero() -> GameState {
    GameState::new(Lang::Tr, "", Character::create("Ada", Species::Human, Class::Fighter))
}
/// A hero in a tavern with so many companions.
async fn party(count: usize) -> GameState {
    let mut s =
        turn(&hero(), 0, "Meyhaneye giriyorum", vec![tavern(), room("Meyhane")]).await.0.unwrap().state;
    for _ in 0..count {
        let name = s.strangers[0].c.name.clone();
        s = turn(&s, 0, "Gel", vec![meet(&name), named("join_party", &name)]).await.0.unwrap().state;
    }
    assert_eq!(s.party.len(), count);
    s
}

#[tokio::test]
async fn travellers_wait_in_taverns_only_and_all_differ() {
    let (o, seen) = turn(&hero(), 0, "Ormanda yürüyorum, hani şu yol", vec![]).await;
    assert!(!asked(&seen[0]).contains("yolcular"));
    let s = o.unwrap().state;
    assert_eq!(s.strangers.len(), 3);
    let mut classes: Vec<_> = s.strangers.iter().map(|p| format!("{:?}", p.c.class)).collect();
    classes.push("Fighter".into());
    classes.sort();
    classes.dedup();
    assert_eq!(classes.len(), 4);
    let (_, seen) = turn(&s, 1, "Bir meyhaneye giriyorum", vec![]).await;
    for p in &s.strangers {
        assert!(asked(&seen[0]).contains(&p.c.name));
        assert!(!asked(&seen[1]).contains(&p.c.name), "the narrator learns only what the DM decides");
    }
}

#[tokio::test]
async fn a_traveller_joins_by_name_and_comes_along_everywhere() {
    let s = party(1).await;
    let name = s.party[0].c.name.clone();
    let view = s.player_view();
    assert_eq!(view.party[0].character.name, name);
    assert!(view.party[0].told.is_empty() && view.party[0].more);
    assert!(view.map.unwrap().people.iter().any(|p| p.name == name && p.friend));
    let gate = ("set_scene", json!({"title":"Şehir Kapısı","description":"","way":"","with":[]}));
    let s = turn(&s, 3, "Kapıya gidiyorum", vec![gate, room("Kapı")]).await.0.unwrap().state;
    assert!(s.player_view().map.unwrap().people.iter().any(|p| p.name == name));
    assert_eq!(s.npcs[0].place, "Şehir Kapısı");
}

#[tokio::test]
async fn anybody_met_can_join_when_their_story_is_given() {
    let s = party(0).await;
    let mut s = s;
    s.npcs.push(Npc {
        name: "Osric".into(),
        place: "Kırık Kupa Meyhanesi".into(),
        attitude: "huysuz".into(),
        note: "".into(),
        alive: true,
        adult: None,
        bond: Bond::default(),
    });
    let (_, seen) = turn(&s, 1, "Osric, gel", vec![named("join_party", "Osric")]).await;
    let Some(Item::ToolResults(r)) = seen[1].items.last() else { panic!() };
    assert!(r[0].is_error && r[0].content.contains("species"), "{r:?}");
    let all = json!({"name":"Osric","species":"Dwarf","class":"Cleric","past":"a","wish":"b","secret":"c","quest":"d"});
    let s = turn(&s, 1, "Osric, gel", vec![("join_party", all)]).await.0.unwrap().state;
    assert_eq!((s.party[0].c.class, s.party[0].c.species), (Class::Cleric, Species::Dwarf));
    assert_eq!(s.party[0].manner, "huysuz");
}

#[tokio::test]
async fn there_is_room_for_four() {
    let s = party(4).await;
    let next = s.strangers[0].c.name.clone();
    let (_, seen) = turn(&s, 1, "Gel", vec![meet(&next), named("join_party", &next)]).await;
    let Some(Item::ToolResults(r)) = seen[1].items.last() else { panic!() };
    assert!(r[1].is_error, "{r:?}");
    let first = s.party[0].c.name.clone();
    // A party of five needs more foes than a lonely hero, and the DM is told.
    assert!(asked(&seen[0]).contains("5 kişiler") && asked(&seen[0]).contains("225 ile 375"));
    let s = turn(&s, 1, "Git", vec![named("leave_party", &first)]).await.0.unwrap().state;
    assert_eq!(s.party.len(), 3);
    assert!(s.strangers.iter().any(|p| p.c.name == first), "they can come back");
}

#[tokio::test]
async fn a_story_is_told_in_parts_and_ends_in_a_quest() {
    let mut s = party(1).await;
    let name = s.party[0].c.name.clone();
    let tell = || vec![named("tell_story", &name)];
    s = turn(&s, 1, "Anlat", tell()).await.0.unwrap().state;
    assert_eq!(s.party[0].told, 1);
    let (_, seen) = turn(&s, 2, "Anlat", tell()).await;
    let Some(Item::ToolResults(r)) = seen[1].items.last() else { panic!() };
    assert!(r[0].is_error, "not so soon");
    let (o, seen) = turn(&s, 5, "Anlat", tell()).await;
    assert!(asked(&seen[0]).contains("HENÜZ ANLATMADI"));
    assert!(asked(&seen[1]).contains("kendi hikâyesinden") && !asked(&seen[1]).contains("HENÜZ"));
    s = o.unwrap().state;
    let before = s.facts.len();
    s = turn(&s, 12, "Anlat", tell()).await.0.unwrap().state;
    assert_eq!((s.party[0].told, s.facts.len()), (3, before + 1));
    assert_eq!(s.facts.last().unwrap().kind, FactKind::Quest);
    assert!(!s.player_view().party[0].more);
}

#[tokio::test]
async fn companions_are_no_foes_and_die_only_in_fights() {
    let s = party(1).await;
    let name = s.party[0].c.name.clone();
    let foe = ("start_fight", json!({"foes":[{"name":name,"kind":"bandit"}]}));
    let mut dead = meet(&name);
    dead.1["alive"] = false.into();
    for call in [foe, dead] {
        let (_, seen) = turn(&s, 1, "x", vec![call]).await;
        let Some(Item::ToolResults(r)) = seen[1].items.last() else { panic!() };
        assert!(r[0].is_error, "{r:?}");
    }
}

fn hero_acts(s: &GameState) -> FightAction {
    let v = s.player_view().fight.unwrap();
    let best =
        v.attacks.iter().flat_map(|a| a.targets.iter().map(move |t| (t.chance, a, t))).max_by_key(|x| x.0);
    match best {
        Some((_, a, t)) => FightAction::Attack { with: a.with.clone(), target: t.name.clone() },
        None if v.others.contains(&"approach") => {
            let near = v.foes.iter().filter(|f| f.fate == Fate::Standing).min_by_key(|f| f.away).unwrap();
            FightAction::Approach { target: near.name.clone() }
        }
        None => FightAction::End,
    }
}

#[tokio::test]
async fn companions_fight_along_and_share_what_happens() {
    let s = party(2).await;
    let foes: Vec<_> = (0..3).map(|i| json!({"name":format!("Haydut {i}"),"kind":"bandit"})).collect();
    let start = turn(&s, 1, "Saldır", vec![("start_fight", json!({"foes":foes}))]).await.0.unwrap().state;
    let names: Vec<String> = s.party.iter().map(|p| p.c.name.clone()).collect();
    let (mut won, mut acted, mut fell, mut killed) = (0, 0, 0, 0);
    for seed in 0..200 {
        let (mut s, mut dice) = (start.clone(), Dice::from_seed(seed));
        let mut events = fight_act(&mut s, &FightAction::Begin, &mut dice).unwrap();
        for _ in 0..300 {
            if s.player_view().fight.unwrap().result.is_some() {
                break;
            }
            let action = hero_acts(&s);
            match fight_act(&mut s, &action, &mut dice) {
                Ok(more) => events.extend(more),
                Err(_) => events.extend(fight_act(&mut s, &FightAction::End, &mut dice).unwrap()),
            }
        }
        let v = s.player_view().fight.unwrap();
        assert_eq!(v.team.len(), 3);
        won += u32::from(v.result.expect("an end") == Outcome::Won);
        acted += events
            .iter()
            .filter(|e| matches!(e, FightEvent::Attack { name, .. } if names.contains(name)))
            .count();
        fell += events.iter().filter(|e| matches!(e, FightEvent::Down { name } if name == "Ada")).count();
        killed += u32::from(s.character.life == Life::Dead);
        for p in &s.party {
            assert!(p.c.life == Life::Awake && p.c.xp == s.character.xp, "{p:?}");
        }
        for n in s.npcs.iter().filter(|n| names.contains(&n.name)) {
            assert_eq!(n.alive, s.party.iter().any(|p| p.c.name == n.name));
        }
    }
    println!("won {won}, companions acted {acted}, hero fell {fell}, killed {killed}");
    assert!(won > 130 && acted > 400 && killed < 20);
}

#[tokio::test]
async fn old_adventures_open_without_a_party() {
    let mut v = serde_json::to_value(hero()).unwrap();
    v.as_object_mut().unwrap().remove("party");
    v.as_object_mut().unwrap().remove("strangers");
    let s: GameState = serde_json::from_value(v).unwrap();
    assert!(s.party.is_empty());
}
