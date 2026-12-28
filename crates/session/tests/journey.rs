//! Places that are remembered, words before a roll, and what play brings in.
use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{Value, json};
use zar_ai::*;
use zar_rules::{Character, Class, Dice, ItemIcon, RollMode, Slot, Species, StoryItem, Worn, take_off};
use zar_session::*;

type Call = (&'static str, Value);

/// Decides once with these calls, then narrates.
struct Dm {
    calls: Vec<Call>,
    seen: Mutex<Vec<Request>>,
}
#[async_trait]
impl Model for Dm {
    async fn reply(&self, r: &Request, _: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        self.seen.lock().unwrap().push(r.clone());
        let calls = if r.tools.is_empty() { &[][..] } else { &self.calls[..] };
        let stop = if calls.is_empty() { Stop::End } else { Stop::ToolUse };
        let call = |(i, (n, v)): (usize, &Call)| ToolCall {
            id: i.to_string(),
            name: (*n).into(),
            input: Ok(v.clone()),
        };
        let tool_calls = calls.iter().enumerate().map(call).collect();
        let message = AssistantMessage { text: "Tamam.".into(), tool_calls, raw: json!([]) };
        Ok(Reply {
            message,
            stop,
            usage: Some(Usage { input_tokens: 10, output_tokens: 1, cached_tokens: 0 }),
        })
    }
}
struct Played {
    state: GameState,
    events: Vec<GameEvent>,
    live: Vec<LiveEvent>,
    seen: Vec<String>,
}
async fn play(s: &GameState, turn: usize, seed: u64, mut calls: Vec<Call>) -> Played {
    for c in calls.iter_mut().filter(|c| c.0 != "resolve" && c.1.get("when").is_none()) {
        c.1["when"] = "always".into();
    }
    if !calls.iter().any(|c| c.0 == "resolve") {
        calls.push(resolve(json!({})));
    }
    let history = vec![PastTurn { player: "x".into(), narration: "y".into() }; turn - 1];
    let model = Dm { calls, seen: Mutex::default() };
    let live = Mutex::new(vec![]);
    let o = run_turn(s, &history, "x", seed, &model, &|e| live.lock().unwrap().push(e)).await.unwrap();
    let seen: Vec<String> =
        model.seen.into_inner().unwrap().iter().map(|r| format!("{}\n{:?}", r.system, r.items)).collect();
    assert_eq!(seen.len(), 2, "nothing here may cost another request");
    Played { state: o.state, events: o.events, live: live.into_inner().unwrap(), seen }
}
fn resolve(change: Value) -> Call {
    let mut r = json!({"attempt":"x","uses_items":false,"relies_on_past":false,"present":[],"items":[],"people":[],"outcome":"olur"});
    r.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
    ("resolve", r)
}
fn check(skill: &str) -> Call {
    resolve(
        json!({"check":{"lead":"Nefesini tutup kapıya yaslanıyorsun.","reason":"kapı","ability":"dex","skill":skill,
        "difficulty":"normal","mode":"normal","success":"iyi","failure":"kötü"}}),
    )
}
fn scene(title: &str) -> Call {
    ("set_scene", json!({"title":title,"description":"","way":"Taş basamakları iniyorsun.","with":[]}))
}
fn draw(name: &str, ground: &str, people: Value) -> Call {
    (
        "draw_map",
        json!({"name":name,"width":6,"height":5,"ground":ground,"areas":[],"player":{"x":1,"y":1},"people":people}),
    )
}
fn hero() -> GameState {
    GameState::new(Lang::En, "Liman", Character::starter("Ada"))
}
fn npc(name: &str, place: &str) -> Npc {
    Npc {
        name: name.into(),
        place: place.into(),
        attitude: "".into(),
        note: "".into(),
        alive: true,
        adult: None,
        bond: Bond::default(),
    }
}
fn ground(s: &GameState) -> &'static str {
    s.player_view().map.unwrap().cells[0].unwrap().ground.name()
}
fn names(s: &GameState) -> Vec<String> {
    s.player_view().map.unwrap().people.into_iter().map(|p| p.name).collect()
}
/// At the harbour with Garric, then alone in the cellar.
async fn in_the_cellar() -> GameState {
    let mut s = hero();
    s.npcs = vec![npc("Garric", "Liman"), npc("Mirena", "Ev")];
    let people = json!([{"name":"Garric","x":3,"y":3}]);
    let s = play(&s, 1, 1, vec![scene("Liman"), draw("Rıhtım", "sand", people)]).await.state;
    play(&s, 2, 1, vec![scene("Kiler"), draw("Kiler", "stone_floor", json!([]))]).await.state
}
fn xp(events: &[GameEvent]) -> u32 {
    events.iter().map(|e| if let GameEvent::Experience { amount } = e { *amount } else { 0 }).sum()
}

#[tokio::test]
async fn a_known_place_has_its_old_map() {
    let s = in_the_cellar().await;
    assert_eq!(ground(&s), "stone_floor");
    let back = play(&s, 3, 1, vec![scene("LİMAN")]).await;
    assert_eq!((ground(&back.state), names(&back.state)), ("sand", vec!["Garric".to_owned()]));
    assert!(back.events.iter().any(|e| matches!(e, GameEvent::SceneChanged { back: true, .. })));
    let again = play(&back.state, 4, 1, vec![scene("Kiler")]).await;
    assert_eq!(ground(&again.state), "stone_floor");
}

/// Drawn all the same, before or after the change of place, the old map stays.
#[tokio::test]
async fn a_known_place_is_not_drawn_anew() {
    let s = in_the_cellar().await;
    let anew = || draw("Rıhtım", "snow", json!([]));
    for calls in [vec![scene("Liman"), anew()], vec![anew(), scene("Liman")]] {
        let back = play(&s, 3, 1, calls).await.state;
        assert_eq!(ground(&back), "sand");
        assert_eq!(ground(&play(&back, 4, 1, vec![scene("Kiler")]).await.state), "stone_floor");
    }
}

#[tokio::test]
async fn a_new_map_drawn_before_the_scene_belongs_to_the_scene() {
    let s = in_the_cellar().await;
    let woods = play(&s, 3, 1, vec![draw("Orman", "grass", json!([])), scene("Orman")]).await.state;
    assert_eq!(ground(&woods), "grass");
    let cellar = play(&woods, 4, 1, vec![scene("Kiler")]).await.state;
    assert_eq!(ground(&cellar), "stone_floor");
    assert_eq!(ground(&play(&cellar, 5, 1, vec![scene("Orman")]).await.state), "grass");
}

#[tokio::test]
async fn whoever_left_is_gone_and_companions_come_along() {
    let mut s = in_the_cellar().await;
    s.npcs[0].place = "Ev".into();
    s.npcs[1].place = "Kiler".into();
    let mut there = scene("Liman");
    there.1["with"] = json!(["Mirena"]);
    let with_her = resolve(json!({"people":["Mirena"],"present":["Mirena"]}));
    let back = play(&s, 3, 1, vec![there, with_her]).await.state;
    assert_eq!(names(&back), ["Mirena"]);
    assert_eq!(back.npcs[1].place, "Liman");
}

#[tokio::test]
async fn the_dm_hears_which_places_have_a_map() {
    let s = in_the_cellar().await;
    let p = play(&s, 3, 1, vec![]).await;
    assert!(p.seen[0].contains("Places that have a map: Liman, Kiler"), "{}", p.seen[0]);
}

#[tokio::test]
async fn staying_put_is_no_change_of_place() {
    let s = in_the_cellar().await;
    let p = play(&s, 3, 1, vec![scene("Kiler")]).await;
    assert!(!p.events.iter().any(|e| matches!(e, GameEvent::SceneChanged { .. })));
}

#[tokio::test]
async fn the_way_there_is_shown_and_not_told_twice() {
    let p = play(&hero(), 1, 1, vec![scene("Kuyu")]).await;
    let GameEvent::SceneChanged { title, way, back } = &p.events[0] else { panic!("{:?}", p.events) };
    assert_eq!((title.as_str(), way.as_str(), *back), ("Kuyu", "Taş basamakları iniyorsun.", false));
    assert!(p.seen[1].contains("has already read") && p.seen[1].contains("Taş basamakları"));
}

#[tokio::test]
async fn a_sentence_comes_before_the_die() {
    let p = play(&hero(), 1, 1, vec![check("perception")]).await;
    let GameEvent::Check { lead, .. } = &p.events[0] else { panic!("{:?}", p.events) };
    assert_eq!(lead, "Nefesini tutup kapıya yaslanıyorsun.");
    assert!(p.seen[1].contains("has already read") && p.seen[1].contains("Nefesini tutup"));
}

/// The new state is there before the story is told.
#[tokio::test]
async fn the_table_changes_before_the_telling() {
    let mut s = hero();
    s.usage.input_tokens = 100;
    let p = play(&s, 1, 1, vec![scene("Kuyu")]).await;
    let LiveEvent::View(view) = p.live.last().unwrap() else { panic!("{:?}", p.live) };
    assert_eq!(view.scene.title, "Kuyu");
    assert_eq!(view.usage.input_tokens, 110);
}

fn with_quest() -> GameState {
    let mut s = hero();
    s.scene.title = "Liman".into();
    let text = "Kayıp gemiyi bul".to_owned();
    s.facts.push(Fact { id: 1, turn: 1, kind: FactKind::Quest, text, open: true });
    s
}

#[tokio::test]
async fn a_finished_quest_is_rewarded() {
    let p = play(&with_quest(), 5, 1, vec![("settle", json!({"id":1,"achieved":true}))]).await;
    let done = GameEvent::Settled { kind: FactKind::Quest, text: "Kayıp gemiyi bul".into() };
    assert_eq!(p.events, [done, GameEvent::Experience { amount: 105 }]);
    assert_eq!(p.state.character.xp, 105);
    assert_eq!(p.state.player_view().progress.part, 35);
    assert!(p.seen[1].contains("Kayıp gemiyi bul"));
}

#[tokio::test]
async fn a_lost_or_instant_quest_brings_nothing() {
    let lost = play(&with_quest(), 5, 1, vec![("settle", json!({"id":1,"achieved":false}))]).await;
    assert!(lost.events.is_empty() && !lost.state.facts[0].open);
    let instant = play(&with_quest(), 1, 1, vec![("settle", json!({"id":1,"achieved":true}))]).await;
    assert!(instant.events.is_empty());
}

#[tokio::test]
async fn successes_and_new_places_bring_a_little() {
    let seed = |high| (0..).find(|s| (Dice::from_seed(*s).roll(20) >= 12) == high).unwrap();
    let mut s = hero();
    s.scene.title = "Liman".into();
    assert_eq!(xp(&play(&s, 2, seed(true), vec![check("perception")]).await.events), 9);
    let low = (0..).find(|s| Dice::from_seed(*s).roll(20) < 5).unwrap();
    assert_eq!(xp(&play(&s, 2, low, vec![check("perception")]).await.events), 0);
    assert_eq!(xp(&play(&s, 2, 1, vec![scene("Kuyu")]).await.events), 15);
    assert_eq!(xp(&play(&hero(), 1, 1, vec![scene("Kuyu")]).await.events), 0, "the beginning is no feat");
}

#[tokio::test]
async fn a_level_is_an_event() {
    let mut s = with_quest();
    s.character.xp = 290;
    let p = play(&s, 5, 1, vec![("settle", json!({"id":1,"achieved":true}))]).await;
    assert_eq!(p.events.last(), Some(&GameEvent::LevelUp { level: 2, max_hp: 20 }));
    assert_eq!(p.state.character.level, 2);
}

#[tokio::test]
async fn chain_mail_hinders_sneaking() {
    let mut s = hero();
    for worn in [true, false] {
        let p = play(&s, 1, 1, vec![check("stealth")]).await;
        let GameEvent::Check { request, .. } = &p.events[0] else { panic!() };
        assert_eq!(request.mode == RollMode::Disadvantage, worn);
        take_off(&mut s.character, Slot::Body);
    }
}

#[tokio::test]
async fn a_weapon_that_is_used_is_in_hand_afterwards() {
    let uses = |item: &str| resolve(json!({"uses_items":true,"items":[item]}));
    let p = play(&hero(), 1, 1, vec![uses("flail")]).await;
    assert!(p.state.character.worn.contains(&Worn { slot: Slot::MainHand, item: "flail".into() }));
    let sell = vec![("take_item", json!({"item":"greatsword","count":1})), uses("greatsword")];
    let sold = play(&hero(), 1, 1, sell).await;
    assert!(!sold.state.character.worn.iter().any(|w| w.slot == Slot::MainHand));
}

#[test]
fn the_player_dresses_the_character() {
    let mut s = hero();
    s.character.story_items.push(StoryItem { name: "Yüzük".into(), note: "".into(), icon: ItemIcon::Ring });
    s.wear("Yüzük", true).unwrap();
    s.wear("chain_mail", false).unwrap();
    assert_eq!(s.character.ac, 11);
    assert!(s.character.worn.contains(&Worn { slot: Slot::Ring, item: "Yüzük".into() }));
    s.wear("Taç", true).unwrap_err();
}

/// The model is told what is in hand, so that the story fits the picture.
#[tokio::test]
async fn the_bag_says_what_is_worn() {
    let p = play(&hero(), 1, 1, vec![]).await;
    assert!(p.seen[0].contains("Worn or in hand: chain_mail, greatsword"), "{}", p.seen[0]);
}

/// Seen in play: everyone was brought along and then sent "away" from the old place.
#[tokio::test]
async fn leaving_the_old_place_takes_nobody_off_the_new_map() {
    let mut s = in_the_cellar().await;
    s.npcs[1].place = "Kiler".into();
    let mut there = scene("Liman");
    there.1["with"] = json!(["Mirena"]);
    let away = resolve(json!({"people":["Mirena"],"present":["Mirena"],
        "moves":[{"who":"Mirena","to":"away","when":"always"}]}));
    let back = play(&s, 3, 1, vec![there, away]).await.state;
    assert!(names(&back).contains(&"Mirena".to_owned()), "{:?}", names(&back));
}

#[tokio::test]
async fn whoever_takes_part_stands_on_the_map() {
    let mut s = in_the_cellar().await;
    s.npcs[1].place = "Kiler".into();
    let talks = |moves: Value| resolve(json!({"people":["Mirena"],"present":["Mirena"],"moves":moves}));
    assert_eq!(names(&play(&s, 3, 1, vec![talks(json!([]))]).await.state), ["Mirena"]);
    let leaves = talks(json!([{"who":"Mirena","to":"away","when":"always"}]));
    assert!(names(&play(&s, 3, 1, vec![leaves]).await.state).is_empty());
}

#[tokio::test]
async fn the_dm_knows_the_birth_and_magic_of_the_character() {
    let elf = GameState::new(Lang::En, "Liman", Character::create("Ada", Species::Elf, Class::Wizard));
    let p = play(&elf, 1, 1, vec![]).await;
    for seen in &p.seen {
        assert!(seen.contains("Ada, Elf Wizard"));
        assert!(seen.contains("sees in the dark") && seen.contains("Mage Hand"));
    }
    let p = play(&hero(), 1, 1, vec![]).await;
    assert!(!p.seen[0].contains("Magic:"));
}
