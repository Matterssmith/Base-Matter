//! Compact, local Matterbot link previews for authorized text replies.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use baileys_rs::{
    proto::{message::{extended_text_message, ExtendedTextMessage}, Message},
    utils::{AnyMessageContent, MessageGenerationOptions},
};

const URL: &str = "https://github.com/Matterssmith/App-Matter";
const THUMBNAIL: &[u8] = include_bytes!("../rich/assets/matterbot/preview.jpg");
const MAX_TEXT_BYTES: usize = 3800;

fn title(command: &str) -> Option<&'static str> {
    match command.split_whitespace().next()? {
        "=/>menu" | "=/>menú" => Some("Matterbot · Menú"),
        "=/>help" | "=/>h" | "=/>ayuda" => Some("Matterbot · Ayuda"),
        "=/>status" | "=/>estado" => Some("Matterbot · Estado"),
        "=/>update" => Some("Matterbot · Update"),
        "=/>restart" => Some("Matterbot · Restart"),
        "=/>reload" => Some("Matterbot · Reload"),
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
    let text = format!("{body}\n\n{URL}");
    AnyMessageContent::Raw(Message {
        extended_text_message: Some(ExtendedTextMessage {
            text: Some(text),
            matched_text: Some(URL.into()),
            title: title(command).map(str::to_owned),
            description: Some("Matter Ecosystem · Recursos oficiales".into()),
            preview_type: Some(extended_text_message::PreviewType::Image as i32),
            jpeg_thumbnail: Some(THUMBNAIL.to_vec()),
            thumbnail_width: Some(96),
            thumbnail_height: Some(48),
            ..Default::default()
        }.into()),
        ..Default::default()
    })
}

pub fn presented_text(chat: &str, command: &str, body: String,
                      options: &MessageGenerationOptions) -> AnyMessageContent {
    let enabled = matches!(std::env::var("MATTER_WA_LINK_PREVIEW").as_deref(), Ok("1"));
    content(enabled, chat, command, body, options)
}

#[cfg(test)]
mod tests {
    use super::*;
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
