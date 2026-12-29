//! Shared Matter maintenance reports and existing socket update policy.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{bail, Result};
use std::{fs::{self, OpenOptions}, io::Write, path::{Path, PathBuf}};
use matter_baileys_rust::classic_template::{self, ReportBlock, ReportRow};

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
        matter_baileys_rust::classic_template::maintenance_reports(sections)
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

/// Milestones describe preparation only, not bytes downloaded, Cargo units
/// or successful activation. Interpolation is visual and explicitly estimated;
/// it never crosses the next real milestone or controls the maintenance job.
pub const UPDATE_PROGRESS_INTERVAL_MS: u64 = 3750;

pub fn update_duration(elapsed_ms: u64) -> String {
    format!("{}.{:03}s ({elapsed_ms} ms)", elapsed_ms / 1000, elapsed_ms % 1000)
}

pub struct UpdateDetails<'a> {
    pub candidate: &'a str,
    pub commits: u64,
    pub files: &'a FileChanges,
    pub changes: &'a [String],
}

pub fn update_phase_percent(phase: &str) -> Option<u8> {
    match phase {
        "PREFLIGHT" => Some(0),
        "FETCH" => Some(8),
        "BUILD" => Some(20),
        "BUILD_BASE_TEST" => Some(25),
        "BUILD_SDK" => Some(35),
        "BUILD_PROVIDER_TEST" => Some(40),
        "BUILD_CONTROLLER" => Some(52),
        "BUILD_EVAL" => Some(62),
        "BUILD_PROVIDER" => Some(70),
        "BUILD_SEAL" => Some(82),
        "SNAPSHOT" => Some(85),
        "VERIFIED" => Some(95),
        _ => None,
    }
}

/// A bounded easing curve gives slow stages visual movement without claiming
/// they have completed. Even an indefinitely blocked stage cannot reach its
/// successor's milestone. The caller supplies time spent in THIS stage.
pub fn estimated_update_percent(phase: &str, phase_elapsed_ms: u64) -> u8 {
    let Some(start) = update_phase_percent(phase) else { return 0; };
    let next = match phase {
        "PREFLIGHT" => 8,
        "FETCH" => 20,
        "BUILD" => 25,
        "BUILD_BASE_TEST" => 35,
        "BUILD_SDK" => 40,
        "BUILD_PROVIDER_TEST" => 52,
        "BUILD_CONTROLLER" => 62,
        "BUILD_EVAL" => 70,
        "BUILD_PROVIDER" => 82,
        "BUILD_SEAL" => 85,
        "SNAPSHOT" => 95,
        "VERIFIED" => 100,
        _ => return start,
    };
    let half = if phase.starts_with("BUILD_") && phase != "BUILD_SEAL" { 20_000u128 } else { 5_000u128 };
    let elapsed = u128::from(phase_elapsed_ms);
    let span = u128::from(next - start - 1);
    let extra = (span * elapsed / (elapsed + half)) as u8;
    start + extra
}

pub fn update_progress_bar(percent: u8) -> String {
    const WIDTH: usize = 5;
    const STEPS_PER_CELL: usize = 8;
    let percent = percent.min(100);
    let total_steps = WIDTH * STEPS_PER_CELL;
    // Round to the nearest eighth of a cell, but never show a full bar
    // before the verified 100% milestone.
    let steps = match percent {
        0 => 0,
        100 => total_steps,
        _ => ((usize::from(percent) * total_steps + 50) / 100).clamp(1, total_steps - 1),
    };
    let filled = steps / STEPS_PER_CELL;
    let partials = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
    let partial = partials[steps % STEPS_PER_CELL];
    let empty = WIDTH - filled - usize::from(!partial.is_empty());
    format!("[{}{}{}] {percent}%", "█".repeat(filled), partial, "░".repeat(empty))
}

pub fn update_failure_percent(phase: &str) -> u8 {
    match phase {
        "Git / descarga" => 8,
        "Pruebas / compilación" => 20,
        "Integridad / snapshot" => 85,
        "Preparación / activación" => 85,
        _ => 0,
    }
}

pub fn update_progress(active: &str, policy: &str, phase: &str, elapsed_ms: u64, phase_elapsed_ms: u64, details: Option<UpdateDetails<'_>>) -> Result<String> {
    let (stage, compile, verification) = match phase {
        "PREFLIGHT" => ("Comprobando checkout", "pendiente", "pendiente"),
        "FETCH" => ("Buscando y descargando cambios", "pendiente", "pendiente"),
        "BUILD" => ("Preparando pruebas y compilación", "en curso", "pendiente"),
        "BUILD_BASE_TEST" => ("Pruebas de Base-Matter", "en curso", "pendiente"),
        "BUILD_SDK" => ("Preparando SDK de Baileys", "en curso", "pendiente"),
        "BUILD_PROVIDER_TEST" => ("Pruebas del proveedor Baileys", "en curso", "pendiente"),
        "BUILD_CONTROLLER" => ("Compilando controlador", "en curso", "pendiente"),
        "BUILD_EVAL" => ("Compilando bibliotecas de Eval", "en curso", "pendiente"),
        "BUILD_PROVIDER" => ("Compilando proveedor Baileys", "en curso", "pendiente"),
        "BUILD_SEAL" => ("Sellando artefactos compilados", "completada", "en curso"),
        "SNAPSHOT" => ("Comprobando integridad del snapshot", "completada", "en curso"),
        "VERIFIED" => ("Preparando informe de activación", "verificada", "OK"),
        _ => ("Preparando actualización", "pendiente", "pendiente"),
    };
    let bar = update_progress_bar(estimated_update_percent(phase, phase_elapsed_ms));
    let frames = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let spinner = frames[((elapsed_ms / UPDATE_PROGRESS_INTERVAL_MS) % frames.len() as u64) as usize];
    let candidate = details.as_ref().map_or("pendiente", |d| d.candidate);
    let commits = details.as_ref().map_or_else(|| "Pendiente".to_owned(), |d| d.commits.to_string());
    let files = details.as_ref().map_or_else(|| "Archivos modificados: Pendiente".to_owned(), |d| d.files.summary());
    let changes = details.as_ref().map_or_else(|| "• Buscando cambios".to_owned(), |d| {
        d.changes.iter().map(|line| format!("• {line}")).collect::<Vec<_>>().join("\n")
    });
    let duration = update_duration(elapsed_ms);
    let body = format!("Estado: Actualizando\nRama: alpha\n{bar}\n{spinner} Progreso estimado\nVersión: {active} → {candidate}\nCommits aplicados: {commits}\n{files}\nVersión en ejecución: {active}\nEtapa: {stage}\nCompilación: {compile}\nSesión: conservada\nCambios (máx. 5):\n{changes}\nDuración: {duration}\nBot: Activo");
    let action = match policy {
        "restart" => UpdateAction::Restart(format!("Estado: Pendiente de verificación\nVersión anterior: {active}\nVersión candidata: {candidate}\nSesión: conservada.\nActivación: no iniciada")),
        "reload" => UpdateAction::Reload(format!("Estado: Pendiente de verificación\nÁmbito: socket actual\nVersión activa: {active}\nSesión: conservada.\nActivación: no iniciada")),
        _ => UpdateAction::None,
    };
    update_message(&body, Some(&format!("Integridad: {verification}\nPruebas: {compile}")), &action, false)
}

/// The start notice contains only facts known before staging begins.
pub fn update_start(active: &str, policy: &str) -> Result<String> {
    let bar = update_progress_bar(0);
    let body = format!("Estado: Actualizando\nRama: alpha\n{bar}\nVersión: {active} → pendiente\nCommits aplicados: Pendiente\nArchivos modificados: Pendiente\nVersión en ejecución: {active}\nCompilación: pendiente\nSesión: conservada\nCambios (máx. 5):\n• Buscando cambios\nDuración: 0.000s (0 ms)\nBot: Activo");
    let action = match policy {
        "restart" => UpdateAction::Restart(format!("Estado: Pendiente de verificación\nVersión anterior: {active}\nVersión preparada: pendiente\nSesión: conservada.\nActivación: no iniciada")),
        "reload" => UpdateAction::Reload(format!("Estado: Pendiente de verificación\nÁmbito: socket actual\nVersión activa: {active}\nSesión: conservada.")),
        _ => UpdateAction::None,
    };
    update_message(&body, Some("Integridad: pendiente\nPruebas: pendientes"), &action, false)
}

/// Distinguish build verification from actual activation using the full SHA.
pub fn activation_result(state: &str, candidate: Option<&str>, active: &str) -> (&'static str, bool) {
    match (state, candidate) {
        ("restarted", Some(expected)) if expected == active => ("Cambios: aplicados y versión activa verificada", true),
        ("restarted", Some(_)) => ("Cambios: activación no confirmada; revisión distinta", false),
        ("restarted", None) => ("Cambios: revisión activa comprobada, candidato no registrado", false),
        ("reloaded", _) => ("Cambios de código: no activados; misma versión", true),
        ("recovered" | "failed", _) => ("Cambios: no activados; versión anterior conservada", false),
        _ => ("Cambios: activación no confirmada", false),
    }
}

/// A short confirmation is emitted only after authenticated reconnection.
pub fn short_activation_confirmation(
    state: &str, candidate: Option<&str>, active: &str, previous: &str, operation: &str,
) -> (&'static str, bool) {
    match (state, operation) {
        ("restarted", "restart") if candidate == Some(active) && active != previous =>
            ("Estado: Completado\nCambios: aplicados", true),
        ("reloaded", "reload") if active == previous =>
            ("Estado: Recargado\nCódigo nuevo: pendiente", true),
        ("failed" | "recovered", _) if active == previous =>
            ("Estado: Fallido\nVersión anterior: conservada", false),
        ("failed" | "recovered", _) =>
            ("Estado: Fallido\nVersión activa: distinta", false),
        ("interrupted", _) =>
            ("Estado: Interrumpido\nResultado: sin confirmar", false),
        ("reloaded", _) =>
            ("Estado: Recarga sin confirmar", false),
        _ => ("Estado: Reinicio sin confirmar\nCambios: sin verificar", false),
    }
}

/// Extract only registered implemented command usages from committed Rust
/// descriptors. These are catalog entries, not proof of client rendering.
pub fn implemented_usages(source: &str) -> std::collections::BTreeSet<String> {
    let mut result = std::collections::BTreeSet::new();
    for spec in source.split("CommandSpec {").skip(1) {
        let Some((_, tail)) = spec.split_once("usages: &[") else { continue; };
        let Some((usages, rest)) = tail.split_once("],") else { continue; };
        if !rest.trim_start().starts_with("implemented: true,") { continue; }
        for usage in usages.split('"').skip(1).step_by(2) {
            if safe_command_usage(usage) {
                result.insert(usage.to_owned());
            }
        }
    }
    result
}

fn safe_command_usage(usage: &str) -> bool {
    !usage.is_empty() && usage.len() <= 96
        && usage.as_bytes()[0].is_ascii_alphabetic()
        && usage.bytes().all(|b| b.is_ascii_alphanumeric() || b" _-<>[]|./:=".contains(&b))
}

/// Extract fixed aliases from the actual normalize match arms, not tests.
/// The source is a committed, verified revision, never arbitrary chat input.
pub fn declared_aliases(source: &str) -> std::collections::BTreeSet<(String, String)> {
    let mut result = std::collections::BTreeSet::new();
    for line in source.lines().take_while(|line| !line.trim_start().starts_with("#[cfg(test)]")) {
        let Some((left, right)) = line.split_once("=>") else { continue; };
        let Some(target) = right.split('"').nth(1).and_then(|s| s.strip_prefix("=/>")).filter(|s| safe_command_usage(s)) else { continue; };
        for alias in left.split('"').skip(1).step_by(2).filter_map(|s| s.strip_prefix("=/>")) {
            if safe_command_usage(alias) && alias != target {
                result.insert((alias.to_owned(), target.to_owned()));
            }
        }
    }
    result
}

/// Explicit behavior notes are versioned catalog data, not inferred from
/// commit subjects. Only bounded, plain command-specific entries are allowed.
pub fn behavior_notes(source: &str) -> std::collections::BTreeSet<(String, String)> {
    source.lines().filter_map(|line| {
        let (command, detail) = line.split_once('\t')?;
        if !safe_command_usage(command) || detail.is_empty() || detail.len() > 160
            || detail.chars().any(|c| c.is_control() || matches!(c, '`' | '*' | '_' | '~')) {
            return None;
        }
        Some((command.to_owned(), detail.to_owned()))
    }).collect()
}

/// Net changes between committed trees only. No working-tree or session files.
#[derive(Default)]
pub struct FileChanges {
    pub modified: usize,
    pub created: usize,
    pub deleted: usize,
    pub unchanged: usize,
    entries: Vec<(&'static str, String)>,
}

impl FileChanges {
    pub fn total(&self) -> usize { self.modified + self.created + self.deleted }

    pub fn summary(&self) -> String {
        format!("*📦 Resumen de archivos*\n📝 Archivos modificados: {}\n📄 Archivos creados: {}\n🗑️ Archivos eliminados: {}\n⏭️ Sin cambios: {}\nTotal de cambios: {}", self.modified, self.created, self.deleted, self.unchanged, self.total())
    }
}

/// NUL-delimited Git name-status output with rename detection disabled.
/// Renames count as deletion + creation; type changes count as modifications.
pub fn tracked_file_changes(diff: &str, previous_tree: &str) -> Result<FileChanges> {
    if (!diff.is_empty() && !diff.ends_with('\0')) || (!previous_tree.is_empty() && !previous_tree.ends_with('\0')) {
        bail!("Incomplete committed file metadata");
    }
    let mut result = FileChanges::default();
    let mut fields = diff.split_terminator('\0');
    while let Some(status) = fields.next() {
        let path = fields.next().filter(|path| !path.is_empty()).ok_or_else(|| anyhow::anyhow!("Missing committed path"))?;
        let icon = match status {
            "A" => { result.created += 1; "📄" }
            "D" => { result.deleted += 1; "🗑️" }
            "M" | "T" => { result.modified += 1; "📝" }
            _ => bail!("Unexpected committed file status"),
        };
        // Only safe, bounded relative paths; never interpolate control
        // characters, absolute paths or formatting delimiters.
        if path.len() <= 200 && !path.starts_with('/')
            && path.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"/_.-".contains(&byte))
            && !path.split('/').any(|part| matches!(part, "" | "." | ".."))
        {
            result.entries.push((icon, path.to_owned()));
        }
    }
    result.unchanged = previous_tree.split_terminator('\0').count()
        .checked_sub(result.modified + result.deleted).ok_or_else(|| anyhow::anyhow!("Inconsistent committed tree"))?;
    Ok(result)
}

fn append_file_changes(output: &mut String, files: &FileChanges) {
    output.push_str(&format!("│\n│·♪·╠[ *📂 Archivos cambiados ({})*\n│ ⏭️ Sin cambios: {}\n", files.total(), files.unchanged));
    let mut kept = 0;
    for (icon, title, count) in [
        ("📝", "Modificados", files.modified),
        ("📄", "Creados", files.created),
        ("🗑️", "Eliminados", files.deleted),
    ] {
        output.push_str(&format!("│\n│·♪·╠[ *{icon} {title} ({count})*\n"));
        for (_, path) in files.entries.iter().filter(|(kind, _)| *kind == icon) {
            let line = format!("│ └ {path}\n");
            // Reserve space for the command catalog and remaining headings.
            if kept >= 12 || output.len() + line.len() > 1400 { break; }
            output.push_str(&line);
            kept += 1;
        }
    }
    if kept < files.total() {
        output.push_str(&format!("│ _{} archivos más no mostrados._\n", files.total() - kept));
    }
}

#[derive(Default)]
pub struct CommandCatalog {
    pub usages: std::collections::BTreeSet<String>,
    pub aliases: std::collections::BTreeSet<(String, String)>,
    pub behavior: std::collections::BTreeSet<(String, String)>,
}

#[derive(Default)]
pub struct CommandChanges {
    pub new: Vec<String>,
    pub expanded: Vec<String>,
    pub aliases: Vec<String>,
    pub modified: Vec<String>,
    pub removed: Vec<String>,
}

fn command_family(usage: &str) -> &str {
    usage.split_whitespace().next().unwrap_or("")
}

pub fn compare_commands(before: &CommandCatalog, after: &CommandCatalog) -> CommandChanges {
    let families: std::collections::BTreeSet<_> = before.usages.iter().map(|s| command_family(s)).collect();
    let mut changes = CommandChanges::default();
    for usage in after.usages.difference(&before.usages) {
        let rendered = format!("`=/> {usage}`").replace("=/> ", "=/>");
        if families.contains(command_family(usage)) {
            changes.expanded.push(rendered);
        } else {
            changes.new.push(rendered);
        }
    }
    for (alias, canonical) in after.aliases.difference(&before.aliases) {
        changes.aliases.push(format!("`=/>{alias}` → `=/>{canonical}`"));
    }
    for (command, detail) in after.behavior.difference(&before.behavior) {
        changes.modified.push(format!("`=/>{command}`: {detail}"));
    }
    for usage in before.usages.difference(&after.usages) {
        changes.removed.push(format!("`=/>{usage}`"));
    }
    for (alias, _) in before.aliases.difference(&after.aliases) {
        if !after.aliases.iter().any(|(current, _)| current == alias) {
            changes.removed.push(format!("`=/>{alias}` (alias)"));
        }
    }
    changes
}

/// Format a command change as an atomic mobile-friendly entry. Each alias
/// occupies two physical lines; a behavior note starts below its command.
/// Native WhatsApp text only: do not require Rich/HTML support.
fn update_entry(entry: &str, kind: &str) -> String {
    if kind == "alias" {
        if let Some((alias, canonical)) = entry.split_once(" → ") {
            return format!("│ {alias}\n│ → {canonical}\n");
        }
    } else if kind == "behavior" {
        if let Some((command, detail)) = entry.split_once("`: ") {
            let mut output = format!("│ {command}`\n");
            // Short physical lines keep the detail aligned even on narrow
            // clients. Break at words; never split UTF-8 or command tokens.
            let mut line = String::new();
            for word in detail.split_whitespace() {
                if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > 32 {
                    output.push_str(&format!("│ {line}\n"));
                    line.clear();
                }
                if !line.is_empty() { line.push(' '); }
                line.push_str(word);
            }
            if !line.is_empty() { output.push_str(&format!("│ {line}\n")); }
            return output;
        }
    }
    format!("│ {entry}\n")
}

/// The second, post-reconnect message is independent of the live Update report.
/// Only the caller's verified restart branch may invoke this renderer.
pub fn completed_update(commands: Option<&CommandChanges>, files: Option<&FileChanges>) -> Result<String> {
    let mut output = format!("{} 𝗥𝗲𝘀𝘁𝗮𝗿𝘁\n│·♪·╠[ Estado: ✅ *Actualización completada*\n│ Bot: _Reiniciado y conectado_\n│ Cambios: aplicados\n│\n│·♪·╠[ *📑 Informe de cambios*\n", classic_template::expand("{{CLASSIC_HEADER}}"));
    if let Some(files) = files {
        append_file_changes(&mut output, files);
    } else {
        output.push_str("│\n│ *Archivos*\n│ _Comparación no disponible._\n");
    }
    match commands {
        Some(changes) => {
            let groups = [
                ("✨ Comandos nuevos", "command", &changes.new),
                ("🧩 Comandos ampliados", "command", &changes.expanded),
                ("🔗 Alias nuevos o modificados", "alias", &changes.aliases),
                ("🛠️ Comportamiento modificado", "behavior", &changes.modified),
                ("🗑️ Opciones retiradas", "command", &changes.removed),
            ];
            let mut any = false;
            for (title, kind, entries) in groups {
                if entries.is_empty() { continue; }
                any = true;
                output.push_str(&format!("│\n│·♪·╠[ *{title}*\n"));
                let mut kept = 0;
                for entry in entries.iter().take(5) {
                    if entry.chars().any(char::is_control) { bail!("Invalid command report entry"); }
                    let formatted = update_entry(entry, kind);
                    // Reserve space for all remaining headings, omission
                    // notices and the footer. Never cut a two-line alias.
                    if output.len() + formatted.len() > 3000 { break; }
                    output.push_str(&formatted);
                    kept += 1;
                }
                if kept < entries.len() {
                    output.push_str(&format!("│ _{} más en esta categoría._\n", entries.len() - kept));
                }
            }
            if !any {
                output.push_str("│\n│ *Comandos*\n│ _Sin cambios registrados en comandos._\n");
            }
        }
        None => output.push_str("│\n│ *Comandos*\n│ _No se pudo comparar el catálogo._\n"),
    }
    output.push_str("│\n│·♪·╚[ *Matter Ecosystem*\n");
    output.push_str(&classic_template::expand("{{CLASSIC_CLOSE}}"));
    if output.len() > 3800 { bail!("Maintenance report exceeds transport limit"); }
    Ok(output)
}

/// The execution path, not the wording of a notice, decides which blocks exist.
pub enum UpdateAction {
    None,
    Note(String),
    Reload(String),
    Restart(String),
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
    let mut pending = false;
    for line in body.lines() {
        if line == "Cambios (máx. 5):" {
            reading_changes = true;
        } else if let Some(change) = line.strip_prefix("• ").filter(|_| reading_changes) {
            changes.push(change);
        } else {
            reading_changes = false;
            if let Some(count) = line.strip_prefix("Commits aplicados: ") {
                applied = count.trim().parse::<u64>().is_ok_and(|count| count > 0);
                pending = count == "Pendiente";
            }
            if line.starts_with("Bot:") || line.starts_with("Duración:") {
                tail.push(line);
            } else {
                summary.push(line);
            }
        }
    }
    let mut rows = summary.into_iter().map(ReportRow::line).collect::<Vec<_>>();
    if applied || pending {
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
        UpdateAction::Restart(body) => blocks.push(ReportBlock {
            title: "Restart",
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
    let blocks = update_blocks(body, verification, action, plain);
    if plain { return render_update_blocks(&blocks, true); }
    let mut output = String::new();
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 { output.push_str("\n   ││\n"); }
        let title = match block.title {
            "Update" => "𝗨𝗽𝗱𝗮𝘁𝗲",
            "Restart" => "𝗥𝗲𝘀𝘁𝗮𝗿𝘁",
            "Reload" => "𝗥𝗲𝗹𝗼𝗮𝗱",
            _ => bail!("Invalid update section"),
        };
        output.push_str(&format!("{} {title}\n", classic_template::expand("{{CLASSIC_HEADER}}")));
        for (row_index, row) in block.rows.iter().enumerate() {
            if row.text.chars().any(char::is_control) || row.children.iter().any(|line| line.chars().any(char::is_control)) {
                bail!("Invalid maintenance row");
            }
            // Social Mati in native text: preserve the original musical
            // anchors for status and sections, with a single-column gutter.
            let heading = if row.text.starts_with("Versión:") && block.title == "Update" {
                Some("🔖 *Revisión*")
            } else if row.text.starts_with("Archivos modificados:") && !body.contains("*📦 Resumen de archivos*") {
                Some("📦 *Resumen de archivos*")
            } else if row.text.starts_with("Versión en ejecución:") && block.title == "Update" {
                Some("⚙️ *Runtime*")
            } else { None };
            if let Some(heading) = heading {
                output.push_str("│\n│·♪·╠[ ");
                output.push_str(heading);
                output.push('\n');
            }
            let section = !row.children.is_empty() || row.text.starts_with("*📦");
            if section { output.push_str("│\n"); }
            let prefix = if row_index + 1 == block.rows.len() { "│·♪·╚[ " }
                else if row.text.starts_with("Estado:") || section { "│·♪·╠[ " }
                else { "│ " };
            output.push_str(if row.text.starts_with('[') { "│ " } else { prefix });
            output.push_str(row.text);
            output.push('\n');
            for (child_index, child) in row.children.iter().enumerate() {
                output.push_str(if child_index + 1 == row.children.len() { "│ └ " } else { "│ ├ " });
                output.push_str(child);
                output.push('\n');
            }
        }
        let footer = if index + 1 == blocks.len() { "{{CLASSIC_CLOSE}}" } else { "{{CLASSIC_JOINED_CLOSE}}" };
        output.push_str(&classic_template::expand(footer));
    }
    if output.len() > 3800 { bail!("Maintenance report exceeds transport limit"); }
    Ok(output)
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
        "Modo: {policy}\nmanual: actualizar sin reiniciar.\nrestart (predeterminado): verificar y reiniciar automáticamente.\nreload: reconectar el socket con la misma versión; código Rust nuevo requiere restart."
    ))
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capture_reports_render_in_both_styles() {
        let body = "Registros: 6\nCAP-0123456789ABCDEF";
        let classic = styled("Capture", body, false).unwrap();
        assert!(classic.starts_with("╭─ 💠 𝗖𝗮𝗽𝘁𝘂𝗿𝗲"));
        assert!(classic.contains("CAP-0123456789ABCDEF"));
        assert_eq!(styled("Capture", body, true).unwrap(), format!("Capture\n{body}"));
    }

    #[test]
    fn update_progress_uses_bounded_milestones() {
        let phases = ["PREFLIGHT", "FETCH", "BUILD", "BUILD_BASE_TEST", "BUILD_SDK", "BUILD_PROVIDER_TEST", "BUILD_CONTROLLER", "BUILD_EVAL", "BUILD_PROVIDER", "BUILD_SEAL", "SNAPSHOT", "VERIFIED"];
        let expected = [0, 8, 20, 25, 35, 40, 52, 62, 70, 82, 85, 95];
        for (phase, percent) in phases.into_iter().zip(expected) {
            assert_eq!(update_phase_percent(phase), Some(percent));
            let report = update_progress("123abcd", "manual", phase, 1000, 0, None).unwrap();
            assert!(report.contains(&update_progress_bar(percent)));
            assert!(!report.contains("100%"));
        }
        assert_eq!(update_phase_percent("untrusted"), None);
        assert_eq!(update_progress_bar(40), "[██░░░] 40%");
        assert_eq!(update_progress_bar(100), "[█████] 100%");
        assert_eq!(update_failure_percent("Pruebas / compilación"), 20);
        assert_eq!(update_failure_percent("Integridad / snapshot"), 85);
        assert!(update_start("123abcd", "manual").unwrap().contains(&update_progress_bar(0)));
        assert_eq!(UPDATE_PROGRESS_INTERVAL_MS, 3750);
        assert_eq!(update_duration(1234), "1.234s (1234 ms)");
        let first = update_progress("123abcd", "manual", "BUILD", 3750, 3750, None).unwrap();
        let next = update_progress("123abcd", "manual", "BUILD", 7500, 7500, None).unwrap();
        assert!(first.contains("⠙"));
        assert!(next.contains("⠹"));
        assert!(next.contains("7.500s (7500 ms)"));
        for field in ["Versión:", "Commits aplicados:", "Archivos modificados:", "𝗖𝗮𝗺𝗯𝗶𝗼𝘀", "𝗩𝗲𝗿𝗶𝗳𝗶𝗰𝗮𝗰𝗶ó𝗻", "Sesión:", "Bot: Activo"] {
            assert!(next.contains(field), "missing {field}");
        }
        let changes = vec!["abcdef1 fix: ejemplo".to_owned()];
        let report = update_progress("123abcd", "restart", "BUILD", 750, 750, Some(UpdateDetails {
            candidate: "abcdef1", commits: 1, files: &FileChanges { modified: 2, ..Default::default() }, changes: &changes,
        })).unwrap();
        for field in ["123abcd → abcdef1", "Commits aplicados: 1", "Archivos modificados: 2", "abcdef1 fix: ejemplo", "Activación: no iniciada"] {
            assert!(report.contains(field), "missing {field}");
        }
    }

    #[test]
    fn estimated_progress_moves_monotonically_and_never_completes_a_stage() {
        let stages = ["PREFLIGHT", "FETCH", "BUILD", "BUILD_BASE_TEST", "BUILD_SDK", "BUILD_PROVIDER_TEST", "BUILD_CONTROLLER", "BUILD_EVAL", "BUILD_PROVIDER", "BUILD_SEAL", "SNAPSHOT", "VERIFIED"];
        let mut previous = 0;
        for (index, phase) in stages.iter().enumerate() {
            let start = update_phase_percent(phase).unwrap();
            let next = stages.get(index + 1).and_then(|p| update_phase_percent(p)).unwrap_or(100);
            assert_eq!(estimated_update_percent(phase, 0), start);
            assert!(start >= previous);
            let mut last = start;
            for ms in [3750, 7500, 15_000, 30_000, 60_000, 120_000, u64::MAX] {
                let value = estimated_update_percent(phase, ms);
                assert!(value >= last && value < next);
                last = value;
            }
            previous = last;
        }
        assert!(estimated_update_percent("BUILD_PROVIDER", 30_000) > 70);
        assert_eq!(estimated_update_percent("unknown", u64::MAX), 0);
        assert_eq!(update_progress_bar(45), "[██▎░░] 45%");
    }

    #[test]
    fn compact_update_bar_keeps_five_cells_and_exact_percentage() {
        let mut previous = 0;
        for percent in 0..=u8::MAX {
            let rendered = update_progress_bar(percent);
            let (bar, label) = rendered.strip_prefix("[").unwrap().split_once("] ").unwrap();
            assert_eq!(bar.chars().count(), 5);
            assert_eq!(label, format!("{}%", percent.min(100)));
            let steps: usize = bar.chars().map(|cell| match cell {
                '░' => 0,
                '▏' => 1,
                '▎' => 2,
                '▍' => 3,
                '▌' => 4,
                '▋' => 5,
                '▊' => 6,
                '▉' => 7,
                '█' => 8,
                _ => panic!("unexpected progress cell"),
            }).sum();
            assert!(steps >= previous);
            assert_eq!(steps == 40, percent >= 100);
            assert_eq!(steps == 0, percent == 0);
            previous = steps;
        }
    }

    #[test]
    fn update_start_is_styled_and_does_not_claim_completion() {
        let start = update_start("123abcd", "restart").unwrap();
        assert!(start.starts_with("╭─ 💠 𝗨𝗽𝗱𝗮𝘁𝗲\n"));
        for field in ["Estado: Actualizando", "Versión en ejecución: 123abcd", "Commits aplicados:", "Archivos modificados:", "Compilación:", "𝗖𝗮𝗺𝗯𝗶𝗼𝘀", "𝗩𝗲𝗿𝗶𝗳𝗶𝗰𝗮𝗰𝗶ó𝗻", "Duración:", "Bot: Activo", "𝗥𝗲𝘀𝘁𝗮𝗿𝘁", "Activación: no iniciada"] {
            assert!(start.contains(field), "missing {field}");
        }
        assert!(start.ends_with("╰───────────⟨ 🌀"));
        assert!(start.contains("│·♪·╠[ Estado: Actualizando"));
        assert!(start.lines().any(|line| line == "│ [░░░░░] 0%"));
        assert!(start.contains("│·♪·╠[ 🔖 *Revisión*"));
        assert!(start.contains("│·♪·╠[ 📦 *Resumen de archivos*"));
        assert!(start.contains("│·♪·╠[ ⚙️ *Runtime*"));
        assert!(!start.contains("<html"));
        for premature in ["Reiniciando", "Código actualizado", "Completado", "Pruebas: OK"] {
            assert!(!start.contains(premature));
        }
        assert!(!update_start("123abcd", "manual").unwrap().contains("𝗥𝗲𝘀𝘁𝗮𝗿𝘁"));
    }

    #[test]
    fn completed_update_classifies_options_aliases_and_behavior() {
        let before = CommandCatalog {
            usages: implemented_usages(r#"CommandSpec { usages: &["status", "status old"], implemented: true, }"#),
            ..Default::default()
        };
        let after = CommandCatalog {
            usages: implemented_usages(r#"CommandSpec { usages: &["status", "status bot", "menu"], implemented: true, }
                CommandSpec { usages: &["future"], implemented: false, }"#),
            aliases: declared_aliases(r#""=/>bot status" | "=/>state bot" => "=/>status bot",
#[cfg(test)]
"=/>fake" => "=/>status""#),
            behavior: behavior_notes("bot on\tRequiere cita del socket\n"),
        };
        let changes = compare_commands(&before, &after);
        let output = completed_update(Some(&changes), None).unwrap();
        for value in ["Actualización completada", "Comandos nuevos", "Comandos ampliados", "Alias nuevos o modificados", "Comportamiento modificado", "Opciones retiradas", "=/>status bot", "=/>bot status", "=/>status old", "Requiere cita del socket"] {
            assert!(output.contains(value), "missing {value}: {output}");
        }
        assert!(!output.contains("future"));
        assert!(!output.contains("fake"));
        assert!(output.contains("│ `=/>bot status`\n│ → `=/>status bot`"));
        assert!(!output.contains("`=/>bot status` →"));
        assert!(output.contains("│ `=/>bot on`\n│ Requiere cita del socket"));
        assert!(output.contains("│·♪·╠[ Estado:"));
        assert!(output.contains("│·♪·╚[ *Matter Ecosystem*"));
        assert!(output.ends_with(&classic_template::expand("{{CLASSIC_CLOSE}}")));
        let dense = CommandChanges {
            aliases: (0..100).map(|n| format!("`=/>alias{n}` → `=/>status bot`")).collect(),
            modified: (0..100).map(|n| format!("`=/>status opt{n}`: {}", "Detalle de comportamiento. ".repeat(5))).collect(),
            ..Default::default()
        };
        let compact = completed_update(Some(&dense), None).unwrap();
        assert!(compact.len() <= 3800);
        assert!(compact.contains("95 más"));
        assert!(!compact.lines().any(|line| line.contains("` → `")));
        assert!(completed_update(Some(&CommandChanges::default()), None).unwrap().contains("Sin cambios registrados"));
        assert!(completed_update(None, None).unwrap().contains("No se pudo comparar"));
        let many = CommandChanges { expanded: (0..30).map(|n| format!("`=/>status option{n}`")).collect(), ..Default::default() };
        assert!(completed_update(Some(&many), None).unwrap().contains("25 más"));
    }

    #[test]
    fn committed_files_count_and_display_without_local_paths() {
        let files = tracked_file_changes("M\0src/menu.rs\0A\0docs/new.md\0D\0src/old.rs\0T\0src/type.rs\0", "src/menu.rs\0src/old.rs\0src/type.rs\0README.md\0").unwrap();
        assert_eq!((files.modified, files.created, files.deleted, files.unchanged, files.total()), (2, 1, 1, 1, 4));
        let rendered = completed_update(None, Some(&files)).unwrap();
        for path in ["src/menu.rs", "docs/new.md", "src/old.rs", "src/type.rs"] { assert!(rendered.contains(path)); }
        assert!(rendered.contains("Sin cambios: 1"));
        assert!(rendered.contains("Modificados (2)"));
        assert!(rendered.contains("Creados (1)"));
        assert!(rendered.contains("Eliminados (1)"));
        assert!(rendered.contains("𝗥𝗲𝘀𝘁𝗮𝗿𝘁"));
        assert!(!rendered.contains("README.md"));
        assert!(tracked_file_changes("A\0partial", "").is_err());
        let unsafe_path = tracked_file_changes("A\0bad\nname\0", "").unwrap();
        let rendered = completed_update(None, Some(&unsafe_path)).unwrap();
        assert!(!rendered.contains("bad"));
        assert!(rendered.contains("1 archivos más"));
    }

    #[test]
    fn pre_restart_report_and_short_confirmation_are_distinct() {
        let notice = update_message("Estado: Código actualizado\nCommits aplicados: 1",
            Some("Integridad: OK"), &UpdateAction::Restart("Estado: Reiniciando\nActivación: pendiente de reconexión".into()), false).unwrap();
        assert!(notice.contains("𝗨𝗽𝗱𝗮𝘁𝗲"));
        assert!(notice.contains("𝗥𝗲𝘀𝘁𝗮𝗿𝘁"));
        assert!(notice.contains("Estado: Reiniciando"));
        assert!(!notice.contains("Estado: Completado"));
        let (short, ok) = short_activation_confirmation("restarted", Some("candidate"), "candidate", "previous", "restart");
        assert!(ok);
        assert_eq!(short, "Estado: Completado\nCambios: aplicados");
        let frame = styled("Restart", short, false).unwrap();
        assert!(frame.starts_with("╭─ 💠 𝗥𝗲𝘀𝘁𝗮𝗿𝘁\n"));
        assert!(frame.contains("│·♪·╚[ Cambios: aplicados"));
        assert!(frame.ends_with("╰───────────⟨ 🌀"));
        assert_eq!(frame.lines().count(), 4);
        let (failure, _) = short_activation_confirmation("recovered", Some("candidate"), "previous", "previous", "restart");
        let frame = styled("Restart", failure, false).unwrap();
        assert!(frame.contains("│·♪·╚[ Versión anterior: conservada"));
        assert_eq!(frame.lines().count(), 4);
        assert!(!short_activation_confirmation("restarted", Some("candidate"), "previous", "previous", "restart").1);
        assert!(!short_activation_confirmation("restarted", None, "candidate", "previous", "restart").1);
        assert!(!short_activation_confirmation("recovered", Some("candidate"), "previous", "previous", "restart").1);
        assert!(short_activation_confirmation("reloaded", Some("candidate"), "previous", "previous", "reload").1);
        assert!(!short_activation_confirmation("reloaded", Some("candidate"), "candidate", "previous", "reload").1);
        assert_eq!(activation_result("restarted", Some("candidate"), "candidate"), ("Cambios: aplicados y versión activa verificada", true));
        assert!(!activation_result("restarted", Some("candidate"), "previous").1);
        assert!(!activation_result("recovered", Some("candidate"), "previous").1);
        assert!(!activation_result("restarted", None, "candidate").1);
        assert!(activation_result("reloaded", Some("candidate"), "previous").0.contains("no activados"));
    }

    #[test]
    fn update_defaults_to_restart_and_explicit_policy_is_preserved() {
        let dir = std::env::temp_dir().join(format!("matter-baileys-update-policy-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let session = dir.join("session.db");
        assert_eq!(update_policy(&session).unwrap(), "restart");
        assert!(set_update(&session, "=/>set update").unwrap().contains("restart (predeterminado)"));
        for mode in ["manual", "reload", "restart"] {
            set_update(&session, &format!("=/>set update {mode}")).unwrap();
            assert_eq!(update_policy(&session).unwrap(), mode);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn no_new_commits_can_still_show_verified_activation() {
        let output = update_message("Estado: Sin actualizaciones\nCommits aplicados: 0",
            Some("Pruebas: OK"), &UpdateAction::Note("Activación: Reinicio autorizado.".into()), false).unwrap();
        assert!(output.starts_with("╭─ 💠 𝗨𝗽𝗱𝗮𝘁𝗲"));
        assert!(output.contains("𝗩𝗲𝗿𝗶𝗳𝗶𝗰𝗮𝗰𝗶ó𝗻"));
        assert!(output.contains("Pruebas: OK"));
    }

    #[test]
    fn original_joined_frame_only_for_real_restart_or_reload() {
        let body = "Estado: Código actualizado\nCommits aplicados: 1\nCambios (máx. 5):\n• abc1234 fix: prueba\nBot: Activo";
        let restart = update_message(body, Some("Integridad: OK"), &UpdateAction::Restart(
            "Estado: Completado\nControlador: activo\nWhatsApp: conectado\nSesión: conservada.".into()), false).unwrap();
        assert!(restart.starts_with("╭─ 💠 𝗨𝗽𝗱𝗮𝘁𝗲"));
        assert!(restart.contains("╰─╮╭────────⟨ 🌀\n   ││\n╭─ 💠 𝗥𝗲𝘀𝘁𝗮𝗿𝘁"));
        assert_eq!(restart.matches("╭─ 💠").count(), 2);
        assert!(restart.ends_with("╰───────────⟨ 🌀"));
        let manual = update_message(body, Some("Integridad: OK"), &UpdateAction::None, false).unwrap();
        assert_eq!(manual.matches("╭─ 💠").count(), 1);
        let reload = update_message(body, Some("Integridad: OK"), &UpdateAction::Reload("Estado: Recargado".into()), false).unwrap();
        assert!(reload.contains("╭─ 💠 𝗥𝗲𝗹𝗼𝗮𝗱"));
        assert!(!reload.contains("╭─ 💠 𝗥𝗲𝘀𝘁𝗮𝗿𝘁"));
    }

    #[test]
    fn update_report_keeps_original_sections() {
        let body = "Estado: Código actualizado\nCommits aplicados: 1\nCambios (máx. 5):\n• abc1234 fix: prueba\nDuración: 1s";
        let output = update_message(body, Some("Integridad: OK"), &UpdateAction::Note("Activar: =/>restart".into()), false).unwrap();
        assert!(output.starts_with("╭─ 💠 𝗨𝗽𝗱𝗮𝘁𝗲"));
        assert!(output.contains("𝗖𝗮𝗺𝗯𝗶𝗼𝘀\n│ └ abc1234 fix: prueba"));
        assert!(output.contains("𝗩𝗲𝗿𝗶𝗳𝗶𝗰𝗮𝗰𝗶ó𝗻"));
        assert!(output.ends_with("╰───────────⟨ 🌀"));
        assert!(output.contains("Integridad: OK"));
        assert!(output.contains("=/>restart"));
    }
}
