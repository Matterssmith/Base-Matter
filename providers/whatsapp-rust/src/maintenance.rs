// Fixed maintenance operations; no shell text or Git arguments come from WhatsApp.
// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use whatsapp_matter_rust_provider::classic_template::{self, ReportBlock, ReportRow};

const REQUEST: &str = "maintenance-restart.pending.json";
const RESULT: &str = "maintenance-restart.result";

fn styled_sections(sections: &[(&str, &str)], plain: bool) -> Result<String> {
    if sections
        .iter()
        .any(|(_, body)| body.is_empty() || body.chars().any(|c| c.is_control() && c != '\n'))
    {
        bail!("Invalid maintenance report");
    }
    let text = if plain {
        sections
            .iter()
            .map(|(title, body)| format!("{title}\n{body}"))
            .collect::<Vec<_>>()
            .join("\n\n")
    } else {
        whatsapp_matter_rust_provider::classic_template::maintenance_reports(sections)
            .ok_or_else(|| anyhow::anyhow!("Invalid maintenance layout"))?
    };
    if text.len() > 3800 {
        bail!("Maintenance report exceeds transport limit");
    }
    Ok(text)
}

pub fn styled(title: &str, body: &str, plain: bool) -> Result<String> {
    styled_sections(&[(title, body)], plain)
}

/// The execution path, not the wording of a notice, decides which blocks exist.
pub enum UpdateAction {
    None,
    Note(String),
    Reload(String),
}

fn render_update_blocks(blocks: &[ReportBlock<'_>], plain: bool) -> Result<String> {
    for block in blocks {
        for row in &block.rows {
            if std::iter::once(row.text)
                .chain(row.children.iter().copied())
                .any(|line| line.chars().any(char::is_control))
            {
                bail!("Invalid maintenance row");
            }
        }
    }
    let text = if plain {
        let mut sections = Vec::new();
        for block in blocks {
            let mut lines = vec![block.title.to_owned()];
            for row in &block.rows {
                lines.push(row.text.to_owned());
                lines.extend(row.children.iter().map(|line| format!("  {line}")));
            }
            sections.push(lines.join("\n"));
        }
        sections.join("\n\n")
    } else {
        classic_template::render_report_blocks(blocks)
            .ok_or_else(|| anyhow::anyhow!("Invalid maintenance layout"))?
    };
    if text.len() > 3800 {
        bail!("Maintenance report exceeds transport limit");
    }
    Ok(text)
}

fn update_blocks<'a>(
    body: &'a str,
    verification: Option<&'a str>,
    action: &'a UpdateAction,
    plain: bool,
) -> Vec<ReportBlock<'a>> {
    let mut summary = Vec::new();
    let mut changes = Vec::new();
    let mut tail = Vec::new();
    let mut reading_changes = false;
    let mut applied = false;
    for line in body.lines() {
        if line == "Cambios (máx. 5):" {
            reading_changes = true;
        } else if let Some(change) = line.strip_prefix("• ").filter(|_| reading_changes) {
            changes.push(change);
        } else {
            reading_changes = false;
            if let Some(count) = line.strip_prefix("Commits aplicados: ") {
                applied = count.trim().parse::<u64>().is_ok_and(|count| count > 0);
            }
            if line.starts_with("Bot:") || line.starts_with("Duración:") {
                tail.push(line);
            } else {
                summary.push(line);
            }
        }
    }
    let mut rows = summary.into_iter().map(ReportRow::line).collect::<Vec<_>>();
    if applied {
        if !changes.is_empty() {
            rows.push(ReportRow {
                text: if plain {
                    "Cambios"
                } else {
                    classic_template::report_section_label("changes").unwrap_or("Cambios")
                },
                children: changes,
            });
        }
        if let Some(verification) = verification.filter(|value| !value.trim().is_empty()) {
            rows.push(ReportRow {
                text: if plain {
                    "Verificación"
                } else {
                    classic_template::report_section_label("verification").unwrap_or("Verificación")
                },
                children: verification.lines().collect(),
            });
        }
    }
    if let UpdateAction::Note(note) = action {
        rows.extend(note.lines().map(ReportRow::line));
    }
    rows.extend(tail.into_iter().map(ReportRow::line));
    let mut blocks = vec![ReportBlock {
        title: "Update",
        rows,
    }];
    match action {
        UpdateAction::Reload(body) => blocks.push(ReportBlock {
            title: "Reload",
            rows: body.lines().map(ReportRow::line).collect(),
        }),
        UpdateAction::None | UpdateAction::Note(_) => {}
    }
    blocks
}

pub fn update_message(
    body: &str,
    verification: Option<&str>,
    action: &UpdateAction,
    plain: bool,
) -> Result<String> {
    render_update_blocks(&update_blocks(body, verification, action, plain), plain)
}

pub fn update_console_rows(
    body: &str,
    verification: Option<&str>,
    action: &UpdateAction,
) -> String {
    update_blocks(body, verification, action, false)
        .iter()
        .map(|block| classic_template::report_rows_with_close(&block.rows, false))
        .collect::<Vec<_>>()
        .join("")
}

fn policy_path(session: &Path) -> Result<PathBuf> {
    Ok(session
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Missing private state"))?
        .join("maintenance-update-policy"))
}

pub fn update_policy(session: &Path) -> Result<String> {
    let path = policy_path(session)?;
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok("restart".into()),
        Err(error) => Err(error.into()),
        Ok(meta) => {
            if !meta.is_file() || meta.len() > 16 {
                bail!("Invalid policy file");
            }
            let value = fs::read_to_string(path)?;
            match value.trim() {
                "manual" | "restart" | "reload" => Ok(value.trim().to_owned()),
                _ => bail!("Invalid update policy"),
            }
        }
    }
}

/// Read the same persisted values as the individual set commands. The
/// fixed query has no value argument and never writes alert configuration.
pub fn settings_overview(session: &Path) -> String {
    let alerts = crate::command_alerts::configure(session, "=/>set alerts")
        .map(|body| {
            body.lines()
                .filter(|line| !line.starts_with("Ámbito:") && !line.starts_with("Modos:"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_else(|_| "Alertas: no disponibles".into());
    let update = update_policy(session).unwrap_or_else(|_| "no disponible".into());
    format!("Actualización: {update}\nAlertas del socket\n{alerts}")
}

pub fn set_update(session: &Path, command: &str) -> Result<String> {
    let words: Vec<_> = command.split_whitespace().collect();
    match words.as_slice() {
        ["=/>set", "update"] => {}
        ["=/>set", "update", mode @ ("manual" | "none" | "restart" | "reload")] => {
            let mode = if *mode == "none" { "manual" } else { *mode };
            let path = policy_path(session)?;
            let _ = update_policy(session)?;
            let temporary = path.with_extension("tmp");
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&temporary)?;
            let written = file
                .write_all(mode.as_bytes())
                .and_then(|()| file.sync_all())
                .and_then(|()| fs::rename(&temporary, &path));
            if let Err(error) = written {
                let _ = fs::remove_file(temporary);
                return Err(error.into());
            }
        }
        _ => bail!("Invalid update policy command"),
    }
    let policy = update_policy(session)?;
    Ok(format!(
        "Modo: {policy}\nmanual: actualizar sin reiniciar.\nrestart (predeterminado): verificar y reiniciar automáticamente.\nreload: recarga de vistas del socket; código Rust nuevo requiere restart."
    ))
}

pub fn activation_pending() -> bool {
    let Ok(running) = std::env::var("MATTER_WA_RUNNING_REVISION") else {
        return false;
    };
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root())
        .output()
        .is_ok_and(|result| {
            result.status.success() && String::from_utf8_lossy(&result.stdout).trim() != running
        })
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn update_source() -> (String, &'static str) {
    let started = Instant::now();
    let output = Command::new("bash")
        .arg(root().join("scripts/matter-update-source.sh"))
        .current_dir(root())
        .env("GIT_TERMINAL_PROMPT", "0")
        .output();
    let Ok(output) = output else {
        return (
            "Estado: Fallido\nMotivo: no se pudo iniciar Git.".into(),
            "MANTENIMIENTO FALLIDO",
        );
    };
    let state = match output.status.code() {
        Some(0) => "MANTENIMIENTO COMPLETADO",
        Some(10) => "MANTENIMIENTO SIN CAMBIOS",
        Some(20) => "MANTENIMIENTO BLOQUEADO",
        _ => "MANTENIMIENTO FALLIDO",
    };
    let report = String::from_utf8_lossy(&output.stdout);
    let body: String = report
        .chars()
        .filter(|c| {
            *c == '\n'
                || (!c.is_control()
                    && !matches!(*c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        })
        .take(1100)
        .collect();
    let body = if body.trim().is_empty() {
        "Estado: Fallido\nMotivo: actualización sin resultado verificable.".into()
    } else {
        body
    };
    let body = if output.status.code() == Some(0) {
        format!(
            "{}\nDuración: {:.2}s\nBot: Activo",
            body.trim(),
            started.elapsed().as_secs_f64()
        )
    } else {
        format!("{}\nBot: Activo", body.trim())
    };
    (body, state)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pending {
    chat: String,
    plain: bool,
    #[serde(default)]
    update: Option<String>,
    #[serde(default)]
    started_ms: Option<u64>,
    #[serde(default)]
    target: Option<super::command_alerts::DeferredTarget>,
}

fn paths(session: &Path) -> Result<(PathBuf, PathBuf)> {
    let parent = session
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Missing state"))?;
    Ok((parent.join(REQUEST), parent.join(RESULT)))
}

fn valid_chat(chat: &str) -> bool {
    let Some((id, domain)) = chat.split_once('@') else {
        return false;
    };
    !id.is_empty()
        && id.len() <= 80
        && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')
        && matches!(domain, "g.us" | "lid" | "s.whatsapp.net")
}

pub fn request_restart(
    session: &Path,
    chat: &str,
    plain: bool,
    update: Option<&str>,
    target: Option<super::command_alerts::DeferredTarget>,
) -> Result<()> {
    let (request, result) = paths(session)?;
    if !valid_chat(chat) || result.exists() {
        bail!("Invalid restart request");
    }
    let data = serde_json::to_vec(&Pending {
        chat: chat.to_owned(),
        plain,
        update: update.map(str::to_owned),
        started_ms: unix_ms(),
        target,
    })?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&request)?;
    if let Err(error) = file.write_all(&data).and_then(|()| file.sync_all()) {
        let _ = fs::remove_file(request);
        return Err(error.into());
    }
    Ok(())
}

fn unix_ms() -> Option<u64> {
    u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_millis(),
    )
    .ok()
}

pub struct RestartReport {
    pub chat: String,
    pub body: String,
    pub target: Option<super::command_alerts::DeferredTarget>,
    pub kind: super::command_alerts::Kind,
}

// Never relay raw compiler output, absolute paths, environment or source lines.
fn failure_gate(gate: &str) -> Option<(&'static str, &'static str)> {
    Some(match gate {
        "PRECHECK" => ("Preverificación", "Requisitos o estado local no válidos"),
        "FORMAT" | "BASE_FORMAT" => ("Formato / Base", "rustfmt rechazó el formato"),
        "PROVIDER_FORMAT" => ("Formato / WhatsApp", "rustfmt rechazó el formato"),
        "BASE_CHECK" => ("Check / Base", "Cargo check falló"),
        "PROVIDER_CHECK" => ("Check / WhatsApp", "Cargo check falló"),
        "BASE_TEST" => ("Pruebas / Base", "Cargo test falló"),
        "PROVIDER_TEST" => ("Pruebas / WhatsApp", "Cargo test falló"),
        "BASE_CLIPPY" => ("Clippy / Base", "Cargo clippy falló"),
        "PROVIDER_CLIPPY" => ("Clippy / WhatsApp", "Cargo clippy falló"),
        "BASE_BUILD" => ("Compilación / Base", "Cargo build falló"),
        "PROVIDER_BUILD" => ("Compilación / WhatsApp", "Cargo build falló"),
        "BASE_CHECK_TEST_CLIPPY" => ("Verificación / Base", "Check, test o Clippy falló"),
        "PROVIDER_CHECK_TEST_CLIPPY" => ("Verificación / WhatsApp", "Check, test o Clippy falló"),
        "BUILD" => ("Compilación", "Cargo build falló"),
        "INTEGRITY" => ("Integridad", "No se verificó el artefacto nuevo"),
        _ => return None,
    })
}

fn safe_source_location(raw: &str, root: &Path) -> Option<String> {
    let (file, line) = raw.trim().trim_end_matches(':').rsplit_once(':')?;
    let line = line.parse::<u32>().ok().filter(|line| *line > 0)?;
    let path = Path::new(file);
    let path = if path.is_absolute() {
        path.strip_prefix(root).ok()?
    } else {
        path
    };
    let path = path.to_str()?;
    if !(path.starts_with("src/")
        || path.starts_with("tests/")
        || path.starts_with("providers/whatsapp-rust/src/")
        || path.starts_with("providers/whatsapp-rust/tests/"))
        || !path.ends_with(".rs")
        || path.len() > 100
        || path.contains("..")
        || !path
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/_-.".contains(&byte))
    {
        return None;
    }
    Some(format!("{path}:{line}"))
}

fn build_failure_summary(log: &str, root: &Path) -> Option<String> {
    let status = log
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("MATTER_BUILD_STATUS="))?
        .parse::<u8>()
        .ok()
        .filter(|status| *status != 0)?;
    let gate = log
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("MATTER_BUILD_LAST_GATE="))
        .or_else(|| {
            log.lines()
                .rev()
                .find_map(|line| line.strip_prefix("MATTER_GATE="))
        })?;
    let (stage, reason) = failure_gate(gate)?;
    let mut report = format!("Etapa: {stage}\nMotivo: {reason}\nCódigo de salida: {status}");
    if let Some(revision) = log
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("MATTER_BUILD_REVISION="))
        .filter(|sha| sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()))
    {
        report.push_str(&format!("\nVersión rechazada: {}", &revision[..7]));
    }
    if let Some(code) = log.lines().find_map(|line| {
        let code = line.trim().strip_prefix("error[")?.split_once(']')?.0;
        (code.len() == 5
            && code.starts_with('E')
            && code[1..].bytes().all(|byte| byte.is_ascii_digit()))
        .then_some(code)
    }) {
        report.push_str(&format!("\nError Rust: {code}"));
    }
    let mut locations = Vec::new();
    for line in log.lines() {
        let line = line.trim();
        let location = if let Some(raw) = line.strip_prefix("Diff in ") {
            safe_source_location(raw, root)
        } else if let Some(raw) = line.strip_prefix("--> ") {
            raw.rsplit_once(':')
                .and_then(|(raw, col)| col.parse::<u32>().ok().map(|_| raw))
                .and_then(|raw| safe_source_location(raw, root))
        } else {
            None
        };
        if let Some(location) = location {
            if !locations.contains(&location) {
                locations.push(location);
            }
        }
        if locations.len() == 3 {
            break;
        }
    }
    for location in locations {
        report.push_str(&format!("\nArchivo: {location}"));
    }
    Some(report)
}

fn recent_build_failure(started_ms: Option<u64>) -> Option<String> {
    let started = started_ms?;
    let root = PathBuf::from(std::env::var_os("MATTER_WA_RECOVERY_ROOT")?);
    let path = PathBuf::from(std::env::var_os("HOME")?)
        .join(".local/state/base-matter/build-logs/last-failed.log");
    let metadata = fs::symlink_metadata(&path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            return None;
        }
    }
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_millis();
    if modified < u128::from(started) {
        return None;
    }
    // Bound memory and disclosure even for very large compiler logs.
    const LIMIT: u64 = 256 * 1024;
    let mut file = fs::File::open(path).ok()?;
    file.seek(SeekFrom::End(
        -i64::try_from(metadata.len().min(LIMIT)).ok()?,
    ))
    .ok()?;
    let mut bytes = Vec::new();
    file.take(LIMIT).read_to_end(&mut bytes).ok()?;
    build_failure_summary(&String::from_utf8_lossy(&bytes), &root)
}

pub fn restart_report(session: &Path) -> Result<Option<RestartReport>> {
    let (request, result) = paths(session)?;
    if !request.is_file() || !result.is_file() {
        return Ok(None);
    }
    for file in [&request, &result] {
        let meta = fs::symlink_metadata(file)?;
        if !meta.is_file() || meta.len() > 8192 {
            bail!("Invalid private maintenance report");
        }
    }
    let pending: Pending = serde_json::from_slice(&fs::read(request)?)?;
    if !valid_chat(&pending.chat) {
        bail!("Invalid maintenance destination");
    }
    let status = fs::read_to_string(result)?;
    let (verification, body) = match status.trim() {
        "verified-built" => (
            Some("Integridad: OK\nFormato: OK\nPruebas: OK\nClippy: OK\nCompilación: OK"),
            "Estado: Completado\nControlador: activo\nWhatsApp: conectado\nSesión: conservada.",
        ),
        "verified" => (
            Some("Compilación verificada: OK"),
            "Estado: Completado\nControlador: activo\nWhatsApp: conectado\nSesión: conservada.",
        ),
        "verified-reused" => (
            Some("Compilación verificada: OK (reutilizada)"),
            "Estado: Completado\nControlador: activo\nWhatsApp: conectado\nSesión: conservada.",
        ),
        "build-failed-recovered" => (
            Some("Verificación o compilación nueva: Fallida"),
            "Estado: Fallido\nRecuperación: versión anterior verificada\nWhatsApp: conectado\nSesión: conservada.",
        ),
        "start-failed-recovered" => (
            Some("Arranque de versión nueva: Fallido"),
            "Estado: Fallido\nRecuperación: versión anterior verificada\nWhatsApp: conectado\nSesión: conservada.",
        ),
        "build-failed" => (
            Some("Verificación o compilación: Fallida"),
            "Estado: Fallido\nWhatsApp: conectado posteriormente.",
        ),
        "start-failed" => (
            Some("Arranque: rechazado"),
            "Estado: Fallido\nWhatsApp: conectado posteriormente.",
        ),
        _ => bail!("Unknown maintenance result"),
    };
    let mut body = body.to_owned();
    if let Ok(revision) = std::env::var("MATTER_WA_RUNNING_REVISION") {
        if revision.len() == 40 && revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            body.push_str(&format!("\nVersión activa: {}", &revision[..7]));
        }
    }
    if matches!(status.trim(), "build-failed" | "build-failed-recovered") {
        if let Some(summary) = recent_build_failure(pending.started_ms) {
            body.push('\n');
            body.push_str(&summary);
        } else {
            body.push_str("\nDetalle técnico: no disponible para este intento.");
        }
        body.push_str("\nRegistro completo: last-failed.log (local)");
    }
    if let Some(elapsed) = pending
        .started_ms
        .and_then(|started| unix_ms()?.checked_sub(started))
    {
        body.push_str(&format!("\nDuración: {:.2}s", elapsed as f64 / 1000.0));
    }
    let message = match pending.update.as_deref() {
        Some(_) => {
            if let Some(verification) = verification {
                body.push_str("\nVerificación:\n");
                body.push_str(verification);
            }
            styled("Update", &body, pending.plain)?
        }
        None => {
            if let Some(verification) = verification {
                body.push('\n');
                body.push_str(verification);
            }
            styled("Restart", &body, pending.plain)?
        }
    };
    let kind = if matches!(
        status.trim(),
        "verified" | "verified-built" | "verified-reused"
    ) {
        super::command_alerts::Kind::Success
    } else {
        super::command_alerts::Kind::Error
    };
    Ok(Some(RestartReport {
        chat: pending.chat,
        body: message,
        target: pending.target,
        kind,
    }))
}

pub fn clear_restart(session: &Path) {
    if let Ok((request, result)) = paths(session) {
        let _ = fs::remove_file(result);
        let _ = fs::remove_file(request);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_policy_defaults_to_restart_and_persists_explicit_modes() {
        let directory =
            std::env::temp_dir().join(format!("matter-update-policy-test-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let session = directory.join("session.db");
        assert_eq!(update_policy(&session).unwrap(), "restart");
        set_update(&session, "=/>set update restart").unwrap();
        assert_eq!(update_policy(&session).unwrap(), "restart");
        set_update(&session, "=/>set update reload").unwrap();
        assert_eq!(update_policy(&session).unwrap(), "reload");
        assert!(set_update(&session, "=/>set update arbitrary").is_err());
        set_update(&session, "=/>set update none").unwrap();
        assert_eq!(update_policy(&session).unwrap(), "manual");
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn settings_overview_reads_current_preferences_without_writing() {
        let directory = std::env::temp_dir().join(format!(
            "matter-settings-overview-test-{}",
            std::process::id()
        ));
        fs::create_dir(&directory).unwrap();
        let session = directory.join("session.db");
        let initial = settings_overview(&session);
        assert!(initial.contains("Actualización: restart"));
        assert!(initial.contains("Procesando: reaction"));
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);

        set_update(&session, "=/>set update reload").unwrap();
        crate::command_alerts::configure(&session, "=/>set alerts success off").unwrap();
        let saved_alerts = fs::read(directory.join("command-alerts.json")).unwrap();
        let saved_update = fs::read(directory.join("maintenance-update-policy")).unwrap();
        let report = settings_overview(&session);
        assert!(report.contains("Actualización: reload"));
        assert!(report.contains("Éxito: off"));
        assert_eq!(
            fs::read(directory.join("command-alerts.json")).unwrap(),
            saved_alerts
        );
        assert_eq!(
            fs::read(directory.join("maintenance-update-policy")).unwrap(),
            saved_update
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn build_failure_report_is_specific_and_does_not_disclose_raw_output() {
        let log = "MATTER_GATE=BASE_FORMAT\nDiff in /private/repo/src/whatsapp_bridge.rs:598:\n-secret=do-not-send\nDiff in /etc/private.rs:8:\nMATTER_BUILD_LAST_GATE=BASE_FORMAT\nMATTER_BUILD_STATUS=1\n";
        let report = build_failure_summary(log, Path::new("/private/repo")).unwrap();
        assert!(report.contains("Etapa: Formato / Base"));
        assert!(report.contains("Archivo: src/whatsapp_bridge.rs:598"));
        assert!(report.contains("Código de salida: 1"));
        assert!(!report.contains("secret"));
        assert!(!report.contains("/private/"));
        assert!(!report.contains("/etc/"));
        let compiler = "MATTER_GATE=PROVIDER_CHECK\nerror[E0308]: private text\n --> providers/whatsapp-rust/src/main.rs:123:4\nMATTER_BUILD_STATUS=101\n";
        let report = build_failure_summary(compiler, Path::new("/repo")).unwrap();
        assert!(report.contains("Error Rust: E0308"));
        assert!(report.contains("Archivo: providers/whatsapp-rust/src/main.rs:123"));
        assert!(!report.contains("private text"));
        assert!(build_failure_summary("MATTER_BUILD_STATUS=0", Path::new("/repo")).is_none());
    }

    #[test]
    fn maintenance_style_and_destination() {
        assert_eq!(
            styled("Update", "Estado: OK", true).unwrap(),
            "Update\nEstado: OK"
        );
        let matter = styled("Update", "Estado: OK", false).unwrap();
        assert_eq!(matter, "╭─ 💠 𝗨𝗽𝗱𝗮𝘁𝗲\n│·♪·╚[ Estado: OK\n╰───────────⟨ 🌀");
        assert!(styled("Restart", "Estado: OK", false)
            .unwrap()
            .starts_with("╭─ 💠 𝗥𝗲𝘀𝘁𝗮𝗿𝘁"));
        assert!(styled("Update", "Estado:\u{0000}", false).is_err());
        let report = update_message(
            "Estado: Código actualizado\nCommits aplicados: 1\nCambios (máx. 5):\n• abc cambio",
            Some("Integridad: OK"),
            &UpdateAction::Note("Activar: =/>restart".into()),
            false,
        )
        .unwrap();
        assert!(report.contains("│·♪·╠[ 𝗖𝗮𝗺𝗯𝗶𝗼𝘀\n│·♪·　 └ abc cambio"));
        assert!(report.contains("𝗩𝗲𝗿𝗶𝗳𝗶𝗰𝗮𝗰𝗶ó𝗻"));
        assert!(!report.contains("╭─ 💠 𝗥𝗲𝘀𝘁𝗮𝗿𝘁"));
        assert_eq!(report.matches("╭─ 💠").count(), 1);
        assert!(report.ends_with("╰───────────⟨ 🌀"));
        let plain = update_message(
            "Estado: Código actualizado\nCommits aplicados: 1\nCambios (máx. 5):\n• abc cambio",
            Some("Integridad: OK"),
            &UpdateAction::None,
            true,
        )
        .unwrap();
        assert!(plain.contains("Cambios\n  abc cambio"));
        assert!(!plain.contains("💠"));
        assert!(!plain.contains("✅"));
        let current = update_message(
            "Estado: Actualizado\nVersión: abc\nCambios pendientes: 0\nBot: Activo",
            None,
            &UpdateAction::None,
            false,
        )
        .unwrap();
        assert_eq!(
            current,
            "╭─ 💠 𝗨𝗽𝗱𝗮𝘁𝗲\n│·♪·╠[ Estado: ✅ Actualizado\n│·♪·╠[ Versión: abc\n│·♪·╠[ Cambios pendientes: 0\n│·♪·╚[ Bot: Activo\n╰───────────⟨ 🌀"
        );
        let reloaded = update_message(
            "Estado: Código actualizado\nCommits aplicados: 1",
            Some("Integridad: OK"),
            &UpdateAction::Reload("Estado: Recarga parcial".into()),
            false,
        )
        .unwrap();
        assert!(reloaded.contains("╭─ 💠 𝗥𝗲𝗹𝗼𝗮𝗱"));
        assert!(!reloaded.contains("╭─ 💠 𝗥𝗲𝘀𝘁𝗮𝗿𝘁"));
        let failed = update_message(
            "Estado: Bloqueado\nCommits locales pendientes: 2",
            None,
            &UpdateAction::None,
            false,
        )
        .unwrap();
        assert_eq!(failed.matches("╭─ 💠").count(), 1);
        assert!(!failed.contains("𝗩𝗲𝗿𝗶𝗳𝗶𝗰𝗮𝗰𝗶ó𝗻"));
        assert!(valid_chat("12345-67890@g.us"));
        assert!(!valid_chat("123@newsletter"));
        assert!(!valid_chat("123@lid\n"));
    }
}
