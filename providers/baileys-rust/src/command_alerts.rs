// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::{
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
    if !meta.is_file() || meta.len() > 1024 {
        bail!("Invalid alert state");
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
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
    if parts.len() > 2 {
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
        let data = serde_json::to_vec(&policy)?;
        let result = file
            .write_all(&data)
            .and_then(|()| file.sync_all())
            .and_then(|()| fs::rename(&temp, &path));
        if let Err(error) = result {
            let _ = fs::remove_file(temp);
            return Err(error.into());
        }
    }
    Ok(format!(
        "Ámbito: Socket\nProcesando: {}\nÉxito: {}\nAdmisión: {}\nPermisos: {}\nErrores: {}\nModos: reaction | text | off",
        policy.processing.unwrap_or(policy.error).label(),
        policy.success.unwrap_or(policy.error).label(),
        policy.admission.label(),
        policy.denied.label(),
        policy.error.label()
    ))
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
    fn legacy_inactive_preference_is_discarded() {
        let raw = r#"{"admission":"reaction","denied":"text","error":"off","inactive":"reaction"}"#;
        let policy: Policy = serde_json::from_str(raw).unwrap();
        assert_eq!(policy.denied, Mode::Text);
        assert_eq!(policy.error, Mode::Off);
        assert!(!serde_json::to_string(&policy).unwrap().contains("inactive"));
    }

}
