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
pub mod wallpaper;
#[path = "../../../src/classic_template.rs"]
pub mod classic_template;

use baileys_rs::proto::Message;
use baileys_rs::utils::{attach_experimental_context, AiRichBuilder};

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
    let html = format!("<div><h2>Matterssmith</h2><pre>{escaped}</pre></div>");
    if html.len() > 12_000 {
        return None;
    }
    let mut message = AiRichBuilder::new()
        .title("Matterssmith")
        .add_native_html_section(html, "", Vec::new())
        .build_message();
    // The upstream builder supplies an empty context. Populate a fresh
    // experimental context without claiming another sender.
    message.message_context_info = None;
    Some(attach_experimental_context(message))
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
        let rich = decoded.rich_response_message.as_ref().unwrap();
        let raw = rich.unified_response.as_ref().unwrap().data.as_ref().unwrap();
        let payload: serde_json::Value = serde_json::from_slice(raw).unwrap();
        let primitive = &payload["sections"][0]["view_model"]["primitive"];
        assert_eq!(primitive["__typename"], "GenAIaeacdsnwHtmlPrimitive");
        let html = primitive["payload"].as_str().unwrap();
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>"));
        assert!(decoded.bot_forwarded_message.is_none());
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
        assert!(extract_experimental_nodes(&decoded)
            .iter()
            .any(|node| node.tag == "bot"));
    }

    #[test]
    fn rejects_invalid_input() {
        assert!(rich_menu_fixture("").is_none());
        assert!(rich_menu_fixture("bad\0input").is_none());
        assert!(rich_menu_fixture(&"a".repeat(3801)).is_none());
    }
}
