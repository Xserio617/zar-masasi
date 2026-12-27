use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use zar_ai::{ToolCall, ToolSpec};
use zar_rules::{Character, Dice, Item, ItemIcon, ItemKind, Life, StoryItem, damage, heal};

use crate::{
    Cell, Fact, FactKind, GameEvent, GameState, Ground, Map, Npc, Object, Person, Scene, Secret, Spot,
    map::{MAX_HEIGHT, MAX_WIDTH},
    records::condition,
    state::{fold, same_name},
};

/// How many maps are kept besides the one on the table.
const MAX_PLACES: usize = 40;

/// Every tool the DM has. There is none that takes a roll or a hit point total.
pub(crate) fn specs() -> Vec<ToolSpec> {
    let text = || json!({"type": "string"});
    let dice = || {
        json!({
            "reason": {"type": "string", "description": "Short cause, in the player's language"},
            "count": {"type": "integer", "minimum": 1, "maximum": 4},
            "sides": {"type": "integer", "enum": [4, 6, 8, 10, 12]}
        })
    };
    let tool = |name: &str, description: &str, properties: Value, optional: &[&str]| {
        let required: Vec<&String> =
            properties.as_object().unwrap().keys().filter(|k| !optional.contains(&k.as_str())).collect();
        ToolSpec {
            name: name.to_owned(),
            description: description.to_owned(),
            input_schema: json!({"type": "object", "properties": properties, "required": required,
                                 "additionalProperties": false}),
        }
    };
    let grounds: Vec<&str> = Ground::ALL.iter().map(|g| g.name()).collect();
    let textures: Vec<&str> = grounds.iter().copied().chain(Object::ALL.iter().map(|o| o.name())).collect();
    let areas = |texture: Value| {
        json!({"type": "array", "items": {
            "type": "object",
            "properties": {
                "texture": texture,
                "x": {"type": "integer"}, "y": {"type": "integer"},
                "width": {"type": "integer"}, "height": {"type": "integer"}
            },
            "required": ["texture", "x", "y", "width", "height"],
            "additionalProperties": false
        }})
    };
    let kinds = ItemKind::ALL.map(ItemKind::name);
    let icons: Vec<_> = ItemIcon::ALL.iter().map(|i| i.name()).collect();
    let mut effects = vec![
        tool(
            "damage",
            "Hurt the player character. The game rolls the dice. count times sides may not exceed 10 times the \
             character's level.",
            dice(),
            &[],
        ),
        tool("heal", "Heal the player character. Same dice limits as damage.", dice(), &[]),
        tool(
            "upsert_npc",
            "Save or update a named person. The player sees every field, so put hidden facts in record_secret.",
            json!({"name": text(), "place": text(), "attitude": text(), "note": text(),
                   "alive": {"type": "boolean"}}),
            &[],
        ),
        tool(
            "set_scene",
            "Record where the character now is. The player sees it. A place on the list of places that have a map \
             gets its map back by itself when title is that name, word for word.",
            json!({"title": text(), "description": text(),
                "way": {"type": "string", "description": "One or two sentences told to the player as you, never by name, in the \
                        present tense: how they get there. They read it while the map changes"},
                "with": {"type": "array", "items": text(), "description": "Who comes along, by name"}}),
            &[],
        ),
        tool(
            "record_secret",
            "Save a hidden fact only you know, so that you stay consistent later.",
            json!({"text": text()}),
            &[],
        ),
        tool(
            "reveal_secret",
            "Mark a hidden fact as learned by the player. Its text then appears in the player's notes.",
            json!({"id": {"type": "integer"}}),
            &[],
        ),
        tool(
            "give_item",
            "Put an item the rules know into the character's bag, such as loot or payment.",
            json!({"item": {"type": "string", "enum": kinds}, "count": {"type": "integer", "minimum": 1}}),
            &[],
        ),
        tool(
            "give_story_item",
            "Put any other thing into the bag, such as a key or a letter. It has no effect on the rules. The \
             player sees the note. icon is the drawing that fits it best; bundle fits anything.",
            json!({"name": text(), "note": text(), "icon": {"type": "string", "enum": icons}}),
            &[],
        ),
        tool(
            "take_item",
            "Take something out of the bag because it was used up, given away, sold or lost. Name it as the bag \
             does.",
            json!({"item": text(), "count": {"type": "integer", "minimum": 1}}),
            &[],
        ),
        tool(
            "remember",
            "Record something that must still be true much later: a promise, a clue the character found, a death, a \
             deal, a new enemy, a quest. One short sentence with names. A quest is worded as its goal in a few words, \
             like a title: Find the lost ship. The player sees it, so hidden facts belong in record_secret.",
            json!({"kind": {"type": "string",
                        "enum": ["promise", "clue", "death", "deal", "enemy", "quest", "other"]},
                   "text": text()}),
            &[],
        ),
        tool(
            "settle",
            "Close a record that is over, such as a promise kept or a quest finished.",
            json!({"id": {"type": "integer"}, "achieved": {"type": "boolean",
                "description": "Whether it ended the way the character wanted. The program rewards that"}}),
            &[],
        ),
        tool(
            "draw_map",
            &format!(
                "Draw the place the character is in as a grid of square tiles, 5 feet each, replacing the old map. \
                 At most {MAX_WIDTH} wide and {MAX_HEIGHT} high; x grows to the right from 0 and y grows down from \
                 0. ground fills the whole map, then areas are painted in order as rectangles, later ones on top. \
                 Painting a floor or wall clears what stood there; objects such as a door, table or tree are put on \
                 the floor below them. Walls are one tile thick and need a door, put on the wall. People and the \
                 player need a free tile that can be walked on: not a wall, water, lava, chasm or large object. The \
                 player sees only what is in the character's line of sight."
            ),
            json!({
                "name": text(),
                "width": {"type": "integer"}, "height": {"type": "integer"},
                "ground": {"type": "string", "enum": grounds},
                "areas": areas(json!({"type": "string", "enum": textures})),
                "player": {"type": "object", "properties": {"x": {"type": "integer"}, "y": {"type": "integer"}},
                    "required": ["x", "y"], "additionalProperties": false},
                "people": {"type": "array", "items": {"type": "object",
                    "properties": {"name": text(), "x": {"type": "integer"}, "y": {"type": "integer"}},
                    "required": ["name", "x", "y"], "additionalProperties": false}}
            }),
            &[],
        ),
        tool(
            "paint_map",
            "Change tiles of the current map, for example when a door is unlocked or a wall falls. Painting the \
             floor again removes an object.",
            json!({"areas": areas(json!({"type": "string", "description": "One of the textures of draw_map"}))}),
            &[],
        ),
    ];
    for t in &mut effects {
        t.input_schema["properties"]["when"] =
            json!({"type": "string", "enum": ["always", "success", "failure"]});
        t.input_schema["required"].as_array_mut().unwrap().push("when".into());
    }
    let read = tool(
        "read",
        "Look something up before you rely on it or change it. query is the name of the person, or the words to \
         look for in the past.",
        json!({"topic": {"type": "string", "enum": ["bag", "character", "map", "person", "past"]}, "query": text()}),
        &["query"],
    );
    let resolve = tool(
        "resolve",
        "End this step. The program rolls the check if there is one, carries out what you queued, and the narrator \
         tells it.",
        json!({
            "attempt": {"type": "string", "description": "What the character tries, as you understood it"},
            "uses_items": {"type": "boolean",
                "description": "Whether the player's text involves anything they carry, wear, draw, hand over or pay"},
            "items": {"type": "array", "items": text(),
                "description": "The items used, named as in the bag. Empty when there are none"},
            "people": {"type": "array", "items": text(),
                "description": "Everyone on record who takes part or is spoken about. Empty when there is nobody"},
            "present": {"type": "array", "items": text(),
                "description": "Those of them who are with the character and act, speak or are spoken to. Never \
                                someone who is elsewhere"},
            "moves": {"type": "array",
                "description": "Everyone who changes position on the map, the player's character as well, in order. \
                                Empty when all stay where they are",
                "items": {"type": "object",
                    "properties": {
                        "who": text(),
                        "to": {"type": "string", "description": "The person they walk up to by name, or a texture \
                               on the map such as door or campfire, or away when they leave the map"},
                        "when": {"type": "string", "enum": ["always", "success", "failure"]}},
                    "required": ["who", "to", "when"], "additionalProperties": false}},
            "relies_on_past": {"type": "boolean",
                "description": "Whether this leans on an event or a promise from before the turns you were shown"},
            "check": {
                "type": "object",
                "description": "Only when the outcome is uncertain. Add the skill whenever one fits",
                "properties": {
                    "lead": {"type": "string", "description": "One vivid sentence told to the player as you, never by name, in the \
                        present tense: how they set about it. They read it before the die falls, so it ends open"},
                    "reason": {"type": "string", "description": "What is rolled for, short, in the player's language"},
                    "ability": {"type": "string", "enum": ["str", "dex", "con", "int", "wis", "cha"]},
                    "skill": {"type": "string", "enum": ["acrobatics", "animal_handling", "arcana", "athletics",
                        "deception", "history", "insight", "intimidation", "investigation", "medicine", "nature",
                        "perception", "performance", "persuasion", "religion", "sleight_of_hand", "stealth",
                        "survival"]},
                    "difficulty": {"type": "string", "enum": ["easy", "normal", "hard", "very_hard"], "description":
                        "normal unless the story gives a clear reason for more, such as a master's lock or a trained \
                         guard on the alert"},
                    "mode": {"type": "string", "enum": ["normal", "advantage", "disadvantage"]},
                    "success": {"type": "string", "description": "What happens if the roll succeeds"},
                    "failure": {"type": "string", "description":
                        "What stops them and what it costs. They do not get what they tried for"}
                },
                "required": ["lead", "reason", "ability", "difficulty", "mode", "success", "failure"],
                "additionalProperties": false
            },
            "outcome": {"type": "string",
                "description": "What happens whatever the dice say. Required when there is no check"}
        }),
        &["check", "outcome"],
    );
    std::iter::once(read).chain(effects).chain([resolve]).collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Area {
    texture: String,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MapInput {
    name: String,
    width: usize,
    height: usize,
    ground: Ground,
    areas: Vec<Area>,
    player: Spot,
    people: Vec<PlaceInput>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PaintInput {
    areas: Vec<Area>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceInput {
    name: String,
    x: usize,
    y: usize,
}

fn paint(map: &mut Map, areas: &[Area]) -> Result<(), String> {
    for a in areas {
        let ends = (a.x.checked_add(a.width), a.y.checked_add(a.height));
        let (Some(right), Some(bottom)) = ends else { return Err("an area is too large".to_owned()) };
        if a.width == 0 || a.height == 0 || right > map.width || bottom > map.height {
            return Err(format!(
                "{} at ({}, {}) with size {}x{} does not fit the {}x{} map",
                a.texture, a.x, a.y, a.width, a.height, map.width, map.height
            ));
        }
        let ground = Ground::ALL.iter().find(|g| g.name() == a.texture);
        let object = Object::ALL.iter().find(|o| o.name() == a.texture);
        for spot in (a.y..bottom).flat_map(|y| (a.x..right).map(move |x| Spot { x, y })) {
            let cell = map.cell_mut(spot);
            match (ground, object) {
                (Some(&ground), _) => *cell = Cell { ground, object: None },
                (None, Some(&object)) => cell.object = Some(object),
                (None, None) => return Err(format!("there is no texture named {}", a.texture)),
            }
        }
    }
    Ok(())
}

/// Keeps the current map for when the character comes back.
fn put_away(state: &mut GameState) {
    let Some(mut map) = state.map.clone() else { return };
    if map.place.is_empty() {
        map.place.clone_from(&state.scene.title);
    }
    if map.place.trim().is_empty() {
        return;
    }
    state.places.retain(|p| !same_name(&p.place, &map.place));
    state.places.push(map);
    if state.places.len() > MAX_PLACES {
        state.places.remove(0);
    }
}

/// Puts the map of the place the character goes to on the table, if there is
/// one. Returns whether they have been there before.
fn change_place(state: &mut GameState, title: &str, turn: u32) -> bool {
    // A map drawn just before belongs to the place they are going to.
    let ahead = state.map.as_ref().is_some_and(|m| m.drawn == turn);
    if !ahead && state.map.as_ref().is_some_and(|m| same_name(&m.place, title)) {
        return true;
    }
    let Some(at) = state.places.iter().position(|p| same_name(&p.place, title)) else {
        if let Some(map) = state.map.as_mut().filter(|_| ahead) {
            title.clone_into(&mut map.place);
        }
        return false;
    };
    let mut map = state.places.remove(at);
    if !ahead {
        put_away(state);
    }
    map.since = turn;
    let title = fold(title);
    map.people.retain(|p| {
        let place = state.npcs.iter().find(|n| same_name(&n.name, &p.name)).map(|n| fold(n.place.trim()));
        place.is_none_or(|place| !place.is_empty() && (place.contains(&title) || title.contains(&place)))
    });
    state.map = Some(map);
    true
}

/// Works on a copy so that a refused change leaves the map as it was.
fn change_map(
    state: &mut GameState,
    change: impl FnOnce(&mut Map) -> Result<(), String>,
) -> Result<(), String> {
    let mut map = state.map.clone().ok_or("there is no map yet; call draw_map")?;
    change(&mut map)?;
    map.check_places()?;
    map.look();
    state.map = Some(map);
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DiceInput {
    reason: String,
    count: u32,
    sides: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NpcInput {
    name: String,
    place: String,
    attitude: String,
    note: String,
    alive: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SceneInput {
    title: String,
    description: String,
    #[serde(default)]
    way: String,
    #[serde(default)]
    with: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SecretInput {
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RevealInput {
    id: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettleInput {
    id: u32,
    #[serde(default)]
    achieved: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemInput {
    item: String,
    count: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoryItemInput {
    name: String,
    note: String,
    #[serde(default)]
    icon: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FactInput {
    kind: FactKind,
    text: String,
}

/// Accepts "dungeoneers pack" as well as "dungeoneers_pack".
pub(crate) fn item_kind(name: &str) -> Option<ItemKind> {
    let name = name.trim().replace(' ', "_");
    ItemKind::ALL.into_iter().find(|k| same_name(k.name(), &name))
}

pub(crate) fn parse<T: DeserializeOwned>(input: Value) -> Result<T, String> {
    serde_json::from_value(input).map_err(|e| e.to_string())
}

pub(crate) fn filled(value: &str, field: &str) -> Result<String, String> {
    match value.trim() {
        "" => Err(format!("{field} must not be empty")),
        text => Ok(text.to_owned()),
    }
}

/// Compares the words and leaves out case and punctuation.
fn same_text(a: &str, b: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        fold(text)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect()
    };
    words(a) == words(b)
}

fn health(c: &Character) -> String {
    let condition = condition(c);
    format!("{} is now at {}/{} HP, {condition}.", c.name, c.hp, c.max_hp)
}

fn roll_dice(c: &Character, input: &DiceInput, dice: &mut Dice) -> Result<Vec<u32>, String> {
    if !(1..=4).contains(&input.count) || ![4, 6, 8, 10, 12].contains(&input.sides) {
        return Err("use 1 to 4 dice with 4, 6, 8, 10 or 12 sides".to_owned());
    }
    let limit = 10 * u32::from(c.level);
    if input.count * input.sides > limit {
        return Err(format!("count times sides may be at most {limit} at this level"));
    }
    if c.life == Life::Dead {
        return Err("the character is dead".to_owned());
    }
    Ok((0..input.count).map(|_| dice.roll(input.sides)).collect())
}

/// Validates and carries out one call. On an error the state is unchanged and
/// the text goes back to the model.
pub(crate) fn apply(
    state: &mut GameState,
    call: &ToolCall,
    dice: &mut Dice,
    turn: u32,
) -> Result<(String, Option<GameEvent>), String> {
    let input = call.input.clone()?;
    match call.name.as_str() {
        "damage" => {
            let input: DiceInput = parse(input)?;
            let rolls = roll_dice(&state.character, &input, dice)?;
            let total = rolls.iter().sum::<u32>() as i32;
            damage(&mut state.character, total).map_err(|e| e.to_string())?;
            let text = format!("{total} damage. {}", health(&state.character));
            Ok((text, Some(GameEvent::Damage { reason: input.reason, rolls, total })))
        }
        "heal" => {
            let input: DiceInput = parse(input)?;
            let rolls = roll_dice(&state.character, &input, dice)?;
            let total = rolls.iter().sum::<u32>() as i32;
            heal(&mut state.character, total).map_err(|e| e.to_string())?;
            let text = format!("{total} healed. {}", health(&state.character));
            Ok((text, Some(GameEvent::Heal { reason: input.reason, rolls, total })))
        }
        "upsert_npc" => {
            let input: NpcInput = parse(input)?;
            let name = filled(&input.name, "name")?;
            let known = state.npcs.iter_mut().find(|n| same_name(&n.name, &name));
            let name = match &known {
                Some(old) if !old.alive && input.alive => {
                    return Err(format!("{} is dead and cannot come back", old.name));
                }
                Some(old) => old.name.clone(),
                None => name,
            };
            let npc = Npc {
                name: name.clone(),
                place: input.place,
                attitude: input.attitude,
                note: input.note,
                alive: input.alive,
            };
            match known {
                Some(old) => *old = npc,
                None => state.npcs.push(npc),
            }
            Ok((format!("Saved {name}."), Some(GameEvent::NpcChanged { name })))
        }
        "set_scene" => {
            let SceneInput { title, description, way, with } = parse(input)?;
            let title = filled(&title, "title")?;
            let moved = !same_name(state.scene.title.trim(), &title);
            for name in &with {
                let known = state.npcs.iter_mut().find(|n| n.alive && same_name(&n.name, name.trim()));
                known.into_iter().for_each(|n| n.place.clone_from(&title));
            }
            let back = moved && change_place(state, &title, turn);
            if let Some(map) = state.map.as_mut().filter(|_| back) {
                let player = state.character.name.clone();
                for npc in state.npcs.iter().filter(|n| with.iter().any(|w| same_name(w.trim(), &n.name))) {
                    if npc.alive && !map.people.iter().any(|p| same_name(&p.name, &npc.name)) {
                        map.approach(&npc.name, &player, &player);
                    }
                }
            }
            state.scene = Scene { title: title.clone(), description };
            let way = way.trim().to_owned();
            Ok(("Scene saved.".to_owned(), moved.then_some(GameEvent::SceneChanged { title, way, back })))
        }
        "record_secret" => {
            let SecretInput { text } = parse(input)?;
            let text = filled(&text, "text")?;
            if let Some(s) = state.secrets.iter().find(|s| same_text(&s.text, &text)) {
                return Ok((format!("Already on record with id {}.", s.id), None));
            }
            let id = state.secrets.iter().map(|s| s.id).max().unwrap_or(0) + 1;
            state.secrets.push(Secret { id, text, revealed: false });
            Ok((format!("Secret saved with id {id}."), None))
        }
        "reveal_secret" => {
            let RevealInput { id } = parse(input)?;
            let secret =
                state.secrets.iter_mut().find(|s| s.id == id).ok_or("there is no secret with that id")?;
            if secret.revealed {
                return Err("that secret is already revealed".to_owned());
            }
            secret.revealed = true;
            let event = GameEvent::SecretRevealed { text: secret.text.clone() };
            Ok(("The player now knows this.".to_owned(), Some(event)))
        }
        "give_item" => {
            let ItemInput { item, count } = parse(input)?;
            let kind = item_kind(&item).ok_or("the rules do not know that item; use give_story_item")?;
            let limit = if kind == ItemKind::Gold { 50 * u32::from(state.character.level) } else { 20 };
            if !(1..=limit).contains(&count) {
                return Err(format!("count must be 1 to {limit} for {}", kind.name()));
            }
            let items = &mut state.character.items;
            match items.iter_mut().find(|i| i.kind == kind) {
                Some(pile) => pile.count = pile.count.saturating_add(count),
                None => items.push(Item { kind, count }),
            }
            let item = kind.name().to_owned();
            Ok((format!("Put {count} {item} into the bag."), Some(GameEvent::ItemGained { item, count })))
        }
        "give_story_item" => {
            let StoryItemInput { name, note, icon } = parse(input)?;
            let name = filled(&name, "name")?;
            if item_kind(&name).is_some() {
                return Err("the rules know that item; use give_item".to_owned());
            }
            let items = &mut state.character.story_items;
            if items.iter().any(|i| same_name(&i.name, &name)) {
                return Err(format!("{name} is already in the bag"));
            }
            let icon = ItemIcon::ALL.into_iter().find(|i| i.name() == icon.trim()).unwrap_or_default();
            items.push(StoryItem { name: name.clone(), note, icon });
            Ok((format!("Put {name} into the bag."), Some(GameEvent::ItemGained { item: name, count: 1 })))
        }
        "take_item" => {
            let ItemInput { item, count } = parse(input)?;
            let c = &mut state.character;
            let missing = || format!("the bag does not hold {count} of {item}");
            if count == 0 {
                return Err("count must be at least 1".to_owned());
            }
            let item = if let Some(kind) = item_kind(&item) {
                let pile = c.items.iter_mut().find(|i| i.kind == kind && i.count >= count);
                pile.ok_or_else(missing)?.count -= count;
                c.items.retain(|i| i.count > 0);
                kind.name().to_owned()
            } else {
                let at = c.story_items.iter().position(|i| count == 1 && same_name(&i.name, item.trim()));
                c.story_items.remove(at.ok_or_else(missing)?).name
            };
            c.check_gear();
            Ok((format!("Took {count} {item} out of the bag."), Some(GameEvent::ItemLost { item, count })))
        }
        "remember" => {
            let FactInput { kind, text } = parse(input)?;
            let text = filled(&text, "text")?;
            if let Some(f) = state.facts.iter().find(|f| f.open && same_text(&f.text, &text)) {
                return Ok((format!("Already on record with id {}.", f.id), None));
            }
            let id = state.facts.iter().map(|f| f.id).max().unwrap_or(0) + 1;
            state.facts.push(Fact { id, turn, kind, text, open: true });
            Ok((format!("Recorded with id {id}."), None))
        }
        "settle" => {
            let SettleInput { id, achieved } = parse(input)?;
            let fact = state.facts.iter_mut().find(|f| f.id == id && f.open);
            let fact = fact.ok_or("there is no open record with that id")?;
            fact.open = false;
            // What begins and ends in the same breath was no task.
            let earned = achieved && fact.turn < turn;
            let event = earned.then(|| GameEvent::Settled { kind: fact.kind, text: fact.text.clone() });
            Ok(("Settled.".to_owned(), event))
        }
        "draw_map" => {
            let input: MapInput = parse(input)?;
            let name = filled(&input.name, "name")?;
            if state.map.as_ref().is_some_and(|m| m.since == turn && m.drawn != turn) {
                let text = "This place already has its map, which stays. Use paint_map for what changed.";
                return Ok((text.to_owned(), None));
            }
            if !(1..=MAX_WIDTH).contains(&input.width) || !(1..=MAX_HEIGHT).contains(&input.height) {
                return Err(format!("the map may be at most {MAX_WIDTH} wide and {MAX_HEIGHT} high"));
            }
            let mut map = Map::new(name.clone(), input.width, input.height, input.ground);
            paint(&mut map, &input.areas)?;
            map.player = input.player;
            for p in input.people {
                let person = Person { name: filled(&p.name, "name")?, at: Spot { x: p.x, y: p.y } };
                // Models tend to list the player among the people as well.
                if !same_name(&person.name, &state.character.name) {
                    map.people.push(person);
                }
            }
            map.check_places()?;
            map.look();
            if state.map.as_ref().is_some_and(|m| m.drawn != turn) {
                put_away(state);
            }
            map.place.clone_from(&state.scene.title);
            (map.drawn, map.since) = (turn, turn);
            state.map = Some(map);
            Ok(("Map drawn.".to_owned(), Some(GameEvent::MapDrawn { name })))
        }
        "paint_map" => {
            let PaintInput { areas } = parse(input)?;
            change_map(state, |map| paint(map, &areas))?;
            Ok(("Map changed.".to_owned(), None))
        }
        other => Err(format!("there is no tool named {other}")),
    }
}
