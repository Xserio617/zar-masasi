use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use zar_ai::{ToolCall, ToolSpec};
use zar_rules::{Ability, Character, CheckRequest, Dice, Life, RollMode, Skill, ability_check, damage, heal};

use crate::{GameEvent, GameState, Npc, Scene, Secret};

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
    vec![
        tool(
            "ability_check",
            "Roll a d20 test for the player character. The game rolls and tells you the result. Add the skill \
             whenever one fits.",
            json!({
                "reason": {"type": "string", "description": "What is attempted, short, in the player's language"},
                "ability": {"type": "string", "enum": ["str", "dex", "con", "int", "wis", "cha"]},
                "skill": {"type": "string", "enum": ["acrobatics", "animal_handling", "arcana", "athletics",
                    "deception", "history", "insight", "intimidation", "investigation", "medicine", "nature",
                    "perception", "performance", "persuasion", "religion", "sleight_of_hand", "stealth",
                    "survival"]},
                "dc": {"type": "integer", "minimum": 5, "maximum": 30,
                    "description": "5 very easy, 10 easy, 15 medium, 20 hard, 25 very hard, 30 nearly impossible"},
                "mode": {"type": "string", "enum": ["normal", "advantage", "disadvantage"]}
            }),
            &["skill"],
        ),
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
            "Record where the character now is. The player sees it.",
            json!({"title": text(), "description": text()}),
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
    ]
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckInput {
    reason: String,
    ability: Ability,
    skill: Option<Skill>,
    dc: u8,
    mode: RollMode,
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

fn parse<T: DeserializeOwned>(input: Value) -> Result<T, String> {
    serde_json::from_value(input).map_err(|e| e.to_string())
}

fn filled(value: &str, field: &str) -> Result<String, String> {
    match value.trim() {
        "" => Err(format!("{field} must not be empty")),
        text => Ok(text.to_owned()),
    }
}

/// Ignores case, including the Turkish dotted and dotless i.
fn same_name(a: &str, b: &str) -> bool {
    let fold = |s: &str| s.replace(['ı', 'İ', 'I'], "i").to_lowercase();
    fold(a) == fold(b)
}

fn health(c: &Character) -> String {
    let condition = match c.life {
        Life::Awake => "conscious",
        Life::Dying { .. } => "unconscious and dying",
        Life::Stable => "unconscious but stable",
        Life::Dead => "DEAD",
    };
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
) -> Result<(String, Option<GameEvent>), String> {
    let input = call.input.clone()?;
    match call.name.as_str() {
        "ability_check" => {
            let CheckInput { reason, ability, skill, dc, mode } = parse(input)?;
            let request = CheckRequest { ability, skill, dc, mode };
            let r = ability_check(&state.character, &request, dice).map_err(|e| e.to_string())?;
            let outcome = if r.success { "SUCCESS" } else { "FAILURE" };
            let text =
                format!("{outcome}: rolled {} {:+} = {} against DC {}.", r.kept, r.modifier, r.total, r.dc);
            Ok((text, Some(GameEvent::Check { reason, request, result: r })))
        }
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
            let SceneInput { title, description } = parse(input)?;
            let title = filled(&title, "title")?;
            state.scene = Scene { title: title.clone(), description };
            Ok(("Scene saved.".to_owned(), Some(GameEvent::SceneChanged { title })))
        }
        "record_secret" => {
            let SecretInput { text } = parse(input)?;
            let text = filled(&text, "text")?;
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
        other => Err(format!("there is no tool named {other}")),
    }
}
