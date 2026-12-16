//! Persistent local runtime suspension; no logout, process termination or pairing.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{anyhow, bail, Result};
use std::{fs::{self, OpenOptions}, io::ErrorKind, path::{Path, PathBuf}};

fn marker(session: &Path) -> Result<PathBuf> {
    Ok(session.parent().ok_or_else(|| anyhow!("Missing private state"))?.join("runtime-paused"))
}

/// The only direct command families admitted while suspended.
pub fn bare_status_request(text: &str) -> bool {
    matches!(text.trim(), "=/>status" | "=/>estado")
}

pub fn status_request(text: &str) -> bool {
    matches!(text.split_whitespace().collect::<Vec<_>>().as_slice(),
        ["=/>status" | "=/>estado"] | ["=/>status", "capture" | "bot" | "server" | "vault" | "device"] | ["=/>status" | "=/>estado", "chat" | "socket" | "global" | "mod" | "--global" | "--mod"])
}

pub fn allows_command(text: &str) -> bool {
    direct_action(text).is_some() || status_request(text)
}

pub fn direct_action(text: &str) -> Option<&'static str> {
    match text.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["=/>stop"] | ["=/>stop", "full"] => Some("stop"),
        ["=/>suspend"] => Some("suspend"),
        ["=/>hibernate"] => Some("hibernate"),
        ["=/>start"] => Some("start"),
        ["=/>tasks"] | ["=/>tasks", "bot"] => Some("tasks-bot"),
        ["=/>tasks", "server"] => Some("tasks-server"),
        _ => None,
    }
}

fn hibernation_path(session: &Path) -> Result<PathBuf> {
    Ok(session.parent().ok_or_else(|| anyhow!("Missing private state"))?.join("runtime-hibernating"))
}

pub fn hibernating(session: &Path) -> bool {
    hibernation_path(session).ok().is_some_and(|path| fs::symlink_metadata(path).is_ok())
}

pub fn set_hibernation(session: &Path, enable: bool) -> Result<()> {
    set_private_marker(hibernation_path(session)?, enable)
}

fn stopped_path(session: &Path) -> Result<PathBuf> {
    Ok(session.parent().ok_or_else(|| anyhow!("Missing private state"))?.join("runtime-stopped"))
}

pub fn stopped(session: &Path) -> bool {
    match stopped_path(session) {
        Ok(path) => !matches!(fs::symlink_metadata(path), Err(e) if e.kind() == ErrorKind::NotFound),
        Err(_) => true,
    }
}

pub fn set_stopped(session: &Path, enable: bool) -> Result<()> {
    set_private_marker(stopped_path(session)?, enable)
}

fn set_private_marker(path: PathBuf, enable: bool) -> Result<()> {
    match fs::symlink_metadata(&path) {
        Ok(meta) => {
            if !meta.is_file() || meta.len() != 0 { bail!("Invalid hibernation marker"); }
            #[cfg(unix)]
            {
                use std::os::unix::fs::{MetadataExt, PermissionsExt};
                if meta.nlink() != 1 || meta.permissions().mode() & 0o077 != 0 { bail!("Unsafe hibernation marker"); }
            }
            if !enable { fs::remove_file(path)?; }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            if enable {
                let mut options = OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
                options.open(path)?.sync_all()?;
            }
        }
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

pub fn state_label(session: &Path) -> &'static str {
    if stopped(session) { "Detenido (STOP) · control disponible" }
    else if hibernating(session) { "Hibernando (HIBERNATE)" }
    else if paused(session) { "Suspendido (SUSPEND)" }
    else { "Activo (START)" }
}

/// Keep the existing controller's style and place provider-only fields inside
/// its standard frame. Plain/custom responses keep their original text.
pub fn append_status_details(body: &str, details: &str, footer: &str) -> String {
    let body = body.trim_end_matches('\n');
    let footer = footer.trim_end_matches('\n');
    if let Some(prefix) = body.strip_suffix(footer).filter(|_| !footer.is_empty()) {
        return format!("{}\n{details}\n{footer}", prefix.trim_end_matches('\n'));
    }
    format!("{body}\n{details}")
}

/// Fail closed on unreadable or suspicious state.
pub fn paused(session: &Path) -> bool {
    if stopped(session) || hibernating(session) { return true; }
    let Ok(path) = marker(session) else { return true; };
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => false,
        _ => true,
    }
}

pub fn set(session: &Path, suspend: bool) -> Result<()> {
    let path = marker(session)?;
    match fs::symlink_metadata(&path) {
        Ok(meta) => {
            if !meta.is_file() || meta.len() != 0 { bail!("Invalid pause marker"); }
            #[cfg(unix)]
            {
                use std::os::unix::fs::{MetadataExt, PermissionsExt};
                if meta.nlink() != 1 || meta.permissions().mode() & 0o077 != 0 { bail!("Unsafe pause marker"); }
            }
            if !suspend { fs::remove_file(path)?; }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            if suspend {
                let mut options = OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
                options.open(path)?.sync_all()?;
            }
        }
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_admits_only_direct_controls_and_read_only_status() {
        assert!(bare_status_request("=/>status"));
        assert!(bare_status_request("=/>estado"));
        assert!(!bare_status_request("=/>status capture"));
        assert!(!bare_status_request("=/>capture status"));
        assert!(!allows_command("=/>capture status"));
        assert!(!allows_command("=/>estado capture"));
        for text in ["=/>start", "=/>stop", "=/>stop full", "=/>suspend", "=/>hibernate", "=/>tasks bot", "=/>tasks server", "=/>status", "=/>estado"] {
            assert!(allows_command(text));
        }
        for text in ["=/>status capture", "=/>status --global", "=/>status --mod", "=/>status chat", "=/>status socket"] {
            assert!(allows_command(text));
        }
        for text in ["=/>ping", "=/>menu", "=/>eval", "=/>exec", "=/>execute", "=/>capture list", "=/>status unknown"] {
            assert!(!allows_command(text));
        }
    }

    #[test]
    fn complete_status_keeps_existing_chat_and_footer() {
        let body = "Status\nChat: ON\nVault: Activo\nCierre\n";
        let extra = "Runtime global: Suspendido (STOP)\nDevice: Android\nCapture: Suspendido";
        assert_eq!(append_status_details(body, extra, "Cierre"),
            format!("Status\nChat: ON\nVault: Activo\n{extra}\nCierre"));
        assert_eq!(append_status_details("Chat: ON", extra, "Cierre"),
            format!("Chat: ON\n{extra}"));
    }

    #[test]
    fn pause_persists_and_start_is_idempotent() {
        let dir = std::env::temp_dir().join(format!("matter-pause-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let session = dir.join("session.db");
        assert!(!paused(&session));
        set(&session, true).unwrap();
        assert!(paused(&session));
        set(&session, true).unwrap();
        assert!(paused(&session));
        set(&session, false).unwrap();
        assert!(!paused(&session));
        set(&session, false).unwrap();
        set_stopped(&session, true).unwrap();
        assert!(paused(&session));
        assert!(state_label(&session).contains("STOP"));
        assert!(allows_command("=/>status"));
        assert!(!allows_command("=/>ping"));
        set_stopped(&session, false).unwrap();
        assert!(!paused(&session));
        fs::remove_dir_all(dir).unwrap();
    }
}
