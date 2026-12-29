//! Offline Rich HTML and signed control bridge. No live WhatsApp socket.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

#[path = "../../common/control.rs"]
pub mod control;
pub mod admission;
pub mod command_grammar;
pub mod ipc;
pub mod ping;
pub mod signal_retry;
pub mod multibranch_protocol;
pub mod multibranch_runtime;
pub mod multibranch;
#[cfg(feature = "code-enrollment")]
pub mod enroll;
pub mod pairing_gate;
pub mod pairing_wire;
pub mod session;
pub mod ui;
pub mod rich_metadata;
pub mod social_mati;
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

/// Offline preview of both fixed Social Mati cards. The non-HTML control
/// does not use this function on the wire.
pub fn matter_probe_html(probe: HtmlProbe) -> String {
    if probe == HtmlProbe::Rich {
        return String::new();
    }
    let (first, second) = social_mati::cards(None).expect("Bundled Social Mati cards");
    first + &second
}

/// Build the same bounded, escaped menu fixture used in the aggregate preview.
pub fn rich_menu_fixture(menu: &str) -> Option<Message> {
    native_menu_builder(menu).map(|builder| build_html_message(&builder))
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

// Keep the SDK's existing Rich primitives, identity and fallback metadata.
fn social_mati_probe_card(probe: HtmlProbe, own_jid: &str, html: String, primary: bool) -> AiRichBuilder {
    let mut builder = AiRichBuilder::new().bot_jid(own_jid).forwarded_context(false);
    if primary {
        builder = builder.title("Social Mati ⭐");
    }
    match probe {
        HtmlProbe::Native => builder
            .add_native_html_section(html, "https://github.com/LuferOS/Baileys-Rust", Vec::new())
            .add_fallback_text("Prueba HTML nativa Social Mati"),
        HtmlProbe::Experimental => builder
            .add_html_section(html, Vec::new())
            .add_fallback_text("Prueba HTML Social Mati"),
        HtmlProbe::Rich => unreachable!("Rich control has no HTML"),
    }
}

pub fn sdk_html_probe_builder(probe: HtmlProbe, own_jid: &str) -> AiRichBuilder {
    if probe == HtmlProbe::Rich {
        return AiRichBuilder::new().bot_jid(own_jid).forwarded_context(false)
            .title("Matter · Control AI Rich")
            .add_text("Prueba Rich sin HTML: **texto visible**")
            .add_fallback_text("Prueba Rich sin HTML: respaldo textual");
    }
    let (first, _) = social_mati::cards(None).expect("Bundled Social Mati cards");
    social_mati_probe_card(probe, own_jid, first, true)
}

pub fn social_mati_probe_actions(probe: HtmlProbe, own_jid: &str) -> Option<AiRichBuilder> {
    if probe == HtmlProbe::Rich {
        return None;
    }
    let (_, second) = social_mati::cards(None)?;
    let builder = social_mati_probe_card(probe, own_jid, second, false);
    rich_metadata::within_budget(&builder).then_some(builder)
}

/// Two independent cards for the normal web menu; catalog remains read-only.
pub fn social_mati_menu_builders(menu: &str) -> Option<(AiRichBuilder, AiRichBuilder)> {
    let (first, second) = social_mati::cards(Some(menu))?;
    let first = rich_metadata::html_builder("Social Mati ⭐", "", &first, None);
    let second = rich_metadata::html_builder("", "", &second, None);
    (rich_metadata::within_budget(&first) && rich_metadata::within_budget(&second))
        .then_some((first, second))
}

/// Aggregate full-menus comparison keeps its one Web slot, without adding
/// extra welcome messages to the classic/buttons comparison.
pub fn native_menu_builder(menu: &str) -> Option<AiRichBuilder> {
    let (first, second) = social_mati::cards(Some(menu))?;
    let html = first + &second;
    let builder = rich_metadata::html_builder("Social Mati ⭐", "", &html, None);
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
    fn matter_design_is_bounded_and_shared() {
        for probe in [HtmlProbe::Experimental, HtmlProbe::Native] {
            let html = matter_probe_html(probe);
            assert!(html.contains("Accesibilidad rápida"));
            assert!(html.contains("prefers-reduced-motion"));
            assert!(html.contains("Ajustes de<br>accesibilidad"));
            assert!(!html.contains("<script"));
        }
        let builder = native_menu_builder("<img src=x onerror=alert(1)>").unwrap();
        let payload = builder.build_payload_value();
        let html = payload["sections"][0]["view_model"]["primitive"]["payload"].as_str().unwrap();
        assert!(html.contains("&lt;img"));
        assert!(!html.contains("<img src=x"));
        assert!(html.contains("Solo lectura"));
    }

    #[test]
    fn social_mati_menu_and_probe_cards_share_design_not_identity() {
        let (first, second) = social_mati_menu_builders("=/>menu\n=/>status").unwrap();
        let a = first.build_payload_value();
        let b = second.build_payload_value();
        let payload = |v: &serde_json::Value| v["sections"][0]["view_model"]["primitive"]["payload"].as_str().unwrap().to_owned();
        assert!(payload(&a).contains("=/&gt;status"));
        assert!(!payload(&a).contains("=/>status"));
        assert!(payload(&a).contains("Accesibilidad rápida"));
        assert!(payload(&b).contains("Ajustes de<br>accesibilidad"));
        for probe in [HtmlProbe::Experimental, HtmlProbe::Native] {
            let builder = social_mati_probe_actions(probe, "123@s.whatsapp.net").unwrap();
            assert!(payload(&builder.build_payload_value()).contains("data:image/jpeg;base64,"));
            assert!(rich_metadata::within_budget(&builder));
        }
        assert!(social_mati_probe_actions(HtmlProbe::Rich, "123@s.whatsapp.net").is_none());
    }

    #[test]
    fn rejects_invalid_input() {
        assert!(rich_menu_fixture("").is_none());
        assert!(rich_menu_fixture("bad\0input").is_none());
        assert!(rich_menu_fixture(&"a".repeat(3801)).is_none());
    }
}
