//! Saves adventures and settings in SQLite. The API key never comes here.

mod schema;

use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use zar_ai::Usage;
use zar_session::{GameEvent, GameState, Lang, TurnOutcome};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    Deepseek,
    Anthropic,
    OpenaiCompat,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub provider: ProviderKind,
    pub base_url: String,
    pub model: String,
    pub lang: Lang,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AdventureInfo {
    pub id: i64,
    pub title: String,
    pub character: String,
    pub turns: u32,
    /// Milliseconds since 1970.
    pub updated_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SavedTurn {
    pub no: u32,
    pub player: String,
    pub narration: String,
    pub events: Vec<GameEvent>,
    /// Missing in turns played before tokens were counted.
    pub usage: Option<Usage>,
}

/// A turn that was started but never finished.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub seed: u64,
    pub text: String,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("the adventure does not exist")]
    NotFound,
    #[error("the database was written by a newer version")]
    NewerVersion,
    #[error("the database failed: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("a saved record cannot be read")]
    Corrupt,
}

type Result<T> = std::result::Result<T, StoreError>;

pub struct Store {
    db: Connection,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn to_json(value: &impl Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(|_| StoreError::Corrupt)
}

fn from_json<T: DeserializeOwned>(text: &str) -> Result<T> {
    serde_json::from_str(text).map_err(|_| StoreError::Corrupt)
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let mut db = Connection::open(path)?;
        db.pragma_update(None, "foreign_keys", true)?;
        schema::migrate(&mut db)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        Ok(Self { db })
    }

    pub fn settings(&self) -> Result<Option<Settings>> {
        let text: Option<String> = self
            .db
            .query_row("SELECT value FROM settings WHERE key = 'connection'", [], |r| r.get(0))
            .optional()?;
        text.map(|t| from_json(&t)).transpose()
    }

    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        self.db.execute(
            "INSERT INTO settings (key, value) VALUES ('connection', ?1)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [to_json(s)?],
        )?;
        Ok(())
    }

    pub fn create(&mut self, title: &str, state: &GameState) -> Result<i64> {
        self.db.execute(
            "INSERT INTO adventures (title, state_json, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
            params![title, to_json(state)?, now()],
        )?;
        Ok(self.db.last_insert_rowid())
    }

    /// Last played first.
    pub fn list(&self) -> Result<Vec<AdventureInfo>> {
        let mut query = self.db.prepare(
            "SELECT id, title, coalesce(CASE WHEN json_valid(state_json)
                        THEN json_extract(state_json, '$.character.name') END, ''),
                    (SELECT count(*) FROM turns WHERE adventure_id = adventures.id), updated_at
             FROM adventures ORDER BY updated_at DESC, id DESC",
        )?;
        let rows = query.query_map([], |r| {
            Ok(AdventureInfo {
                id: r.get(0)?,
                title: r.get(1)?,
                character: r.get(2)?,
                turns: r.get(3)?,
                updated_at: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn load(&self, id: i64) -> Result<(GameState, Vec<SavedTurn>, Option<Pending>)> {
        let state: String = self
            .db
            .query_row("SELECT state_json FROM adventures WHERE id = ?1", [id], |r| r.get(0))
            .optional()?
            .ok_or(StoreError::NotFound)?;
        let mut query = self.db.prepare(
            "SELECT no, player, narration, events_json, usage_json FROM turns WHERE adventure_id = ?1 ORDER BY no",
        )?;
        let rows = query.query_map([id], |r| {
            let text = |i| r.get::<_, String>(i);
            Ok((r.get::<_, u32>(0)?, text(1)?, text(2)?, text(3)?, r.get::<_, Option<String>>(4)?))
        })?;
        let mut turns = vec![];
        for row in rows {
            let (no, player, narration, events, usage) = row?;
            let usage = usage.map(|u| from_json(&u)).transpose()?;
            turns.push(SavedTurn { no, player, narration, events: from_json(&events)?, usage });
        }
        let pending = self
            .db
            .query_row("SELECT seed, player_text FROM pending_turns WHERE adventure_id = ?1", [id], |r| {
                Ok(Pending { seed: r.get::<_, i64>(0)?.cast_unsigned(), text: r.get(1)? })
            })
            .optional()?;
        Ok((from_json(&state)?, turns, pending))
    }

    /// Records what is about to be played and returns the seed to use. An
    /// unfinished turn keeps its seed whatever the new text says.
    pub fn begin_turn(&mut self, id: i64, text: &str, fresh_seed: u64) -> Result<u64> {
        let exists: bool =
            self.db
                .query_row("SELECT EXISTS (SELECT 1 FROM adventures WHERE id = ?1)", [id], |r| r.get(0))?;
        if !exists {
            return Err(StoreError::NotFound);
        }
        let seed: i64 = self.db.query_row(
            "INSERT INTO pending_turns (adventure_id, seed, player_text) VALUES (?1, ?2, ?3)
             ON CONFLICT (adventure_id) DO UPDATE SET player_text = excluded.player_text
             RETURNING seed",
            params![id, fresh_seed.cast_signed(), text],
            |r| r.get(0),
        )?;
        Ok(seed.cast_unsigned())
    }

    /// Saves a change made between turns. An unfinished turn stays as it is.
    pub fn save_state(&mut self, id: i64, state: &GameState) -> Result<()> {
        let changed = self.db.execute(
            "UPDATE adventures SET state_json = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, to_json(state)?, now()],
        )?;
        if changed == 0 { Err(StoreError::NotFound) } else { Ok(()) }
    }

    pub fn commit_turn(&mut self, id: i64, player: &str, o: &TurnOutcome) -> Result<()> {
        let tx = self.db.transaction()?;
        let changed = tx.execute(
            "UPDATE adventures SET state_json = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, to_json(&o.state)?, now()],
        )?;
        if changed == 0 {
            return Err(StoreError::NotFound);
        }
        tx.execute(
            "INSERT INTO turns (adventure_id, no, player, narration, events_json, usage_json)
             VALUES (?1, (SELECT coalesce(max(no), 0) + 1 FROM turns WHERE adventure_id = ?1), ?2, ?3, ?4, ?5)",
            params![id, player, o.narration, to_json(&o.events)?, to_json(&o.usage)?],
        )?;
        tx.execute("DELETE FROM pending_turns WHERE adventure_id = ?1", [id])?;
        tx.commit()?;
        Ok(())
    }
}
