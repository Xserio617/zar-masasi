use rusqlite::Connection;

use crate::StoreError;

/// Each entry moves the database one version up. Never edit a released entry.
const MIGRATIONS: &[&str] = &[
    "
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE adventures (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    state_json TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE turns (
    adventure_id INTEGER NOT NULL REFERENCES adventures(id) ON DELETE CASCADE,
    no INTEGER NOT NULL,
    player TEXT NOT NULL,
    narration TEXT NOT NULL,
    events_json TEXT NOT NULL,
    PRIMARY KEY (adventure_id, no)
);
CREATE TABLE pending_turns (
    adventure_id INTEGER PRIMARY KEY REFERENCES adventures(id) ON DELETE CASCADE,
    seed INTEGER NOT NULL,
    player_text TEXT NOT NULL
);
",
    "ALTER TABLE turns ADD COLUMN usage_json TEXT;",
];

pub(crate) fn migrate(db: &mut Connection) -> Result<(), StoreError> {
    let version: u32 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let version = version as usize;
    if version > MIGRATIONS.len() {
        return Err(StoreError::NewerVersion);
    }
    for (done, sql) in MIGRATIONS.iter().enumerate().skip(version) {
        let tx = db.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", done as i64 + 1)?;
        tx.commit()?;
    }
    Ok(())
}
