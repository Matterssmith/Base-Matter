//! Matter Capture Engine: explicit, bounded private research; no code execution.
//! Hecho por Lournyx Matterssmith [Lou-Nyx].
//! Design reference: IDKBOT .ext, supplied 2026-12-07 (Go, not copied).
use anyhow::{anyhow, bail, Result};
use baileys_rs::{proto::Message, types::WaMessage};
use matter_baileys_rust::control::Config;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::{BTreeSet, VecDeque}, fs::{self, OpenOptions}, io::{Read, Write}, path::{Path, PathBuf}, time::{Duration, Instant}};

const LIMIT: usize = 128;
const MAX_CODE: usize = 8192;
const MAX_RECORD: usize = 32768;
const MAX_RICH: usize = 2 * 1024 * 1024;
const TTL: Duration = Duration::from_secs(900);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Shape {
    fields: BTreeSet<String>,
    sections: usize,
    screens: usize,
    bytes: usize,
    limited: bool,
}

fn restricted(m: &Message) -> bool {
    m.view_once_message.is_some() || m.view_once_message_v2.is_some()
        || m.view_once_message_v2_extension.is_some() || m.ephemeral_message.is_some()
        || m.protocol_message.is_some() || m.edited_message.is_some()
        || m.limit_sharing_message.is_some()
}
fn shape(m: &Message) -> Option<Shape> {
    if restricted(m) { return None; }
    let mut s = Shape::default();
    let mut inner = m;
    if let Some(wrapper) = &m.bot_forwarded_message {
        s.fields.insert("botForwardedMessage".into());
        inner = wrapper.message.as_deref()?;
        if restricted(inner) || inner.bot_forwarded_message.is_some() { return None; }
    }
    let rich = inner.rich_response_message.as_ref()?;
    s.fields.insert("richResponseMessage".into());
    if m.message_context_info.is_some() { s.fields.insert("messageContextInfo".into()); }
    if m.message_context_info.as_ref().is_some_and(|c| c.bot_metadata.is_some()) {
        s.fields.insert("botMetadata".into());
    }
    if rich.context_info.is_some() { s.fields.insert("contextInfo".into()); }
    if !rich.submessages.is_empty() { s.fields.insert("submessages".into()); }
    let Some(data) = rich.unified_response.as_ref().and_then(|u| u.data.as_ref()) else { return Some(s); };
    s.fields.insert("unifiedResponse".into());
    s.bytes = data.len();
    if data.len() > MAX_RICH { s.limited = true; return Some(s); }
    let Ok(root) = serde_json::from_slice::<Value>(data) else { s.limited = true; return Some(s); };
    if !root.is_object() { s.limited = true; return Some(s); }
    s.sections = root.get("sections").and_then(Value::as_array).map_or(0, Vec::len);
    s.screens = root.get("embedded_screens").and_then(Value::as_array).map_or(0, Vec::len);
    // Only known schema labels and fixed field names. Never preserve arbitrary
    // strings, HTML, identifiers, URLs, forwarded identities, secrets or values.
    let mut todo = vec![(&root, 0usize)];
    let mut visited = 0;
    while let Some((v, depth)) = todo.pop() {
        visited += 1;
        if depth > 32 || visited > 8000 { s.limited = true; break; }
        if let Some(o) = v.as_object() {
            for key in ["sections", "embedded_screens", "footer_sections", "tabs", "view_model", "primitive", "payload", "step_entries", "trusted_sources", "url"] {
                if o.contains_key(key) { s.fields.insert(key.into()); }
            }
            if let Some(name) = o.get("__typename").and_then(Value::as_str) {
                if matches!(name, "GenAIUnifiedResponse" | "GenAIUnifiedResponseSection" | "GenAISingleLayoutViewModel" | "FOAHtmlPrimitiveDemoDONOTUSE" | "GenAIaeacdsnwHtmlPrimitive" | "FOAIDNixelButtonSheets" | "GenAIMarkdownTextUXPrimitive" | "GenAIMetadataTextPrimitive") {
                    s.fields.insert(name.into());
                }
            }
            // Do not inspect arbitrary user content nested under payload.
            for (key, value) in o {
                if matches!(key.as_str(), "sections" | "embedded_screens" | "footer_sections" | "content" | "tabs" | "view_model" | "primitive" | "primitives") {
                    if todo.len() >= 8000 { s.limited = true; break; }
                    todo.push((value, depth + 1));
                }
            }
        } else if let Some(a) = v.as_array() {
            for item in a.iter().take(256) { todo.push((item, depth+1)); }
            if a.len() > 256 { s.limited = true; }
        }
    }
    Some(s)
}

#[derive(Default)]
pub struct Cache(VecDeque<(String, String, Instant, Shape)>);
impl Cache {
    pub fn observe(&mut self, chat: &str, message: &WaMessage) {
        let now = Instant::now();
        self.0.retain(|(_, _, at, _)| now.saturating_duration_since(*at) < TTL);
        let Some(id) = message.key.id.as_deref().filter(|id| !id.is_empty() && id.len() <= 256) else { return; };
        let Some(s) = message.message.as_ref().and_then(|m| shape(m)) else { return; };
        self.0.retain(|(c, i, _, _)| c != chat || i != id);
        if self.0.len() >= 120 { self.0.pop_front(); }
        self.0.push_back((chat.into(), id.into(), now, s));
    }
    fn get(&self, chat: &str, id: &str) -> Option<Shape> {
        self.0.iter().rev().find(|(c, i, at, _)| c == chat && i == id && at.elapsed() < TTL).map(|(_,_,_,s)| s.clone())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Record {
    version: u8,
    id: String,
    fingerprint: String,
    original: Option<Shape>,
    quoted: Option<Shape>,
    code: Option<String>,
    features: BTreeSet<String>,
}

fn code_features(code: &str) -> BTreeSet<String> {
    let lower = code.to_ascii_lowercase();
    ["html", "<style", "<script", "airich", "richresponse", "embedded_screens", "unifiedresponse", "serde_json", "relaymessage", "send_message", "fn ", "function ", "const ", "import ", "async ", "let ", "def ", "func ", "class ", "package ", "return ", "console.log(", "print(", "println!(", "fmt.print", "cargo ", "npm ", "select ", "=>", "pub struct", "impl ", "#include", "using ", "export ", "require(", "document.", "window."]
        .into_iter().filter(|feature| lower.contains(feature)).map(str::to_owned).collect()
}

// The reply is the explicit archival request; default mode recognizes code
// even if the sender did not format it as a fenced Markdown block.
fn looks_like_code(code: &str) -> bool {
    let lower = code.to_ascii_lowercase();
    if code.starts_with("```") { return true; }
    if lower.starts_with('<') && lower.contains('>') { return true; }
    if (lower.starts_with('{') || lower.starts_with('[')) && serde_json::from_str::<Value>(code).is_ok() { return true; }
    if ["console.log(", "print(", "println!(", "fmt.print", "require(", "document.", "window.", "relaymessage(", "send_message(", "api::", "#include "].iter().any(|x| lower.contains(x)) { return true; }
    let declaration = ["fn ", "function ", "const ", "let ", "var ", "def ", "func ", "class ", "package ", "import ", "export ", "async ", "pub ", "impl ", "return ", "using ", "select ", "cargo ", "npm "].iter().any(|prefix| lower.lines().any(|line| line.trim_start().starts_with(prefix)));
    let punctuation = ['=', '(', ')', '{', '}', ';', ':', '<', '>'].iter().any(|c| code.contains(*c));
    declaration && (punctuation || code.contains('\n') || lower.starts_with("cargo ") || lower.starts_with("npm "))
        || (lower.contains("=>") && punctuation)
}

fn code_from_quote(m: &Message) -> Result<String> {
    if restricted(m) { bail!("Restricted message"); }
    let text = m.conversation.as_deref().or_else(|| m.extended_text_message.as_ref().and_then(|e| e.text.as_deref())).ok_or_else(|| anyhow!("Not text"))?;
    let code = text.trim();
    if code.is_empty() || code.len() > MAX_CODE || code.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')) || code.starts_with("=/>") { bail!("Invalid source"); }
    let lower = code.to_ascii_lowercase();
    if ["password", "passwd", "secret", "api_key", "apikey", "api-key", "token", "authorization", "bearer ", "private key", "session", "credentials", "cookie", "-----begin", "sk-", "ghp_", "github_pat_"].iter().any(|x| lower.contains(x)) {
        bail!("Potential credential");
    }
    if !looks_like_code(code) { bail!("Not recognizable code"); }
    Ok(code.to_owned())
}

#[cfg(unix)]
fn directory(config: &Config) -> Result<PathBuf> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    let parent = config.session_db.parent().ok_or_else(|| anyhow!("Missing state"))?;
    let metadata = fs::symlink_metadata(parent)?;
    if !metadata.is_dir() || metadata.permissions().mode() & 0o077 != 0 { bail!("Unsafe parent"); }
    let name = format!("capture-{}", hex::encode(Sha256::digest(config.socket_id.as_bytes())));
    let dir = parent.join(name);
    match fs::DirBuilder::new().mode(0o700).create(&dir) {
        Ok(()) => {},
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {},
        Err(e) => return Err(e.into()),
    }
    let meta = fs::symlink_metadata(&dir)?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 { bail!("Unsafe capture directory"); }
    Ok(dir)
}
#[cfg(not(unix))]
fn directory(_config: &Config) -> Result<PathBuf> { bail!("Private capture storage unavailable") }

fn valid_id(id: &str) -> bool {
    id.len() == 20 && id.starts_with("CAP-") && id[4..].bytes().all(|b| b.is_ascii_hexdigit())
}
fn load(dir: &Path) -> Result<Vec<Record>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str().and_then(|s| s.strip_suffix(".json")) else { continue; };
        if !valid_id(name) { continue; }
        if out.len() >= LIMIT { bail!("Record limit"); }
        let meta = fs::symlink_metadata(entry.path())?;
        if !meta.is_file() || meta.len() > MAX_RECORD as u64 { bail!("Unsafe record"); }
        #[cfg(unix)] {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            if meta.nlink() != 1 || meta.permissions().mode() & 0o077 != 0 { bail!("Unsafe record"); }
        }
        let mut data = Vec::new();
        fs::File::open(entry.path())?.take((MAX_RECORD+1) as u64).read_to_end(&mut data)?;
        if data.len() > MAX_RECORD { bail!("Record too large"); }
        let r: Record = serde_json::from_slice(&data)?;
        if r.id != name || r.version != 1 { bail!("Invalid record"); }
        out.push(r);
    }
    out.sort_by(|a,b| a.id.cmp(&b.id));
    Ok(out)
}

fn store(dir: &Path, record: &Record) -> Result<()> {
    let bytes = serde_json::to_vec(record)?;
    if bytes.len() > MAX_RECORD { bail!("Record too large"); }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
    let temporary = dir.join(format!("{}.tmp", record.id));
    let path = dir.join(format!("{}.json", record.id));
    let mut file = options.open(&temporary)?;
    let result = (|| -> Result<()> {
        file.write_all(&bytes)?;
        file.sync_all()?;
        // hard_link refuses to replace an existing record.
        fs::hard_link(&temporary, &path)?;
        Ok(())
    })();
    drop(file);
    let cleanup = fs::remove_file(temporary);
    result?;
    cleanup?;
    Ok(())
}

fn schema_features(original: &Option<Shape>, quoted: &Option<Shape>, code: Option<&str>) -> BTreeSet<String> {
    let mut features = original.as_ref().or(quoted.as_ref()).map(|s| s.fields.clone()).unwrap_or_default();
    if let Some(code) = code { features.extend(code_features(code)); }
    features
}

fn similar(a: &BTreeSet<String>, b: &BTreeSet<String>) -> bool {
    let union = a.union(b).count();
    union > 0 && a.intersection(b).count()*100 >= union*60
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Detected,
    Saved,
    Warning,
    Error,
    Notice,
}
impl State {
    pub fn emoji(self) -> &'static str {
        match self {
            Self::Detected => "🔵",
            Self::Saved => "🟢",
            Self::Warning => "🟡",
            Self::Error => "🔴",
            Self::Notice => "🟣",
        }
    }
}

pub fn is_capture(command: &str) -> bool {
    matches!(command.split_whitespace().collect::<Vec<_>>().as_slice(),
        ["=/>capture"] | ["=/>capture", "code"])
}

pub struct Prepared {
    original: Option<Shape>,
    quoted: Option<Shape>,
    code: Option<String>,
    features: BTreeSet<String>,
    partial: bool,
}

// Validation happens before a detection reaction. No source text is returned
// to the caller or logged, and only an explicitly authorized quote qualifies.
pub fn prepare(chat: &str, message: &WaMessage, command: &str, cache: &Cache) -> Result<Prepared> {
    if !is_capture(command) { bail!("Invalid capture request"); }
    let context = message.message.as_ref().and_then(|m| m.extended_text_message.as_ref()).and_then(|e| e.context_info.as_ref()).ok_or_else(|| anyhow!("Reply required"))?;
    if context.remote_jid.as_deref().is_some_and(|remote| remote != chat) { bail!("Foreign quote"); }
    let id = context.stanza_id.as_deref().filter(|id| !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)).ok_or_else(|| anyhow!("Missing quote ID"))?;
    let quote = context.quoted_message.as_deref();
    if quote.is_some_and(restricted) { bail!("Restricted quote"); }
    let original = cache.get(chat, id);
    let quoted = quote.and_then(shape);
    let code = if command.split_whitespace().count() == 2 {
        Some(code_from_quote(quote.ok_or_else(|| anyhow!("Missing quote"))?)?)
    } else {
        quote.and_then(|m| code_from_quote(m).ok())
    };
    if original.is_none() && quoted.is_none() && code.is_none() {
        bail!("No inspectable Rich message or recognized safe source");
    }
    let features = schema_features(&original, &quoted, code.as_deref());
    let partial = original.as_ref().is_some_and(|s| s.limited)
        || quoted.as_ref().is_some_and(|s| s.limited)
        || (original.is_none() && quoted.is_some() && code.is_none());
    Ok(Prepared { original, quoted, code, features, partial })
}

// Return green only after the normalized static profile has been saved.
// This never executes external code or merges unreviewed source into Matter.
pub fn save(config: &Config, prepared: Prepared) -> Result<State> {
    let dir = directory(config)?;
    let records = load(&dir)?;
    let Prepared { original, quoted, code, features, partial } = prepared;
    let fingerprint = hex::encode(Sha256::digest(serde_json::to_vec(&(&original, &quoted, &code))?));
    if records.iter().any(|r| r.fingerprint == fingerprint) {
        return Ok(State::Notice);
    }
    if records.len() >= LIMIT { return Ok(State::Warning); }
    let mut random = [0u8;8];
    rand::rngs::OsRng.fill_bytes(&mut random);
    let id = format!("CAP-{}", hex::encode_upper(random));
    let r = Record { version: 1, id, fingerprint, original, quoted, code, features };
    store(&dir, &r)?;
    Ok(if partial { State::Warning } else { State::Saved })
}

pub fn run_query(config: &Config, chat: &str, command: &str) -> Result<String> {
    let words: Vec<_> = command.split_whitespace().collect();
    if chat.ends_with("@g.us") { bail!("Private query required"); }
    let dir = directory(config)?;
    let records = load(&dir)?;
    match words.as_slice() {
        ["=/>capture", "status"] => Ok(format!("Estado: Habilitado por defecto\nCaptura: respuesta explícita, Rich o código\nRegistros: {}/{}\nCache estructural: 120 / 15 min\nEjecución: deshabilitada\nAlmacenamiento: privado local", records.len(), LIMIT)),
        ["=/>capture", "list"] => {
            let ids = records.iter().take(16).map(|r|r.id.as_str()).collect::<Vec<_>>().join("\n");
            Ok(format!("Registros: {}\n{}\nPrimeros 16; contenido no mostrado.", records.len(), ids))
        }
        ["=/>capture", "analyze" | "compare"] => {
            let mut union = BTreeSet::new();
            let mut common = records.first().map(|r|r.features.clone()).unwrap_or_default();
            let mut pairs = 0;
            for (i,r) in records.iter().enumerate() {
                union.extend(r.features.iter().cloned());
                common.retain(|f|r.features.contains(f));
                pairs += records[..i].iter().filter(|x|similar(&x.features,&r.features)).count();
            }
            let common_labels = common.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
            let combined_labels = union.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
            Ok(format!("Registros: {}\nPares similares: {pairs}\nRasgos comunes: {}\nRasgos combinados: {}\nComunes: {common_labels}\nInventario combinado: {combined_labels}\nAnálisis: estático; no se fusionó ni ejecutó código.",records.len(),common.len(),union.len()))
        }
        ["=/>capture", "info" | "test", id] => {
            let r = records.iter().find(|r|r.id == *id).ok_or_else(||anyhow!("Unknown capture"))?;
            let differences = match (&r.original,&r.quoted) {
                (Some(a),Some(b)) if !a.limited && !b.limited => format!("{}",a.fields.symmetric_difference(&b.fields).count()),
                _ => "no comparables".into(),
            };
            Ok(format!("ID: {}\nRasgos: {}\nDiferencias original/cita: {differences}\nCódigo archivado: {}\nPrueba: estática; ejecución no realizada",r.id,r.features.len(),r.code.is_some()))
        }
        ["=/>capture", "delete", id] if valid_id(id) => {
            if !records.iter().any(|r|r.id == *id) { bail!("Unknown capture"); }
            fs::remove_file(dir.join(format!("{id}.json")))?;
            Ok("Estado: Registro eliminado".into())
        }
        _ => bail!("Invalid capture command"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reaction_states_are_distinct() {
        assert_eq!(State::Detected.emoji(), "🔵");
        assert_eq!(State::Saved.emoji(), "🟢");
        assert_eq!(State::Warning.emoji(), "🟡");
        assert_eq!(State::Error.emoji(), "🔴");
        assert_eq!(State::Notice.emoji(), "🟣");
        assert!(is_capture("=/>capture"));
        assert!(is_capture("=/>capture code"));
        assert!(!is_capture("=/>capture list"));
    }
    #[test]
    fn rich_shape_never_contains_user_payload() {
        let msg = baileys_rs::utils::AiRichBuilder::new().bot_jid("").add_html_section("<p>PRIVATE_TEXT</p>",Vec::new()).build_message();
        let s = shape(&msg).unwrap();
        assert!(s.fields.contains("richResponseMessage"));
        assert!(!serde_json::to_string(&s).unwrap().contains("PRIVATE_TEXT"));
        assert!(shape(&Message { view_once_message: Some(Default::default()), ..Default::default() }).is_none());
    }
    #[test]
    fn explicit_text_rejects_secret_and_noncode() {
        let message = |s: &str| Message { conversation: Some(s.into()), ..Default::default() };
        assert!(code_from_quote(&message("const x = 1;")).is_ok());
        assert!(code_from_quote(&message("print(42)")).is_ok());
        assert!(code_from_quote(&message("<h1>Hola</h1>")).is_ok());
        assert!(code_from_quote(&message("fn main() { println!(\"ok\"); }")).is_ok());
        assert!(code_from_quote(&message("Me gusta html")).is_err());
        assert!(code_from_quote(&message("const token = 'x';")).is_err());
        assert!(code_from_quote(&message("hello")).is_err());
        assert!(code_from_quote(&message("=/>eval rust 4")).is_err());
        assert!(similar(&code_features("const x = html;"),&code_features("const y = html;")));
    }
}
