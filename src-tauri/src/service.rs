//! Everything the interface can ask for, without Tauri.

use std::{
    collections::HashSet,
    sync::{Mutex, MutexGuard, PoisonError},
};

use async_trait::async_trait;
use serde::Serialize;
use zar_ai::{AiError, Anthropic, Model, OpenAiCompat, Probe, Reply, Request, Usage, probe};
use zar_rules::{About, Character, Class, Dice, Gender, Names, Species};
use zar_session::{
    FightAction, FightEvent, GameEvent, GameState, Heir, JournalEdit, LiveEvent, PastTurn, PlayerView,
    check_input, fight_act, run_turn,
};
use zar_storage::{AdventureInfo, ProviderKind, SavedTurn, Settings, Store};

use crate::{
    error::AppError,
    keys::{ANTHROPIC_URL, DEEPSEEK_URL, KeyVault, account},
};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    pub settings: Option<Settings>,
    pub has_key: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAdventure {
    /// A turn is being played right now, with the pending text.
    pub running: bool,
    pub view: PlayerView,
    pub turns: Vec<SavedTurn>,
    pub pending_text: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PlayedTurn {
    pub view: PlayerView,
    pub turn: SavedTurn,
}

/// What came of a choice in a fight, one thing after the other.
#[derive(Clone, Debug, Serialize)]
pub struct FoughtTurn {
    pub view: PlayerView,
    pub events: Vec<FightEvent>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LiveMessage {
    Text {
        text: String,
    },
    Game {
        event: GameEvent,
    },
    /// How things stand before the telling begins.
    View {
        view: Box<PlayerView>,
    },
}

pub struct Service {
    store: Mutex<Store>,
    vault: Box<dyn KeyVault>,
    playing: Mutex<HashSet<i64>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Marks an adventure as being played until dropped.
struct Playing<'a>(&'a Mutex<HashSet<i64>>, i64);

impl Drop for Playing<'_> {
    fn drop(&mut self) {
        lock(self.0).remove(&self.1);
    }
}

/// Counts the tokens of every reply, so that a turn that fails is counted too.
struct Counted<'a> {
    model: &'a dyn Model,
    spent: Mutex<Usage>,
}

#[async_trait]
impl Model for Counted<'_> {
    async fn reply(&self, r: &Request, on_text: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        let reply = self.model.reply(r, on_text).await?;
        *lock(&self.spent) += reply.usage.unwrap_or_default();
        Ok(reply)
    }
}

const MAX_ABOUT: usize = 4000;

fn clean(key: Option<String>) -> Option<String> {
    key.map(|k| k.trim().to_owned()).filter(|k| !k.is_empty())
}

fn filled(text: &str) -> Result<&str, AppError> {
    match text.trim() {
        "" => Err(AppError::new("empty_input")),
        text => Ok(text),
    }
}

/// What the player wrote about a character, if it is not too long.
fn described(about: About) -> Result<About, AppError> {
    let short = |text: String| match text.trim() {
        text if text.chars().count() > MAX_ABOUT => Err(AppError::new("input_too_long")),
        text => Ok(text.to_owned()),
    };
    Ok(About { personality: short(about.personality)?, past: short(about.past)?, ..about })
}

/// A name for a new character.
pub fn random_name(gender: Gender) -> String {
    let names = Names::draw(&mut Dice::from_seed(rand::random()), &[]);
    let woman = match gender {
        Gender::Woman => true,
        Gender::Man => false,
        _ => rand::random(),
    };
    if woman { names.women } else { names.men }.swap_remove(0)
}

impl Service {
    pub fn new(store: Store, vault: Box<dyn KeyVault>) -> Self {
        Self { store: Mutex::new(store), vault, playing: Mutex::default() }
    }

    pub fn setup(&self) -> Result<Setup, AppError> {
        let settings = lock(&self.store).settings()?;
        let has_key = match &settings {
            Some(s) => self.vault.get(&account(s)?)?.is_some(),
            None => false,
        };
        Ok(Setup { settings, has_key })
    }

    /// Saves the connection. No key means the stored one stays.
    pub fn save_setup(&self, settings: Settings, key: Option<String>) -> Result<(), AppError> {
        let key = clean(key);
        match self.model(&settings, key.clone()) {
            // Saving first and adding the key later is fine.
            Err(e) if e.code != "missing_key" => return Err(e),
            _ => {}
        }
        if let Some(key) = key {
            self.vault.set(&account(&settings)?, &key)?;
        }
        Ok(lock(&self.store).save_settings(&settings)?)
    }

    pub fn model(&self, s: &Settings, key: Option<String>) -> Result<Box<dyn Model>, AppError> {
        let model = s.model.trim();
        if model.is_empty() {
            return Err(AppError::new("missing_model"));
        }
        let key = match clean(key) {
            Some(key) => Some(key),
            None => self.vault.get(&account(s)?)?,
        };
        Ok(match s.provider {
            ProviderKind::Deepseek => {
                let key = key.ok_or(AppError::new("missing_key"))?;
                Box::new(OpenAiCompat::deepseek(DEEPSEEK_URL, &key, model)?)
            }
            ProviderKind::Anthropic => {
                let key = key.ok_or(AppError::new("missing_key"))?;
                Box::new(Anthropic::new(ANTHROPIC_URL, &key, model)?)
            }
            ProviderKind::OpenaiCompat => Box::new(OpenAiCompat::new(&s.base_url, key.as_deref(), model)?),
        })
    }

    pub fn saved_model(&self) -> Result<Box<dyn Model>, AppError> {
        let settings = lock(&self.store).settings()?.ok_or(AppError::new("missing_setup"))?;
        self.model(&settings, None)
    }

    pub async fn test(&self, s: &Settings, key: Option<String>) -> Result<&'static str, AppError> {
        let model = self.model(s, key)?;
        Ok(match probe(&*model).await? {
            Probe::Ready => "ready",
            Probe::NoToolSupport => "no_tool_support",
        })
    }

    pub fn list(&self) -> Result<Vec<AdventureInfo>, AppError> {
        Ok(lock(&self.store).list()?)
    }

    pub fn create(
        &self,
        title: &str,
        premise: &str,
        character: &str,
        (species, class): (Species, Class),
        about: About,
    ) -> Result<i64, AppError> {
        let mut store = lock(&self.store);
        let settings = store.settings()?.ok_or(AppError::new("missing_setup"))?;
        let (title, name) = (filled(title)?, filled(character)?);
        let character = Character { about: described(about)?, ..Character::create(name, species, class) };
        let state = GameState::new(settings.lang, premise.trim(), character);
        Ok(store.create(title, &state)?)
    }

    pub fn open(&self, id: i64) -> Result<OpenAdventure, AppError> {
        // Asked first: a turn that ends in between is then reported once too often, never missed.
        let running = lock(&self.playing).contains(&id);
        let (state, turns, pending) = lock(&self.store).load(id)?;
        Ok(OpenAdventure { running, view: state.player_view(), turns, pending_text: pending.map(|p| p.text) })
    }

    fn start_playing(&self, id: i64) -> Result<Playing<'_>, AppError> {
        if lock(&self.playing).insert(id) {
            Ok(Playing(&self.playing, id))
        } else {
            Err(AppError::new("turn_in_progress"))
        }
    }

    /// Changes the state outside a turn.
    fn change(
        &self,
        id: i64,
        change: impl FnOnce(&mut GameState) -> Result<(), AppError>,
    ) -> Result<PlayerView, AppError> {
        let _playing = self.start_playing(id)?;
        let mut store = lock(&self.store);
        let (mut state, ..) = store.load(id)?;
        change(&mut state)?;
        store.save_state(id, &state)?;
        Ok(state.player_view())
    }

    pub fn edit_journal(&self, id: i64, edit: JournalEdit) -> Result<PlayerView, AppError> {
        self.change(id, |state| Ok(state.edit_journal(edit)?))
    }

    pub fn wear(&self, id: i64, item: &str, on: bool) -> Result<PlayerView, AppError> {
        self.change(id, |state| Ok(state.wear(item, on)?))
    }

    /// Goes on with somebody else after the hero has died.
    pub fn succeed(&self, id: i64, mut heir: Heir) -> Result<PlayerView, AppError> {
        if let Heir::New { about, .. } = &mut heir {
            *about = described(std::mem::take(about))?;
        }
        let _playing = self.start_playing(id)?;
        let mut store = lock(&self.store);
        let (mut state, turns, _) = store.load(id)?;
        state.succeed(heir, turns.last().map_or(0, |t| t.no))?;
        store.save_state(id, &state)?;
        Ok(state.player_view())
    }

    pub fn fight(&self, id: i64, action: &FightAction) -> Result<FoughtTurn, AppError> {
        let mut events = vec![];
        let view = self.change(id, |state| {
            events = fight_act(state, action, &mut Dice::from_seed(rand::random()))?;
            Ok(())
        })?;
        Ok(FoughtTurn { view, events })
    }

    pub async fn play(
        &self,
        id: i64,
        text: &str,
        model: &dyn Model,
        on_event: &(dyn Fn(LiveMessage) + Send + Sync),
    ) -> Result<PlayedTurn, AppError> {
        let _playing = self.start_playing(id)?;

        let (state, turns, seed) = {
            let mut store = lock(&self.store);
            let (state, turns, _) = store.load(id)?;
            let text = check_input(&state, text)?;
            let seed = store.begin_turn(id, text, rand::random())?;
            (state, turns, seed)
        };
        let text = text.trim();
        let no = turns.last().map_or(0, |t| t.no) + 1;
        let history: Vec<PastTurn> =
            turns.into_iter().map(|t| PastTurn { player: t.player, narration: t.narration }).collect();
        let model = Counted { model, spent: Mutex::default() };
        let outcome = run_turn(&state, &history, text, seed, &model, &|e| {
            on_event(match e {
                LiveEvent::Text(text) => LiveMessage::Text { text },
                LiveEvent::Game(event) => LiveMessage::Game { event },
                LiveEvent::View(view) => LiveMessage::View { view },
            });
        })
        .await;
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(e) => {
                let mut state = state;
                state.usage += *lock(&model.spent);
                lock(&self.store).save_state(id, &state)?;
                return Err(e.into());
            }
        };
        lock(&self.store).commit_turn(id, text, &outcome)?;
        Ok(PlayedTurn {
            view: outcome.state.player_view(),
            turn: SavedTurn {
                no,
                player: text.to_owned(),
                narration: outcome.narration,
                events: outcome.events,
                usage: Some(outcome.usage),
            },
        })
    }
}
