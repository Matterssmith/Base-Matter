//! Offline Rich HTML and signed control bridge. No live WhatsApp socket.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

#[path = "../../common/control.rs"]
pub mod control;
pub mod admission;
pub mod ipc;
pub mod ping;
#[cfg(feature = "code-enrollment")]
pub mod enroll;
pub mod pairing_gate;
pub mod pairing_wire;
pub mod session;
pub mod ui;
pub mod rich_metadata;
pub mod wallpaper;
#[path = "../../../src/classic_template.rs"]
pub mod classic_template;

use baileys_rs::proto::Message;
use baileys_rs::utils::AiRichBuilder;

/// Offline fixture: rely on the SDK's complete Rich wrapper and metadata.
/// Do not assign an AI identity; the live sender binds its authenticated JID.
pub fn build_html_message(builder: &AiRichBuilder) -> Message {
    builder.clone().bot_jid("").wrap_bot_forwarded(true).build_message()
}

const MATTER_RICH_CSS: &str = include_str!("../../common/matter-rich.css");

fn matter_panel(title: &str, content: &str, status: &str) -> String {
    format!(
        r#"<style>{MATTER_RICH_CSS}</style><section class="matter-shell" aria-label="Matter panel"><header>Matter · MSEL Design<h2>{title}</h2></header><p class="matter-status">{status}</p>{content}<footer>Hecho por Lournyx Matterssmith [Lou-Nyx].</footer></section>"#
    )
}

pub fn matter_probe_html(probe: HtmlProbe) -> String {
    let (title, status) = match probe {
        HtmlProbe::Experimental => ("Prueba HTML", "Presentación experimental"),
        HtmlProbe::Native => ("Prueba HTML nativa", "Presentación nativa experimental"),
        HtmlProbe::Rich => ("Control Rich", "Control de presentación"),
    };
    matter_panel(
        title,
        "<p>Comprueba la barra de título, contraste y lectura del panel.</p><p>Ayuda: confirma visualmente el resultado en tu dispositivo.</p>",
        status,
    )
}

/// Create a bounded, escaped, static Matter HTML fixture, never arbitrary HTML.
pub fn rich_menu_fixture(menu: &str) -> Option<Message> {
    if menu.is_empty()
        || menu.len() > 3800
        || menu.chars().any(|c| c.is_control() && c != '\n')
    {
        return None;
    }
    let mut escaped = String::new();
    for ch in menu.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }
    let html = matter_panel("Menú de comandos", &format!("<pre>{escaped}</pre>"), "Consulta · Solo lectura");
    if html.len() > rich_metadata::menu_html_limit() {
        return None;
    }
    let builder = rich_metadata::html_builder("Matterssmith", "", &html, None);
    Some(build_html_message(&builder))
}


/// Exact test variants, never arbitrary HTML input from chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HtmlProbe { Experimental, Native, Rich }

pub fn html_probe(command: &str) -> Option<HtmlProbe> {
    let words: Vec<_> = command.split_whitespace().collect();
    match words.as_slice() {
        ["=/>test", "html"] => Some(HtmlProbe::Experimental),
        ["=/>test", "html", "native"] => Some(HtmlProbe::Native),
        ["=/>test", "html", "rich"] => Some(HtmlProbe::Rich),
        _ => None,
    }
}

pub const TEST_HTML: &str = "<div><h1>Matter-Bot</h1><p>Prueba HTML</p><p>Si ves este contenido con formato, WhatsApp lo ha renderizado.</p></div>";

/// Minimal upstream example control, separate from Matter's styled HTML.
/// Use the authenticated bot JID rather than the SDK's external default.
pub fn sdk_html_probe_builder(probe: HtmlProbe, own_jid: &str) -> AiRichBuilder {
    let builder = AiRichBuilder::new().bot_jid(own_jid).forwarded_context(false);
    match probe {
        HtmlProbe::Rich => builder.title("Matter · Control AI Rich")
            .add_text("Prueba Rich sin HTML: **texto visible**")
            .add_fallback_text("Prueba Rich sin HTML: respaldo textual"),
        HtmlProbe::Experimental => builder
            .title("Baileys-Rust")
            .footer("HTML Card")
            .add_html_section("<h2>Baileys-Rust AI HTML</h2><p>Prueba de HTML en WhatsApp.</p>", Vec::new()),
        HtmlProbe::Native => builder
            .title("Panel Nativo")
            .footer("Baileys-Rust")
            .disclaimer("Respuesta generada por el bot")
            .add_native_html_section(
                "<div style='padding:12px'><h3>Vista Nativa HTML</h3><p>Prueba de HTML nativo.</p></div>",
                "https://github.com/LuferOS/Baileys-Rust",
                Vec::new(),
            ),
    }
}

/// Build menu content using only escaped controller output, not chat HTML.

pub fn native_menu_builder(menu: &str) -> Option<AiRichBuilder> {
    if menu.is_empty() || menu.len() > 3800 || menu.chars().any(|c| c.is_control() && c != '\n') { return None; }
    let mut escaped = String::new();
    for ch in menu.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }
    let html = matter_panel("Menú de comandos", &format!("<pre>{escaped}</pre>"), "Consulta · Solo lectura");
    if html.len() > rich_metadata::menu_html_limit() { return None; }
    let builder = rich_metadata::html_builder("Matter-Bot", "Matterssmith", &html, None);
    rich_metadata::within_budget(&builder).then_some(builder)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baileys_rs::utils::extract_experimental_nodes;
    use prost::Message as _;

    #[test]
    fn rich_fixture_roundtrip() {
        let msg = rich_menu_fixture("=/>menu\n<script>").unwrap();
        let decoded = Message::decode(msg.encode_to_vec().as_slice()).unwrap();
        let rich = decoded.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap().rich_response_message.as_ref().unwrap();
        let raw = rich.unified_response.as_ref().unwrap().data.as_ref().unwrap();
        let payload: serde_json::Value = serde_json::from_slice(raw).unwrap();
        let primitive = &payload["sections"][0]["view_model"]["primitive"];
        assert_eq!(primitive["__typename"], "FOAHtmlPrimitiveDemoDONOTUSE");
        let html = primitive["payload"].as_str().unwrap();
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>"));
        assert!(decoded.bot_forwarded_message.is_some());
        assert_eq!(
            decoded
                .message_context_info
                .as_ref()
                .unwrap()
                .message_secret
                .as_ref()
                .unwrap()
                .len(),
            32
        );
        assert!(!extract_experimental_nodes(&decoded)
            .iter()
            .any(|node| node.tag == "bot"));
    }

    #[test]
    fn probes_and_native_menu_are_distinct_and_escaped() {
        assert_eq!(html_probe("=/>test html"), Some(HtmlProbe::Experimental));
        assert_eq!(html_probe("=/>test html native"), Some(HtmlProbe::Native));
        assert!(html_probe("=/>test html nativo").is_none());
        assert!(html_probe("=/>test html <script>").is_none());
        let payload = native_menu_builder("<script>\n=/>menu").unwrap().build_payload_value();
        let primitive = &payload["sections"][0]["view_model"]["primitive"];
        assert_eq!(primitive["__typename"], "FOAHtmlPrimitiveDemoDONOTUSE");
        assert!(primitive["payload"].as_str().unwrap().contains("&lt;script&gt;"));
    }

    #[test]
    fn live_html_builders_attach_fresh_own_metadata_by_default() {
        let builders = [
            AiRichBuilder::new().add_html_section(TEST_HTML, Vec::new()),
            AiRichBuilder::new().add_native_html_section(TEST_HTML, "", Vec::new()),
            native_menu_builder("=/>menu").unwrap(),
        ];
        let mut previous_secret = None;
        let mut previous_id = None;
        for builder in &builders {
            let message = build_html_message(builder);
            let decoded = Message::decode(message.encode_to_vec().as_slice()).unwrap();
            assert!(decoded.rich_response_message.is_none());
            let inner = decoded.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap();
            assert!(inner.rich_response_message.is_some());
            let context = decoded.message_context_info.as_ref().unwrap();
            assert_eq!(context.device_list_metadata_version, Some(2));
            assert!(context.device_list_metadata.is_some());
            let secret = context.message_secret.as_ref().unwrap();
            assert_eq!(secret.len(), 32);
            assert_ne!(previous_secret.as_ref(), Some(secret));
            previous_secret = Some(secret.clone());
            let metadata = context.bot_metadata.as_ref().unwrap();
            let id = metadata.bot_response_id.as_ref().unwrap();
            assert!(!id.is_empty());
            assert_eq!(context.bot_message_secret.as_ref().unwrap().len(), 32);
            let raw = inner.rich_response_message.as_ref().unwrap()
                .unified_response.as_ref().unwrap().data.as_ref().unwrap();
            let payload: serde_json::Value = serde_json::from_slice(raw).unwrap();
            assert_eq!(payload["response_id"].as_str(), Some(id.as_str()));
            assert_ne!(previous_id.as_ref(), Some(id));
            previous_id = Some(id.clone());
            assert!(metadata.persona_id.is_none());
            assert!(metadata.invoker_jid.is_none());
            assert!(metadata.verification_metadata.is_none());
            assert!(!extract_experimental_nodes(&decoded).iter().any(|node| node.tag == "bot"));
        }
    }

    #[test]
    fn sdk_live_probes_keep_complete_wrapper_metadata_and_fallback() {
        use baileys_rs::utils::{generate_wa_message, AnyMessageContent, MessageGenerationOptions};
        let own = "5215598765432@s.whatsapp.net";
        for (probe, primitive_type) in [
            (HtmlProbe::Experimental, "FOAHtmlPrimitiveDemoDONOTUSE"),
            (HtmlProbe::Native, "GenAIaeacdsnwHtmlPrimitive"),
        ] {
            let builder = sdk_html_probe_builder(probe, own);
            let generated = generate_wa_message(
                "120363000000000000@g.us",
                AnyMessageContent::Raw(builder.build_message()),
                &MessageGenerationOptions { user_jid: Some(own.to_owned()), ..Default::default() },
            ).unwrap();
            let message = generated.message.unwrap();
            let context = message.message_context_info.as_ref().unwrap();
            let meta = context.bot_metadata.as_ref().unwrap();
            assert_eq!(meta.invoker_jid.as_deref(), Some(own));
            assert_eq!(context.device_list_metadata_version, Some(2));
            assert_eq!(context.message_secret.as_ref().unwrap().len(), 32);
            assert_eq!(context.bot_message_secret.as_ref().unwrap().len(), 32);
            let rich = message.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap().rich_response_message.as_ref().unwrap();
            assert_eq!(rich.message_type, Some(1));
            assert!(rich.submessages.iter().any(|sub| sub.message_text.as_ref().is_some_and(|text| text.contains("Prueba"))));
            let json: serde_json::Value = serde_json::from_slice(rich.unified_response.as_ref().unwrap().data.as_ref().unwrap()).unwrap();
            assert_eq!(json["__typename"], "GenAIUnifiedResponse");
            assert_eq!(json["response_id"].as_str(), meta.bot_response_id.as_deref());
            let primitive = &json["sections"][0]["view_model"]["primitive"];
            assert_eq!(primitive["__typename"], primitive_type);
            assert_eq!(primitive["trusted_sources"], serde_json::json!([]));
            if probe == HtmlProbe::Native {
                assert_eq!(primitive["url"], "https://github.com/LuferOS/Baileys-Rust");
            } else {
                assert!(primitive.get("url").is_none());
            }
            assert!(!extract_experimental_nodes(&message).iter().any(|node| node.tag == "bot"));
        }
    }

    #[test]
    fn rich_control_contains_no_html() {
        let builder = sdk_html_probe_builder(HtmlProbe::Rich, "5215598765432@s.whatsapp.net");
        let payload = builder.build_payload_value();
        let primitive = &payload["sections"][0]["view_model"]["primitive"];
        assert_eq!(primitive["__typename"], "GenAIMarkdownTextUXPrimitive");
        assert!(primitive.get("payload").is_none());
        assert!(builder.to_plain_text().contains("Prueba Rich sin HTML"));
        assert_eq!(html_probe("=/>test html rich"), Some(HtmlProbe::Rich));
    }

    #[test]
    fn matter_design_is_static_and_shared() {
        for probe in [HtmlProbe::Experimental, HtmlProbe::Native] {
            let html = matter_probe_html(probe);
            assert!(html.contains("matter-shell"));
            assert!(html.contains("prefers-reduced-motion"));
            assert!(html.contains("forced-colors"));
            assert!(!html.contains("<script"));
        }
        let builder = native_menu_builder("<img src=x onerror=alert(1)>").unwrap();
        let payload = builder.build_payload_value();
        let html = payload["sections"][0]["view_model"]["primitive"]["payload"].as_str().unwrap();
        assert!(html.contains("&lt;img"));
        assert!(!html.contains("<img"));
        assert!(html.contains("Solo lectura"));
    }

    #[test]
    fn rejects_invalid_input() {
        assert!(rich_menu_fixture("").is_none());
        assert!(rich_menu_fixture("bad\0input").is_none());
        assert!(rich_menu_fixture(&"a".repeat(3801)).is_none());
    }
}
