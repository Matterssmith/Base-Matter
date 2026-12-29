//! Visual-only full status using the bundled Matter classic frame.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use matter_baileys_rust::classic_template::{self, ReportBlock, ReportRow};

// Native WhatsApp formatting is selective: avoid competing highlights.
// Never wrap multiline or already marked segments in another delimiter.
fn marked(value: &str, marker: &str) -> String {
    if value.is_empty()
        || value.trim() != value
        || value
            .chars()
            .any(|c| c.is_control() || matches!(c, '*' | '_' | '~' | '`'))
    {
        return value.to_owned();
    }
    format!("{marker}{value}{marker}")
}

fn emphasis(line: &str) -> String {
    let Some((label, value)) = line.split_once(": ") else {
        return marked(line, "_");
    };
    let value = match label {
        "Estado del grupo" | "Estado del chat" => {
            if let Some((state, explanation)) = value.split_once(". ") {
                format!("{}. {}", marked(state, "*"), marked(explanation, "_"))
            } else {
                marked(value, "*")
            }
        }
        "Vault-Matter" | "Rango" | "Runtime global" | "Estado" => marked(value, "*"),
        "Comandos" | "Detección" | "Predeterminado general" => marked(value, "_"),
        "Registros" => marked(value, "```"),
        _ => value.to_owned(),
    };
    format!("{label}: {value}")
}

fn anti_rule(line: &str) -> Option<(&str, &str)> {
    let (name, setting) = line.split_once(": ")?;
    if !name.is_empty()
        && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
        && matches!(setting, "on [warn]" | "on [delete]" | "on [kick]"
            | "off [warn]" | "off [delete]" | "off [kick]")
    {
        Some((name, setting))
    } else {
        None
    }
}

/// Only replace the exact built-in status frame. Plain and custom themes
/// retain their existing presentation and receive the same provider details.
/// All input is already authorized; this renderer never grants permissions.
pub fn render(body: &str, details: &str) -> String {
    let footer = classic_template::expand("{{CLASSIC_CLOSE}}");
    let fallback = || crate::runtime_pause::append_status_details(body, details, &footer);
    let layout = classic_template::expanded_layout("status");
    let Some((prefix, suffix)) = layout.split_once("{{BODY}}") else {
        return fallback();
    };
    let Some(core) = body.strip_prefix(prefix).and_then(|s| {
        s.trim_end_matches('\n').strip_suffix(suffix.trim_end_matches('\n'))
    }) else {
        return fallback();
    };

    let mut general = Vec::new();
    let mut chat = Vec::new();
    let mut antis = Vec::new();
    let mut capture = Vec::new();
    let mut anti_groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for line in core.lines().chain(details.lines()).filter(|line| !line.is_empty()) {
        if line == "Módulo: Capture" {
            // Represent the module marker through the dedicated Capture title.
            continue;
        }
        if let Some((name, setting)) = anti_rule(line) {
            if let Some((_, names)) = anti_groups.iter_mut().find(|(key, _)| *key == setting) {
                names.push(name);
            } else {
                anti_groups.push((setting, vec![name]));
            }
        } else if line.starts_with("Antis") || line.starts_with("Dominios Anti Link:") {
            antis.push(emphasis(line));
        } else if line.starts_with("Estado del grupo:")
            || line.starts_with("Estado del chat:")
            || line.starts_with("Predeterminado general")
        {
            chat.push(emphasis(line));
        } else if ["Estado:", "Modo:", "Detección:", "Ejecución externa:", "Captura automática:",
            "Registros:", "Automáticos:", "Menús:", "Rich:", "Código:", "Salidas de bots:",
            "Formatos estimados:", "Cache estructural:", "Almacenamiento:"]
            .iter().any(|key| line.starts_with(key))
        {
            capture.push(emphasis(line));
        } else {
            general.push(emphasis(line));
        }
    }
    for (setting, names) in anti_groups {
        antis.push(format!(
            "{} · {}",
            marked(&setting.to_ascii_uppercase(), "`"),
            marked(&format!("{} reglas", names.len()), "_")
        ));
        for chunk in names.chunks(4) {
            antis.push(chunk.join(" · "));
        }
    }
    let mut rows = Vec::new();
    for (title, lines) in [
        ("*Sistema y usuario*", &general),
        ("*Configuración del chat*", &chat),
        ("*Antis*", &antis),
    ] {
        if !lines.is_empty() {
            rows.push(ReportRow {
                text: title,
                children: lines.iter().map(String::as_str).collect(),
            });
        }
    }
    let mut blocks = vec![ReportBlock { title: "Status", rows }];
    if !capture.is_empty() {
        blocks.push(ReportBlock {
            title: "Capture",
            rows: capture.iter().map(|line| ReportRow::line(line)).collect(),
        });
    }
    classic_template::render_report_blocks(&blocks)
        .filter(|text| text.len() <= 3800)
        .unwrap_or_else(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_groups_antis_and_retains_status_values() {
        let template = classic_template::expanded_layout("status");
        let body = template.replace("{{BODY}}", "Estado del grupo: BOT ACTIVADO\nAntis del grupo (solo configuración):\nlink: off [warn]\nimage: on [delete]\nspam: off [warn]\nDominios Anti Link: 0\nVault-Matter: Activo · autenticado\nRango: Owner global");
        let details = "Runtime global: Suspendido (STOP)\nDevice (estimado por formato): Android\nMódulo: Capture\nEstado: Suspendido (STOP)\nRegistros: 21/128";
        let text = render(&body, details);
        for expected in [
            "𝗦𝘁𝗮𝘁𝘂𝘀",
            "*Sistema y usuario*",
            "*Configuración del chat*",
            "*Antis*",
            "`OFF [WARN]` · _2 reglas_",
            "link · spam",
            "`ON [DELETE]` · _1 reglas_",
            "image",
            "Vault-Matter: *Activo · autenticado*",
            "Rango: *Owner global*",
            "Runtime global: *Suspendido (STOP)*",
            "Device (estimado por formato): Android",
            "𝗖𝗮𝗽𝘁𝘂𝗿𝗲",
            "Estado: *Suspendido (STOP)*",
            "Registros: ```21/128```",
            "solo configuración",
            "Dominios Anti Link: 0",
        ] {
            assert!(text.contains(expected), "Missing {expected}: {text}");
        }
        assert_eq!(text.matches(&classic_template::expand("{{CLASSIC_CLOSE}}")).count(), 1);
        assert!(!text.contains("𝗖𝗼𝗻𝘁𝗿𝗼𝗹"));
        assert!(!text.contains("`link`"));
        assert!(!text.contains("`image`"));
        assert!(!text.contains("*Device"));
    }

    #[test]
    fn native_whatsapp_markers_are_selective_and_preserve_text() {
        assert_eq!(
            emphasis("Estado del grupo: BOT ACTIVADO (origen: Group). El bot respeta la política."),
            "Estado del grupo: *BOT ACTIVADO (origen: Group)*. _El bot respeta la política._"
        );
        assert_eq!(
            emphasis("Comandos: Según política del chat y rango"),
            "Comandos: _Según política del chat y rango_"
        );
        assert_eq!(emphasis("Modo: Automático"), "Modo: Automático");
        assert_eq!(emphasis("Menús: 9"), "Menús: 9");
        assert_eq!(emphasis("Registros: 24/128"), "Registros: ```24/128```");
        assert_eq!(emphasis("Dato: `ya marcado`"), "Dato: `ya marcado`");
        assert_eq!(marked("a_b", "```"), "a_b");
        assert_eq!(marked("a\nb", "```"), "a\nb");
    }

    #[test]
    fn plain_and_custom_status_remain_unchanged() {
        assert_eq!(render("Chat: ON", "Device: Android"), "Chat: ON\nDevice: Android");
        let footer = classic_template::expand("{{CLASSIC_CLOSE}}");
        let body = format!("Custom\nChat: ON\n{footer}");
        assert_eq!(render(&body, "Device: Android"), format!("Custom\nChat: ON\nDevice: Android\n{footer}"));
    }
}
