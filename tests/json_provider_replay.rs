//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use matter_base::security::{
    JsonProviderAssertionReplayStore, ProviderAssertionReplayStore,
    SqliteProviderAssertionReplayStore,
};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Barrier},
    thread,
};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let mut random = [0u8; 16];
        getrandom::fill(&mut random).unwrap();
        let path = std::env::temp_dir().join(hex::encode(random));
        fs::create_dir(&path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        Self(fs::canonicalize(path).unwrap())
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn import_restart_and_corruption_fail_closed() {
    let dir = Temp::new();
    let sqlite = dir.0.join("old.db");
    let json = dir.0.join("new.json");
    let old = SqliteProviderAssertionReplayStore::open(&sqlite).unwrap();
    old.record_once("vault", "audience", "id", 200, 100, 1)
        .unwrap();
    drop(old);
    let store = JsonProviderAssertionReplayStore::import_sqlite(&sqlite, &json).unwrap();
    drop(store);
    let store = JsonProviderAssertionReplayStore::open(&json).unwrap();
    assert!(store
        .record_once("vault", "audience", "id", 201, 101, 1)
        .is_err());
    assert!(store
        .record_once("vault", "audience", "other", 201, 101, 1)
        .is_err());
    store
        .record_once("vault", "audience", "other", 300, 201, 1)
        .unwrap();
    assert!(JsonProviderAssertionReplayStore::import_sqlite(&sqlite, &json).is_err());
    fs::write(&json, b"corrupt").unwrap();
    assert!(JsonProviderAssertionReplayStore::open(&json).is_err());
    assert!(store
        .record_once("vault", "audience", "new", 400, 301, 1)
        .is_err());
    assert!(JsonProviderAssertionReplayStore::initialize(&json).is_err());
    assert!(sqlite.exists());
}

#[test]
fn independent_handles_reject_simultaneous_replay() {
    let dir = Temp::new();
    let json = dir.0.join("replay.json");
    let first = JsonProviderAssertionReplayStore::initialize(&json).unwrap();
    let second = JsonProviderAssertionReplayStore::open(&json).unwrap();
    let barrier = Arc::new(Barrier::new(3));
    let handles: Vec<_> = [first, second]
        .into_iter()
        .map(|store| {
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                store.record_once("vault", "audience", "same", 200, 100, 10)
            })
        })
        .collect();
    barrier.wait();
    let successes = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .filter(Result::is_ok)
        .count();
    assert_eq!(successes, 1);
}
