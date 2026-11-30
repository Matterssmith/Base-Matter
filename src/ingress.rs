/*
 * Matter-Base — Authenticated platform ingress and replay protection.
 *
 * Créditos:
 * Hecho por Lournyx Matterssmith [Lou-Nyx].
 */

use crate::control::{ControlDispatcher, DispatchResult};
use crate::json_store::JsonStore;
use crate::msel_bridge::{MselCommandRunner, MselMessageEvent};
use anyhow::{anyhow, bail, Result};
use hmac::{Hmac, Mac};
use rusqlite::{params, Connection, OpenFlags, TransactionBehavior};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::HashSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

const MAX_EVENT_BYTES: usize = 16 * 1024;
const MAX_EVENT_ID_BYTES: usize = 256;
const MAX_CONTEXT_BYTES: usize = 128;
const MAX_REPLAY_RECORDS: i64 = 100_000;

/// Untrusted incoming provider payload. It contains NO authenticated actor
/// or socket identity; the application verifier must independently derive
/// those from an authenticated provider connection.
#[derive(Debug, Clone)]
pub struct InboundEvent {
    pub platform: String,
    pub event_id: String,
    pub text: String,
}

impl InboundEvent {
    fn validate(&self) -> Result<()> {
        validate_platform(&self.platform)?;
        if self.event_id.is_empty()
            || self.event_id.len() > MAX_EVENT_ID_BYTES
            || self.event_id.chars().any(char::is_control)
            || self.text.is_empty()
            || self.text.len() > MAX_EVENT_BYTES
        {
            bail!("Invalid inbound event");
        }
        Ok(())
    }
}

/// Trusted data derived from the provider's verified connection and subject.
#[derive(Debug, Clone)]
pub struct VerifiedIngress {
    pub platform: String,
    pub socket_id: String,
    pub actor_id: String,
    pub source_id: String,
    pub group_id: Option<String>,
}

impl VerifiedIngress {
    fn validate(&self) -> Result<()> {
        validate_platform(&self.platform)?;
        validate_context(&self.socket_id)?;
        validate_context(&self.actor_id)?;
        validate_context(&self.source_id)?;
        if let Some(group) = &self.group_id {
            validate_context(group)?;
        }
        Ok(())
    }
}

/// The provider adapter MUST verify webhook signatures or the live connection
/// identity. Claimed user IDs in event text are never trusted.
pub trait InboundAuthenticator: Send + Sync {
    fn authenticate(&self, event: &InboundEvent) -> Result<VerifiedIngress>;
}

/// Required consent, ownership, connection generation and platform policy.
/// Runs BEFORE replay claim or bot handler, including on control commands.
pub trait InboundAdmission: Send + Sync {
    fn authorize(&self, event: &InboundEvent, trusted: &VerifiedIngress) -> Result<()>;
}

/// Durable HMAC-keyed replay guard. The secret is injected by the application
/// and never persisted. All processes must share the SAME active key while
/// enforcing a retention window. Rotations and pruning require coordination.
pub struct InboundReplayStore {
    backend: ReplayBackend,
    key: Zeroizing<[u8; 32]>,
}

enum ReplayBackend {
    Sqlite(Mutex<Connection>),
    Json(JsonStore),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplayState {
    version: u32,
    key_tag: String,
    records: Vec<ReplayRecord>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct ReplayRecord {
    fingerprint: String,
    recorded_at: i64,
}

fn replay_key_tag(key: &[u8; 32]) -> Result<String> {
    if key.iter().all(|byte| *byte == 0) {
        bail!("Invalid replay binding key");
    }
    let mut mac = Hmac::<Sha256>::new_from_slice(key)
        .map_err(|_| anyhow!("Replay key binding unavailable"))?;
    mac.update(b"matter-inbound-replay-json-key-v1\0");
    Ok(hex::encode(mac.finalize().into_bytes()))
}

fn validate_replay_state(state: &ReplayState, key: &[u8; 32]) -> Result<()> {
    let tag = replay_key_tag(key)?;
    if state.version != 1
        || state.records.len() > MAX_REPLAY_RECORDS as usize
        || !bool::from(state.key_tag.as_bytes().ct_eq(tag.as_bytes()))
    {
        bail!("Invalid inbound replay JSON or key binding");
    }
    let mut unique = HashSet::with_capacity(state.records.len());
    for record in &state.records {
        if record.fingerprint.len() != 64
            || !record
                .fingerprint
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || !unique.insert(record.fingerprint.as_str())
        {
            bail!("Invalid or duplicate inbound replay fingerprint");
        }
    }
    Ok(())
}

impl InboundReplayStore {
    pub fn open(path: impl AsRef<Path>, key: [u8; 32]) -> Result<Self> {
        let connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        // WAL avoids rollback-journal churn while FULL preserves durable
        // replay claims across process crashes and power loss.
        connection.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;")?;
        Self::from_connection(connection, key)
    }

    /// Explicitly open an existing JSON store. Never create missing state.
    pub fn open_json(path: impl AsRef<Path>, key: [u8; 32]) -> Result<Self> {
        let store = JsonStore::new(path)?;
        validate_replay_state(&store.snapshot::<ReplayState>()?, &key)?;
        Ok(Self {
            backend: ReplayBackend::Json(store),
            key: Zeroizing::new(key),
        })
    }

    /// Create an empty store only for a genuinely new replay domain.
    pub fn initialize_json(path: impl AsRef<Path>, key: [u8; 32]) -> Result<Self> {
        let store = JsonStore::new(path)?;
        store.initialize(&ReplayState {
            version: 1,
            key_tag: replay_key_tag(&key)?,
            records: Vec::new(),
        })?;
        Ok(Self {
            backend: ReplayBackend::Json(store),
            key: Zeroizing::new(key),
        })
    }

    /// Offline import: stop all source writers and retain the same replay key.
    /// A legacy SQLite database cannot attest that the supplied key is correct.
    /// Never overwrite the target or delete the original.
    pub fn import_sqlite_to_json(
        source: impl AsRef<Path>,
        target: impl AsRef<Path>,
        key: [u8; 32],
    ) -> Result<Self> {
        let key_tag = replay_key_tag(&key)?;
        let connection = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        let mut statement = connection.prepare(
            "SELECT fingerprint, recorded_at FROM inbound_replay ORDER BY fingerprint LIMIT 100001",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(ReplayRecord {
                fingerprint: row.get(0)?,
                recorded_at: row.get(1)?,
            })
        })?;
        let state = ReplayState {
            version: 1,
            key_tag,
            records: rows.collect::<rusqlite::Result<Vec<_>>>()?,
        };
        validate_replay_state(&state, &key)?;
        let store = JsonStore::new(target)?;
        store.initialize(&state)?;
        let persisted = store.snapshot::<ReplayState>()?;
        validate_replay_state(&persisted, &key)?;
        if persisted.records != state.records {
            bail!("Inbound replay import verification failed");
        }
        Ok(Self {
            backend: ReplayBackend::Json(store),
            key: Zeroizing::new(key),
        })
    }

    pub fn in_memory(key: [u8; 32]) -> Result<Self> {
        Self::from_connection(Connection::open_in_memory()?, key)
    }

    fn from_connection(connection: Connection, key: [u8; 32]) -> Result<Self> {
        if key.iter().all(|byte| *byte == 0) {
            bail!("Invalid replay binding key");
        }
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS inbound_replay(
                 fingerprint TEXT PRIMARY KEY NOT NULL,
                 recorded_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_inbound_replay_time
                 ON inbound_replay(recorded_at);",
        )?;
        Ok(Self {
            backend: ReplayBackend::Sqlite(Mutex::new(connection)),
            key: Zeroizing::new(key),
        })
    }

    /// Returns false for a repeated event. The claim occurs before handler
    /// side effects; failures leave uncertain effects and must not be retried
    /// blindly. Exhausted storage fails closed until trusted pruning occurs.
    pub fn claim(&self, platform: &str, socket: &str, event_id: &str) -> Result<bool> {
        validate_platform(platform)?;
        validate_context(socket)?;
        if event_id.is_empty()
            || event_id.len() > MAX_EVENT_ID_BYTES
            || event_id.chars().any(char::is_control)
        {
            bail!("Invalid replay identifier");
        }
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.key[..])
            .map_err(|_| anyhow!("Replay fingerprint unavailable"))?;
        mac.update(b"matter-inbound-replay-v1\0");
        for part in [platform.as_bytes(), socket.as_bytes(), event_id.as_bytes()] {
            mac.update(&(part.len() as u32).to_be_bytes());
            mac.update(part);
        }
        let fingerprint = hex::encode(mac.finalize().into_bytes());
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        let connection = match &self.backend {
            ReplayBackend::Sqlite(connection) => connection,
            ReplayBackend::Json(store) => {
                return store.transaction_if_changed(|state: &mut ReplayState| {
                    validate_replay_state(state, &self.key)?;
                    if state
                        .records
                        .iter()
                        .any(|record| record.fingerprint == fingerprint)
                    {
                        return Ok((false, false));
                    }
                    if state.records.len() >= MAX_REPLAY_RECORDS as usize {
                        bail!("Inbound replay capacity exhausted");
                    }
                    state.records.push(ReplayRecord {
                        fingerprint,
                        recorded_at: now,
                    });
                    Ok((true, true))
                });
            }
        };
        let mut connection = connection
            .lock()
            .map_err(|_| anyhow!("Inbound replay store unavailable"))?;
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let existing: i64 = tx.query_row(
            "SELECT COUNT(*) FROM inbound_replay WHERE fingerprint=?1",
            params![fingerprint],
            |row| row.get(0),
        )?;
        if existing != 0 {
            return Ok(false);
        }
        let count: i64 =
            tx.query_row("SELECT COUNT(*) FROM inbound_replay", [], |row| row.get(0))?;
        if count >= MAX_REPLAY_RECORDS {
            bail!("Inbound replay capacity exhausted");
        }
        tx.execute(
            "INSERT INTO inbound_replay(fingerprint,recorded_at)
             VALUES(?1,?2)",
            params![fingerprint, now],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// Retention must be configured by trusted host policy; pruning reopens
    /// the replay window and requires provider delivery idempotency controls.
    pub fn prune_before(&self, timestamp: i64) -> Result<usize> {
        let connection = match &self.backend {
            ReplayBackend::Sqlite(connection) => connection,
            ReplayBackend::Json(store) => {
                return store.transaction_if_changed(|state: &mut ReplayState| {
                    validate_replay_state(state, &self.key)?;
                    let before = state.records.len();
                    state
                        .records
                        .retain(|record| record.recorded_at >= timestamp);
                    let removed = before - state.records.len();
                    Ok((removed, removed != 0))
                });
            }
        };
        let mut connection = connection
            .lock()
            .map_err(|_| anyhow!("Inbound replay store unavailable"))?;
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let removed = tx.execute(
            "DELETE FROM inbound_replay WHERE recorded_at < ?1",
            params![timestamp],
        )?;
        tx.commit()?;
        Ok(removed)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum InboundOutcome {
    Duplicate,
    Dispatched(DispatchResult),
}

#[derive(Debug, PartialEq, Eq)]
pub enum MselInboundOutcome {
    Duplicate,
    /// Authorized reply data only; the caller must independently authorize
    /// any actual WhatsApp send through its trusted transport.
    Replies(Vec<String>),
}

/// Trusted callback gateway. No provider authenticator or admission policy
/// is bundled. The replay claim precedes command effects; a crash after
/// claiming may need manual reconciliation, not automatic re-execution.
pub struct InboundGateway {
    authenticate: Arc<dyn InboundAuthenticator>,
    admission: Arc<dyn InboundAdmission>,
    replay: Arc<InboundReplayStore>,
    control: Arc<ControlDispatcher>,
}

impl InboundGateway {
    pub fn new(
        authenticate: Arc<dyn InboundAuthenticator>,
        admission: Arc<dyn InboundAdmission>,
        replay: Arc<InboundReplayStore>,
        control: Arc<ControlDispatcher>,
    ) -> Self {
        Self {
            authenticate,
            admission,
            replay,
            control,
        }
    }

    /// Separate bot route. Never call ingest() and ingest_msel() for the same
    /// message: both claim the same durable replay fingerprint.
    ///
    /// The installed InboundAuthenticator MUST attest the provider, and
    /// InboundAdmission MUST check consent, socket, bot-on state, group policy
    /// and message.read/reply permissions before the MSEL interpreter runs.
    /// This method does not transmit any output or handle =/> control input.
    pub fn ingest_msel(
        &self,
        event: &InboundEvent,
        runner: &MselCommandRunner,
    ) -> Result<MselInboundOutcome> {
        event.validate()?;
        if event.text.starts_with("=/>") {
            bail!("MSEL cannot handle global control commands");
        }
        let trusted = catch_unwind(AssertUnwindSafe(|| self.authenticate.authenticate(event)))
            .map_err(|_| anyhow!("Inbound authentication denied"))?
            .map_err(|_| anyhow!("Inbound authentication denied"))?;
        trusted.validate()?;
        if trusted.platform != event.platform {
            bail!("Inbound provider identity mismatch");
        }
        catch_unwind(AssertUnwindSafe(|| {
            self.admission.authorize(event, &trusted)
        }))
        .map_err(|_| anyhow!("Inbound admission denied"))?
        .map_err(|_| anyhow!("Inbound admission denied"))?;
        if !self
            .replay
            .claim(&trusted.platform, &trusted.socket_id, &event.event_id)?
        {
            return Ok(MselInboundOutcome::Duplicate);
        }
        let data = MselMessageEvent {
            provider: &trusted.platform,
            chat: trusted.group_id.as_deref().unwrap_or(&trusted.source_id),
            sender: &trusted.source_id,
            message_id: &event.event_id,
            text: &event.text,
        };
        let replies = runner.execute(&data)?;
        Ok(MselInboundOutcome::Replies(replies))
    }

    pub fn ingest(&self, event: &InboundEvent) -> Result<InboundOutcome> {
        event.validate()?;
        let trusted = catch_unwind(AssertUnwindSafe(|| self.authenticate.authenticate(event)))
            .map_err(|_| anyhow!("Inbound authentication denied"))?
            .map_err(|_| anyhow!("Inbound authentication denied"))?;
        trusted.validate()?;
        if trusted.platform != event.platform {
            bail!("Inbound provider identity mismatch");
        }
        catch_unwind(AssertUnwindSafe(|| {
            self.admission.authorize(event, &trusted)
        }))
        .map_err(|_| anyhow!("Inbound admission denied"))?
        .map_err(|_| anyhow!("Inbound admission denied"))?;
        if !self
            .replay
            .claim(&trusted.platform, &trusted.socket_id, &event.event_id)?
        {
            return Ok(InboundOutcome::Duplicate);
        }
        self.control
            .dispatch(
                &trusted.socket_id,
                &trusted.actor_id,
                &trusted.source_id,
                trusted.group_id.as_deref(),
                &event.text,
            )
            .map(InboundOutcome::Dispatched)
    }
}

fn validate_platform(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        bail!("Invalid inbound platform");
    }
    Ok(())
}

fn validate_context(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > MAX_CONTEXT_BYTES
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:@/-".contains(&byte))
    {
        bail!("Invalid authenticated ingress context");
    }
    Ok(())
}
