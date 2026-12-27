use std::path::PathBuf;

use rusqlite::Connection;
use tempfile::TempDir;
use zar_ai::Usage;
use zar_rules::Character;
use zar_session::*;
use zar_storage::*;

struct Disk(#[allow(dead_code)] TempDir, PathBuf);
impl Disk {
    fn new() -> Self {
        let d = TempDir::new().unwrap();
        let p = d.path().join("test.db");
        Self(d, p)
    }
    fn open(&self) -> Store {
        Store::open(&self.1).unwrap()
    }
}
fn state() -> GameState {
    GameState::new(Lang::Tr, "Liman", Character::starter("Işıl"))
}
const USAGE: Usage = Usage { input_tokens: 9, output_tokens: 2, cached_tokens: 5 };
fn outcome(hp: i32) -> TurnOutcome {
    let mut state = state();
    state.character.hp = hp;
    state.secrets.push(Secret { id: 1, text: "gizli".into(), revealed: false });
    TurnOutcome {
        state,
        narration: format!("can {hp}"),
        events: vec![GameEvent::DeathSave { roll: 7 }],
        usage: USAGE,
    }
}

#[test]
fn survives_reopen() {
    let disk = Disk::new();
    let mut s = disk.open();
    let id = s.create("Sis", &state()).unwrap();
    for hp in [9, 4] {
        s.begin_turn(id, "bak", 1).unwrap();
        s.commit_turn(id, "bak", &outcome(hp)).unwrap();
    }
    drop(s);
    let (got, turns, pending) = disk.open().load(id).unwrap();
    assert_eq!(got, outcome(4).state);
    assert_eq!(
        turns.iter().map(|t| (t.no, t.narration.as_str())).collect::<Vec<_>>(),
        [(1, "can 9"), (2, "can 4")]
    );
    assert_eq!((turns[1].player.as_str(), &turns[1].events), ("bak", &outcome(4).events));
    assert_eq!(turns[1].usage, Some(USAGE));
    assert_eq!(pending, None);
}

/// Turns saved before tokens were counted stay readable.
#[test]
fn a_database_from_the_first_version_opens() {
    let disk = Disk::new();
    let mut s = disk.open();
    let id = s.create("Sis", &state()).unwrap();
    s.commit_turn(id, "bak", &outcome(9)).unwrap();
    drop(s);
    let db = Connection::open(&disk.1).unwrap();
    db.execute_batch("ALTER TABLE turns DROP COLUMN usage_json; PRAGMA user_version = 1;").unwrap();
    drop(db);
    let (_, turns, _) = disk.open().load(id).unwrap();
    assert_eq!((turns[0].narration.as_str(), turns[0].usage), ("can 9", None));
}

#[test]
fn retry_reuses_seed() {
    let mut s = Disk::new().open();
    let id = s.create("Sis", &state()).unwrap();
    assert_eq!(s.begin_turn(id, "a", 1).unwrap(), 1);
    assert_eq!(s.begin_turn(id, "b", 2).unwrap(), 1);
    assert_eq!(s.load(id).unwrap().2, Some(Pending { seed: 1, text: "b".into() }));
    s.commit_turn(id, "b", &outcome(5)).unwrap();
    assert_eq!(s.begin_turn(id, "c", 3).unwrap(), 3);
}

#[test]
fn large_seed_round_trips() {
    let mut s = Disk::new().open();
    let id = s.create("Sis", &state()).unwrap();
    s.begin_turn(id, "a", u64::MAX).unwrap();
    assert_eq!(s.begin_turn(id, "a", 1).unwrap(), u64::MAX);
}

#[test]
fn pending_text_survives_reopen() {
    let disk = Disk::new();
    let mut s = disk.open();
    let id = s.create("Sis", &state()).unwrap();
    s.begin_turn(id, "yarım kalan", 8).unwrap();
    drop(s);
    let (got, turns, pending) = disk.open().load(id).unwrap();
    assert_eq!(pending, Some(Pending { seed: 8, text: "yarım kalan".into() }));
    assert_eq!((got, turns.len()), (state(), 0));
}

#[test]
fn commit_is_atomic() {
    let disk = Disk::new();
    let mut s = disk.open();
    let id = s.create("Sis", &state()).unwrap();
    s.begin_turn(id, "a", 1).unwrap();
    // The state is written first; make the later step fail.
    let raw = Connection::open(&disk.1).unwrap();
    raw.execute_batch(
        "CREATE TRIGGER boom BEFORE DELETE ON pending_turns BEGIN SELECT RAISE(ABORT, 'x'); END",
    )
    .unwrap();
    assert!(s.commit_turn(id, "a", &outcome(1)).is_err());
    let (got, turns, pending) = s.load(id).unwrap();
    assert_eq!((got, turns.len(), pending.is_some()), (state(), 0, true));
}

#[test]
fn newer_schema_is_refused() {
    let disk = Disk::new();
    drop(disk.open());
    Connection::open(&disk.1).unwrap().pragma_update(None, "user_version", 999).unwrap();
    assert!(matches!(Store::open(&disk.1), Err(StoreError::NewerVersion)));
    let v: i64 =
        Connection::open(&disk.1).unwrap().pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
    assert_eq!(v, 999);
}

#[test]
fn damaged_state_is_corrupt() {
    let disk = Disk::new();
    let id = disk.open().create("Sis", &state()).unwrap();
    Connection::open(&disk.1).unwrap().execute("UPDATE adventures SET state_json = '{'", []).unwrap();
    assert!(matches!(disk.open().load(id), Err(StoreError::Corrupt)));
}

#[test]
fn list_orders_by_last_played() {
    let disk = Disk::new();
    let mut s = disk.open();
    let a = s.create("A", &state()).unwrap();
    let b = s.create("B", &state()).unwrap();
    let raw = Connection::open(&disk.1).unwrap();
    raw.execute("UPDATE adventures SET updated_at = 1000", []).unwrap();
    s.begin_turn(a, "x", 1).unwrap();
    s.commit_turn(a, "x", &outcome(3)).unwrap();
    let list = s.list().unwrap();
    assert_eq!(list.iter().map(|i| i.id).collect::<Vec<_>>(), [a, b]);
    assert_eq!((list[0].title.as_str(), list[0].character.as_str(), list[0].turns), ("A", "Işıl", 1));
    assert!(list[0].updated_at > 1000);
}

#[test]
fn missing_adventure_is_not_found() {
    let mut s = Disk::new().open();
    assert!(matches!(s.load(9), Err(StoreError::NotFound)));
    assert!(matches!(s.begin_turn(9, "a", 1), Err(StoreError::NotFound)));
    assert!(matches!(s.commit_turn(9, "a", &outcome(1)), Err(StoreError::NotFound)));
}

#[test]
fn settings_round_trip() {
    let disk = Disk::new();
    let s = disk.open();
    assert_eq!(s.settings().unwrap(), None);
    for (provider, lang) in [(ProviderKind::Anthropic, Lang::Tr), (ProviderKind::OpenaiCompat, Lang::En)] {
        let want = Settings { provider, base_url: "https://x".into(), model: "m".into(), lang };
        s.save_settings(&want).unwrap();
        assert_eq!(disk.open().settings().unwrap(), Some(want));
    }
}
