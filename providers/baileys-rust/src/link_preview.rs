//! Compact, local Matterbot link previews for authorized text replies.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use baileys_rs::{
    proto::{message::{extended_text_message, ExtendedTextMessage}, Message},
    utils::{AnyMessageContent, MessageGenerationOptions},
};

const URL: &str = "https://github.com/Matterssmith/App-Matter";
const THUMBNAIL: &[u8] = include_bytes!("../rich/assets/matterbot/preview.jpg");
const MAX_TEXT_BYTES: usize = 3800;

type Thumbnail = (&'static [u8], u32, u32);
const MAIN: Thumbnail = (THUMBNAIL, 96, 48);
macro_rules! variant {
    ($file:literal) => {
        (include_bytes!(concat!("../rich/assets/matterbot/", $file, ".jpg")), 48, 32)
    };
}
const GREETING: Thumbnail = variant!("expression-greeting");
const TALKING: Thumbnail = variant!("expression-talking");
const READING: Thumbnail = variant!("expression-reading");
const WORKING: Thumbnail = variant!("expression-working");
const FOCUS: Thumbnail = variant!("expression-focus");
const EXCITED: Thumbnail = variant!("expression-excited");
const PET_SLEEP: Thumbnail = variant!("pet-sleep");
const PET_FOCUS: Thumbnail = variant!("pet-focus");
const PET_WORKING: Thumbnail = variant!("pet-working");
const PET_HAPPY: Thumbnail = variant!("pet-happy");

/// Only recognize explicitly formatted system status rows, never commit
/// summaries, arbitrary text arguments, or unverified progress estimates.
fn state_rows(body: &str) -> impl Iterator<Item = &str> {
    body.lines().filter_map(|line| {
        let line = line.trim().strip_prefix("│·♪·╠[ ").unwrap_or(line.trim());
        line.strip_prefix("Estado: ")
    })
}

fn thumbnail(command: &str, body: &str) -> Thumbnail {
    let family = command.split_whitespace().next().unwrap_or_default();
    if matches!(family, "=/>update" | "=/>restart" | "=/>reload" | "=/>start" | "=/>stop") {
        let has = |markers: &[&str]| state_rows(body).any(|state| markers.contains(&state));
        if has(&["Fallido", "Bloqueado", "Interrumpido", "Reinicio sin confirmar", "Recarga sin confirmar"]) {
            return PET_FOCUS;
        }
        if has(&["Completado", "Recargado", "✅ *Actualización completada*"]) {
            return EXCITED;
        }
        if has(&["Sin actualizaciones"]) { return PET_HAPPY; }
        if has(&["Detenido", "Desactivado"]) { return PET_SLEEP; }
        if has(&["Actualizando", "Reiniciando", "Pendiente de verificación"]) {
            return WORKING;
        }
    }
    match family {
        "=/>menu" | "=/>menú" => MAIN,
        "=/>help" | "=/>h" | "=/>ayuda" => READING,
        "=/>status" | "=/>estado" => FOCUS,
        "=/>update" => WORKING,
        "=/>restart" => PET_WORKING,
        "=/>reload" => TALKING,
        "=/>start" => GREETING,
        "=/>stop" => PET_FOCUS,
        "=/>bot" => TALKING,
        "=/>credits" | "=/>creditos" | "=/>créditos" => GREETING,
        _ => MAIN,
    }
}

fn title(command: &str) -> Option<&'static str> {
    let family = command.split_whitespace().next()?;
    match family {
        "=/>menu" | "=/>menú" => Some("Matterbot · Menú"),
        "=/>help" | "=/>h" | "=/>ayuda" => Some("Matterbot · Ayuda"),
        "=/>status" | "=/>estado" => Some("Matterbot · Estado"),
        "=/>update" => Some("Matterbot · Update"),
        "=/>restart" => Some("Matterbot · Restart"),
        "=/>reload" => Some("Matterbot · Reload"),
        "=/>start" => Some("Matterbot · Start"),
        "=/>stop" => Some("Matterbot · Stop"),
        "=/>bot" => Some("Matterbot · Bot"),
        "=/>credits" | "=/>creditos" | "=/>créditos" => Some("Matterbot · Créditos"),
        // Sensitive, diagnostic, identity, and arbitrary execution replies
        // never receive a public preview, even if routed through a text sender.
        "=/>eval" | "=/>exec" | "=/>vault" | "=/>capture" | "=/>codex"
        | "=/>test" | "=/>ping" | "=/>all" | "=/>set" | "=/>anti"
        | "=/>link" | "=/>download" | "=/>reload-session" => None,
        family if family.starts_with("=/>")
            && family.len() <= 40
            && family[3..].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') =>
                Some("Matterbot · Respuesta"),
        _ => None,
    }
}

fn eligible(enabled: bool, chat: &str, command: &str, body: &str,
            options: &MessageGenerationOptions) -> bool {
    let lower = body.to_ascii_lowercase();
    enabled && chat.ends_with("@g.us") && title(command).is_some()
        && !body.trim().is_empty() && body.len() + URL.len() + 2 <= MAX_TEXT_BYTES
        && !lower.contains("http://") && !lower.contains("https://") && !lower.contains("www.")
        && options.edit.is_none() && !options.view_once
        && options.background_color.is_none() && options.font.is_none()
}

fn content(enabled: bool, chat: &str, command: &str, body: String,
           options: &MessageGenerationOptions) -> AnyMessageContent {
    if !eligible(enabled, chat, command, &body, options) {
        return AnyMessageContent::Text(body);
    }
    // A genuine public Matter link, matched to visible text. No ad, forwarded
    // identity, remote fetch, media upload, rich wrapper, or user-supplied URL.
    let (jpeg, width, height) = thumbnail(command, &body);
    let text = format!("{body}\n\n{URL}");
    AnyMessageContent::Raw(Message {
        extended_text_message: Some(ExtendedTextMessage {
            text: Some(text),
            matched_text: Some(URL.into()),
            title: title(command).map(str::to_owned),
            description: Some("Matter Ecosystem · Recursos oficiales".into()),
            preview_type: Some(extended_text_message::PreviewType::Image as i32),
            jpeg_thumbnail: Some(jpeg.to_vec()),
            thumbnail_width: Some(width),
            thumbnail_height: Some(height),
            ..Default::default()
        }.into()),
        ..Default::default()
    })
}

fn enabled_from_env(value: Option<&str>) -> bool {
    !matches!(value, Some("0" | "off" | "false" | "disabled"))
}

pub fn presented_text(chat: &str, command: &str, body: String,
                      options: &MessageGenerationOptions) -> AnyMessageContent {
    let enabled = enabled_from_env(std::env::var("MATTER_WA_LINK_PREVIEW").ok().as_deref());
    content(enabled, chat, command, body, options)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_is_enabled_by_default_with_an_explicit_kill_switch() {
        assert!(enabled_from_env(None));
        assert!(enabled_from_env(Some("1")));
        assert!(enabled_from_env(Some("true")));
        assert!(!enabled_from_env(Some("0")));
        assert!(!enabled_from_env(Some("off")));
        assert!(!enabled_from_env(Some("false")));
        assert!(!enabled_from_env(Some("disabled")));
    }

    #[test]
    fn generic_safe_commands_get_a_preview_but_sensitive_families_do_not() {
        assert_eq!(title("=/>profile"), Some("Matterbot · Respuesta"));
        assert_eq!(title("=/>group"), Some("Matterbot · Respuesta"));
        for command in ["=/>eval", "=/>exec", "=/>vault", "=/>capture",
            "=/>codex", "=/>test", "=/>ping", "=/>all", "=/>set", "=/>anti"] {
            assert_eq!(title(command), None);
        }
    }

    #[test]
    fn compact_preview_uses_actual_link_and_embedded_jpeg() {
        let opts = MessageGenerationOptions::default();
        let AnyMessageContent::Raw(message) = content(true, "120363000123@g.us",
            "=/>menu classic", "Menú original".into(), &opts) else { panic!("missing preview") };
        let ext = message.extended_text_message.unwrap();
        assert_eq!(ext.text.as_deref(), Some("Menú original\n\nhttps://github.com/Matterssmith/App-Matter"));
        assert_eq!(ext.matched_text.as_deref(), Some(URL));
        assert_eq!(ext.title.as_deref(), Some("Matterbot · Menú"));
        assert_eq!(ext.thumbnail_width, Some(96));
        assert_eq!(ext.thumbnail_height, Some(48));
        let bytes = ext.jpeg_thumbnail.as_deref().unwrap();
        assert_eq!(bytes.len(), 1178);
        assert!(bytes.starts_with(&[0xff, 0xd8]) && bytes.ends_with(&[0xff, 0xd9]));
        assert!(message.image_message.is_none() && message.view_once_message.is_none());
    }

    #[test]
    fn variants_are_distinct_and_bound_to_command_or_confirmed_report() {
        assert_eq!(thumbnail("=/>menu", ""), MAIN);
        assert_eq!(thumbnail("=/>help", ""), READING);
        assert_eq!(thumbnail("=/>status", ""), FOCUS);
        assert_eq!(thumbnail("=/>update", "│·♪·╠[ Estado: Actualizando"), WORKING);
        assert_eq!(thumbnail("=/>update", "│·♪·╠[ Estado: ✅ *Actualización completada*"), EXCITED);
        assert_eq!(thumbnail("=/>update", "Estado: Completado\nEstado: Fallido"), PET_FOCUS);
        assert_eq!(thumbnail("=/>update", "• abc Estado: Completado"), WORKING);
        assert_eq!(thumbnail("=/>update", "Estado: Sin actualizaciones"), PET_HAPPY);
        assert_eq!(thumbnail("=/>stop", "Estado: Detenido"), PET_SLEEP);
        assert_eq!(thumbnail("=/>restart", ""), PET_WORKING);
        assert_eq!(thumbnail("=/>reload", ""), TALKING);
        assert_eq!(thumbnail("=/>start", ""), GREETING);
        let all = [GREETING, TALKING, READING, WORKING, FOCUS, EXCITED,
            PET_SLEEP, PET_FOCUS, PET_WORKING, PET_HAPPY];
        for (i, &(bytes, w, h)) in all.iter().enumerate() {
            assert_eq!((w, h), (48, 32));
            assert!(bytes.starts_with(&[0xff, 0xd8]) && bytes.ends_with(&[0xff, 0xd9]));
            assert!(bytes.len() < 1500);
            assert!(all[..i].iter().all(|other| other.0 != bytes));
        }
    }

    #[test]
    fn preview_never_replaces_sensitive_or_existing_link_replies() {
        let opts = MessageGenerationOptions::default();
        for (enabled, chat, command, body) in [
            (false, "1@g.us", "=/>menu", "hello"),
            (true, "1@s.whatsapp.net", "=/>menu", "hello"),
            (true, "1@g.us", "=/>eval", "hello"),
            (true, "1@g.us", "=/>capture", "hello"),
            (true, "1@g.us", "=/>vault", "hello"),
            (true, "1@g.us", "=/>menu", "https://example.org"),
        ] {
            assert!(matches!(content(enabled, chat, command, body.into(), &opts),
                AnyMessageContent::Text(s) if s == body));
        }
        let long = "x".repeat(MAX_TEXT_BYTES);
        assert!(matches!(content(true, "1@g.us", "=/>status", long.clone(), &opts),
            AnyMessageContent::Text(s) if s == long));
        for command in ["=/>update", "=/>restart", "=/>reload", "=/>help", "=/>status"] {
            assert!(matches!(content(true, "1@g.us", command, "hello".into(), &opts),
                AnyMessageContent::Raw(_)));
        }
    }
}
