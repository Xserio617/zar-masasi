//! Tests of the private pieces: tools and prompt.
use serde_json::{Value, json};
use zar_ai::ToolCall;
use zar_rules::{Character, Dice, ItemIcon, ItemKind, Life};

use crate::{Fact, FactKind, GameEvent, GameState, Lang, specs::all as specs, tools::apply};

fn state() -> GameState {
    GameState::new(Lang::En, "Sisli bir liman", Character::starter("Ada"))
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
fn npc(name: &str, alive: bool) -> Value {
    json!({"name":name,"place":"Liman","attitude":"dostça","note":"","alive":alive})
}

#[test]
fn ai_cannot_supply_a_roll() {
    refused(&state(), "damage", json!({"reason":"x","count":1,"sides":4,"total":1}));
}

#[test]
fn damage_message_reports_new_hp() {
    let mut s = state();
    let (text, event) = run(&mut s, "damage", json!({"reason":"tuzak","count":1,"sides":4})).unwrap();
    let Some(GameEvent::Damage { rolls, total, .. }) = event else { panic!() };
    assert_eq!(rolls.len(), 1);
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
    for (tool, most) in [("damage", 4), ("heal", 10)] {
        for (count, sides) in [(0, 6), (5, 4), (1, 7), (1, 20), (1, 12), (2, 6), (-1, 6)] {
            refused(&s, tool, json!({"reason":"x","count":count,"sides":sides}));
        }
        run(&mut state(), tool, json!({"reason":"x","count":1,"sides":most})).unwrap();
    }
}

/// One mishap may hurt, but not nearly kill.
#[test]
fn a_mishap_costs_at_most_a_third_of_the_hit_points() {
    refused(&state(), "damage", json!({"reason":"x","count":1,"sides":6}));
    let mut weak = state();
    weak.character.max_hp = 7;
    run(&mut weak, "damage", json!({"reason":"x","count":1,"sides":4})).unwrap();
    let mut higher = state();
    (higher.character.level, higher.character.hp, higher.character.max_hp) = (5, 49, 49);
    refused(&higher, "damage", json!({"reason":"x","count":3,"sides":6}));
    run(&mut higher, "damage", json!({"reason":"x","count":2,"sides":8})).unwrap();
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
    assert_eq!(e, Some(GameEvent::SceneChanged { title: "Fener".into(), way: String::new(), back: false }));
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
    let names: Vec<_> = specs(Lang::En).iter().map(|t| t.name.clone()).collect();
    let records = [
        "damage",
        "heal",
        "start_fight",
        "rest",
        "upsert_npc",
        "feel",
        "romance",
        "join_party",
        "leave_party",
        "tell_story",
        "set_scene",
        "record_secret",
        "reveal_secret",
    ];
    let things = ["give_item", "give_story_item", "take_item", "remember", "settle"];
    let map = ["draw_map", "paint_map"];
    assert_eq!(names, [&["read"][..], &records, &things, &map, &["resolve"]].concat());
    for t in specs(Lang::En) {
        assert_eq!(t.input_schema["additionalProperties"], false, "{}", t.name);
        let timed = t.input_schema["required"].as_array().unwrap().contains(&json!("when"));
        assert_eq!(timed, !["read", "resolve"].contains(&t.name.as_str()), "{}", t.name);
    }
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
fn story_items_get_one_of_the_drawn_icons() {
    let mut s = state();
    run(&mut s, "give_story_item", json!({"name":"Mektup","note":"","icon":"letter"})).unwrap();
    // The icon is only a picture, so a wrong one must not cost the turn.
    run(&mut s, "give_story_item", json!({"name":"Taç","note":"","icon":"crown_of_doom"})).unwrap();
    run(&mut s, "give_story_item", json!({"name":"Bez","note":""})).unwrap();
    let icons: Vec<_> = s.character.story_items.iter().map(|i| i.icon).collect();
    assert_eq!(icons, [ItemIcon::Letter, ItemIcon::Bundle, ItemIcon::Bundle]);
    assert_eq!(serde_json::to_value(&s.character.story_items[0]).unwrap()["icon"], "letter");
    let spec = specs(Lang::En).into_iter().find(|t| t.name == "give_story_item").unwrap();
    assert_eq!(
        spec.input_schema["properties"]["icon"]["enum"].as_array().unwrap().len(),
        ItemIcon::ALL.len()
    );
}

#[test]
fn story_items_saved_without_an_icon_open() {
    let mut s = state();
    run(&mut s, "give_story_item", json!({"name":"Mektup","note":"","icon":"bundle"})).unwrap();
    let mut old = serde_json::to_value(&s).unwrap();
    old["character"]["story_items"][0].as_object_mut().unwrap().remove("icon").unwrap();
    assert_eq!(serde_json::from_value::<GameState>(old).unwrap(), s);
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
    for field in ["facts", "chapters", "summarized", "places"] {
        old.as_object_mut().unwrap().remove(field).expect(field);
    }
    old["character"].as_object_mut().unwrap().remove("story_items").unwrap();
    assert_eq!(serde_json::from_value::<GameState>(old).unwrap(), state());
}

#[test]
fn the_player_can_correct_the_journal() {
    use crate::{Chapter, EditError, JournalEdit};
    let mut s = state();
    run(&mut s, "remember", json!({"kind":"clue","text":"Depo boş"})).unwrap();
    s.chapters =
        vec![Chapter { last_turn: 30, text: "Bir".into() }, Chapter { last_turn: 60, text: "İki".into() }];
    s.summarized = 60;
    run(&mut s, "record_secret", json!({"text":"Kaptan hain"})).unwrap();
    let v = s.player_view();
    assert_eq!((v.facts, v.chapters), (s.facts.clone(), s.chapters.clone()));

    let mut edit = |json: Value| s.edit_journal(serde_json::from_value::<JournalEdit>(json).unwrap());
    edit(json!({"target":"fact","id":1,"text":" Depo dolu "})).unwrap();
    edit(json!({"target":"chapter","last_turn":30,"text":"Düzeltildi"})).unwrap();
    edit(json!({"target":"chapter","last_turn":60,"text":null})).unwrap();
    assert_eq!(edit(json!({"target":"fact","id":1,"text":" "})), Err(EditError::Empty));
    assert_eq!(edit(json!({"target":"fact","id":1,"text":"ı".repeat(4001)})), Err(EditError::TooLong));
    assert_eq!(edit(json!({"target":"fact","id":9,"text":null})), Err(EditError::NotFound));
    assert_eq!(edit(json!({"target":"chapter","last_turn":31,"text":"x"})), Err(EditError::NotFound));
    assert_eq!(s.facts[0].text, "Depo dolu");
    assert_eq!(s.chapters, [Chapter { last_turn: 30, text: "Düzeltildi".into() }]);
    assert_eq!(s.summarized, 60);
    s.edit_journal(JournalEdit::Fact { id: 1, text: None }).unwrap();
    assert!(s.facts.is_empty());
}
