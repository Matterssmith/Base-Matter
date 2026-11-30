//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use matter_base::InboundReplayStore;
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Barrier},
    thread,
};

const KEY: [u8; 32] = [0x72; 32];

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
fn import_preserves_fingerprints_and_rejects_wrong_key() {
    let dir = Temp::new();
    let sqlite = dir.0.join("old.db");
    let json = dir.0.join("replay.json");
    let old = InboundReplayStore::open(&sqlite, KEY).unwrap();
    assert!(old.claim("whatsapp", "socket", "event-1").unwrap());
    drop(old);
    let store = InboundReplayStore::import_sqlite_to_json(&sqlite, &json, KEY).unwrap();
    assert!(!store.claim("whatsapp", "socket", "event-1").unwrap());
    assert!(store.claim("whatsapp", "other", "event-1").unwrap());
    drop(store);
    assert!(InboundReplayStore::open_json(&json, [1; 32]).is_err());
    let store = InboundReplayStore::open_json(&json, KEY).unwrap();
    let before = fs::read(&json).unwrap();
    assert!(!store.claim("whatsapp", "socket", "event-1").unwrap());
    assert_eq!(fs::read(&json).unwrap(), before);
    assert!(!String::from_utf8(before).unwrap().contains("event-1"));
    assert!(InboundReplayStore::import_sqlite_to_json(&sqlite, &json, KEY).is_err());
    assert!(sqlite.is_file());
    assert_eq!(store.prune_before(i64::MAX).unwrap(), 2);
    assert!(store.claim("whatsapp", "socket", "event-1").unwrap());
    fs::write(&json, b"corrupt").unwrap();
    assert!(store.claim("whatsapp", "socket", "event-2").is_err());
    assert!(InboundReplayStore::open_json(&json, KEY).is_err());
    assert!(InboundReplayStore::initialize_json(&json, KEY).is_err());
}

#[test]
fn json_claim_has_one_winner_across_independent_handles() {
    let dir = Temp::new();
    let json = dir.0.join("replay.json");
    assert!(InboundReplayStore::open_json(&json, KEY).is_err());
    assert!(InboundReplayStore::initialize_json(&json, [0; 32]).is_err());
    let first = InboundReplayStore::initialize_json(&json, KEY).unwrap();
    let second = InboundReplayStore::open_json(&json, KEY).unwrap();
    let barrier = Arc::new(Barrier::new(3));
    let handles: Vec<_> = [first, second]
        .into_iter()
        .map(|store| {
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                store.claim("whatsapp", "socket", "same").unwrap()
            })
        })
        .collect();
    barrier.wait();
    let winners = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .filter(|won| *won)
        .count();
    assert_eq!(winners, 1);
}
