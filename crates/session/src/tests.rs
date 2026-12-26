//! Tests of the private pieces: tools and prompt.
use serde_json::{Value, json};
use zar_ai::{Item, ToolCall};
use zar_rules::{Character, Dice, ItemKind, Life};

use crate::{
    Fact, FactKind, GameEvent, GameState, Lang, PastTurn,
    prompt::{self, build},
    tools::{apply, specs},
};

fn state() -> GameState {
    GameState::new(Lang::Tr, "Sisli bir liman", Character::starter("Ada"))
}
fn run(s: &mut GameState, name: &str, input: Value) -> Result<(String, Option<GameEvent>), String> {
    let call = ToolCall { id: "1".into(), name: name.into(), input: Ok(input) };
    apply(s, &call, &mut Dice::from_seed(1), 7)
}
/// The call must fail and leave the state alone.
fn refused(s: &GameState, name: &str, input: Value) -> String {
    let mut after = s.clone();
    let e = run(&mut after, name, input.clone()).expect_err(&format!("{name} {input}"));
    assert_eq!(&after, s);
    e
}
fn check(dc: i64) -> Value {
    json!({"reason":"kapı","ability":"wis","skill":"perception","dc":dc,"mode":"normal"})
}
fn npc(name: &str, alive: bool) -> Value {
    json!({"name":name,"place":"Liman","attitude":"dostça","note":"","alive":alive})
}

#[test]
fn check_rolls_and_reports() {
    let mut s = state();
    let (text, event) = run(&mut s, "ability_check", check(12)).unwrap();
    let Some(GameEvent::Check { reason, result, .. }) = event else { panic!() };
    assert_eq!(reason, "kapı");
    assert_eq!(result.modifier, 3);
    assert!(text.contains(&result.total.to_string()));
    assert!(text.contains(if result.success { "SUCCESS" } else { "FAILURE" }));
}

#[test]
fn check_without_skill() {
    let input = json!({"reason":"it","ability":"str","dc":10,"mode":"advantage"});
    let (_, event) = run(&mut state(), "ability_check", input).unwrap();
    let Some(GameEvent::Check { result, .. }) = event else { panic!() };
    assert_eq!(result.rolls.len(), 2);
}

#[test]
fn bad_checks_refused() {
    let s = state();
    refused(&s, "ability_check", check(4));
    refused(&s, "ability_check", check(31));
    refused(&s, "ability_check", check(-1));
    refused(&s, "ability_check", json!({"reason":"x","ability":"luck","dc":10,"mode":"normal"}));
    let mut asleep = state();
    asleep.character.life = Life::Stable;
    refused(&asleep, "ability_check", check(10));
}

#[test]
fn ai_cannot_supply_a_roll() {
    let mut input = check(12);
    input["roll"] = 20.into();
    refused(&state(), "ability_check", input);
    refused(&state(), "damage", json!({"reason":"x","count":1,"sides":4,"total":1}));
}

#[test]
fn damage_message_reports_new_hp() {
    let mut s = state();
    let (text, event) = run(&mut s, "damage", json!({"reason":"tuzak","count":2,"sides":4})).unwrap();
    let Some(GameEvent::Damage { rolls, total, .. }) = event else { panic!() };
    assert_eq!(rolls.len(), 2);
    assert_eq!(total, rolls.iter().sum::<u32>() as i32);
    assert_eq!(s.character.hp, 12 - total);
    assert!(text.contains(&format!("{}/12", s.character.hp)));
}

#[test]
fn heal_restores_hp() {
    let mut s = state();
    s.character.hp = 1;
    let (_, event) = run(&mut s, "heal", json!({"reason":"iksir","count":1,"sides":4})).unwrap();
    let Some(GameEvent::Heal { total, .. }) = event else { panic!() };
    assert_eq!(s.character.hp, 1 + total);
}

#[test]
fn dice_outside_limits_refused() {
    let s = state();
    for tool in ["damage", "heal"] {
        for (count, sides) in [(0, 6), (5, 4), (1, 7), (1, 20), (1, 12), (2, 6), (-1, 6)] {
            refused(&s, tool, json!({"reason":"x","count":count,"sides":sides}));
        }
        run(&mut state(), tool, json!({"reason":"x","count":1,"sides":10})).unwrap();
    }
    let mut higher = state();
    higher.character.level = 5;
    run(&mut higher, "damage", json!({"reason":"x","count":4,"sides":12})).unwrap();
}

#[test]
fn dead_character_cannot_heal() {
    let mut s = state();
    (s.character.hp, s.character.life) = (0, Life::Dead);
    refused(&s, "heal", json!({"reason":"x","count":1,"sides":4}));
}

#[test]
fn npcs_are_added_then_updated() {
    let mut s = state();
    let (_, e) = run(&mut s, "upsert_npc", npc("Işıl", true)).unwrap();
    assert_eq!(e, Some(GameEvent::NpcChanged { name: "Işıl".into() }));
    let mut update = npc("  ışıl ", true);
    update["place"] = "Fener".into();
    run(&mut s, "upsert_npc", update).unwrap();
    assert_eq!(s.npcs.len(), 1);
    assert_eq!((s.npcs[0].name.as_str(), s.npcs[0].place.as_str()), ("Işıl", "Fener"));
}

#[test]
fn dead_npcs_stay_dead() {
    let mut s = state();
    run(&mut s, "upsert_npc", npc("Rıza", false)).unwrap();
    refused(&s, "upsert_npc", npc("rıza", true));
    run(&mut s, "upsert_npc", npc("Rıza", false)).unwrap();
}

#[test]
fn blank_texts_refused() {
    let s = state();
    refused(&s, "upsert_npc", npc("  ", true));
    refused(&s, "set_scene", json!({"title":" ","description":"x"}));
    refused(&s, "record_secret", json!({"text":""}));
    refused(&s, "no_such_tool", json!({}));
}

#[test]
fn scene_changes() {
    let mut s = state();
    let (_, e) = run(&mut s, "set_scene", json!({"title":"Fener","description":"Rüzgârlı"})).unwrap();
    assert_eq!(e, Some(GameEvent::SceneChanged { title: "Fener".into() }));
    assert_eq!(s.scene.description, "Rüzgârlı");
}

#[test]
fn secrets_are_silent_until_revealed() {
    let mut s = state();
    let (text, e) = run(&mut s, "record_secret", json!({"text":"Kaptan hain"})).unwrap();
    assert_eq!(e, None);
    assert!(text.contains('1'));
    let hidden = serde_json::to_string(&s.player_view()).unwrap();
    assert!(!hidden.contains("Kaptan"));
    refused(&s, "reveal_secret", json!({"id":9}));
    let (_, e) = run(&mut s, "reveal_secret", json!({"id":1})).unwrap();
    assert_eq!(e, Some(GameEvent::SecretRevealed { text: "Kaptan hain".into() }));
    assert_eq!(s.player_view().revealed, ["Kaptan hain"]);
    refused(&s, "reveal_secret", json!({"id":1}));
}

#[test]
fn every_tool_has_a_closed_schema() {
    let names: Vec<_> = specs().iter().map(|t| t.name.clone()).collect();
    let records =
        ["ability_check", "damage", "heal", "upsert_npc", "set_scene", "record_secret", "reveal_secret"];
    let things = ["give_item", "give_story_item", "take_item", "remember", "settle"];
    let map = ["draw_map", "paint_map", "place_on_map", "remove_from_map"];
    assert_eq!(names, [&records[..], &things, &map].concat());
    for t in specs() {
        assert_eq!(t.input_schema["additionalProperties"], false, "{}", t.name);
    }
}

#[test]
fn sends_last_ten_turns() {
    let history: Vec<PastTurn> =
        (0..15).map(|i| PastTurn { player: format!("p{i}"), narration: format!("n{i}") }).collect();
    let r = build(&state(), &history, "şimdi", None);
    assert_eq!(r.items.len(), 21);
    assert_eq!(r.items[0], Item::User("p5".into()));
    assert_eq!(r.items[1], Item::AssistantText("n5".into()));
    assert_eq!(r.items[20], Item::User("şimdi".into()));
    assert!(!r.system.contains("şimdi"));
}

#[test]
fn prompt_marks_secrets_npcs_and_language() {
    let mut s = state();
    run(&mut s, "record_secret", json!({"text":"Kaptan hain"})).unwrap();
    run(&mut s, "record_secret", json!({"text":"Hazine sahte"})).unwrap();
    run(&mut s, "reveal_secret", json!({"id":2})).unwrap();
    run(&mut s, "upsert_npc", npc("Rıza", false)).unwrap();
    let r = build(&s, &[], "x", Some("NOTE-1"));
    let secret_part = r.system.split(prompt::SECRETS).nth(1).unwrap();
    assert!(secret_part.contains("1: Kaptan hain"));
    assert!(!secret_part.contains("Hazine"));
    assert!(r.system.contains("Hazine sahte"));
    assert!(r.system.contains("Rıza (DEAD)"));
    assert!(r.system.contains("Sisli bir liman"));
    assert!(r.system.contains("NOTE-1"));
    assert!(r.system.contains("Respond in Turkish"));
    s.lang = Lang::En;
    assert!(build(&s, &[], "x", None).system.contains("Respond in English"));
}

fn count(s: &GameState, kind: ItemKind) -> u32 {
    s.character.items.iter().filter(|i| i.kind == kind).map(|i| i.count).sum()
}

#[test]
fn rules_items_are_added_and_taken() {
    let mut s = state();
    let (_, e) = run(&mut s, "give_item", json!({"item":"gold","count":6})).unwrap();
    assert_eq!(e, Some(GameEvent::ItemGained { item: "gold".into(), count: 6 }));
    assert_eq!(count(&s, ItemKind::Gold), 10);
    assert_eq!(s.character.items.len(), 6, "the same pile grows");
    refused(&s, "take_item", json!({"item":"gold","count":11}));
    run(&mut s, "take_item", json!({"item":"Gold","count":10})).unwrap();
    assert!(s.character.items.iter().all(|i| i.kind != ItemKind::Gold));
    refused(&s, "take_item", json!({"item":"gold","count":1}));
    run(&mut s, "give_item", json!({"item":"gold","count":1})).unwrap();
    assert_eq!(count(&s, ItemKind::Gold), 1);
}

#[test]
fn item_amounts_and_names_are_limited() {
    let s = state();
    for (item, n) in [("gold", 51), ("gold", 0), ("javelin", 21), ("vorpal_sword", 1)] {
        refused(&s, "give_item", json!({"item":item,"count":n}));
    }
    run(&mut state(), "give_item", json!({"item":"gold","count":50})).unwrap();
    run(&mut state(), "give_item", json!({"item":"javelin","count":20})).unwrap();
}

#[test]
fn story_items_have_a_name_and_no_rules() {
    let mut s = state();
    let key = json!({"name":"Paslı Anahtar","note":"Üstünde tilki kabartması var"});
    run(&mut s, "give_story_item", key.clone()).unwrap();
    assert_eq!(s.character.story_items[0].note, "Üstünde tilki kabartması var");
    refused(&s, "give_story_item", key);
    refused(&s, "give_story_item", json!({"name":" ","note":""}));
    refused(&s, "give_story_item", json!({"name":"Gold","note":""}));
    refused(&s, "take_item", json!({"item":"paslı anahtar","count":2}));
    let (_, e) = run(&mut s, "take_item", json!({"item":"PASLI ANAHTAR","count":1})).unwrap();
    assert_eq!(e, Some(GameEvent::ItemLost { item: "Paslı Anahtar".into(), count: 1 }));
    assert!(s.character.story_items.is_empty());
}

#[test]
fn records_keep_their_turn_and_can_be_settled() {
    let mut s = state();
    run(&mut s, "remember", json!({"kind":"promise","text":"Rıza'ya borcunu ödeyecek"})).unwrap();
    run(&mut s, "remember", json!({"kind":"clue","text":"Depo kilitli"})).unwrap();
    let first =
        Fact {
            id: 1, turn: 7, kind: FactKind::Promise, text: "Rıza'ya borcunu ödeyecek".into(), open: true
        };
    assert_eq!(s.facts[0], first);
    assert_eq!(s.facts[1].id, 2);
    refused(&s, "remember", json!({"kind":"rumour","text":"x"}));
    refused(&s, "remember", json!({"kind":"clue","text":" "}));
    run(&mut s, "settle", json!({"id":1})).unwrap();
    assert!(!s.facts[0].open);
    refused(&s, "settle", json!({"id":1}));
    refused(&s, "settle", json!({"id":9}));
}

#[test]
fn saves_from_the_first_plan_open() {
    let mut old = serde_json::to_value(state()).unwrap();
    for field in ["facts", "chapters", "summarized"] {
        old.as_object_mut().unwrap().remove(field).expect(field);
    }
    old["character"].as_object_mut().unwrap().remove("story_items").unwrap();
    assert_eq!(serde_json::from_value::<GameState>(old).unwrap(), state());
}
