// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Reaction,
    Text,
    Off,
}

impl Mode {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "reaction" => Ok(Self::Reaction),
            "text" => Ok(Self::Text),
            "off" => Ok(Self::Off),
            _ => bail!("Invalid alert mode"),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Reaction => "reaction",
            Self::Text => "text",
            Self::Off => "off",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Processing,
    Success,
    Admission,
    HtmlUnverified,
    HtmlTimeout,
    Denied,
    Error,
}

impl Kind {
    pub fn emoji(self) -> &'static str {
        let name = match self {
            Self::Processing => "processing",
            Self::Success => "success",
            Self::Admission | Self::HtmlUnverified | Self::HtmlTimeout | Self::Denied => "warning",
            Self::Error => "error",
        };
        matter_baileys_rust::classic_template::alert_emoji(name)
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::Processing => "Procesando comando.",
            Self::Success => "Comando completado.",
            Self::Admission => "Comando reconocido, no disponible en este contexto.",
            Self::HtmlUnverified => "HTML enviado; visualización en WhatsApp sin verificar.",
            Self::HtmlTimeout => "HTML: tiempo de espera agotado; envío sin confirmar.",
            Self::Denied => "Comando denegado o servicio no disponible.",
            Self::Error => "No se pudo completar el comando.",
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    #[serde(default)]
    processing: Option<Mode>,
    #[serde(default)]
    success: Option<Mode>,
    admission: Mode,
    denied: Mode,
    error: Mode,
    #[serde(default)]
    reconnect_socket: bool,
    #[serde(default)]
    reconnect_reaction: Option<bool>,
    #[serde(default)]
    reconnect_chats: BTreeMap<String, Option<bool>>,
    // Read the previous preference without exposing or honoring it.
    #[serde(default, rename = "inactive", skip_serializing)]
    _legacy_inactive: Option<Mode>,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            processing: None,
            success: None,
            admission: Mode::Reaction,
            denied: Mode::Reaction,
            error: Mode::Reaction,
            reconnect_socket: false,
            reconnect_reaction: None,
            reconnect_chats: BTreeMap::new(),
            _legacy_inactive: None,
        }
    }
}

static LOCK: Mutex<()> = Mutex::new(());

fn path(session: &Path) -> Result<PathBuf> {
    Ok(session
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Missing private state"))?
        .join("command-alerts.json"))
}

fn read(session: &Path) -> Result<Policy> {
    let path = path(session)?;
    let meta = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Policy::default());
        }
        Err(error) => return Err(error.into()),
    };
    if !meta.is_file() || meta.len() > 16384 {
        bail!("Invalid alert state");
    }
    let policy: Policy = serde_json::from_slice(&fs::read(path)?)?;
    if policy.reconnect_chats.len() > 32 || policy.reconnect_chats.keys().any(|chat| !valid_chat(chat)) {
        bail!("Invalid reconnect alert destinations");
    }
    Ok(policy)
}

pub fn mode(session: &Path, kind: Kind) -> Mode {
    let Ok(policy) = read(session) else {
        return Mode::Off;
    };
    match kind {
        Kind::Processing => policy.processing.unwrap_or(policy.error),
        Kind::Success => policy.success.unwrap_or(policy.error),
        Kind::Admission | Kind::HtmlUnverified | Kind::HtmlTimeout => policy.admission,
        Kind::Denied => policy.denied,
        Kind::Error => policy.error,
    }
}

pub fn configure(session: &Path, command: &str) -> Result<String> {
    let _guard = LOCK
        .lock()
        .map_err(|_| anyhow::anyhow!("Alert configuration unavailable"))?;
    let mut policy = read(session)?;
    let parts: Vec<_> = command.split_whitespace().collect();
    match parts.as_slice() {
        ["=/>set", "alerts"] => {}
        ["=/>set", "alerts", value] => {
            let mode = Mode::parse(value)?;
            policy.processing = Some(mode);
            policy.success = Some(mode);
            policy.admission = mode;
            policy.denied = mode;
            policy.error = mode;
            policy.reconnect_reaction = None;
        }
        ["=/>set", "alerts", kind, value] => {
            let mode = Mode::parse(value)?;
            match *kind {
                "processing" => policy.processing = Some(mode),
                "success" => policy.success = Some(mode),
                "admission" => policy.admission = mode,
                "denied" => policy.denied = mode,
                "error" => policy.error = mode,
                _ => bail!("Invalid alert type"),
            }
        }
        _ => bail!("Invalid alert command"),
    }
    if parts.len() > 2 { save(session, &policy)?; }
    Ok(format!(
        "Ámbito: Socket\nProcesando: {}\nÉxito: {}\nAdmisión: {}\nPermisos: {}\nErrores: {}\nModos: reaction | text | off",
        policy.processing.unwrap_or(policy.error).label(),
        policy.success.unwrap_or(policy.error).label(),
        policy.admission.label(),
        policy.denied.label(),
        policy.error.label()
    ))
}


fn save(session: &Path, policy: &Policy) -> Result<()> {
        let path = path(session)?;
        let temp = path.with_extension("tmp");
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temp)?;
        let data = serde_json::to_vec(policy)?;
        let result = file
            .write_all(&data)
            .and_then(|()| file.sync_all())
            .and_then(|()| fs::rename(&temp, &path));
        if let Err(error) = result {
            let _ = fs::remove_file(temp);
            return Err(error.into());
        }
    Ok(())
}

fn valid_chat(chat: &str) -> bool {
    let Some((id, domain)) = chat.split_once('@') else { return false; };
    match domain {
        "g.us" => !id.is_empty() && id.len() <= 64
            && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')
            && id.bytes().any(|b| b.is_ascii_digit()),
        "s.whatsapp.net" | "lid" => (8..=20).contains(&id.len())
            && id.bytes().all(|b| b.is_ascii_digit()),
        _ => false,
    }
}

fn reconnect_enabled(policy: &Policy, chat: &str) -> bool {
    // Unknown chats never receive a proactive notification, including when
    // the socket default is on. Inherit explicitly enrolls this destination.
    policy.reconnect_chats.get(chat).is_some_and(|value| value.unwrap_or(policy.reconnect_socket))
}

pub fn reconnect_targets(session: &Path) -> Vec<String> {
    let Ok(policy) = read(session) else { return Vec::new(); };
    policy.reconnect_chats.keys().filter(|chat| reconnect_enabled(&policy, chat)).cloned().collect()
}

pub fn reconnect_allowed(session: &Path, chat: &str) -> bool {
    read(session).is_ok_and(|policy| reconnect_enabled(&policy, chat))
}

fn reaction_enabled(policy: &Policy) -> bool {
    policy.reconnect_reaction.unwrap_or(policy.success.unwrap_or(policy.error) == Mode::Reaction)
}

pub fn reconnect_reaction_allowed(session: &Path) -> bool {
    read(session).is_ok_and(|policy| reaction_enabled(&policy))
}

fn state(value: bool) -> &'static str { if value { "on" } else { "off" } }

pub fn reconnect_summary(session: &Path, chat: &str) -> Result<String> {
    let policy = read(session)?;
    let configured = match policy.reconnect_chats.get(chat) {
        Some(Some(true)) => "on",
        Some(Some(false)) => "off",
        Some(None) => "inherit",
        None => "off (sin activar)",
    };
    Ok(format!("Reconexión · reacción del socket: {} ({}; {})\nReconexión · mensaje del chat: {configured} (efectivo: {})\nReconexión · mensaje del socket (chats inscritos): {}",
        state(reaction_enabled(&policy)), if policy.reconnect_reaction.is_none() { "hereda alertas de éxito" } else { "explícito" },
        matter_baileys_rust::classic_template::alert_emoji("reconnect"),
        state(reconnect_enabled(&policy, chat)), state(policy.reconnect_socket)))
}

/// Only called after authenticated controller admission. The destination is the
/// current transport chat, never an arbitrary command argument.
pub fn configure_reconnect(session: &Path, chat: &str, command: &str) -> Result<String> {
    if !valid_chat(chat) { bail!("Chat no admitido para alertas de reconexión"); }
    let _guard = LOCK.lock().map_err(|_| anyhow::anyhow!("Alert configuration unavailable"))?;
    let mut policy = read(session)?;
    let mut scope = None;
    let mut action = None;
    let mut tokens = command.split_whitespace().skip(3).peekable();
    let reaction = tokens.peek() == Some(&"reaction");
    if reaction || tokens.peek() == Some(&"message") { tokens.next(); }
    for token in tokens {
        match token {
            "--chat" | "--socket" | "--mod" if scope.is_none() => scope = Some(token),
            "on" | "off" | "inherit" if action.is_none() => action = Some(token),
            _ => bail!("Uso: =/>set alerts reconnect [on|off|inherit] [--chat|--socket]"),
        }
    }
    if reaction {
        if scope == Some("--chat") { bail!("La reacción de reconexión es del socket"); }
        if let Some(action) = action {
            policy.reconnect_reaction = match action { "on" => Some(true), "off" => Some(false), _ => None };
            save(session, &policy)?;
        }
        return reconnect_summary(session, chat);
    }
    if let Some(action) = action {
        if matches!(scope, Some("--socket" | "--mod")) {
            policy.reconnect_socket = match action {
                "on" => true, "off" => false,
                _ => bail!("El socket solo admite on/off"),
            };
        } else if action == "off" {
            // Removing enrollment also prevents any future socket-wide default
            // from enabling the destination implicitly.
            policy.reconnect_chats.remove(chat);
        } else {
            if !policy.reconnect_chats.contains_key(chat) && policy.reconnect_chats.len() >= 32 {
                bail!("Límite de 32 destinos inscritos; desactiva un chat primero");
            }
            policy.reconnect_chats.insert(chat.to_owned(), if action == "on" { Some(true) } else { None });
        }
        save(session, &policy)?;
    }
    reconnect_summary(session, chat)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_preferences_persist_and_default_to_reaction() {
        let dir = std::env::temp_dir().join(format!("matter-alerts-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let session = dir.join("session.db");
        assert_eq!(mode(&session, Kind::Processing), Mode::Reaction);
        assert_eq!(mode(&session, Kind::Success), Mode::Reaction);
        assert_eq!(mode(&session, Kind::Denied), Mode::Reaction);
        configure(&session, "=/>set alerts text").unwrap();
        assert_eq!(mode(&session, Kind::Admission), Mode::Text);
        configure(&session, "=/>set alerts error off").unwrap();
        assert_eq!(mode(&session, Kind::Error), Mode::Off);
        assert_eq!(mode(&session, Kind::Denied), Mode::Text);
        assert!(configure(&session, "=/>set alerts denied invalid").is_err());
        configure(&session, "=/>set alerts off").unwrap();
        assert_eq!(mode(&session, Kind::Processing), Mode::Off);
        assert_eq!(mode(&session, Kind::Success), Mode::Off);
        assert_eq!(mode(&session, Kind::Denied), Mode::Off);
        configure(&session, "=/>set alerts success reaction").unwrap();
        assert_eq!(mode(&session, Kind::Success), Mode::Reaction);
        assert_eq!(mode(&session, Kind::Error), Mode::Off);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reconnect_is_opt_in_and_socket_inheritance_is_explicit() {
        let dir = std::env::temp_dir().join(format!("matter-reconnect-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let session = dir.join("session.db");
        let a = "120123456789@g.us";
        let b = "120987654321@g.us";
        let c = "5215555555555@s.whatsapp.net";
        assert!(reconnect_targets(&session).is_empty());
        configure_reconnect(&session, a, "=/>set alerts reconnect on").unwrap();
        assert_eq!(reconnect_targets(&session), vec![a.to_owned()]);
        assert!(!reconnect_allowed(&session, b));
        configure_reconnect(&session, a, "=/>set alerts reconnect --socket on").unwrap();
        assert!(!reconnect_allowed(&session, b));
        configure_reconnect(&session, b, "=/>set alerts reconnect inherit").unwrap();
        assert!(reconnect_allowed(&session, b));
        configure_reconnect(&session, b, "=/>set alerts reconnect --socket off").unwrap();
        assert!(!reconnect_allowed(&session, b));
        assert!(reconnect_allowed(&session, a));
        configure_reconnect(&session, c, "=/>set alerts reconnect on").unwrap();
        assert!(reconnect_allowed(&session, c));
        configure_reconnect(&session, a, "=/>set alerts reconnect off").unwrap();
        assert!(!reconnect_allowed(&session, a));
        assert!(configure_reconnect(&session, c, "=/>set alerts reconnect --global on").is_err());
        assert!(configure_reconnect(&session, "status@broadcast", "=/>set alerts reconnect on").is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reconnect_reaction_follows_alerts_and_message_is_independent() {
        let dir = std::env::temp_dir().join(format!("matter-reaction-reconnect-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let session = dir.join("session.db");
        let chat = "120123456789@g.us";
        assert!(reconnect_reaction_allowed(&session));
        assert!(!reconnect_allowed(&session, chat));
        configure(&session, "=/>set alerts off").unwrap();
        assert!(!reconnect_reaction_allowed(&session));
        configure_reconnect(&session, chat, "=/>set alerts reconnect reaction on").unwrap();
        assert!(reconnect_reaction_allowed(&session));
        configure_reconnect(&session, chat, "=/>set alerts reconnect message on").unwrap();
        configure_reconnect(&session, chat, "=/>set alerts reconnect reaction off").unwrap();
        assert!(!reconnect_reaction_allowed(&session));
        assert!(reconnect_allowed(&session, chat));
        configure(&session, "=/>set alerts reaction").unwrap();
        assert!(reconnect_reaction_allowed(&session));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn legacy_inactive_preference_is_discarded() {
        let raw = r#"{"admission":"reaction","denied":"text","error":"off","inactive":"reaction"}"#;
        let policy: Policy = serde_json::from_str(raw).unwrap();
        assert_eq!(policy.denied, Mode::Text);
        assert_eq!(policy.error, Mode::Off);
        assert!(!serde_json::to_string(&policy).unwrap().contains("inactive"));
    }

}
