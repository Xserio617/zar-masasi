use serde::{Deserialize, Serialize};
use zar_ai::Usage;
use zar_rules::{Character, CheckRequest, CheckResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    Tr,
    En,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Npc {
    pub name: String,
    pub place: String,
    pub attitude: String,
    pub note: String,
    pub alive: bool,
}

/// Something only the DM knows until it is revealed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secret {
    pub id: u32,
    pub text: String,
    pub revealed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    pub title: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    pub lang: Lang,
    pub premise: String,
    pub character: Character,
    pub scene: Scene,
    pub npcs: Vec<Npc>,
    pub secrets: Vec<Secret>,
    pub usage: Usage,
}

/// What may be shown to the player. Hidden secrets have no place in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerView {
    pub character: Character,
    pub scene: Scene,
    pub npcs: Vec<Npc>,
    pub revealed: Vec<String>,
    pub usage: Usage,
}

impl GameState {
    pub fn new(lang: Lang, premise: &str, character: Character) -> Self {
        Self {
            lang,
            premise: premise.to_owned(),
            character,
            scene: Scene::default(),
            npcs: vec![],
            secrets: vec![],
            usage: Usage::default(),
        }
    }

    pub fn player_view(&self) -> PlayerView {
        PlayerView {
            character: self.character.clone(),
            scene: self.scene.clone(),
            npcs: self.npcs.clone(),
            revealed: self.secrets.iter().filter(|s| s.revealed).map(|s| s.text.clone()).collect(),
            usage: self.usage,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastTurn {
    pub player: String,
    pub narration: String,
}

/// Something the engine did during a turn, shown to the player.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GameEvent {
    Check { reason: String, request: CheckRequest, result: CheckResult },
    Damage { reason: String, rolls: Vec<u32>, total: i32 },
    Heal { reason: String, rolls: Vec<u32>, total: i32 },
    DeathSave { roll: u32 },
    NpcChanged { name: String },
    SceneChanged { title: String },
    SecretRevealed { text: String },
}
