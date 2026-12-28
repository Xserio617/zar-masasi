use serde::{Deserialize, Serialize};
use zar_ai::Usage;
use zar_rules::{
    Character, CheckRequest, CheckResult, Monster, Progress, RuleError, progress, put_on, take_off,
};

use crate::{
    Bond, Companion, CompanionView, Fallen, Fight, FightView, MAX_INPUT_CHARS, Map, MapView, Spot, fight,
    party,
};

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
    /// Whether they are grown, once the DM has said so.
    #[serde(default)]
    pub adult: Option<bool>,
    #[serde(default)]
    pub bond: Bond,
}

/// Something only the DM knows until it is revealed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secret {
    pub id: u32,
    pub text: String,
    pub revealed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FactKind {
    Promise,
    Clue,
    Death,
    Deal,
    Enemy,
    Quest,
    Other,
}

/// Something that happened and must not be forgotten. The player sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fact {
    pub id: u32,
    pub turn: u32,
    pub kind: FactKind,
    pub text: String,
    /// False once it is settled and needs no more attention.
    pub open: bool,
}

/// A summary that stands in for turns no longer sent to the model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub last_turn: u32,
    pub text: String,
}

/// A correction by the player. Without a text the entry is deleted.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "target", rename_all = "snake_case", deny_unknown_fields)]
pub enum JournalEdit {
    Fact { id: u32, text: Option<String> },
    Chapter { last_turn: u32, text: Option<String> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EditError {
    #[error("there is no such entry")]
    NotFound,
    #[error("the text is empty")]
    Empty,
    #[error("the text is too long")]
    TooLong,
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
    #[serde(default)]
    pub map: Option<Map>,
    /// The maps of places the character has left, the last one left at the end.
    #[serde(default)]
    pub places: Vec<Map>,
    #[serde(default)]
    pub facts: Vec<Fact>,
    #[serde(default)]
    pub chapters: Vec<Chapter>,
    /// Turns covered by a summary, even if the player deleted it later.
    #[serde(default)]
    pub summarized: u32,
    /// Kept after its end until the next turn tells how it went on.
    #[serde(default)]
    pub fight: Option<Fight>,
    /// Those who travel with the character. They are on record as people too.
    #[serde(default)]
    pub party: Vec<Companion>,
    /// Those who might, met or not.
    #[serde(default)]
    pub strangers: Vec<Companion>,
    /// The heroes the player had before this one.
    #[serde(default)]
    pub fallen: Vec<Fallen>,
    /// What the next turn has to begin with.
    #[serde(default)]
    pub opening: Option<String>,
    pub usage: Usage,
}

/// What may be shown to the player. Hidden secrets have no place in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerView {
    pub character: Character,
    pub party: Vec<CompanionView>,
    pub scene: Scene,
    pub npcs: Vec<Npc>,
    pub revealed: Vec<String>,
    pub facts: Vec<Fact>,
    pub chapters: Vec<Chapter>,
    pub map: Option<MapView>,
    pub fight: Option<FightView>,
    pub progress: Progress,
    pub fallen: Vec<Fallen>,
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
            map: None,
            places: vec![],
            facts: vec![],
            chapters: vec![],
            summarized: 0,
            fight: None,
            party: vec![],
            strangers: vec![],
            fallen: vec![],
            opening: None,
            usage: Usage::default(),
        }
    }

    pub fn player_view(&self) -> PlayerView {
        PlayerView {
            character: self.character.clone(),
            party: self.party.iter().map(Companion::view).collect(),
            scene: self.scene.clone(),
            npcs: self.npcs.clone(),
            revealed: self.secrets.iter().filter(|s| s.revealed).map(|s| s.text.clone()).collect(),
            facts: self.facts.clone(),
            chapters: self.chapters.clone(),
            map: self.map.as_ref().map(|m| {
                m.view(
                    |name| self.is_alive(name),
                    |name| self.foe(name),
                    |name| party::companion(self, name).is_some(),
                )
            }),
            fight: fight::view(self),
            progress: progress(&self.character),
            fallen: self.fallen.clone(),
            usage: self.usage,
        }
    }

    /// Puts something from the bag on, or takes it off, outside a turn.
    pub fn wear(&mut self, item: &str, on: bool) -> Result<(), RuleError> {
        let c = &mut self.character;
        if on {
            return put_on(c, item);
        }
        let worn = c.worn.iter().find(|w| same_name(&w.item, item.trim())).ok_or(RuleError::NotInBag)?;
        take_off(c, worn.slot);
        Ok(())
    }

    /// Corrects or deletes an entry of the journal, outside a turn.
    pub fn edit_journal(&mut self, edit: JournalEdit) -> Result<(), EditError> {
        let (JournalEdit::Fact { text, .. } | JournalEdit::Chapter { text, .. }) = &edit;
        let text = text.as_deref().map(str::trim);
        match text {
            Some("") => return Err(EditError::Empty),
            Some(text) if text.chars().count() > MAX_INPUT_CHARS => return Err(EditError::TooLong),
            _ => {}
        }
        fn change<T>(
            entries: &mut Vec<T>,
            is_it: impl Fn(&T) -> bool,
            text: Option<&str>,
            field: impl Fn(&mut T) -> &mut String,
        ) -> Result<(), EditError> {
            let at = entries.iter().position(is_it).ok_or(EditError::NotFound)?;
            match text {
                Some(text) => *field(&mut entries[at]) = text.to_owned(),
                None => drop(entries.remove(at)),
            }
            Ok(())
        }
        match &edit {
            JournalEdit::Fact { id, .. } => change(&mut self.facts, |f| f.id == *id, text, |f| &mut f.text),
            JournalEdit::Chapter { last_turn, .. } => {
                change(&mut self.chapters, |c| c.last_turn == *last_turn, text, |c| &mut c.text)
            }
        }
    }

    fn foe(&self, name: &str) -> Option<Monster> {
        let foes = self.fight.as_ref().map_or(&[][..], |f| &f.foes);
        foes.iter().find(|f| same_name(&f.name, name)).map(|f| f.kind)
    }

    /// Every name somebody has.
    pub(crate) fn all_names(&self) -> Vec<String> {
        let on_map = self.map.iter().flat_map(|m| &m.people).map(|p| &p.name);
        let travellers = self.party.iter().chain(&self.strangers).map(|p| &p.c.name);
        let all = self.npcs.iter().map(|n| &n.name).chain(on_map).chain(travellers);
        all.chain([&self.character.name]).cloned().collect()
    }

    fn is_alive(&self, name: &str) -> bool {
        self.npcs.iter().find(|n| same_name(&n.name, name)).is_none_or(|n| n.alive)
    }
}

/// Ignores case, including the Turkish dotted and dotless i.
pub(crate) fn fold(text: &str) -> String {
    text.replace(['ı', 'İ', 'I'], "i").to_lowercase()
}

pub(crate) fn same_name(a: &str, b: &str) -> bool {
    fold(a) == fold(b)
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
    Check {
        /// Sets the scene for the roll. The player reads it before the die falls.
        #[serde(default)]
        lead: String,
        reason: String,
        request: CheckRequest,
        result: CheckResult,
    },
    Damage {
        reason: String,
        rolls: Vec<u32>,
        total: i32,
    },
    Heal {
        reason: String,
        rolls: Vec<u32>,
        total: i32,
    },
    DeathSave {
        roll: u32,
    },
    NpcChanged {
        name: String,
    },
    /// Somebody comes along from now on.
    Joined {
        name: String,
    },
    Left {
        name: String,
    },
    /// Somebody feels closer to the character than before, or less close.
    Bond {
        name: String,
        change: i32,
        reason: String,
    },
    Romance {
        name: String,
        begins: bool,
    },
    /// A companion tells something about themselves.
    StoryTold {
        name: String,
        text: String,
    },
    SceneChanged {
        title: String,
        /// What happens on the way there.
        #[serde(default)]
        way: String,
        /// Whether the character has been there before.
        #[serde(default)]
        back: bool,
    },
    MapDrawn {
        name: String,
    },
    /// Every tile on the way, the first and the last one as well.
    Moved {
        name: String,
        path: Vec<Spot>,
    },
    SecretRevealed {
        text: String,
    },
    ItemGained {
        item: String,
        count: u32,
    },
    ItemLost {
        item: String,
        count: u32,
    },
    /// A record that ended the way the character wanted.
    Settled {
        kind: FactKind,
        text: String,
    },
    /// The story stops and the fight takes over.
    FightBegins {
        foes: Vec<String>,
    },
    Rested {
        long: bool,
        healed: i32,
    },
    Experience {
        amount: u32,
    },
    LevelUp {
        level: u8,
        max_hp: i32,
    },
}

impl GameEvent {
    /// Whether something goes wrong, hurts or comes to light. The interface
    /// asks the same in `marks.ts`.
    pub(crate) fn is_blow(&self) -> bool {
        match self {
            Self::Check { result, .. } => !result.success,
            Self::Damage { .. } | Self::DeathSave { .. } | Self::SecretRevealed { .. } => true,
            _ => false,
        }
    }
}
