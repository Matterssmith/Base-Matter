//! Matter Capture Engine: private archival of code, Rich and useful menus; no code execution.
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source_scope: Option<String>,
    features: BTreeSet<String>,
}

// Fixed semantic labels: only positive evidence is retained; never copy code,
// user names, comments or strings into the public report.
const FUNCTIONS: &[(&str, &str, &[&str], &[&str])] = &[
    ("group-status", "Publicar estados de grupo", &["gstatus", "swgc"], &["groupstatusmessage", "group_status_message", "groupstatusproducer", "group_status_producer", "groupstatus", "group_status"]),
    ("chat-wallpaper", "Cambiar fondo del chat", &["wallpaper", "fondo", "setwallpaper", "setfondo"], &["setchatwallpaper", "set_chat_wallpaper", "chatwallpaper", "chat_wallpaper", "wallpapersettings", "setwallpaper"]),
    ("welcome", "Configurar bienvenida", &["welcome", "bienvenida", "setwelcome", "testwelcome"], &["setwelcome", "testwelcome", "welcome_message", "welcomemessage"]),
    ("goodbye", "Configurar despedida", &["bye", "despedida", "setbye", "testbye"], &["setbye", "testbye", "goodbye_message", "goodbyemessage"]),
    ("group-moderation", "Moderar participantes", &["kick", "sacar", "add", "promote", "demote", "warn", "unwarn", "mute", "unmute"], &["groupparticipantsupdate", "group_participants_update"]),
    ("group-settings", "Cambiar configuración del grupo", &["open", "abrir", "close", "cerrar", "groupname", "groupdesc", "setgpp"], &["groupsettingupdate", "group_setting_update", "groupupdatesubject", "groupupdatedescription"]),
    ("anti-link", "Detectar enlaces del grupo", &["antilink"], &["antilink", "anti_link"]),
    ("mentions", "Mencionar participantes", &["tagall", "hidetag", "todos", "tag"], &["mentionedjid", "mentioned_jid", "tagall", "hidetag"]),
    ("interactive", "Enviar botones y listas interactivas", &[], &["interactive_message", "interactivemessage", "buttonsmessage", "nativeflowmessage", "native_flow_message"]),
    ("rich-html", "Enviar HTML Rich", &[], &["airich", "foahtmlprimitivedemo", "genaiaeacdsnwhtmlprimitive", "add_html_section"]),
    ("rich-screen", "Mostrar pantallas embebidas", &[], &["embedded_screens", "embeddedscreens"]),
    ("pairing", "Vincular dispositivos por código", &["pairingcode", "serbot"], &["requestpairingcode", "request_pairing_code"]),
    ("media-download", "Descargar multimedia", &["ytdl", "ytsearch", "tiktoksearch", "spotifysearch", "pinterest"], &["downloadmediamessage", "download_media_message", "ytdl-core"]),
    ("stickers", "Crear o enviar stickers", &["sticker", "s", "stickerpack", "brat", "emojimix"], &["sendsticker", "sticker_message", "stickermessage"]),
    ("profile", "Consultar perfil de usuario", &["profile", "perfil", "me"], &["profilepictureurl", "profile_picture_url"]),
    ("latency", "Medir latencia del bot", &["ping", "pong"], &["ping_ms", "pingms"]),
    ("eval", "Evaluar código", &["eval"], &["eval_reply_command", "evalcommand"]),
];

fn semantic_code_features(code: &str) -> BTreeSet<String> {
    let lower = code.to_ascii_lowercase();
    FUNCTIONS.iter().filter(|(_, _, _, patterns)| patterns.iter().any(|p| lower.contains(*p)))
        .map(|(key, _, _, _)| format!("function:{key}")).collect()
}

fn semantic_labels(record: &Record) -> Vec<(&'static str, &'static str)> {
    let code = record.code.as_deref().map(semantic_code_features).unwrap_or_default();
    let mut labels = Vec::new();
    for &(key, label, commands, patterns) in FUNCTIONS {
        let feature = format!("function:{key}");
        let static_match = record.features.contains(&feature) || code.contains(&feature)
            || record.features.iter().any(|f| patterns.iter().any(|p| f.eq_ignore_ascii_case(p)));
        let menu_match = commands.iter().any(|cmd| record.features.contains(&format!("cmd:{cmd}")));
        if static_match {
            labels.push((label, "Indicios técnicos"));
        } else if menu_match {
            labels.push((label, "Anunciada en menú"));
        }
    }
    labels
}

fn record_title(record: &Record) -> String {
    let labels = semantic_labels(record);
    if !labels.is_empty() {
        let mut title = labels.iter().take(2).map(|(label, _)| *label).collect::<Vec<_>>().join(" / ");
        if labels.len() > 2 { title.push_str(&format!(" (+{})", labels.len()-2)); }
        return title;
    }
    if record.features.contains("auto:menu") { "Menú: funciones no identificadas".into() }
    else if record.features.contains("richResponseMessage") { "Mensaje Rich: función no identificada".into() }
    else if record.code.is_some() || record.features.contains("auto:code") { "Código: función no identificada".into() }
    else { "Salida de bot: función no identificada".into() }
}

fn record_summary(record: &Record) -> String {
    let labels = semantic_labels(record);
    let functions = if labels.is_empty() { "No identificada con los datos disponibles".into() }
        else { labels.iter().map(|(label, evidence)| format!("{label} · {evidence}")).collect::<Vec<_>>().join("\n") };
    let kind = if record.code.is_some() { "Sí" } else { "No; Rich o menú útil" };
    format!("ID: {}\nNombre: {}\nFunciones detectadas:\n{functions}\nCódigo archivado: {kind}\nVerificación funcional: no realizada", record.id, record_title(record))
}

fn search_record(record: &Record, terms: &[&str]) -> bool {
    let normalize = |s: &str| s.to_lowercase().replace('á', "a").replace('é', "e").replace('í', "i").replace('ó', "o").replace('ú', "u");
    let mut haystack = record_title(record);
    for (label, _) in semantic_labels(record) { haystack.push(' '); haystack.push_str(label); }
    for feature in &record.features { haystack.push(' '); haystack.push_str(feature); }
    let haystack = normalize(&haystack);
    terms.iter().all(|term| haystack.contains(&normalize(term)))
}

fn code_features(code: &str) -> BTreeSet<String> {
    let lower = code.to_ascii_lowercase();
    let mut features: BTreeSet<String> = ["html", "<style", "<script", "airich", "richresponse", "embedded_screens", "unifiedresponse", "serde_json", "relaymessage", "send_message", "fn ", "function ", "const ", "import ", "async ", "let ", "def ", "func ", "class ", "package ", "return ", "console.log(", "print(", "println!(", "fmt.print", "cargo ", "npm ", "select ", "=>", "pub struct", "impl ", "#include", "using ", "export ", "require(", "document.", "window."]
        .into_iter().filter(|feature| lower.contains(feature)).map(str::to_owned).collect();
    features.extend(semantic_code_features(code));
    features
}

// The reply is the explicit archival request; default mode recognizes code
// even if the sender did not format it as a fenced Markdown block.
fn looks_like_code(code: &str) -> bool {
    let code = if code.starts_with("```") {
        let Some((_, body)) = code.split_once('\n') else { return false; };
        let Some(body) = body.trim_end().strip_suffix("```") else { return false; };
        body.trim()
    } else { code };
    if code.is_empty() { return false; }
    let lower = code.to_ascii_lowercase();
    if lower.starts_with('<') && lower.as_bytes().get(1).is_some_and(|b| b.is_ascii_alphabetic() || *b == b'!') && lower.contains('>') { return true; }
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
    let mut obsolete = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str().and_then(|s| s.strip_suffix(".json")) else { continue; };
        if !valid_id(name) { continue; }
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
        if retained_record(&r) { out.push(r); } else { obsolete.push(entry.path()); }
    }
    // Validate every candidate before removing obsolete CAP records. Preserve
    // source, Rich and useful menus; never delete unknown or unsafe files.
    for path in obsolete { fs::remove_file(path)?; }
    out.sort_by(|a,b| a.id.cmp(&b.id));
    Ok(out)
}

pub fn prune_profiles(config: &Config) -> Result<()> {
    load(&directory(config)?).map(|_| ())
}

fn retained_record(r: &Record) -> bool {
    r.code.is_some() || r.original.is_some() || r.quoted.is_some()
        || r.features.contains("richResponseMessage")
        || useful_menu(&r.features)
}

fn store(dir: &Path, record: &Record) -> Result<()> {
    if !retained_record(record) { bail!("No useful capture"); }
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
    pub fn automatic_reaction(self) -> Option<&'static str> {
        match self {
            Self::Saved | Self::Warning | Self::Error => Some(self.emoji()),
            Self::Detected | Self::Notice => None,
        }
    }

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

// Menu listings are not source code. Archive only positive technical signals;
// never download menu links or invoke commands.
const MAX_MENU_TEXT: usize = 128 * 1024;
const SAFE_COMMANDS: &str = "menu help h ayuda ping p pong status estado info infobot botinfo bots sockets lang language setlang setprefix prefix setmenu setstyle setbanner setbotname setname setcurrency currency profile perfil me level lvl rank welcome bienvenida bye despedida setwelcome setbye testwelcome testbye group grupo open abrir close cerrar kick sacar add invite promote demote warn unwarn mute unmute delete link revoke poll encuesta antilink antispam antiraid antimedia antitoxic onlyadmin tagall hidetag tag all todos admin admins infogroup infogrupo groupname groupdesc setgpp gstatus swgc tempmsg event evento fondo wallpaper setwallpaper setfondo daily weekly monthly work trabajar balance bank saldo deposit withdraw transfer inventory inventario adventure hunt mine gacha roll claim harem trade sell buy charinfo animeinfo sticker s brat emojimix toimg stickerpack stickerly image imagen hd upscale ocr pdf compress audio video shazam lyrics letra search yts ytsearch tiktoksearch spotifysearch pinterest githubsearch npmjs weather clima tiempo horario calcular cal suma resta multiplicar division chess ajedrez tictactoe hangman ahorcado rps ppt gameboy nes sega arcade mario tetris geometrydash ship top chiste chistes meme chat chatgpt gpt ia gemini deepseek claude grok code pairingcode serbot qr logout restart reload update filecheck locate system sys radar vitals report bug sug sandbox test eval setrole roles role setprimary delprimary resetprimary setbio setbirth setgenre setdesc marry divorce hug kiss wave smile laugh clap dance coffee";

fn menu_features(text: &str) -> Option<BTreeSet<String>> {
    if text.len() > MAX_MENU_TEXT || text.lines().count() < 2 { return None; }
    let lower = text.to_lowercase();
    let marker = ["menú", "menu", "comandos", "commands", "categoría", "categorias", "categorías"]
        .iter().any(|s| lower.contains(s));
    let mut names = BTreeSet::new();
    let mut command_lines = 0usize;
    let mut distinct = BTreeSet::new();
    // A prefix after whitespace or menu punctuation, not a URL, domain or decimal.
    for line in lower.lines() {
        let mut chars = line.chars().peekable();
        let mut previous = None;
        let mut on_line = false;
        while let Some(ch) = chars.next() {
            let boundary = previous.map_or(true, |p: char| p.is_whitespace() || matches!(p, '*' | '_' | '\x60' | '›' | '•' | '»' | '(' | '[' | ':' | '➪' | '✎'));
            if boundary && matches!(ch, '.' | '#' | '!' | '/') {
                let mut name = String::new();
                while chars.peek().is_some_and(|n| n.is_ascii_alphanumeric() || *n == '_' || *n == '-') {
                    if name.len() < 33 { name.push(*chars.peek().unwrap()); }
                    chars.next();
                }
                if (1..=32).contains(&name.len()) && name.as_bytes()[0].is_ascii_alphabetic()
                    && !chars.peek().is_some_and(|n| matches!(*n, '.' | '/' | '@' | ':')) {
                    on_line = true;
                    if distinct.len() < 512 { distinct.insert(name.clone()); }
                    if SAFE_COMMANDS.split_whitespace().any(|allowed| allowed == name.as_str()) {
                        names.insert(format!("cmd:{name}"));
                    }
                }
            }
            previous = Some(ch);
        }
        if on_line { command_lines += 1; }
    }
    let linked_menu = marker && (lower.contains("https://") || lower.contains("http://"))
        && ["comandos", "commands"].iter().any(|s| lower.contains(s))
        && ["menú", "menu", "lista"].iter().any(|s| lower.contains(s));
    let interactive_menu = lower.contains("mostrar comandos") && marker;
    if !(marker && distinct.len() >= 2 && command_lines >= 2
        || distinct.len() >= 5 && command_lines >= 4
        || linked_menu || interactive_menu) { return None; }
    names.insert("auto:menu".into());
    if linked_menu { names.insert("menu:external-catalog".into()); }
    if interactive_menu { names.insert("menu:interactive".into()); }
    let band = match distinct.len() { 0 => "0", 1..=9 => "1-9", 10..=49 => "10-49", 50..=99 => "50-99", _ => "100+" };
    names.insert(format!("menu:commands:{band}"));
    Some(names)
}

// A menu is useful when it advertises a relevant capability beyond basic
// commands. Fixed allowlist: do not fetch external catalogs or store their URLs.
fn useful_menu(features: &BTreeSet<String>) -> bool {
    features.contains("auto:menu") && [
        "gstatus", "swgc", "wallpaper", "fondo", "setwallpaper", "setfondo",
        "tempmsg", "event", "evento", "setprimary", "resetprimary",
        "setmenu", "setstyle", "setbanner", "setlang", "setcurrency",
        "antiraid", "antimedia", "antitoxic", "antispam", "antilink",
        "poll", "encuesta", "pairingcode", "serbot", "setwelcome", "setbye",
        "ocr", "compress", "stickerpack", "inventory", "inventario",
        "gacha", "harem", "trade", "charinfo", "gameboy", "nes", "sega"
    ].iter().any(|cmd| features.contains(&format!("cmd:{cmd}")))
}

// The pinned SDK classifies message-id formats, not hardware or verified OS.
// Only fixed labels are retained in anonymous technical profiles.
fn client_format(id: Option<&str>) -> &'static str {
    let Some(id) = id.filter(|id| !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_hexdigit())) else {
        return "client-format:unknown";
    };
    match baileys_rs::utils::get_device(id) {
        "web" => "client-format:web",
        "android" => "client-format:android",
        "ios" => "client-format:ios",
        "desktop" => "client-format:desktop",
        _ => "client-format:unknown",
    }
}

/// Display only the current message's SDK format, never a raw message ID.
pub fn device_label(id: Option<&str>) -> &'static str {
    match client_format(id) {
        "client-format:web" => "Web",
        "client-format:android" => "Android",
        "client-format:ios" => "iOS",
        "client-format:desktop" => "Desktop",
        _ => "Desconocido",
    }
}

// Bot recognition is a short-lived, chat-local heuristic, not device identity.
// A sender observed publishing a catalog can be a human; never retain raw content.
#[derive(Default)]
pub struct BotObservations(VecDeque<(String, String, Instant)>);
impl BotObservations {
    fn known(&mut self, chat: &str, sender: &str) -> bool {
        self.0.retain(|(_, _, at)| at.elapsed() < TTL);
        !sender.is_empty() && self.0.iter().any(|(c, s, _)| c == chat && s == sender)
    }
    fn remember(&mut self, chat: &str, sender: &str) {
        if sender.is_empty() { return; }
        self.0.retain(|(c, s, at)| at.elapsed() < TTL && !(c == chat && s == sender));
        if self.0.len() >= 120 { self.0.pop_front(); }
        self.0.push_back((chat.into(), sender.into(), Instant::now()));
    }
    pub fn prepare(&mut self, chat: &str, sender: &str, message: &WaMessage) -> Option<Prepared> {
        let proto = message.message.as_ref()?;
        if restricted(proto) { return None; }
        let bot_marker = proto.bot_forwarded_message.is_some()
            || proto.message_context_info.as_ref().is_some_and(|c| c.bot_metadata.is_some());
        // Keep explicit Matter commands out of the passive reaction path.
        let text = proto.conversation.as_deref().or_else(|| proto.extended_text_message.as_ref().and_then(|e| e.text.as_deref()));
        if text.is_some_and(|t| t.trim_start().starts_with("=/>")) { return None; }
        let known = self.known(chat, sender);
        let technical = prepare_auto(chat, message);
        let catalog = technical.as_ref().is_some_and(|p| p.features.contains("auto:menu"));
        if bot_marker || catalog { self.remember(chat, sender); }
        let candidate = bot_marker || catalog || known;
        // Generic bot profiles, ordinary media, and sender history alone
        // never qualify for archival.
        let mut prepared = technical?;
        if candidate {
            prepared.features.insert("origin:bot-signal".into());
            // Never classify ordinary messages solely because their ID looks like Web.
            // Do not store IDs or associate the platform label with a sender.
            prepared.features.insert(client_format(message.key.id.as_deref()).into());
        }
        Some(prepared)
    }
}

#[cfg(test)]
fn bot_message_features(m: &Message) -> Option<BTreeSet<String>> {
    if restricted(m) { return None; }
    let kind = if m.conversation.is_some() || m.extended_text_message.is_some() { "message:text" }
    else if m.interactive_message.is_some() { "message:interactive" }
    else if m.buttons_message.is_some() { "message:buttons" }
    else if m.list_message.is_some() { "message:list" }
    else if m.image_message.is_some() { "message:image" }
    else if m.video_message.is_some() { "message:video" }
    else if m.audio_message.is_some() { "message:audio" }
    else if m.document_message.is_some() { "message:document" }
    else if m.sticker_message.is_some() { "message:sticker" }
    else { return None; };
    Some(["auto:bot-output".to_owned(), kind.to_owned()].into_iter().collect())
}

pub fn prepare_auto(chat: &str, message: &WaMessage) -> Option<Prepared> {
    let m = message.message.as_ref()?;
    if restricted(m) { return None; }
    if let Some(s) = shape(m) {
        let partial = s.limited;
        let mut features = s.fields.clone();
        features.insert("auto:rich".into());
        return Some(Prepared { original: Some(s), quoted: None, code: None, source_scope: None, features, partial });
    }
    let text = m.conversation.as_deref().or_else(|| m.extended_text_message.as_ref().and_then(|e| e.text.as_deref()))?;
    if text.trim_start().starts_with("=/>") { return None; }
    if let Some(features) = menu_features(text) {
        if !useful_menu(&features) { return None; }
        return Some(Prepared { original: None, quoted: None, code: None, source_scope: None, features, partial: false });
    }
    let code = code_from_quote(m).ok()?;
    if chat.is_empty() { return None; }
    let mut features = code_features(&code);
    if features.is_empty() { features.insert("code:syntax".into()); }
    features.insert("auto:code".into());
    Some(Prepared { original: None, quoted: None, code: Some(code), source_scope: Some(source_scope(chat)), features, partial: false })
}

pub fn is_capture(command: &str) -> bool {
    matches!(command.split_whitespace().collect::<Vec<_>>().as_slice(),
        ["=/>capture"] | ["=/>capture", "code"])
}

pub fn has_quote(message: &WaMessage) -> bool {
    message.message.as_ref().and_then(|m| m.extended_text_message.as_ref())
        .and_then(|e| e.context_info.as_ref()).and_then(|c| c.stanza_id.as_deref())
        .is_some_and(|id| !id.is_empty())
}

pub fn is_help(command: &str, quoted: bool) -> bool {
    match command.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["=/>capture"] => !quoted,
        ["=/>capture", "help"] => true,
        _ => false,
    }
}

const CAPTURE_HELP: &str = "Modo: Automático · código, Rich y menús útiles · sin límite fijo de registros\n=/>status capture — estado\n=/>capture — ayuda o captura al responder\n=/>capture code — responder a código autorizado\n=/>capture list [página] — nombres y registros\n=/>capture search PALABRAS — buscar funciones\n=/>capture analyze [CAP-ID] — análisis\n=/>capture compare [CAP-ID CAP-ID] — similitud\n=/>capture info CAP-ID — metadatos\n=/>capture test CAP-ID — prueba estática\n=/>capture show CAP-ID — descripción de funciones\n=/>capture source CAP-ID [página] — fuente autorizada del mismo chat (Owner principal)\n=/>capture delete CAP-ID — borrar (Owner principal)\nConsultas: grupos y privados; solo source muestra fuente.";

pub struct Prepared {
    original: Option<Shape>,
    quoted: Option<Shape>,
    code: Option<String>,
    source_scope: Option<String>,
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
    let source_scope = code.as_ref().map(|_| source_scope(chat));
    Ok(Prepared { original, quoted, code, source_scope, features, partial })
}

// Return green only after the normalized static profile has been saved.
// This never executes external code or merges unreviewed source into Matter.
pub fn save(config: &Config, prepared: Prepared) -> Result<State> {
    let dir = directory(config)?;
    save_in(&dir, prepared)
}

fn save_in(dir: &Path, prepared: Prepared) -> Result<State> {
    let records = load(dir)?;
    let Prepared { original, quoted, code, source_scope, features, partial } = prepared;
    let fingerprint_bytes = if let Some(source) = code.as_deref() {
        let scope = source_scope.as_deref().ok_or_else(|| anyhow!("Missing source scope"))?;
        if records.iter().any(|r| r.code.as_deref() == Some(source) && r.source_scope.as_deref() == Some(scope)) {
            return Ok(State::Notice);
        }
        serde_json::to_vec(&(source, scope))?
    } else if features.iter().any(|f| f.starts_with("auto:")) {
        // Same technical evidence should not create another record solely
        // because sender attribution or client format changed.
        let technical: BTreeSet<_> = features.iter().filter(|f| !f.starts_with("client-format:") && !f.starts_with("origin:")).cloned().collect();
        if records.iter().any(|r| r.code.is_none() && r.original == original && r.quoted == quoted && r.features.iter().filter(|f| !f.starts_with("client-format:") && !f.starts_with("origin:")).cloned().collect::<BTreeSet<_>>() == technical) {
            return Ok(State::Notice);
        }
        serde_json::to_vec(&(&original, &quoted, &technical))?
    } else { serde_json::to_vec(&(&original, &quoted, &code))? };
    let fingerprint = hex::encode(Sha256::digest(fingerprint_bytes));
    if records.iter().any(|r| r.fingerprint == fingerprint) { return Ok(State::Notice); }
    let mut random = [0u8;8];
    rand::rngs::OsRng.fill_bytes(&mut random);
    let id = format!("CAP-{}", hex::encode_upper(random));
    let r = Record { version: 1, id, fingerprint, original, quoted, code, source_scope, features };
    store(dir, &r)?;
    Ok(if partial { State::Warning } else { State::Saved })
}

pub fn is_status(command: &str) -> bool {
    matches!(command.split_whitespace().collect::<Vec<_>>().as_slice(),
        ["=/>status", "capture"])
}

pub fn status_report(config: &Config, detailed: bool, suspended: bool) -> String {
    let records = directory(config).and_then(|dir| load(&dir));
    let state = if suspended { "Suspendido (STOP)" }
        else if records.is_ok() { "Operativo" } else { "Almacenamiento no disponible" };
    let mut body = format!("Módulo: Capture\nEstado: {state}\nModo: Automático\nDetección: código, Rich y menús útiles\nEjecución externa: deshabilitada");
    if detailed {
        if suspended { body.push_str("\nCaptura automática: pausada"); }
        if let Ok(records) = records {
            let automatic = records.iter().filter(|r| r.features.iter().any(|f| f.starts_with("auto:"))).count();
            let menus = records.iter().filter(|r| useful_menu(&r.features)).count();
            let rich = records.iter().filter(|r| r.original.is_some() || r.quoted.is_some() || r.features.contains("richResponseMessage")).count();
            let code = records.iter().filter(|r| r.code.is_some()).count();
            body.push_str(&format!("\nRegistros: {} (sin límite fijo)\nAutomáticos: {automatic}\nMenús útiles: {menus}\nRich: {rich}\nCódigo: {code}\nPerfiles genéricos: 0", records.len()));
        }
        body.push_str("\nAlmacenamiento: privado local");
    }
    body
}

pub fn query_error_reason(error: &anyhow::Error) -> &'static str {
    match error.to_string().as_str() {
        "Unknown capture" => "Registro CAP no encontrado",
        "Invalid capture command" => "Comando de consulta inválido",
        "No archived source" => "El registro contiene Rich o un menú útil, no código fuente",
        "Source scope mismatch" => "Fuente de otro chat o registro antiguo; vuelve a capturar en este chat",
        "Invalid capture page" => "Página fuera de rango",
        "Source safety check" => "La fuente no pasó la revisión de contenido",
        _ => "No se pudo consultar el almacenamiento",
    }
}

fn bounded_labels(labels: &BTreeSet<String>) -> String {
    let mut result = String::new();
    let mut included = 0;
    for label in labels {
        if label.chars().any(char::is_control) || result.len() + label.len() + 2 > 1000 { break; }
        if !result.is_empty() { result.push_str(", "); }
        result.push_str(label);
        included += 1;
    }
    if included < labels.len() {
        result.push_str(&format!(" … (+{} rasgos)", labels.len() - included));
    }
    if result.is_empty() { result.push_str("ninguno"); }
    result
}

fn source_scope(chat: &str) -> String {
    hex::encode(Sha256::digest(format!("MatterCaptureSourceV1:{chat}").as_bytes()))
}

fn page_number(value: Option<&&str>) -> Result<usize> {
    match value {
        None => Ok(1),
        Some(value) => value.parse::<usize>().ok().filter(|n| *n > 0).ok_or_else(|| anyhow!("Invalid capture page")),
    }
}

fn source_pages(source: &str) -> Vec<&str> {
    let mut pages = Vec::new();
    let mut start = 0;
    while start < source.len() {
        let mut end = (start + 1800).min(source.len());
        while !source.is_char_boundary(end) { end -= 1; }
        if end < source.len() {
            if let Some(last_newline) = source[start..end].rfind('\n') {
                if last_newline >= 900 { end = start + last_newline + 1; }
            }
        }
        pages.push(&source[start..end]);
        start = end;
    }
    pages
}

pub fn is_source_query(command: &str) -> bool {
    matches!(command.split_whitespace().collect::<Vec<_>>().as_slice(), ["=/>capture", "source", ..])
}

fn source_view(record: &Record, chat: &str, page: usize) -> Result<String> {
    let code = record.code.as_deref().ok_or_else(|| anyhow!("No archived source"))?;
    if record.source_scope.as_deref() != Some(source_scope(chat).as_str()) {
        bail!("Source scope mismatch");
    }
    // Recheck the archival filter; no code execution or parsing as a layout.
    let message = Message { conversation: Some(code.to_owned()), ..Default::default() };
    code_from_quote(&message).map_err(|_| anyhow!("Source safety check"))?;
    let pages = source_pages(code);
    let chunk = pages.get(page.saturating_sub(1)).ok_or_else(|| anyhow!("Invalid capture page"))?;
    Ok(format!("Capture · {} · código {page}/{}\n\n{chunk}", record.id, pages.len()))
}

fn find_record<'a>(records: &'a [Record], id: &str) -> Result<&'a Record> {
    if !valid_id(id) { bail!("Invalid capture command"); }
    records.iter().find(|r| r.id.eq_ignore_ascii_case(id)).ok_or_else(|| anyhow!("Unknown capture"))
}

pub fn run_query(config: &Config, chat: &str, command: &str) -> Result<String> {
    if is_help(command, false) { return Ok(CAPTURE_HELP.into()); }
    let words: Vec<_> = command.split_whitespace().collect();
    let dir = directory(config)?;
    let records = load(&dir)?;
    match words.as_slice() {
        ["=/>capture", "list"] | ["=/>capture", "list", _] => {
            let page = page_number(words.get(2))?;
            let pages = records.len().div_ceil(16).max(1);
            if page > pages { bail!("Invalid capture page"); }
            let ids = records.iter().skip((page-1)*16).take(16).map(|r| {
                format!("{} · {}\n{}", r.id, if r.code.is_some() { "Código" } else if useful_menu(&r.features) { "Menú útil" } else { "Rich" }, record_title(r))
            }).collect::<Vec<_>>().join("\n");
            Ok(format!("Registros: {}\nPágina: {page}/{pages}\n{}\nContenido no mostrado.", records.len(), if ids.is_empty() { "Sin registros" } else { &ids }))
        }
        ["=/>capture", "show", id] => Ok(record_summary(find_record(&records, id)?)),
        ["=/>capture", "source", id] | ["=/>capture", "source", id, _] => {
            source_view(find_record(&records, id)?, chat, page_number(words.get(3))?)
        }
        ["=/>capture", "search", terms @ ..] if !terms.is_empty() && terms.len() <= 5 => {
            let found: Vec<_> = records.iter().filter(|r| search_record(r, terms)).collect();
            let rows = found.iter().take(16).map(|r| format!("{} · {}", r.id, record_title(r))).collect::<Vec<_>>().join("\n");
            Ok(format!("Coincidencias: {}\n{}\n{}", found.len(), if rows.is_empty() { "Sin coincidencias" } else { &rows }, if found.len() > 16 { "Primeras 16; afina las palabras." } else { "Contenido no mostrado." }))
        }
        ["=/>capture", "compare", left, right] => {
            let a = find_record(&records, left)?;
            let b = find_record(&records, right)?;
            let union = a.features.union(&b.features).count();
            let common = a.features.intersection(&b.features).cloned().collect::<BTreeSet<_>>();
            let percent = if union == 0 { 0 } else { common.len()*100/union };
            Ok(format!("Registros: {} / {}\nSimilitud: {percent}%\nRasgos comunes: {}\nComunes: {}\nAnálisis estático", a.id, b.id, common.len(), bounded_labels(&common)))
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
            let common_labels = bounded_labels(&common);
            let combined_labels = bounded_labels(&union);
            Ok(format!("Registros: {}\nPares similares: {pairs}\nRasgos comunes: {}\nRasgos combinados: {}\nComunes: {common_labels}\nInventario combinado: {combined_labels}\nAnálisis: estático; no se fusionó ni ejecutó código.",records.len(),common.len(),union.len()))
        }
        ["=/>capture", "info" | "test" | "analyze", id] => {
            let r = find_record(&records, id)?;
            let differences = match (&r.original,&r.quoted) {
                (Some(a),Some(b)) if !a.limited && !b.limited => format!("{}",a.fields.symmetric_difference(&b.fields).count()),
                _ => "no comparables".into(),
            };
            Ok(format!("{}\nRasgos: {}\nInventario: {}\nDiferencias original/cita: {differences}\nPrueba: estática; ejecución no realizada",record_summary(r),r.features.len(),bounded_labels(&r.features)))
        }
        ["=/>capture", "delete", id] if valid_id(id) => {
            let r = find_record(&records, id)?;
            fs::remove_file(dir.join(format!("{}.json", r.id)))?;
            Ok("Estado: Registro eliminado".into())
        }
        _ => bail!("Invalid capture command"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn client_format_uses_sdk_without_persisting_identifiers() {
        let web = format!("3E{}", "A".repeat(20));
        let ios = format!("3A{}", "B".repeat(18));
        let android = "C".repeat(21);
        let desktop = "D".repeat(18);
        assert_eq!(client_format(Some(&web)), "client-format:web");
        assert_eq!(client_format(Some(&ios)), "client-format:ios");
        assert_eq!(client_format(Some(&android)), "client-format:android");
        assert_eq!(client_format(Some(&desktop)), "client-format:desktop");
        assert_eq!(client_format(Some("3Einvalid")), "client-format:unknown");
        assert_eq!(client_format(None), "client-format:unknown");
        assert_eq!(device_label(Some(&android)), "Android");
        assert_eq!(device_label(Some(&web)), "Web");
        assert_eq!(device_label(None), "Desconocido");
        let message = WaMessage {
            key: baileys_rs::types::WaMessageKey { id: Some(web.clone()), ..Default::default() },
            message: Some(Message { conversation: Some("ordinary text".into()), ..Default::default() }),
            ..Default::default()
        };
        let mut bots = BotObservations::default();
        assert!(bots.prepare("chat", "sender", &message).is_none());
        bots.remember("chat", "sender");
        assert!(bots.prepare("chat", "sender", &message).is_none());
        let menu = WaMessage {
            key: message.key.clone(),
            message: Some(Message { conversation: Some("Menú\n.gstatus\n.wallpaper".into()), ..Default::default() }),
            ..Default::default()
        };
        let profile = bots.prepare("chat", "sender", &menu).unwrap();
        assert!(profile.features.contains("client-format:web"));
        assert!(profile.code.is_none());
        assert!(!serde_json::to_string(&profile.features).unwrap().contains(&web));
    }

    #[test]
    fn bot_observations_are_chat_local_and_bounded() {
        let mut bots = BotObservations::default();
        assert!(!bots.known("chat-a", "sender"));
        bots.remember("chat-a", "sender");
        assert!(bots.known("chat-a", "sender"));
        assert!(!bots.known("chat-b", "sender"));
        let msg = Message { conversation: Some("PRIVATE_TEXT".into()), ..Default::default() };
        let f = bot_message_features(&msg).unwrap();
        assert!(f.contains("message:text"));
        assert!(!serde_json::to_string(&f).unwrap().contains("PRIVATE_TEXT"));
        assert!(bot_message_features(&Message::default()).is_none());
        assert!(bot_message_features(&Message { ephemeral_message: Some(Default::default()), ..Default::default() }).is_none());
    }
    #[test]
    fn automatic_capture_never_treats_known_sender_as_evidence() {
        let text = |body: &str| WaMessage {
            message: Some(Message { conversation: Some(body.into()), ..Default::default() }),
            ..Default::default()
        };
        let mut bots = BotObservations::default();
        assert!(bots.prepare("chat", "sender", &text("Menú\n.gstatus\n.wallpaper")).is_some());
        for body in ["hola", "buenas tardes", ".ping", "gracias", "=/>status", "Menú\n.ping\n.help", "```text\nhola\n```", "const token = 'x';"] {
            assert!(bots.prepare("chat", "sender", &text(body)).is_none());
        }
        let media = WaMessage {
            message: Some(Message { image_message: Some(Default::default()), ..Default::default() }),
            ..Default::default()
        };
        assert!(bots.prepare("chat", "sender", &media).is_none());
        assert!(bots.prepare("chat", "other", &text("hola")).is_none());
        let p = bots.prepare("chat", "sender", &text("const x = 1;")).unwrap();
        assert_eq!(p.code.as_deref(), Some("const x = 1;"));
        assert_eq!(p.source_scope, Some(source_scope("chat")));
        assert!(prepare_auto("chat", &text("Menú\n.ping\n.help")).is_none());
        assert!(prepare_auto("chat", &text("Menú\n.gstatus\n.wallpaper")).is_some());
        assert!(bots.prepare("chat", "sender", &text("Menú\n.gstatus\n.wallpaper")).is_some());
    }

    #[test]
    fn automatic_menus_are_metadata_only() {
        let message = |s: &str| Message { conversation: Some(s.into()), ..Default::default() };
        let aura = "┏━━〔 SYSTEM 〕━━⬣\n┃ ➪ \x60.ping\x60 › \x60.p\x60\n┃ ➪ \x60.menu\x60\n┃ ➪ \x60.crash\x60\n┃ ✦ https://private.example/path";
        let features = menu_features(aura).unwrap();
        assert!(features.contains("auto:menu"));
        assert!(features.contains("cmd:ping"));
        assert!(!features.iter().any(|x| x.contains("crash") || x.contains("private.example")));
        assert!(menu_features("◈ menú\n◈ comandos\nhttps://example.com/media/menu").unwrap().contains("menu:external-catalog"));
        assert!(menu_features("Menú principal\nToca Mostrar comandos").is_some());
        assert!(menu_features("Comando desconocido. Usa *.help*").is_none());
        assert!(menu_features(".menu").is_none());
        assert!(code_from_quote(&message("const token = 'x';")).is_err());
        let long = format!("menú\n{}\n*#ping • #p*\n*#help • #menu*", "\u{200e}".repeat(10000));
        assert!(menu_features(&long).unwrap().contains("cmd:ping"));
    }
    #[test]
    fn status_aliases_are_exact() {
        assert!(is_status("=/>status capture"));
        assert!(!is_status("=/>estado capture"));
        assert!(!is_status("=/>capture status"));
        assert!(!is_status("=/>status capture --global"));
        assert!(!is_status("=/>capture list"));
    }
    #[test]
    fn capture_analysis_labels_are_bounded_and_error_details_are_safe() {
        let labels = (0..100).map(|i| format!("feature:{i:03}:{}", "x".repeat(50))).collect::<BTreeSet<_>>();
        let output = bounded_labels(&labels);
        assert!(output.len() < 1100);
        assert!(output.contains("rasgos)"));
        assert_eq!(bounded_labels(&BTreeSet::new()), "ninguno");
        assert_eq!(query_error_reason(&anyhow!("Unknown capture")), "Registro CAP no encontrado");
        assert_eq!(query_error_reason(&anyhow!("/private/path")), "No se pudo consultar el almacenamiento");
    }
    #[test]
    fn source_view_is_same_chat_only_and_lossless() {
        let code = format!("const x = \"{}\";", "á".repeat(1500));
        let mut record = Record { version: 1, id: "CAP-0123456789ABCDEF".into(), fingerprint: String::new(), original: None, quoted: None, code: Some(code.clone()), source_scope: Some(source_scope("group-a")), features: BTreeSet::new() };
        assert_eq!(source_pages(&code).concat(), code);
        assert!(source_pages(&code).iter().all(|part| part.len() <= 1800));
        assert!(source_view(&record, "group-a", 1).is_ok());
        assert!(source_view(&record, "group-b", 1).is_err());
        assert!(source_view(&record, "group-a", 128).is_err());
        record.source_scope = None;
        assert!(source_view(&record, "group-a", 1).is_err());
        record.code = None;
        assert_eq!(query_error_reason(&source_view(&record, "group-a", 1).unwrap_err()), "El registro contiene Rich o un menú útil, no código fuente");
        assert_eq!(page_number(None).unwrap(), 1);
        assert!(page_number(Some(&"0")).is_err());
    }
    #[test]
    fn capture_help_distinguishes_queries_from_replies() {
        assert!(is_help("=/>capture", false));
        assert!(!is_help("=/>capture", true));
        assert!(is_help("=/>capture help", true));
        assert!(!is_help("=/>capture code", false));
        assert!(!is_help("=/>capture list", false));
        assert!(CAPTURE_HELP.contains("grupos y privados"));
    }
    #[test]
    #[cfg(unix)]
    fn archive_has_no_record_ceiling_and_prunes_only_obsolete_profiles() {
        let dir = std::env::temp_dir().join(format!("matter-capture-test-{}", rand::random::<u64>()));
        fs::create_dir(&dir).unwrap();
        let legacy = |n: usize, features: BTreeSet<String>| Record {
            version: 1, id: format!("CAP-{n:016X}"), fingerprint: format!("legacy-{n}"),
            original: None, quoted: None, code: None, source_scope: None, features,
        };
        let obsolete = legacy(1, ["auto:bot-output".into()].into_iter().collect());
        let obsolete_code_metadata = legacy(2, ["auto:code".into()].into_iter().collect());
        let basic_menu = legacy(3, ["auto:menu".into(), "cmd:ping".into()].into_iter().collect());
        for record in [&obsolete, &obsolete_code_metadata, &basic_menu] {
            use std::os::unix::fs::OpenOptionsExt;
            let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).open(dir.join(format!("{}.json", record.id))).unwrap();
            f.write_all(&serde_json::to_vec(record).unwrap()).unwrap();
        }
        let menu = legacy(4, ["auto:menu".into(), "cmd:gstatus".into()].into_iter().collect());
        let rich = legacy(5, ["auto:rich".into(), "richResponseMessage".into()].into_iter().collect());
        store(&dir, &menu).unwrap();
        store(&dir, &rich).unwrap();
        let text = |body: String| WaMessage { message: Some(Message { conversation: Some(body), ..Default::default() }), ..Default::default() };
        for n in 0..140 {
            let p = prepare_auto("chat-a", &text(format!("const x = {n};"))).unwrap();
            assert_eq!(save_in(&dir, p).unwrap(), State::Saved);
        }
        let p = prepare_auto("chat-a", &text("const x = 0;".into())).unwrap();
        assert_eq!(save_in(&dir, p).unwrap(), State::Notice);
        let p = prepare_auto("chat-b", &text("const x = 0;".into())).unwrap();
        assert_eq!(save_in(&dir, p).unwrap(), State::Saved);
        let records = load(&dir).unwrap();
        assert_eq!(records.len(), 143);
        assert_eq!(records.iter().filter(|r| r.code.is_some()).count(), 141);
        assert!(records.iter().any(|r| r.id == menu.id));
        assert!(records.iter().any(|r| r.id == rich.id));
        assert!(!dir.join(format!("{}.json", obsolete.id)).exists());
        assert!(!dir.join(format!("{}.json", obsolete_code_metadata.id)).exists());
        assert!(!dir.join(format!("{}.json", basic_menu.id)).exists());
        assert_eq!(page_number(Some(&"129")).unwrap(), 129);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reaction_states_are_distinct() {
        assert_eq!(State::Detected.emoji(), "🔵");
        assert_eq!(State::Saved.emoji(), "🟢");
        assert_eq!(State::Warning.emoji(), "🟡");
        assert_eq!(State::Error.emoji(), "🔴");
        assert_eq!(State::Notice.emoji(), "🟣");
        assert_eq!(State::Notice.automatic_reaction(), None);
        assert_eq!(State::Detected.automatic_reaction(), None);
        assert_eq!(State::Saved.automatic_reaction(), Some("🟢"));
        assert_eq!(State::Warning.automatic_reaction(), Some("🟡"));
        assert_eq!(State::Error.automatic_reaction(), Some("🔴"));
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
    fn names_distinguish_menu_claims_from_static_evidence() {
        let mut r = Record { version: 1, id: "CAP-0123456789ABCDEF".into(), fingerprint: String::new(), original: None, quoted: None, code: None, source_scope: None, features: ["cmd:gstatus".into(), "cmd:wallpaper".into()].into_iter().collect() };
        assert!(record_title(&r).contains("Publicar estados de grupo"));
        assert!(record_title(&r).contains("Cambiar fondo del chat"));
        assert!(record_summary(&r).contains("Anunciada en menú"));
        assert!(search_record(&r, &["fondo", "chat"]));
        r.features.clear();
        r.features.extend(semantic_code_features("await sock.relayMessage(jid, {groupStatusMessage: data});"));
        assert!(record_summary(&r).contains("Indicios técnicos"));
        assert!(!record_summary(&r).contains("relayMessage"));
        r.features.clear();
        assert!(record_title(&r).contains("no identificada"));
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
