use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{Value, json};
use zar_ai::*;
use zar_rules::{Character, Life};
use zar_session::*;

/// Answers from a script of tool calls, then narrates. Keeps what it was sent.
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
        let stop = if calls.is_empty() { Stop::End } else { Stop::ToolUse };
        let tool_calls = calls
            .into_iter()
            .enumerate()
            .map(|(i, (n, v))| ToolCall { id: i.to_string(), name: n.into(), input: Ok(v) })
            .collect();
        let message = AssistantMessage { text: "Tamam.".into(), tool_calls, raw: json!([]) };
        Ok(Reply { message, stop, usage: None })
    }
}
fn resolve() -> Vec<(&'static str, Value)> {
    let input = json!({"attempt": "x", "uses_items": false,"relies_on_past":false,"present":[], "items": [], "people": [], "outcome": "olur"});
    vec![("resolve", input)]
}
fn results(r: &Request) -> &[ToolResult] {
    let Some(Item::ToolResults(results)) = r.items.last() else { panic!() };
    results
}

/// The new state and, for every call, whether it was refused.
async fn dm(s: &GameState, mut calls: Vec<(&'static str, Value)>) -> (GameState, Vec<bool>) {
    calls.iter_mut().for_each(|c| c.1["when"] = "always".into());
    let script = vec![vec![("read", json!({"topic": "map"}))], calls, resolve()];
    let model = Dm { script: Mutex::new(script), seen: Mutex::default() };
    let state = run_turn(s, &[], "x", 1, &model, &|_| {}).await.unwrap().state;
    let seen = model.seen.into_inner().unwrap();
    (state, results(&seen[2]).iter().map(|r| r.is_error).collect())
}
/// Everything the model learns when it reads these topics.
async fn reads(s: &GameState, topics: &[&str]) -> String {
    let calls = topics.iter().map(|t| ("read", json!({"topic": t}))).collect();
    let model = Dm { script: Mutex::new(vec![calls, resolve()]), seen: Mutex::default() };
    run_turn(s, &[], "x", 1, &model, &|_| {}).await.unwrap();
    let seen = model.seen.into_inner().unwrap();
    results(&seen[1]).iter().map(|r| r.content.as_str()).collect::<Vec<_>>().join("\n")
}

fn area(texture: &str, x: i32, y: i32, width: i32, height: i32) -> Value {
    json!({"texture": texture, "x": x, "y": y, "width": width, "height": height})
}
/// 9 by 5 grass, split at x = 4 by a wall with a door at (4, 2). Ada stands
/// at (1, 2), Reis behind the wall at (7, 2) next to a chest.
fn house(door: &str) -> Value {
    json!({"name": "Ev", "width": 9, "height": 5, "ground": "grass",
        "areas": [area("parquet", 5, 0, 4, 5), area("castle_wall", 4, 0, 1, 5), area(door, 4, 2, 1, 1),
                  area("chest", 7, 1, 1, 1)],
        "player": {"x": 1, "y": 2},
        "people": [{"name": "Reis", "x": 7, "y": 2}]})
}
async fn at_house(door: &str) -> GameState {
    let start = GameState::new(Lang::Tr, "", Character::starter("Ada"));
    let (s, refused) = dm(&start, vec![("draw_map", house(door))]).await;
    assert_eq!(refused, [false]);
    s
}
fn view(s: &GameState) -> MapView {
    s.player_view().map.unwrap()
}
fn cell(s: &GameState, x: usize, y: usize) -> Option<Cell> {
    let v = view(s);
    v.cells[y * v.width + x]
}

#[tokio::test]
async fn hidden_room_is_not_sent_until_seen() {
    let mut s = at_house("door").await;
    assert_eq!(cell(&s, 0, 0).unwrap().ground, Ground::Grass);
    assert_eq!(cell(&s, 4, 0).unwrap().ground, Ground::CastleWall, "the wall itself is visible");
    assert_eq!(cell(&s, 4, 2).unwrap().object, Some(Object::Door));
    assert_eq!(cell(&s, 6, 2), None);
    assert!(view(&s).people.is_empty());
    let sent = serde_json::to_string(&s.player_view()).unwrap();
    assert!(!sent.contains("Reis") && !sent.contains("chest") && !sent.contains("parquet"));

    s.walk(4, 2).unwrap();
    assert_eq!(view(&s).player, Spot { x: 4, y: 2 });
    assert_eq!(cell(&s, 7, 1).unwrap().object, Some(Object::Chest));
    assert_eq!(view(&s).people[0].name, "Reis");

    s.walk(0, 0).unwrap();
    assert!(cell(&s, 7, 1).is_some(), "a seen tile stays seen");
    assert!(view(&s).people.is_empty(), "but people out of sight are not tracked");
}

#[tokio::test]
async fn walking_obeys_the_tiles() {
    let mut s = at_house("locked_door").await;
    for (x, y) in [(4, 0), (4, 2), (6, 2), (9, 0), (1, 2)] {
        assert_eq!(s.walk(x, y), Err(MoveError::NoPath), "{x},{y}");
    }
    assert_eq!(view(&s).player, Spot { x: 1, y: 2 });
    assert!(!view(&s).reach.contains(&Spot { x: 4, y: 2 }));
    assert!(view(&s).reach.contains(&Spot { x: 3, y: 4 }));

    let (mut s, refused) = dm(&s, vec![("paint_map", json!({"areas": [area("door", 4, 2, 1, 1)]}))]).await;
    assert_eq!(refused, [false]);
    s.walk(4, 2).unwrap();
    assert_eq!(s.walk(7, 2), Err(MoveError::NoPath), "Reis stands there");
    s.walk(8, 4).unwrap();
}

#[tokio::test]
async fn no_squeezing_between_wall_corners() {
    let map = json!({"name": "X", "width": 2, "height": 2, "ground": "grass",
        "areas": [area("stone_wall", 1, 0, 1, 1), area("stone_wall", 0, 1, 1, 1)],
        "player": {"x": 0, "y": 0}, "people": []});
    let start = GameState::new(Lang::Tr, "", Character::starter("Ada"));
    let (mut s, _) = dm(&start, vec![("draw_map", map)]).await;
    assert_eq!(s.walk(1, 1), Err(MoveError::NoPath));
}

#[tokio::test]
async fn walking_needs_a_map_and_an_awake_character() {
    let mut s = GameState::new(Lang::Tr, "", Character::starter("Ada"));
    assert_eq!(s.walk(0, 0), Err(MoveError::NoMap));
    let mut s = at_house("door").await;
    s.character.life = Life::Stable;
    assert_eq!(s.walk(2, 2), Err(MoveError::CannotMove));
}

#[tokio::test]
async fn bad_maps_change_nothing() {
    let s = at_house("door").await;
    let with = |key: &str, value: Value| {
        let mut m = house("door");
        m[key] = value;
        ("draw_map", m)
    };
    let bad = vec![
        with("name", json!(" ")),
        with("width", json!(21)),
        with("height", json!(0)),
        with("ground", json!("chest")),
        with("ground", json!("lazer")),
        with("areas", json!([area("lazer", 0, 0, 1, 1)])),
        with("areas", json!([area("grass", 8, 0, 2, 1)])),
        with("areas", json!([area("grass", -1, 0, 1, 1)])),
        with("areas", json!([area("water", 1, 2, 1, 1)])),
        with("player", json!({"x": 4, "y": 0})),
        with("people", json!([{"name": "Reis", "x": 1, "y": 2}])),
    ];
    let count = bad.len();
    let (after, refused) = dm(&s, bad).await;
    assert_eq!(refused, vec![true; count]);
    assert_eq!(after, s);
}

#[tokio::test]
async fn later_changes_are_checked_too() {
    let s = at_house("door").await;
    let (after, refused) = dm(
        &s,
        vec![
            ("paint_map", json!({"areas": [area("lava", 0, 0, 3, 3)]})),
            ("paint_map", json!({"areas": [area("bed", 7, 2, 1, 1)]})),
            ("place_on_map", json!({"name": "Reis", "x": 4, "y": 0})),
            ("remove_from_map", json!({"name": "Ada"})),
            ("remove_from_map", json!({"name": "Kimse"})),
        ],
    )
    .await;
    assert_eq!(refused, [true; 5]);
    assert_eq!(after, s);
}

#[tokio::test]
async fn dm_moves_people_and_the_player() {
    let s = at_house("door").await;
    let place = |name: &str, x: i32| ("place_on_map", json!({"name": name, "x": x, "y": 3}));
    let (s, refused) = dm(&s, vec![place("REİS", 2), place("ada", 3), place("Nermin", 0)]).await;
    assert_eq!(refused, [false; 3]);
    let v = view(&s);
    assert_eq!(v.player, Spot { x: 3, y: 3 });
    let names: Vec<_> = v.people.iter().map(|p| (p.name.as_str(), p.x)).collect();
    assert_eq!(names, [("Reis", 2), ("Nermin", 0)]);
    let (s, _) = dm(&s, vec![("remove_from_map", json!({"name": "reis"}))]).await;
    assert_eq!(view(&s).people.len(), 1);
}

#[tokio::test]
async fn dm_knows_the_map_and_the_bag() {
    let mut s = at_house("door").await;
    s.walk(3, 4).unwrap();
    let text = reads(&s, &["map", "bag"]).await;
    for part in ["Ada is at (3, 4)", "Reis at (7, 2)", "chest at (7, 1)", "door at (4, 2)", "greatsword"] {
        assert!(text.contains(part), "{part}");
    }
}

#[test]
fn saves_from_before_the_map_still_open() {
    let s = GameState::new(Lang::Tr, "", Character::starter("Ada"));
    let mut old = serde_json::to_value(&s).unwrap();
    old.as_object_mut().unwrap().remove("map");
    old["character"].as_object_mut().unwrap().remove("items");
    let s: GameState = serde_json::from_value(old).unwrap();
    assert!(s.player_view().map.is_none());
}

#[test]
fn every_texture_has_a_drawing() {
    let sheet: Value = serde_json::from_str(include_str!("../../../src/assets/tiles.json")).unwrap();
    let names = Ground::ALL.iter().map(|g| g.name()).chain(Object::ALL.iter().map(|o| o.name()));
    for name in names {
        assert!(sheet[name].is_array(), "{name}");
    }
    for g in Ground::ALL {
        assert_eq!(serde_json::to_value(g).unwrap(), g.name());
    }
    for o in Object::ALL {
        assert_eq!(serde_json::to_value(o).unwrap(), o.name());
    }
}
