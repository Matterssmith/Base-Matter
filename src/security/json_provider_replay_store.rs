//! JSON backend for provider assertion replay protection, opt-in.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use crate::{json_store::JsonStore, security::ProviderAssertionReplayStore};
use anyhow::{bail, Result};
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

const MAX_ENTRIES: usize = 65_536;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    vault_id: String,
    audience: String,
    assertion_id: String,
    expires_at: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    version: u32,
    entries: Vec<Entry>,
}

fn valid_identifier(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 128 && !value.chars().any(char::is_control)
}

fn validate(state: &State) -> Result<()> {
    if state.version != 1 || state.entries.len() > MAX_ENTRIES {
        bail!("Invalid replay JSON version or capacity");
    }
    let mut keys = HashSet::new();
    for entry in &state.entries {
        if !valid_identifier(&entry.vault_id)
            || !valid_identifier(&entry.audience)
            || !valid_identifier(&entry.assertion_id)
            || !keys.insert((&entry.vault_id, &entry.audience, &entry.assertion_id))
        {
            bail!("Invalid or duplicate replay JSON entry");
        }
    }
    Ok(())
}

pub struct JsonProviderAssertionReplayStore {
    store: JsonStore,
}

impl JsonProviderAssertionReplayStore {
    pub fn initialize(path: impl AsRef<Path>) -> Result<Self> {
        let store = JsonStore::new(path)?;
        store.initialize(&State {
            version: 1,
            entries: Vec::new(),
        })?;
        Ok(Self { store })
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let store = JsonStore::new(path)?;
        validate(&store.snapshot::<State>()?)?;
        Ok(Self { store })
    }

    /// Offline import only: the operator MUST stop all source writers first.
    /// A new target is required. No modification or deletion of SQLite.
    pub fn import_sqlite(source: impl AsRef<Path>, target: impl AsRef<Path>) -> Result<Self> {
        let connection = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut statement = connection.prepare(
            "SELECT vault_id, audience, assertion_id, expires_at FROM provider_assertion_replays ORDER BY vault_id, audience, assertion_id LIMIT 65537",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(Entry {
                vault_id: row.get(0)?,
                audience: row.get(1)?,
                assertion_id: row.get(2)?,
                expires_at: row.get(3)?,
            })
        })?;
        let state = State {
            version: 1,
            entries: rows.collect::<rusqlite::Result<Vec<_>>>()?,
        };
        validate(&state)?;
        let store = JsonStore::new(target)?;
        store.initialize(&state)?;
        Ok(Self { store })
    }
}

impl ProviderAssertionReplayStore for JsonProviderAssertionReplayStore {
    fn record_once(
        &self,
        vault_id: &str,
        audience: &str,
        assertion_id: &str,
        expires_at: i64,
        now: i64,
        capacity: usize,
    ) -> Result<()> {
        if !valid_identifier(vault_id)
            || !valid_identifier(audience)
            || !valid_identifier(assertion_id)
            || expires_at <= now
            || capacity == 0
        {
            bail!("Invalid replay record");
        }
        self.store.transaction(|state: &mut State| {
            validate(state)?;
            state.entries.retain(|entry| entry.expires_at > now);
            let scope = |entry: &&Entry| entry.vault_id == vault_id && entry.audience == audience;
            if state
                .entries
                .iter()
                .filter(scope)
                .any(|entry| entry.assertion_id == assertion_id)
            {
                bail!("Provider assertion replay detected");
            }
            if state.entries.iter().filter(scope).count() >= capacity
                || state.entries.len() >= MAX_ENTRIES
            {
                bail!("Provider replay capacity reached");
            }
            state.entries.push(Entry {
                vault_id: vault_id.to_owned(),
                audience: audience.to_owned(),
                assertion_id: assertion_id.to_owned(),
                expires_at,
            });
            Ok(())
        })
    }
}
