//! What people feel about the hero, and who goes on when the hero dies.
use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{Value, json};
use zar_ai::*;
use zar_rules::{About, Character, Class, Item as Thing, ItemKind, Life, Species, gain};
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

fn feel(name: &str, way: &str, strength: &str) -> (&'static str, Value) {
    ("feel", json!({"name":name,"way":way,"strength":strength,"reason":"onu kolladı"}))
}
fn romance(name: &str) -> (&'static str, Value) {
    ("romance", json!({"name":name,"begins":true}))
}
fn answer(seen: &[Request], at: usize) -> &ToolResult {
    let Some(Item::ToolResults(r)) = seen[1].items.last() else { panic!("{:?}", seen[1].items) };
    &r[at]
}
fn bond<'a>(s: &'a mut GameState, name: &str) -> &'a mut Bond {
    &mut s.npcs.iter_mut().find(|n| n.name == name).unwrap().bond
}
fn stranger(name: &str, kinship: Kinship) -> Heir {
    Heir::New {
        name: name.into(),
        species: Species::Elf,
        class: Class::Bard,
        about: About::default(),
        arrival: Arrival::Captive,
        kinship,
    }
}

#[tokio::test]
async fn kindness_brings_people_closer_at_their_own_pace() {
    let mut s = party(1).await;
    let name = s.party[0].c.name.clone();
    let (o, seen) =
        turn(&s, 1, "x", vec![feel(&name, "closer", "clear"), feel(&name, "closer", "deep")]).await;
    let o = o.unwrap();
    assert!(asked(&seen[1]).contains("yakınlaştı: onu kolladı"));
    assert_eq!(
        o.events,
        [GameEvent::Bond { name: name.clone(), change: 8, reason: "onu kolladı".into() }],
        "once a turn"
    );
    bond(&mut s, &name).pace = 200;
    let mut quick = turn(&s, 1, "x", vec![feel(&name, "closer", "clear")]).await.0.unwrap().state;
    assert_eq!(bond(&mut quick, &name).closeness, 16);
    // A quarrel is not slower or faster for it, but what goes deep changes the pace.
    let mut cold = turn(&s, 1, "x", vec![feel(&name, "apart", "deep")]).await.0.unwrap().state;
    let b = bond(&mut cold, &name);
    assert_eq!((b.closeness, b.pace, b.mood), (-15, 185, 35));
}

#[tokio::test]
async fn the_tie_counts_when_somebody_is_first_saved_and_the_model_reads_feelings_in_words() {
    let s = party(0).await;
    let mut brother = meet("Osric");
    (brother.1["tie"], brother.1["adult"]) = ("family".into(), false.into());
    let mut s = turn(&s, 1, "Kardeşim Osric nerede", vec![brother]).await.0.unwrap().state;
    let b = bond(&mut s, "Osric").clone();
    assert_eq!((b.closeness, b.pace, b.tie), (30, 175, Tie::Family));
    let mut again = meet("Osric");
    (again.1["tie"], again.1["adult"]) = ("enemy".into(), true.into());
    let (o, seen) = turn(&s, 2, "Osric", vec![again]).await;
    assert!(asked(&seen[0]).contains("ısınmaya başladı, ailesinden"));
    let n = &o.unwrap().state.npcs[0];
    assert_eq!((n.bond.tie, n.adult), (Tie::Family, Some(false)));
}

#[tokio::test]
async fn love_takes_two_adults_who_are_close() {
    let mut s = party(1).await;
    let name = s.party[0].c.name.clone();
    let (_, seen) = turn(&s, 1, "x", vec![romance(&name)]).await;
    assert!(answer(&seen, 0).is_error, "too early");
    bond(&mut s, &name).closeness = 70;
    let (o, _) = turn(&s, 1, "x", vec![romance(&name)]).await;
    let o = o.unwrap();
    assert_eq!(o.events, [GameEvent::Romance { name: name.clone(), begins: true }]);
    assert!(o.state.npcs[0].bond.romance);

    let mut young = s.clone();
    young.character.about.age = Some(16);
    assert!(answer(&turn(&young, 1, "x", vec![romance(&name)]).await.1, 0).is_error);
    let mut kin = s.clone();
    bond(&mut kin, &name).tie = Tie::Family;
    assert!(answer(&turn(&kin, 1, "x", vec![romance(&name)]).await.1, 0).is_error);
    // Nobody is taken for an adult unless that is on record.
    let mut met = s.clone();
    met.npcs.push(Npc { name: "Osric".into(), adult: None, ..s.npcs[0].clone() });
    assert!(answer(&turn(&met, 1, "x", vec![romance("Osric")]).await.1, 0).is_error);
    met.npcs[1].adult = Some(false);
    assert!(answer(&turn(&met, 1, "x", vec![romance("Osric")]).await.1, 0).is_error);
    met.npcs[1].adult = Some(true);
    assert!(turn(&met, 1, "x", vec![romance("Osric")]).await.0.unwrap().state.npcs[1].bond.romance);
}

#[tokio::test]
async fn joining_the_party_does_not_make_anybody_an_adult() {
    let mut s = party(0).await;
    s = turn(&s, 1, "Osric", vec![meet("Osric")]).await.0.unwrap().state;
    let all = json!({"name":"Osric","species":"Dwarf","class":"Cleric","past":"a","wish":"b","secret":"c","quest":"d"});
    s = turn(&s, 1, "Osric, gel", vec![("join_party", all)]).await.0.unwrap().state;
    bond(&mut s, "Osric").closeness = 90;
    assert!(answer(&turn(&s, 1, "x", vec![romance("Osric")]).await.1, 0).is_error);
    // Once it is known that somebody is a child, a love story cannot stand.
    s.npcs[0].adult = Some(true);
    s = turn(&s, 1, "x", vec![romance("Osric")]).await.0.unwrap().state;
    let mut child = meet("Osric");
    child.1["adult"] = false.into();
    s = turn(&s, 1, "x", vec![child]).await.0.unwrap().state;
    assert!(!bond(&mut s, "Osric").romance);
}

/// A dead hero of level 3 with two companions: one a friend, one an enemy.
async fn fallen() -> (GameState, String, String) {
    let mut s = party(2).await;
    let (a, b) = (s.party[0].c.name.clone(), s.party[1].c.name.clone());
    gain(&mut s.character, 900);
    s.character.items.push(Thing { kind: ItemKind::Orb, count: 1 });
    (s.character.life, s.character.hp) = (Life::Dead, 0);
    (bond(&mut s, &a).closeness, bond(&mut s, &b).closeness) = (80, -60);
    bond(&mut s, &a).romance = true;
    (s, a, b)
}

#[tokio::test]
async fn somebody_new_starts_a_level_lower_and_as_if_never_met() {
    let (mut s, a, b) = fallen().await;
    s.succeed(stranger("Lyra", Kinship::Stranger), 7).unwrap();
    let c = &s.character;
    assert_eq!((c.name.as_str(), c.level, c.xp, c.life, c.hp), ("Lyra", 2, 300, Life::Awake, c.max_hp));
    assert!(c.items.iter().any(|i| i.kind == ItemKind::Orb), "the party kept the things of the dead");
    let grieving = bond(&mut s, &a).clone();
    assert_eq!((grieving.closeness, grieving.pace, grieving.romance), (0, 100, false));
    assert!(grieving.mood == 0 && grieving.mourns.as_deref() == Some("Ada"), "{grieving:?}");
    let glad = bond(&mut s, &b).clone();
    assert_eq!((glad.closeness, glad.pace, glad.mood, glad.mourns), (0, 100, 50, None));
    assert!(s.npcs.iter().any(|n| n.name == "Ada" && !n.alive));

    let (o, seen) = turn(&s, 7, "x", vec![]).await;
    let Item::User(text) = &seen[0].items[0] else { panic!() };
    assert!(text.contains("Lyra") && text.contains("tutsak") && text.contains("Yasını tuttuğu kişi: Ada"));
    assert!(seen[0].system.contains("- Ada, İnsan Savaşçı: 7. tura kadar"), "{}", seen[0].system);
    let s = o.unwrap().state;
    let (_, seen) = turn(&s, 8, "x", vec![]).await;
    assert!(!asked(&seen[0]).contains("tutsak"), "told once");
}

#[tokio::test]
async fn family_of_the_dead_is_loved_or_hated_faster() {
    let (mut s, a, b) = fallen().await;
    s.succeed(stranger("Lyra", Kinship::Family), 7).unwrap();
    let (near, far) = (bond(&mut s, &a).clone(), bond(&mut s, &b).clone());
    assert_eq!((near.closeness, near.pace, far.closeness, far.pace), (0, 160, 0, 55));
}

#[tokio::test]
async fn the_player_can_go_on_as_a_companion() {
    let (mut s, a, b) = fallen().await;
    let secret = s.party[1].c.class;
    let spot = s.player_view().map.unwrap().people.iter().find(|p| p.name == b).map(|p| (p.x, p.y)).unwrap();
    s.succeed(Heir::Companion { name: b.clone() }, 7).unwrap();
    assert_eq!((&s.character.name, s.character.class, s.character.level), (&b, secret, 2));
    assert!(!s.character.about.past.is_empty() && s.character.items.iter().any(|i| i.kind == ItemKind::Orb));
    assert_eq!(s.party.iter().map(|p| p.c.name.clone()).collect::<Vec<_>>(), [a]);
    let view = s.player_view();
    let map = view.map.unwrap();
    assert_eq!((map.player.x, map.player.y), spot);
    assert!(
        map.people.iter().any(|p| p.name == "Ada" && !p.alive) && !map.people.iter().any(|p| p.name == b)
    );
    assert!(s.facts.iter().any(|f| f.kind == FactKind::Quest && f.open), "their own quest goes on");
    assert!(turn(&s, 7, "x", vec![]).await.0.is_ok());
}

#[tokio::test]
async fn nobody_takes_over_who_should_not() {
    let (s, a, _) = fallen().await;
    let try_it = |s: &GameState, heir| s.clone().succeed(heir, 1);
    assert_eq!(try_it(&s, stranger("ada", Kinship::Stranger)), Err(HeirError::NameTaken));
    assert_eq!(try_it(&s, stranger(&a, Kinship::Stranger)), Err(HeirError::NameTaken));
    assert_eq!(try_it(&s, stranger(" ", Kinship::Stranger)), Err(HeirError::NoName));
    assert_eq!(try_it(&s, Heir::Companion { name: "Kimse".into() }), Err(HeirError::NotFound));
    let mut alone = s.clone();
    alone.party.clear();
    assert_eq!(try_it(&alone, stranger("Lyra", Kinship::Stranger)), Err(HeirError::NobodyLeft));
    let mut alive = s;
    alive.character.life = Life::Awake;
    assert_eq!(try_it(&alive, stranger("Lyra", Kinship::Stranger)), Err(HeirError::Alive));
}

#[tokio::test]
async fn a_companion_remembers_who_helped_with_their_quest() {
    let mut s = party(1).await;
    let name = s.party[0].c.name.clone();
    s.facts.push(Fact {
        id: 1,
        turn: 1,
        kind: FactKind::Quest,
        text: format!("{name}: Mührü bul"),
        open: true,
    });
    let done = ("settle", json!({"id":1,"achieved":true}));
    let mut s = turn(&s, 5, "x", vec![done]).await.0.unwrap().state;
    assert_eq!(bond(&mut s, &name).closeness, 20);
}

#[tokio::test]
async fn grief_passes_and_old_adventures_open() {
    let mut s = party(1).await;
    let name = s.party[0].c.name.clone();
    (bond(&mut s, &name).mood, bond(&mut s, &name).mourns) = (43, Some("Ada".into()));
    let mut s = turn(&s, 1, "x", vec![]).await.0.unwrap().state;
    assert!(bond(&mut s, &name).mourns.is_some());
    let mut s = turn(&s, 1, "x", vec![]).await.0.unwrap().state;
    assert_eq!((bond(&mut s, &name).mood, bond(&mut s, &name).mourns.clone()), (45, None));

    let mut v = serde_json::to_value(&s).unwrap();
    for k in ["fallen", "opening"] {
        v.as_object_mut().unwrap().remove(k);
    }
    for k in ["bond", "adult"] {
        v["npcs"][0].as_object_mut().unwrap().remove(k);
    }
    let old: GameState = serde_json::from_value(v).unwrap();
    assert_eq!(old.npcs[0].bond, Bond::default());
}
