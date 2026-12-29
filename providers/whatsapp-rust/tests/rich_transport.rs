/*
 * WhatsApp-Matter — self-chat-only experimental rich transport regression.
 * Offline. No session, connection, impersonation or privilege change.
 *
 * Créditos:
 * Hecho por Lournyx Matterssmith [Lou-Nyx].
 */
use whatsapp_matter_rust_provider::{
    rich_preview::original_menu, rich_transport::experimental_self_chat_rich_message,
};

#[test]
fn rich_transport_wraps_original_owner_menu_without_fake_meta_ai_origin() {
    let message = experimental_self_chat_rich_message(original_menu()).unwrap();
    assert!(message.rich_response_message.as_option().is_none());
    let context = message.message_context_info.as_option().unwrap();
    assert_eq!(context.message_secret.as_deref().unwrap().len(), 32);
    let metadata = context.bot_metadata.as_option().unwrap();
    let nested = message
        .bot_forwarded_message
        .as_option()
        .unwrap()
        .message
        .as_option()
        .unwrap();
    let rich = nested.rich_response_message.as_option().unwrap();
    assert!(rich.context_info.as_option().is_none());
    assert_eq!(rich.submessages.len(), 1);
    let body = rich
        .unified_response
        .as_option()
        .unwrap()
        .data
        .as_deref()
        .unwrap();
    assert!(body.len() <= 16_384);
    let json: serde_json::Value = serde_json::from_slice(body).unwrap();
    assert!(json["response_id"]
        .as_str()
        .unwrap()
        .starts_with("matterssmith-"));
    assert_eq!(
        metadata.bot_response_id.as_deref(),
        json["response_id"].as_str()
    );
    assert_eq!(json["__typename"], "GenAIUnifiedResponse");
    assert_eq!(
        json["sections"][0]["__typename"],
        "GenAIUnifiedResponseSection"
    );
    assert_eq!(json["sections"].as_array().unwrap().len(), 1);
    assert!(json.get("embedded_screens").is_none());
    let html = json["sections"][0]["view_model"]["primitive"]["payload"]
        .as_str()
        .unwrap();
    assert!(html.contains("Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]."));
    assert!(html.contains("꧁✪⃢.✪ 𝐌𝐚𝐭𝐭𝐞𝐫𝐬𝐬𝐦𝐢𝐭𝐡"));
    assert!(html.contains("<details class=\"matter-details\"><summary>Mostrar menú de texto"));
    assert!(!html.contains("<details open"));
    assert!(!html.contains("<script"));
    // Escaping ">" in user-visible command text is intentional and required.
    assert!(html.contains("=/&gt;status"));
    assert!(!html.contains("=/>status"));
    assert_eq!(
        json["sections"][0]["view_model"]["primitive"]["__typename"],
        "GenAIaeacdsnwHtmlPrimitive"
    );
    let wire = json.to_string();
    for marker in [
        "0@bot",
        "botForwardedMessage",
        "forwardedAiBotMessageInfo",
        "isForwarded",
        "<script",
    ] {
        assert!(!wire.contains(marker), "forbidden marker: {marker}");
    }
}

#[test]
fn rich_transport_bounds_inputs_and_uses_fresh_message_ids() {
    for invalid in ["", "NUL\u{0000}", "\u{001b}"] {
        assert!(experimental_self_chat_rich_message(invalid).is_err());
    }
    assert!(experimental_self_chat_rich_message(&"x".repeat(4000)).is_err());
    let first = experimental_self_chat_rich_message(original_menu()).unwrap();
    let second = experimental_self_chat_rich_message(original_menu()).unwrap();
    let secret = |message: &whatsapp_rust::prelude::wa::Message| {
        message
            .message_context_info
            .as_option()
            .unwrap()
            .message_secret
            .as_ref()
            .unwrap()
            .clone()
    };
    assert_ne!(secret(&first), secret(&second));
    let get_id = |message: whatsapp_rust::prelude::wa::Message| {
        let nested = message.bot_forwarded_message.as_option().unwrap();
        let rich = nested
            .message
            .as_option()
            .unwrap()
            .rich_response_message
            .as_option()
            .unwrap();
        let data = rich
            .unified_response
            .as_option()
            .unwrap()
            .data
            .as_deref()
            .unwrap()
            .to_vec();
        let value: serde_json::Value = serde_json::from_slice(&data).unwrap();
        value["response_id"].as_str().unwrap().to_owned()
    };
    assert_ne!(get_id(first), get_id(second));
}

#[test]
fn long_menu_uses_bounded_html_and_plain_style_keeps_html() {
    use whatsapp_matter_rust_provider::rich_transport::styled_rich_message;
    let text = "x".repeat(3800);
    for plain in [false, true] {
        let message = styled_rich_message(&text, plain).unwrap();
        let nested = message.bot_forwarded_message.as_option().unwrap();
        let rich = nested
            .message
            .as_option()
            .unwrap()
            .rich_response_message
            .as_option()
            .unwrap();
        let data = rich
            .unified_response
            .as_option()
            .unwrap()
            .data
            .as_deref()
            .unwrap();
        assert!(data.len() <= 16_384);
        let json: serde_json::Value = serde_json::from_slice(data).unwrap();
        let html = json["sections"][0]["view_model"]["primitive"]["payload"]
            .as_str()
            .unwrap();
        assert!(html.contains(&text));
        assert_eq!(html.contains("#46e7ff"), !plain);
        assert!(!html.contains("<script"));
    }
}
