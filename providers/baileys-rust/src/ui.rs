//! NativeFlow navigation for the isolated Baileys-Rust pilot.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use crate::control::MenuItem;
use anyhow::{bail, Result};
use baileys_rs::{
    proto::{message::interactive_response_message, Message},
    utils::{build_interactive_message, InteractiveInput, NativeButtonInput},
};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;

pub fn valid_test_ack(family: &str, selection: &str) -> bool {
    matches!((family, selection), ("row" | "legacy", "audio" | "mp4" | "link") | ("ui", "a" | "b" | "one" | "two"))
}

pub fn button_command(id: &str) -> Option<&'static str> {
    match id {
        "matter.test.row.legacy.audio" => Some("=/>test ack legacy audio"),
        "matter.test.row.legacy.mp4" => Some("=/>test ack legacy mp4"),
        "matter.test.row.legacy.link" => Some("=/>test ack legacy link"),
        "matter.test.row.native.audio" => Some("=/>test ack row audio"),
        "matter.test.row.native.mp4" => Some("=/>test ack row mp4"),
        "matter.test.row.native.link" => Some("=/>test ack row link"),
        "matter.test.a" => Some("=/>test ack ui a"),
        "matter.test.b" => Some("=/>test ack ui b"),
        "matter.test.one" => Some("=/>test ack ui one"),
        "matter.test.two" => Some("=/>test ack ui two"),
        "matter.read.status" => Some("=/>status"),
        "matter.read.ping" => Some("=/>ping"),
        "matter.read.menu" => Some("=/>menu"),
        "matter.read.antis" => Some("=/>menu antis"),
        "matter.read.help" => Some("=/>help"),
        "matter.read.menu.ia" => Some("=/>menu ia"),
        "matter.read.menu.anti" => Some("=/>menu anti"),
        "matter.read.menu.all" => Some("=/>menu all"),
        "matter.read.menu.classic" | "matter.read.menu.matter" => Some("=/>menu classic"),
        "matter.read.menu.web" => Some("=/>menu web"),
        "matter.read.menu.buttons" => Some("=/>menu buttons"),
        "matter.read.menu.config" => Some("=/>menu config"),
        "matter.read.menu.downloads" => Some("=/>menu downloads"),
        "matter.read.menu.economy" => Some("=/>menu economy"),
        "matter.read.menu.fun" => Some("=/>menu fun"),
        "matter.read.menu.gacha" => Some("=/>menu gacha"),
        "matter.read.menu.games" => Some("=/>menu games"),
        "matter.read.menu.group" => Some("=/>menu group"),
        "matter.read.menu.info" => Some("=/>menu info"),
        "matter.read.menu.links" => Some("=/>menu links"),
        "matter.read.menu.main" => Some("=/>menu main"),
        "matter.read.menu.mode" => Some("=/>menu mode"),
        "matter.read.menu.owner" => Some("=/>menu owner"),
        "matter.read.menu.profile" => Some("=/>menu profile"),
        "matter.read.menu.reactions" => Some("=/>menu reactions"),
        "matter.read.menu.search" => Some("=/>menu search"),
        "matter.read.menu.sockets" => Some("=/>menu sockets"),
        "matter.read.menu.system" => Some("=/>menu system"),
        "matter.read.menu.utils" => Some("=/>menu utils"),
        "matter.read.menu.page.1" => Some("=/>menu page 1"),
        "matter.read.menu.page.2" => Some("=/>menu page 2"),
        "matter.read.menu.page.3" => Some("=/>menu page 3"),
        // Historical response IDs are aliases only; no legacy categories appear.
        "matter.read.menu.ai" => Some("=/>menu ia"),
        "matter.read.menu.antis" => Some("=/>menu anti"),
        "matter.read.menu.set" => Some("=/>menu config"),
        "matter.read.menu.bot" => Some("=/>menu mode"),
        "matter.read.menu.status" => Some("=/>menu info"),
        "matter.read.menu.roles" => Some("=/>menu owner"),
        "matter.read.menu.sandbox" => Some("=/>menu utils"),
        "matter.read.menu.navigation" => Some("=/>menu main"),
        "matter.read.help.status" => Some("=/>help status"),
        "matter.read.help.bot" => Some("=/>help bot"),
        "matter.read.help.set" => Some("=/>help set"),
        "matter.read.help.antis" => Some("=/>help antis"),
        "matter.read.help.roles" => Some("=/>help roles"),
        "matter.read.help.system" => Some("=/>help system"),
        "matter.read.help.sandbox" => Some("=/>help sandbox"),
        "matter.read.help.ai" => Some("=/>help ai"),
        "matter.read.help.navigation" => Some("=/>help navigation"),
        _ => None,
    }
}


#[derive(Deserialize)]
struct Selection {
    #[serde(
        alias = "selectedRowId",
        alias = "selected_row_id",
        alias = "rowId",
        alias = "row_id",
        alias = "selectedId",
        alias = "selected_id",
        alias = "selectedButtonId",
        alias = "selected_button_id"
    )]
    id: String,
}

/// Unwrap only original interactive responses, never edits or quoted text.
pub(crate) fn response_content(mut message: &Message) -> Option<&Message> {
    for depth in 0..=5 {
        if message.protocol_message.is_some() || message.edited_message.is_some() {
            return None;
        }
        if message.interactive_response_message.is_some()
            || message.buttons_response_message.is_some()
            || message.list_response_message.is_some()
            || message.template_button_reply_message.is_some()
        {
            return Some(message);
        }
        if depth == 5 {
            return None;
        }
        let wrapper = message.ephemeral_message.as_ref()
            .or_else(|| message.view_once_message.as_ref())
            .or_else(|| message.view_once_message_v2.as_ref())
            .or_else(|| message.view_once_message_v2_extension.as_ref())?;
        message = std::borrow::Borrow::<Message>::borrow(wrapper.message.as_ref()?);
    }
    None
}

/// Treat all selections as untrusted IDs, not free-form command strings.
pub fn selected_command(message: &Message) -> Option<&'static str> {
    let message = response_content(message)?;
    if let Some(response) = &message.interactive_response_message {
        let interactive_response_message::InteractiveResponseMessage::NativeFlowResponseMessage(flow) =
            response.interactive_response_message.as_ref()?;
        if !matches!(flow.name.as_deref(), None | Some("quick_reply" | "single_select")) {
            eprintln!("MATTER_BAILEYS_SELECTION=UNSUPPORTED_FLOW");
            return None;
        }
        let Some(raw) = flow.params_json.as_deref().filter(|raw| raw.len() <= 2048) else {
            eprintln!("MATTER_BAILEYS_SELECTION=MISSING_OR_OVERSIZE_PARAMS");
            return None;
        };
        let Ok(selection) = serde_json::from_str::<Selection>(raw) else {
            eprintln!("MATTER_BAILEYS_SELECTION=INVALID_PARAMS");
            return None;
        };
        let command = button_command(&selection.id);
        if command.is_none() {
            eprintln!("MATTER_BAILEYS_SELECTION=UNKNOWN_ID");
        }
        return command;
    }
    if let Some(response) = &message.buttons_response_message {
        return button_command(response.selected_button_id.as_deref()?);
    }
    if let Some(response) = &message.list_response_message {
        return button_command(response.single_select_reply.as_ref()?.selected_row_id.as_deref()?);
    }
    if let Some(response) = &message.template_button_reply_message {
        return button_command(response.selected_id.as_deref()?);
    }
    None
}

fn safe_text(text: &str, max: usize) -> bool {
    !text.is_empty() && text.len() <= max && !text.chars().any(|c| c.is_control() && c != '\n')
}

fn card(body: String, buttons: Vec<NativeButtonInput>) -> Message {
    // Single-select cards need the compatibility envelope. Keep plain quick
    // replies on their existing path; this is not evidence of client rendering.
    let wrap_view_once = crate::rich_metadata::wrap_single_select()
        && buttons.iter().any(|button| matches!(button, NativeButtonInput::SingleSelect { .. }));
    build_interactive_message(&InteractiveInput {
        body: Some(body),
        buttons,
        wrap_view_once,
        ..Default::default()
    })
}

/// Explicit, read-only NativeFlow probe; both buttons and selector use
/// allowlisted signed commands, never arbitrary callback text.
pub fn native_ui_probe() -> Message {
    card("🧪 Prueba de botones WhatsApp\nPulsa A, B o una opción del selector. Cada selección solicita un acuse del controlador.".to_owned(), vec![
        NativeButtonInput::QuickReply { display_text: "Prueba A".into(), id: "matter.test.a".into() },
        NativeButtonInput::QuickReply { display_text: "Prueba B".into(), id: "matter.test.b".into() },
        NativeButtonInput::SingleSelect {
            title: "Seleccionar".into(),
            sections: json!([{"title":"Prueba UI","rows":[
                {"title":"Opción 1","id":"matter.test.one","description":"Acuse de la opción 1"},
                {"title":"Opción 2","id":"matter.test.two","description":"Acuse de la opción 2"}
            ]}]),
        },
    ])
}

/// Modern equivalent of the three-button row. Uses family-specific callback
/// IDs, with NativeFlow metadata supplied by the SDK.
pub fn native_row_probe() -> Message {
    card("🧪 Tarjeta de prueba (NativeFlow)\nElige Audio, MP4 o Enlace. No hay descargas.".into(),
        [("Audio", "matter.test.row.native.audio"), ("MP4", "matter.test.row.native.mp4"), ("Enlace", "matter.test.row.native.link")]
            .into_iter().map(|(label, id)| NativeButtonInput::QuickReply {
                display_text: label.into(), id: id.into(),
            }).collect())
}

/// Real legacy ButtonsMessage, not NativeFlow or text masquerading as buttons.
/// The client may hide this older protocol variant.
pub fn legacy_row_probe() -> Message {
    use baileys_rs::proto::message::{buttons_message, ButtonsMessage};
    let response = |id: &str, label: &str| buttons_message::Button {
        button_id: Some(id.to_owned()),
        button_text: Some(buttons_message::button::ButtonText {
            display_text: Some(label.to_owned()),
        }.into()),
        r#type: Some(buttons_message::button::Type::Response as i32),
        ..Default::default()
    };
    Message {
        buttons_message: Some(ButtonsMessage {
            content_text: Some("🧪 Tarjeta de prueba (ButtonsRow)\nElige Audio, MP4 o Enlace. No hay descargas.".into()),
            footer_text: Some("Matter-Bot · diagnóstico".into()),
            header_type: Some(buttons_message::HeaderType::Empty as i32),
            buttons: vec![
                response("matter.test.row.legacy.audio", "Audio"),
                response("matter.test.row.legacy.mp4", "MP4"),
                response("matter.test.row.legacy.link", "Enlace"),
            ],
            ..Default::default()
        }.into()),
        ..Default::default()
    }
}

/// One native message containing every authorized category button.
/// No chunking: all category actions travel in a single NativeFlow message.
pub fn navigation_cards(body: &str, mode: &str, items: &[MenuItem]) -> Result<Vec<Message>> {
    if !safe_text(body, 3800) || items.len() > 21 || !matches!(mode, "classic" | "matter" | "buttons") {
        bail!("Invalid native menu");
    }
    let mut seen = HashSet::new();
    if items.iter().any(|item| {
        button_command(&item.id).is_none()
            || !safe_text(&item.title, 128)
            || item.title.chars().any(char::is_control)
            || !seen.insert(item.id.as_str())
    }) {
        bail!("Invalid native menu descriptor");
    }

    if mode == "buttons" && !items.is_empty() {
        let buttons = items.iter().map(|item| NativeButtonInput::QuickReply {
            display_text: item.title.clone(),
            id: item.id.clone(),
        }).collect();
        return Ok(vec![card(body.to_owned(), buttons)]);
    }

    // Empty descriptors are used by the compatibility selector probe. Keep
    // that envelope intact while production menus carry all category actions.
    let current = if mode == "matter" { "classic" } else { mode };
    let rows: Vec<_> = [
        ("classic", "Menu Classic", "matter.read.menu.classic"),
        ("web", "Menu Web", "matter.read.menu.web"),
        ("buttons", "Menu Buttons", "matter.read.menu.buttons"),
    ].iter().filter(|(mode, _, _)| *mode != current)
        .map(|(_, title, id)| json!({"title": title, "id": id}))
        .collect();
    Ok(vec![card(body.to_owned(), vec![NativeButtonInput::SingleSelect {
        title: "Otros menús".to_owned(),
        sections: json!([{"title": "Otros menús", "rows": rows}]),
    }])])
}

#[cfg(test)]
mod tests {
    use super::*;
    use baileys_rs::proto::message::{interactive_message, InteractiveResponseMessage};
    use prost::Message as _;

    #[test]
    fn native_cards_roundtrip_and_reject_unknown_ids() {
        let items = vec![MenuItem { id: "matter.read.ping".into(), title: "Ping".into() }];
        let cards = navigation_cards("Menu", "buttons", &items).unwrap();
        assert_eq!(cards.len(), 1, "all category buttons must be sent in one message");
        let decoded = Message::decode(cards[0].encode_to_vec().as_slice()).unwrap();
        let native = decoded.interactive_message.unwrap().interactive_message.unwrap();
        let interactive_message::InteractiveMessage::NativeFlowMessage(flow) = native else {
            panic!("wrong native payload");
        };
        assert_eq!(flow.buttons.len(), 1);
        assert_eq!(flow.buttons[0].name.as_deref(), Some("quick_reply"));
        let json: serde_json::Value = serde_json::from_str(flow.buttons[0].button_params_json.as_deref().unwrap()).unwrap();
        assert_eq!(json["id"], "matter.read.ping");
        let category_ids = [
            "matter.read.menu.ia", "matter.read.menu.anti", "matter.read.menu.all",
            "matter.read.menu.config", "matter.read.menu.downloads", "matter.read.menu.economy",
            "matter.read.menu.fun", "matter.read.menu.gacha", "matter.read.menu.games",
            "matter.read.menu.group", "matter.read.menu.info", "matter.read.menu.links",
            "matter.read.menu.main", "matter.read.menu.mode", "matter.read.menu.owner",
            "matter.read.menu.profile", "matter.read.menu.reactions", "matter.read.menu.search",
            "matter.read.menu.sockets", "matter.read.menu.system", "matter.read.menu.utils",
        ];
        let all_items: Vec<_> = category_ids.iter().enumerate().map(|(n, id)| MenuItem {
            id: (*id).to_owned(),
            title: format!("Categoría {}", n + 1),
        }).collect();
        let all = navigation_cards("Menú completo", "buttons", &all_items).unwrap();
        assert_eq!(all.len(), 1);
        let payload = Message::decode(all[0].encode_to_vec().as_slice()).unwrap();
        let interactive = payload.interactive_message.unwrap().interactive_message.unwrap();
        let interactive_message::InteractiveMessage::NativeFlowMessage(flow) = interactive else { panic!("wrong native payload"); };
        assert_eq!(flow.buttons.len(), 21);
        assert!(navigation_cards("Menu", "buttons", &[MenuItem { id: "=/>restart".into(), title: "bad".into() }]).is_err());
        assert!(navigation_cards("Menu", "web", &items).is_err());
    }

    #[test]
    fn ui_probe_contains_two_buttons_and_selector_with_known_ids() {
        let decoded = Message::decode(native_ui_probe().encode_to_vec().as_slice()).unwrap();
        assert!(decoded.interactive_message.is_none());
        assert_eq!(baileys_rs::utils::extract_experimental_nodes(&decoded)[0].tag, "biz");
        let inner = decoded.view_once_message.unwrap().message.unwrap();
        let native = inner.interactive_message.unwrap().interactive_message.unwrap();
        let interactive_message::InteractiveMessage::NativeFlowMessage(flow) = native else {
            panic!("wrong native payload");
        };
        assert_eq!(flow.buttons.len(), 3);
        for (button, id, command) in [
            (&flow.buttons[0], "matter.test.a", "=/>test ack ui a"),
            (&flow.buttons[1], "matter.test.b", "=/>test ack ui b"),
        ] {
            assert_eq!(button.name.as_deref(), Some("quick_reply"));
            let params: serde_json::Value = serde_json::from_str(button.button_params_json.as_deref().unwrap()).unwrap();
            assert_eq!(params["id"], id);
            assert_eq!(button_command(id), Some(command));
        }
        assert_eq!(flow.buttons[2].name.as_deref(), Some("single_select"));
        let params: serde_json::Value = serde_json::from_str(flow.buttons[2].button_params_json.as_deref().unwrap()).unwrap();
        assert_eq!(params["sections"][0]["rows"][0]["id"], "matter.test.one");
        assert_eq!(params["sections"][0]["rows"][1]["id"], "matter.test.two");
        assert_eq!(button_command("matter.test.one"), Some("=/>test ack ui one"));
        assert_eq!(button_command("matter.test.two"), Some("=/>test ack ui two"));
    }

    #[test]
    fn navigation_selector_has_compatibility_envelope() {
        for mode in ["classic", "buttons"] {
            let cards = navigation_cards("Menu", mode, &[]).unwrap();
            let decoded = Message::decode(cards.last().unwrap().encode_to_vec().as_slice()).unwrap();
            assert!(decoded.interactive_message.is_none());
            let nodes = baileys_rs::utils::extract_experimental_nodes(&decoded);
            assert_eq!(nodes.len(), 1);
            assert_eq!(nodes[0].tag, "biz");
            let inner = decoded.view_once_message.unwrap().message.unwrap();
            let interactive_message::InteractiveMessage::NativeFlowMessage(flow) =
                inner.interactive_message.unwrap().interactive_message.unwrap() else {
                    panic!("wrong selector payload");
                };
            assert_eq!(flow.buttons.len(), 1);
            assert_eq!(flow.buttons[0].name.as_deref(), Some("single_select"));
            let params: serde_json::Value = serde_json::from_str(
                flow.buttons[0].button_params_json.as_deref().unwrap()
            ).unwrap();
            for row in params["sections"][0]["rows"].as_array().unwrap() {
                assert!(button_command(row["id"].as_str().unwrap()).is_some());
            }
        }
    }

    #[test]
    fn native_row_contains_three_quick_replies() {
        let decoded = Message::decode(native_row_probe().encode_to_vec().as_slice()).unwrap();
        assert!(decoded.buttons_message.is_none());
        let native = decoded.interactive_message.unwrap().interactive_message.unwrap();
        let interactive_message::InteractiveMessage::NativeFlowMessage(flow) = native else {
            panic!("wrong native payload");
        };
        assert_eq!(flow.buttons.len(), 3);
        for (button, id) in flow.buttons.iter().zip(["matter.test.row.native.audio", "matter.test.row.native.mp4", "matter.test.row.native.link"]) {
            assert_eq!(button.name.as_deref(), Some("quick_reply"));
            let params: serde_json::Value = serde_json::from_str(button.button_params_json.as_deref().unwrap()).unwrap();
            assert_eq!(params["id"], id);
            assert!(button_command(id).is_some());
        }
    }

    #[test]
    fn ack_families_are_disjoint() {
        assert!(valid_test_ack("row", "audio"));
        assert!(valid_test_ack("legacy", "audio"));
        assert!(valid_test_ack("ui", "a"));
        assert!(!valid_test_ack("row", "a"));
        assert!(!valid_test_ack("ui", "audio"));
        assert!(!valid_test_ack("legacy", "one"));
        assert!(button_command("matter.test.row.audio").is_none());
        assert_ne!(button_command("matter.test.row.native.audio"), button_command("matter.test.row.legacy.audio"));
    }

    #[test]
    fn legacy_row_roundtrips_and_routes_only_readonly_ids() {
        use baileys_rs::proto::message::ButtonsResponseMessage;
        let decoded = Message::decode(legacy_row_probe().encode_to_vec().as_slice()).unwrap();
        assert!(decoded.interactive_message.is_none());
        let row = decoded.buttons_message.unwrap();
        assert_eq!(row.buttons.len(), 3);
        for (button, (label, id, command)) in row.buttons.iter().zip([
            ("Audio", "matter.test.row.legacy.audio", "=/>test ack legacy audio"),
            ("MP4", "matter.test.row.legacy.mp4", "=/>test ack legacy mp4"),
            ("Enlace", "matter.test.row.legacy.link", "=/>test ack legacy link"),
        ]) {
            assert_eq!(button.button_id.as_deref(), Some(id));
            assert_eq!(button.button_text.as_ref().unwrap().display_text.as_deref(), Some(label));
            let message = Message {
                buttons_response_message: Some(ButtonsResponseMessage {
                    selected_button_id: Some(id.into()),
                    ..Default::default()
                }.into()),
                ..Default::default()
            };
            assert_eq!(selected_command(&message), Some(command));
        }
        assert!(button_command("matter.test.row.restart").is_none());
    }

    #[test]
    fn only_known_readonly_response_ids_route() {
        let message = |params: &str, name: &str| Message {
            interactive_response_message: Some(InteractiveResponseMessage {
                interactive_response_message: Some(interactive_response_message::InteractiveResponseMessage::NativeFlowResponseMessage(
                    interactive_response_message::NativeFlowResponseMessage {
                        name: Some(name.into()),
                        params_json: Some(params.into()),
                        ..Default::default()
                    }.into()
                )),
                ..Default::default()
            }.into()),
            ..Default::default()
        };
        assert_eq!(selected_command(&message(r#"{"id":"matter.read.ping"}"#, "quick_reply")), Some("=/>ping"));
        assert!(selected_command(&message(r#"{"id":"=/>restart"}"#, "quick_reply")).is_none());
        assert!(selected_command(&message(r#"{"id":"matter.read.ping","id":"matter.read.status"}"#, "quick_reply")).is_none());
        assert!(selected_command(&message(r#"{"id":"matter.read.ping"}"#, "cta_url")).is_none());
        assert_eq!(selected_command(&message(r#"{"selectedButtonId":"matter.test.row.native.audio"}"#, "quick_reply")), Some("=/>test ack row audio"));
        assert_eq!(selected_command(&message(r#"{"selectedRowId":"matter.test.one"}"#, "single_select")), Some("=/>test ack ui one"));
        assert!(selected_command(&message(r#"{"id":"matter.test.row.native.audio","selectedButtonId":"matter.test.row.native.mp4"}"#, "quick_reply")).is_none());
        for (params, expected) in [
            (r#"{"row_id":"matter.test.one"}"#, "=/>test ack ui one"),
            (r#"{"rowId":"matter.test.two"}"#, "=/>test ack ui two"),
            (r#"{"selected_id":"matter.read.menu.web"}"#, "=/>menu web"),
            (r#"{"selected_row_id":"matter.read.menu.buttons"}"#, "=/>menu buttons"),
        ] {
            let original = message(params, "single_select");
            assert_eq!(selected_command(&original), Some(expected));
            let wrapped = Message {
                ephemeral_message: Some(baileys_rs::proto::message::FutureProofMessage {
                    message: Some(original.clone().into()),
                }.into()),
                ..Default::default()
            };
            assert_eq!(selected_command(&wrapped), Some(expected));
            let incoming = baileys_rs::types::WaMessage {
                message: Some(wrapped),
                ..Default::default()
            };
            assert_eq!(crate::admission::message_text(&incoming), Some(expected));
            let edited = Message {
                edited_message: Some(baileys_rs::proto::message::FutureProofMessage {
                    message: Some(original.into()),
                }.into()),
                ..Default::default()
            };
            assert!(selected_command(&edited).is_none());
        }
        assert!(selected_command(&message(r#"{"id":"matter.test.one","row_id":"matter.test.two"}"#, "single_select")).is_none());
        assert!(selected_command(&message(r#"{"row_id":"=/>restart"}"#, "single_select")).is_none());
    }
}
