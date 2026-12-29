//! Central presentation schema, not Meta credentials or authorization.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{anyhow, bail, Result};
use baileys_rs::proto::{message::{FutureProofMessage, protocol_message, ProtocolMessage}, Message};
use baileys_rs::socket::{MessageRelayOptions, MessagesSocket};
use baileys_rs::types::{WaMessage, WaMessageKey};
use baileys_rs::utils::{AiRichBuilder, AnyMessageContent, MessageGenerationOptions};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use serde_json::{json, Value};
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Profile {
    schema_version: u32,
    types: Types,
    limits: Limits,
    native_flow: NativeFlow,
}

#[derive(Deserialize)]
struct Types {
    response: String,
    section: String,
    layout: String,
    inline_html: String,
    native_html: String,
}

#[derive(Deserialize)]
struct Limits {
    eval_html_bytes: usize,
    menu_html_bytes: usize,
    serialized_json_bytes: usize,
}

#[derive(Deserialize)]
struct NativeFlow {
    wrap_single_select: bool,
}

fn profile() -> &'static Profile {
    static PROFILE: OnceLock<Profile> = OnceLock::new();
    PROFILE.get_or_init(|| {
        let profile: Profile =
            serde_json::from_str(include_str!("../rich/metadata.json"))
                .expect("Bundled Rich presentation schema");
        assert_eq!(profile.schema_version, 1);
        profile
    })
}

pub fn eval_html_limit() -> usize {
    profile().limits.eval_html_bytes
}

pub fn menu_html_limit() -> usize {
    profile().limits.menu_html_bytes
}

/// Global Rich policy: wrap the fresh SDK payload once, retaining the original
/// MessageContextInfo (secrets and authenticated bot metadata) at the root.
/// The SDK's generic view_once option instead nests that metadata. Use raw
/// content with normal generation options so quotes still reach the Rich leaf.
/// Client compatibility is experimental; never apply this to text or edits.
pub fn rich_transport_message(mut message: Message) -> Message {
    if message.view_once_message.is_some() {
        return message;
    }
    let message_context_info = message.message_context_info.take();
    Message {
        message_context_info,
        view_once_message: Some(FutureProofMessage {
            message: Some(Box::new(message)),
        }.into()),
        ..Default::default()
    }
}

/// Reuse only the exact generated Rich payload and its own confirmed SDK key.
/// Match the AIRich edit envelope: BotForwarded -> Protocol MESSAGE_EDIT.
/// The initial payload is preserved exactly, including ViewOnce when enabled.
fn rich_edit_message(chat: &str, sent: &WaMessage) -> Option<Message> {
    let id = sent.key.id.as_deref()?;
    if sent.key.from_me != Some(true)
        || sent.key.remote_jid.as_deref() != Some(chat)
        || id.is_empty() || id.len() > 256 || id.chars().any(char::is_control)
    {
        return None;
    }
    let payload = sent.message.as_ref()?;
    let normalized = baileys_rs::utils::normalize_message_content(payload);
    if normalized.rich_response_message.is_none() {
        return None;
    }
    let target = WaMessageKey {
        remote_jid: Some(chat.to_owned()),
        id: Some(id.to_owned()),
        from_me: Some(true),
        ..Default::default()
    };
    Some(Message {
        bot_forwarded_message: Some(FutureProofMessage {
            message: Some(Box::new(Message {
                protocol_message: Some(ProtocolMessage {
                    key: Some(target.to_proto()),
                    r#type: Some(protocol_message::Type::MessageEdit as i32),
                    edited_message: Some(Box::new(payload.clone())),
                    ..Default::default()
                }.into()),
                ..Default::default()
            })),
        }.into()),
        ..Default::default()
    })
}

fn rich_edit_relay_options(edit: &Message) -> MessageRelayOptions {
    let mut options = MessageRelayOptions::default();
    // Bail AIRich.sendEdit calls relayMessage without an explicit edit attribute.
    // Keep the protocol edit itself; do not use the SDK's generic text edit.
    options.additional_nodes = baileys_rs::utils::extract_experimental_nodes(edit);
    options
}

/// One fresh Rich card followed by one edit of that card, never a second card.
/// Do not regenerate secrets, apply a generic edit wrapper or retry on error.
pub async fn send_rich(
    messages: &MessagesSocket,
    chat: &str,
    payload: Message,
    options: MessageGenerationOptions,
) -> Result<WaMessage> {
    send_rich_mode(messages, chat, payload, options, RichProbeMode::NORMAL).await
}

/// Fixed, owner-authorized group diagnostics only. Production retains its edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RichProbeMode {
    Direct,
    DirectInitial,
    DirectSdk,
    DirectLeaf,
    InlineReference,
    InlineReferenceViewOnce,
    ViewOnceEdit,
    ViewOnceInitial,
    ViewOnceSdk,
    ViewOnceInner,
    ViewOnceV2,
}

impl RichProbeMode {
    const NORMAL: Self = Self::ViewOnceEdit;

    fn view_once(self) -> bool { !matches!(self, Self::Direct | Self::DirectInitial | Self::DirectSdk | Self::DirectLeaf | Self::InlineReference) }
    fn initial_only(self) -> bool { !matches!(self, Self::Direct | Self::ViewOnceEdit) }
    fn sdk_json(self) -> bool { matches!(self, Self::ViewOnceSdk | Self::DirectSdk | Self::DirectLeaf) }
    fn inline_reference(self) -> bool { matches!(self, Self::InlineReference | Self::InlineReferenceViewOnce) }

    pub fn label(self) -> &'static str {
        match self {
            Self::Direct => "RICH DIRECT",
            Self::DirectInitial => "RICH DIRECT INITIAL",
            Self::DirectSdk => "RICH DIRECT SDK",
            Self::DirectLeaf => "RICH DIRECT LEAF",
            Self::InlineReference => "RICH INLINE",
            Self::InlineReferenceViewOnce => "RICH INLINE VIEWONCE",
            Self::ViewOnceEdit => "RICH VIEWONCE",
            Self::ViewOnceInitial => "RICH VIEWONCE INITIAL",
            Self::ViewOnceSdk => "RICH VIEWONCE SDK",
            Self::ViewOnceInner => "RICH VIEWONCE INNER",
            Self::ViewOnceV2 => "RICH VIEWONCE V2",
        }
    }
}

pub fn matter_rich_probe_mode(command: &str) -> Option<RichProbeMode> {
    match command.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["=/>test", "html", "direct"] => Some(RichProbeMode::Direct),
        ["=/>test", "html", "direct", "initial"] => Some(RichProbeMode::DirectInitial),
        ["=/>test", "html", "direct", "sdk"] => Some(RichProbeMode::DirectSdk),
        ["=/>test", "html", "leaf"] => Some(RichProbeMode::DirectLeaf),
        ["=/>test", "html", "inline"] => Some(RichProbeMode::InlineReference),
        ["=/>test", "html", "inline", "viewonce"] => Some(RichProbeMode::InlineReferenceViewOnce),
        ["=/>test", "html", "inner"] | ["=/>test", "html", "direct", "viewonce", "inner"] => Some(RichProbeMode::ViewOnceInner),
        ["=/>test", "html", "v2"] | ["=/>test", "html", "direct", "viewonce", "v2"] => Some(RichProbeMode::ViewOnceV2),
        ["=/>test", "html", "direct", "viewonce"] => Some(RichProbeMode::ViewOnceEdit),
        ["=/>test", "html", "direct", "viewonce", "initial"] => Some(RichProbeMode::ViewOnceInitial),
        ["=/>test", "html", "direct", "viewonce", "sdk"] => Some(RichProbeMode::ViewOnceSdk),
        _ => None,
    }
}

pub async fn send_matter_rich_probe(
    messages: &MessagesSocket, chat: &str, own_jid: &str,
    mut options: MessageGenerationOptions, mode: RichProbeMode,
) -> Result<WaMessage> {
    if !chat.ends_with("@g.us") || own_jid.is_empty() {
        bail!("Prueba Rich limitada a grupos autorizados");
    }
    let html = if mode.inline_reference() {
        options.quoted = None;
        MATTER_INLINE_DOCUMENT
    } else {
        "<style>p{color:#a855f7;font-weight:bold}</style><p>HTML Matter visible</p>"
    };
    let builder = html_builder("Matter · Rich", "Control HTML", html, None)
        .bot_jid(own_jid);
    send_rich_mode(messages, chat, builder.build_message(), options, mode).await
}

// Fixed local document: no external requests, identity claims, clipboard or data collection.
const MATTER_INLINE_DOCUMENT: &str = r#"<!DOCTYPE html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>body{font:16px system-ui;color:#f5f3ff;background:#160c28;padding:16px}main{border:1px solid #a855f7;border-radius:14px;padding:16px}button{background:#a855f7;color:white;padding:10px;border:0;border-radius:8px}</style></head><body><main><h2>Matter · HTML</h2><p id="state">HTML visible</p><button id="check" type="button">Probar interacción</button></main><script>document.getElementById('check').addEventListener('click',function(){document.getElementById('state').textContent='JavaScript activo';});</script></body></html>"#;

// Reproduce the documented inline section schema, not an unknown external
// constructor or captured credentials. Keep the SDK's authenticated root metadata.
fn apply_inline_reference(message: &mut Message) -> Result<()> {
    let rich = message.bot_forwarded_message.as_mut()
        .and_then(|w| w.message.as_mut()).and_then(|m| m.rich_response_message.as_mut())
        .ok_or_else(|| anyhow!("Prueba inline sin Rich"))?;
    let unified = rich.unified_response.as_mut().ok_or_else(|| anyhow!("Prueba inline sin JSON"))?;
    let original: Value = serde_json::from_slice(unified.data.as_deref()
        .ok_or_else(|| anyhow!("Prueba inline sin datos"))?)?;
    let id = original.get("response_id").and_then(Value::as_str)
        .filter(|s| !s.is_empty()).ok_or_else(|| anyhow!("Prueba inline sin response_id"))?;
    let html = original.pointer("/sections/0/view_model/primitive/payload").and_then(Value::as_str)
        .ok_or_else(|| anyhow!("Prueba inline sin HTML"))?;
    let section = |primitive: Value| json!({
        "__typename": "GenAIUnifiedResponseSection",
        "view_model": {"__typename": "GenAISingleLayoutViewModel", "primitive": primitive}
    });
    let payload = json!({"response_id": id, "sections": [
        section(json!({"__typename": "FOAHtmlPrimitiveDemoDONOTUSE", "trusted_sources": [], "payload": html})),
        section(json!({"__typename": "GenAIMetadataTextPrimitive", "text": "Matter · Control HTML"}))
    ]});
    // Match Go's JSON HTML escaping; do not claim byte identity with a missing capture.
    let encoded = serde_json::to_string(&payload)?
        .replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026")
        .replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
    if encoded.len() > profile().limits.serialized_json_bytes { bail!("Prueba inline excede presupuesto"); }
    unified.data = Some(encoded.into_bytes());
    rich.submessages.clear();
    rich.context_info = None;
    Ok(())
}

fn prepare_rich_payload(mut payload: Message, mode: RichProbeMode) -> Result<(Message, &'static str)> {
    let profile = if mode.inline_reference() {
        apply_inline_reference(&mut payload)?;
        "MATTER_INLINE_SECTIONS"
    } else if !mode.sdk_json() && apply_matter_rich_presentation(&mut payload)? {
        "MATTER_RICH_JSON"
    } else {
        "SDK_JSON"
    };
    let payload = match mode {
        RichProbeMode::DirectLeaf => {
            // SDK supports a bare rich_response_message (wrap_bot_forwarded(false)).
            // Preserve the generated response and root metadata, removing only the outer wrapper.
            let mut wrapper = payload.bot_forwarded_message.take()
                .ok_or_else(|| anyhow!("Prueba Rich sin BotForwarded"))?;
            let inner = wrapper.message.take()
                .ok_or_else(|| anyhow!("Prueba Rich sin contenido"))?;
            payload.rich_response_message = inner.rich_response_message;
            if payload.rich_response_message.is_none() {
                bail!("Prueba Rich sin hoja");
            }
            payload
        }
        RichProbeMode::ViewOnceInner => {
            // Keep the SDK's BotForwarded envelope and authenticated root metadata.
            // Move only its existing Rich leaf under one ViewOnce wrapper.
            let inner = payload.bot_forwarded_message.as_mut()
                .and_then(|wrapper| wrapper.message.as_mut())
                .ok_or_else(|| anyhow!("Prueba Rich sin BotForwarded"))?;
            if inner.rich_response_message.is_none() || inner.view_once_message.is_some() {
                bail!("Prueba Rich: estructura inicial no válida");
            }
            let leaf = std::mem::take(inner.as_mut());
            **inner = rich_transport_message(leaf);
            payload
        }
        RichProbeMode::ViewOnceV2 => {
            // The pinned protobuf defines viewOnceMessageV2 (field 55).
            // Keep the same payload and root metadata; change only wrapper field.
            let mut wrapped = rich_transport_message(payload);
            wrapped.view_once_message_v2 = wrapped.view_once_message.take();
            wrapped
        }
        _ if mode.view_once() => rich_transport_message(payload),
        _ => payload,
    };
    Ok((payload, profile))
}

async fn send_rich_mode(
    messages: &MessagesSocket,
    chat: &str,
    payload: Message,
    mut options: MessageGenerationOptions,
    mode: RichProbeMode,
) -> Result<WaMessage> {
    if options.edit.is_some() {
        bail!("Rich inicial no admite una edición preexistente");
    }
    options.view_once = false;
    let view_once = mode.view_once();
    let (payload, profile) = prepare_rich_payload(payload, mode)?;
    println!("MATTER_BAILEYS_RICH_TRANSPORT=INITIAL_STARTED; PROFILE={profile}; VIEW_ONCE={view_once}; INITIAL_ONLY={}; RENDER_UNVERIFIED", mode.initial_only());
    let sent = messages.send_message(
        chat, AnyMessageContent::Raw(payload), options,
    ).await.map_err(|_| {
        println!("MATTER_BAILEYS_RICH_TRANSPORT=INITIAL_REJECTED; RENDER_UNVERIFIED");
        anyhow!("SDK rechazó Rich inicial")
    })?;
    println!("MATTER_BAILEYS_RICH_TRANSPORT=INITIAL_ACCEPTED; RENDER_UNVERIFIED");
    if mode.initial_only() {
        println!("MATTER_BAILEYS_RICH_TRANSPORT=EDIT_SKIPPED_DIAGNOSTIC; RENDER_UNVERIFIED");
        return Ok(sent);
    }
    let Some(edit) = rich_edit_message(chat, &sent) else {
        println!("MATTER_BAILEYS_RICH_TRANSPORT=EDIT_TARGET_INVALID; RENDER_UNVERIFIED");
        bail!("Rich inicial aceptado; destino de edición no válido");
    };
    // Match Bail's explicit AIRich relay, not the generic SDK text edit.
    // relay_message allocates a fresh wire ID and keeps the SDK's encryption.
    println!("MATTER_BAILEYS_RICH_TRANSPORT=EDIT_RELAY_STARTED; PROFILE={profile}; VIEW_ONCE={view_once}; RENDER_UNVERIFIED");
    match messages.relay_message(
        chat, &edit, rich_edit_relay_options(&edit),
    ).await {
        Ok(_) => {
            println!("MATTER_BAILEYS_RICH_TRANSPORT=EDIT_ACCEPTED; RENDER_UNVERIFIED");
            Ok(sent)
        }
        Err(_) => {
            println!("MATTER_BAILEYS_RICH_TRANSPORT=EDIT_REJECTED; RENDER_UNVERIFIED");
            bail!("Rich inicial aceptado; SDK rechazó su edición")
        }
    }
}

pub fn wrap_single_select() -> bool {
    profile().native_flow.wrap_single_select
}

fn html_section(html: &str, url: Option<&str>) -> Value {
    let types = &profile().types;
    let mut primitive = json!({
        "__typename": if url.is_some() { &types.native_html } else { &types.inline_html },
        "trusted_sources": [],
        "payload": html
    });
    if let Some(url) = url {
        primitive["url"] = json!(url);
    }
    json!({
        "__typename": &types.section,
        "view_model": {
            "__typename": &types.layout,
            "primitive": primitive
        }
    })
}

/// Only presentation is configurable; identity stays outside this file.
/// Never inherit the SDK's default external bot identity.
pub fn html_builder(title: &str, footer: &str, html: &str, url: Option<&str>) -> AiRichBuilder {
    let builder = AiRichBuilder::new()
        .bot_jid("")
        .forwarded_context(false)
        .title(title)
        .footer(footer);
    match url {
        Some(url) => builder.add_native_html_section(html, url, Vec::new()),
        None => builder.add_html_section(html, Vec::new()),
    }
}

/// A fixed genuine text submessage, not a claim of HTML support.
pub fn html_builder_with_text_control(title: &str, footer: &str, html: &str) -> AiRichBuilder {
    html_builder(title, footer, html, None)
        .add_fallback_text("Matter: alternativa textual de la prueba AIRich.")
}

/// Accept the original local JS adapter shape and the complete SDK shape.
/// Rebuild from the extracted HTML; never forward the caller's raw section.
pub fn airich_html(section: &Value) -> Option<&str> {
    let html = section.pointer("/view_model/primitive/payload")?.as_str()?;
    if html.is_empty() || html.len() > eval_html_limit()
        || html.chars().any(|c| c.is_control() && c != '\n') {
        return None;
    }
    let canonical = html_section(html, None);
    if section == &canonical {
        return Some(html);
    }
    let mut legacy = canonical;
    legacy.as_object_mut()?.remove("__typename");
    (section == &legacy).then_some(html)
}

/// Budget the serialized presentation JSON, not the final encrypted frame.
/// The 700 KB research budget is not a proven WhatsApp server limit.
pub fn within_budget(builder: &AiRichBuilder) -> bool {
    let payload = builder.build_payload_value();
    payload["__typename"].as_str() == Some(profile().types.response.as_str())
        && serde_json::to_vec(&payload)
            .is_ok_and(|bytes| bytes.len() <= profile().limits.serialized_json_bytes)
}


// Field order follows the upstream JS presentation object. This is a
// serialization contract, not an assertion of platform verification.
#[derive(Serialize)]
struct MatterRichPayload<'a> {
    response_id: &'a str,
    sections: Vec<MatterRichSection<'a>>,
}

#[derive(Serialize)]
struct MatterRichSection<'a> {
    view_model: MatterRichLayout<'a>,
}

#[derive(Serialize)]
struct MatterRichLayout<'a> {
    #[serde(rename = "__typename")]
    kind: &'a str,
    primitive: MatterRichPrimitive<'a>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum MatterRichPrimitive<'a> {
    Html {
        #[serde(rename = "__typename")]
        kind: &'a str,
        trusted_sources: [(); 0],
        payload: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        url: Option<&'a str>,
    },
    Footer {
        text: &'a str,
        #[serde(rename = "__typename")]
        kind: &'a str,
    },
}

// Match the reference's JSON.stringify followed by UTF-16 escaping, including
// DEL and surrogate pairs. Do not escape ordinary printable ASCII twice.
fn matter_rich_ascii_json(value: &MatterRichPayload<'_>) -> Option<Vec<u8>> {
    let json = serde_json::to_string(value).ok()?;
    let mut output = String::with_capacity(json.len());
    for c in json.chars() {
        if c < '\u{7f}' {
            output.push(c);
        } else {
            let mut buf = [0u16; 2];
            for unit in c.encode_utf16(&mut buf) {
                write!(&mut output, "\\u{:04x}", unit).ok()?;
            }
        }
        if output.len() > profile().limits.serialized_json_bytes {
            return None;
        }
    }
    Some(output.into_bytes())
}

fn matter_rich_presentation_json(payload: &Value) -> Option<Vec<u8>> {
    let root = payload.as_object()?;
    if root.contains_key("embedded_screens") {
        return None;
    }
    let types = &profile().types;
    let layout = types.layout.as_str();
    let mut sections = Vec::new();
    for section in root.get("sections")?.as_array()? {
        let view = section.get("view_model")?;
        if view.get("__typename")?.as_str()? != layout {
            return None;
        }
        let primitive = view.get("primitive")?;
        let kind = primitive.get("__typename")?.as_str()?;
        if !primitive.get("trusted_sources")?.as_array()?.is_empty() {
            return None;
        }
        let html = primitive.get("payload")?.as_str()?;
        let (kind, url) = if kind == types.inline_html.as_str() {
            (types.inline_html.as_str(), None)
        } else if kind == types.native_html.as_str() {
            let url = primitive.get("url")?.as_str()?;
            if url.is_empty() {
                // Matter's default menu had a native primitive with no URL;
                // use the exact inline presentation shape observed in Rich.
                (types.inline_html.as_str(), None)
            } else {
                // Explicit native tests retain their distinct existing format.
                (types.native_html.as_str(), Some(url))
            }
        } else {
            return None;
        };
        sections.push(MatterRichSection {
            view_model: MatterRichLayout {
                kind: layout,
                primitive: MatterRichPrimitive::Html {
                    kind,
                    trusted_sources: [],
                    payload: html,
                    url,
                },
            },
        });
    }
    if let Some(footer) = root.get("footer").and_then(Value::as_str).filter(|s| !s.is_empty()) {
        sections.push(MatterRichSection {
            view_model: MatterRichLayout {
                kind: layout,
                primitive: MatterRichPrimitive::Footer {
                    text: footer,
                    kind: "GenAIMetadataTextPrimitive",
                },
            },
        });
    }
    matter_rich_ascii_json(&MatterRichPayload {
        response_id: root.get("response_id")?.as_str()?,
        sections,
    })
}

/// Experimental Rich presentation profile. The authenticated transport and
/// fresh SDK secrets remain unchanged.
pub fn matter_rich_presentation_message(builder: &AiRichBuilder) -> Option<baileys_rs::proto::Message> {
    let mut message = builder.build_message();
    apply_matter_rich_presentation(&mut message).ok()?.then_some(message)
}

/// Reuse the exact SDK-generated payload and secrets in every live HTML path.
/// Non-HTML and embedded sheets retain their distinct SDK schema.
fn apply_matter_rich_presentation(message: &mut Message) -> Result<bool> {
    let Some(rich) = message.bot_forwarded_message.as_mut()
        .and_then(|w| w.message.as_mut()).and_then(|m| m.rich_response_message.as_mut()) else {
        return Ok(false);
    };
    let Some(unified) = rich.unified_response.as_mut() else { return Ok(false); };
    let Some(data) = unified.data.as_ref() else { return Ok(false); };
    let payload: Value = serde_json::from_slice(data)?;
    let types = &profile().types;
    let html_only = !payload.get("embedded_screens").is_some()
        && payload.get("sections").and_then(Value::as_array).is_some_and(|sections| {
            !sections.is_empty() && sections.iter().all(|section| {
                section.pointer("/view_model/primitive/__typename").and_then(Value::as_str)
                    .is_some_and(|kind| kind == types.inline_html || kind == types.native_html)
            })
        });
    if !html_only { return Ok(false); }
    unified.data = Some(matter_rich_presentation_json(&payload)
        .ok_or_else(|| anyhow!("HTML Rich no cumple el esquema o presupuesto"))?);
    if let Some(meta) = message.message_context_info.as_mut().and_then(|c| c.bot_metadata.as_mut()) {
        if meta.message_disclaimer_text.as_deref().unwrap_or_default().is_empty() {
            meta.message_disclaimer_text = payload.get("title").and_then(Value::as_str).map(str::to_owned);
        }
        // Keep the response identifier already generated for this exact payload.
        // A second builder call can generate a different UUID.
        meta.bot_response_id = Some(
            payload.get("response_id").and_then(Value::as_str)
                .ok_or_else(|| anyhow!("HTML Rich sin response_id válido"))?
                .to_owned(),
        );
    }
    Ok(true)
}

/// Build one embedded sheet using the complete SDK schema and authenticated identity.
pub fn embedded_sheet_message(title: &str, tab: &str, html: &str, jid: &str) -> Option<baileys_rs::proto::Message> {
    if jid.is_empty() || title.is_empty() || title.len() > 128 || tab.is_empty()
        || tab.len() > 128 || html.is_empty() || html.len() > eval_html_limit()
        || [title, tab, html].iter().any(|v| v.chars().any(|c| c.is_control() && c != '\n')) {
        return None;
    }
    let builder = AiRichBuilder::new()
        .bot_jid(jid)
        .title(title)
        .add_fallback_text(title)
        .add_markdown_section(title)
        .add_embedded_screen_html(title, tab, html, "https://example.com", Vec::new());
    if !within_budget(&builder) { return None; }
    Some(builder.build_message())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rich_transport_wraps_sdk_payload_once_without_changing_metadata() {
        use baileys_rs::utils::{generate_wa_message_content, AnyMessageContent, MessageGenerationOptions};
        use prost::Message as _;
        let jid = "123@s.whatsapp.net";
        let html = "<p>Control</p><button onclick=\"this.textContent='OK'\">Test</button>";
        let messages = [
            html_builder("Matter", "Test", html, None).bot_jid(jid).build_message(),
            html_builder("Matter", "Test", html, Some("https://example.com")).bot_jid(jid).build_message(),
            AiRichBuilder::new().bot_jid(jid).add_markdown_section("Control Rich").build_message(),
            embedded_sheet_message("Matter", "Test", html, jid).unwrap(),
        ];
        for mut original in messages {
            let options = MessageGenerationOptions {
                user_jid: Some(jid.into()),
                ..Default::default()
            };
            assert!(!options.view_once);
            let expected_metadata = original.message_context_info.as_ref().unwrap().encode_to_vec();
            let wrapped = rich_transport_message(original.clone());
            let once = wrapped.encode_to_vec();
            assert_eq!(rich_transport_message(wrapped.clone()).encode_to_vec(), once);
            original.message_context_info = None;
            let expected = original.encode_to_vec();
            let wrapped = generate_wa_message_content(AnyMessageContent::Raw(wrapped), &options).unwrap();
            assert!(wrapped.bot_forwarded_message.is_none());
            assert!(wrapped.rich_response_message.is_none());
            let decoded = baileys_rs::proto::Message::decode(wrapped.encode_to_vec().as_slice()).unwrap();
            assert_eq!(decoded.message_context_info.as_ref().unwrap().encode_to_vec(), expected_metadata);
            let inner = decoded.view_once_message.as_ref().unwrap().message.as_ref().unwrap();
            assert!(inner.view_once_message.is_none());
            assert!(inner.message_context_info.is_none());
            assert_eq!(inner.encode_to_vec(), expected);
        }
        let plain = generate_wa_message_content(
            AnyMessageContent::Text("Control texto".into()),
            &MessageGenerationOptions::default(),
        ).unwrap();
        assert!(plain.view_once_message.is_none());
    }

    #[test]
    fn rich_edit_targets_original_card_with_exact_generated_payload() {
        use prost::Message as _;
        let chat = "120363000000000000@g.us";
        let payload = rich_transport_message(
            AiRichBuilder::new().bot_jid("123@s.whatsapp.net").add_html_section("<p>Test</p>", Vec::new()).build_message()
        );
        let mut sent = WaMessage {
            key: WaMessageKey {
                remote_jid: Some(chat.into()),
                id: Some("original-card".into()),
                from_me: Some(true),
                ..Default::default()
            },
            message: Some(payload.clone()),
            ..Default::default()
        };
        let edit = rich_edit_message(chat, &sent).unwrap();
        let relay = rich_edit_relay_options(&edit);
        assert!(!relay.additional_attributes.contains_key("edit"));
        assert!(relay.message_id.is_none());
        let decoded = Message::decode(edit.encode_to_vec().as_slice()).unwrap();
        assert!(decoded.view_once_message.is_none());
        let inner = decoded.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap();
        let protocol = inner.protocol_message.as_ref().unwrap();
        assert_eq!(protocol.r#type, Some(protocol_message::Type::MessageEdit as i32));
        let key = protocol.key.as_ref().unwrap();
        assert_eq!(key.id.as_deref(), Some("original-card"));
        assert_eq!(key.remote_jid.as_deref(), Some(chat));
        assert_eq!(key.from_me, Some(true));
        assert_eq!(protocol.edited_message.as_ref().unwrap().encode_to_vec(), payload.encode_to_vec());
        assert!(rich_edit_message("different@g.us", &sent).is_none());
        sent.key.from_me = Some(false);
        assert!(rich_edit_message(chat, &sent).is_none());
        sent.key.from_me = Some(true);
        sent.key.id = None;
        assert!(rich_edit_message(chat, &sent).is_none());
        sent.key.id = Some("original-card".into());
        sent.message = Some(Message::default());
        assert!(rich_edit_message(chat, &sent).is_none());
    }

    #[test]
    fn live_matter_rich_profile_and_viewonce_control() {
        use prost::Message as _;
        let builder = html_builder("Matter", "Pie", "<p>Control</p>", None);
        let mut payload = builder.build_message();
        assert!(apply_matter_rich_presentation(&mut payload).unwrap());
        let rich = baileys_rs::utils::normalize_message_content(&payload);
        let data = rich.rich_response_message.as_ref().unwrap().unified_response.as_ref().unwrap().data.as_ref().unwrap();
        let json: Value = serde_json::from_slice(data).unwrap();
        assert_eq!(json.as_object().unwrap().len(), 2);
        let chat = "120363000000000000@g.us";
        for view_once in [false, true] {
            let card = if view_once { rich_transport_message(payload.clone()) } else { payload.clone() };
            assert_eq!(card.view_once_message.is_some(), view_once);
            let sent = WaMessage { key: WaMessageKey { remote_jid: Some(chat.into()),
                id: Some("probe".into()), from_me: Some(true), ..Default::default() },
                message: Some(card.clone()), ..Default::default() };
            let edit = rich_edit_message(chat, &sent).unwrap();
            let protocol = edit.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap().protocol_message.as_ref().unwrap();
            assert_eq!(protocol.edited_message.as_ref().unwrap().encode_to_vec(), card.encode_to_vec());
        }
        assert_eq!(matter_rich_probe_mode("=/>test html direct"), Some(RichProbeMode::Direct));
        assert_eq!(matter_rich_probe_mode("=/>test html direct viewonce"), Some(RichProbeMode::ViewOnceEdit));
        assert_eq!(matter_rich_probe_mode("=/>test html direct viewonce initial"), Some(RichProbeMode::ViewOnceInitial));
        assert_eq!(matter_rich_probe_mode("=/>test html direct viewonce sdk"), Some(RichProbeMode::ViewOnceSdk));
        assert_eq!(matter_rich_probe_mode("=/>test html direct initial"), Some(RichProbeMode::DirectInitial));
        assert_eq!(matter_rich_probe_mode("=/>test html direct sdk"), Some(RichProbeMode::DirectSdk));
        assert_eq!(matter_rich_probe_mode("=/>test html direct viewonce inner"), Some(RichProbeMode::ViewOnceInner));
        assert_eq!(matter_rich_probe_mode("=/>test html direct viewonce v2"), Some(RichProbeMode::ViewOnceV2));
        assert_eq!(matter_rich_probe_mode("=/>test html inner"), Some(RichProbeMode::ViewOnceInner));
        assert_eq!(matter_rich_probe_mode("=/>test html v2"), Some(RichProbeMode::ViewOnceV2));
        assert_eq!(matter_rich_probe_mode("=/>test html leaf"), Some(RichProbeMode::DirectLeaf));
        assert_eq!(matter_rich_probe_mode("=/>test html direct other"), None);
    }

    #[test]
    fn rich_diagnostics_compare_wrapper_position_and_direct_baselines() {
        use prost::Message as _;
        let payload = html_builder("Matter", "Control", "<p>Control</p>", None).build_message();
        let (direct, _) = prepare_rich_payload(payload.clone(), RichProbeMode::Direct).unwrap();
        let (initial, _) = prepare_rich_payload(payload.clone(), RichProbeMode::DirectInitial).unwrap();
        let (sdk, _) = prepare_rich_payload(payload.clone(), RichProbeMode::DirectSdk).unwrap();
        let (inner, _) = prepare_rich_payload(payload.clone(), RichProbeMode::ViewOnceInner).unwrap();
        let (v2, _) = prepare_rich_payload(payload.clone(), RichProbeMode::ViewOnceV2).unwrap();
        assert_eq!(direct.encode_to_vec(), initial.encode_to_vec());
        assert_eq!(sdk.encode_to_vec(), payload.encode_to_vec());
        let (bare, profile) = prepare_rich_payload(payload.clone(), RichProbeMode::DirectLeaf).unwrap();
        assert_eq!(profile, "SDK_JSON");
        assert!(bare.bot_forwarded_message.is_none() && bare.view_once_message.is_none());
        assert_eq!(bare.rich_response_message.as_ref().unwrap().encode_to_vec(),
            baileys_rs::utils::normalize_message_content(&sdk).rich_response_message.as_ref().unwrap().encode_to_vec());
        assert_eq!(bare.message_context_info.as_ref().unwrap().encode_to_vec(), sdk.message_context_info.as_ref().unwrap().encode_to_vec());
        assert!(RichProbeMode::DirectLeaf.initial_only());
        assert!(direct.view_once_message.is_none() && sdk.view_once_message.is_none());
        let leaf = inner.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap();
        assert!(inner.view_once_message.is_none() && leaf.view_once_message.is_some());
        assert!(v2.view_once_message.is_none() && v2.view_once_message_v2.is_some());
        for card in [inner, v2] {
            assert_eq!(card.message_context_info.as_ref().unwrap().encode_to_vec(), direct.message_context_info.as_ref().unwrap().encode_to_vec());
            assert_eq!(baileys_rs::utils::normalize_message_content(&card).encode_to_vec(),
                baileys_rs::utils::normalize_message_content(&direct).encode_to_vec());
            let wire = Message::decode(card.encode_to_vec().as_slice()).unwrap();
            assert_eq!(wire.encode_to_vec(), card.encode_to_vec());
        }
        for mode in [RichProbeMode::DirectInitial, RichProbeMode::DirectSdk, RichProbeMode::ViewOnceInner, RichProbeMode::ViewOnceV2] {
            assert!(mode.initial_only());
        }
    }

    #[test]
    fn inline_reference_keeps_both_section_types_and_authenticated_metadata() {
        use prost::Message as _;
        let original = html_builder("Matter", "Control", MATTER_INLINE_DOCUMENT, None).build_message();
        let (direct, profile) = prepare_rich_payload(original.clone(), RichProbeMode::InlineReference).unwrap();
        let (wrapped, _) = prepare_rich_payload(original.clone(), RichProbeMode::InlineReferenceViewOnce).unwrap();
        assert_eq!(profile, "MATTER_INLINE_SECTIONS");
        assert_eq!(direct.message_context_info.as_ref().unwrap().encode_to_vec(), original.message_context_info.as_ref().unwrap().encode_to_vec());
        assert!(direct.view_once_message.is_none() && wrapped.view_once_message.is_some());
        let normalized = baileys_rs::utils::normalize_message_content(&direct);
        let rich = normalized.rich_response_message.as_ref().unwrap();
        let data = rich.unified_response.as_ref().unwrap().data.as_ref().unwrap();
        let v: Value = serde_json::from_slice(data).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 2);
        assert_eq!(v["sections"].as_array().unwrap().len(), 2);
        for section in v["sections"].as_array().unwrap() {
            assert_eq!(section["__typename"], "GenAIUnifiedResponseSection");
        }
        assert_eq!(v["sections"][0]["view_model"]["primitive"]["payload"], MATTER_INLINE_DOCUMENT);
        assert_eq!(v["sections"][1]["view_model"]["primitive"]["__typename"], "GenAIMetadataTextPrimitive");
        assert!(rich.submessages.is_empty() && rich.context_info.is_none());
        assert_eq!(normalized.encode_to_vec(), baileys_rs::utils::normalize_message_content(&wrapped).encode_to_vec());
        assert!(RichProbeMode::InlineReference.initial_only() && RichProbeMode::InlineReferenceViewOnce.initial_only());
        assert_eq!(matter_rich_probe_mode("=/>test html inline"), Some(RichProbeMode::InlineReference));
        assert_eq!(matter_rich_probe_mode("=/>test html inline viewonce"), Some(RichProbeMode::InlineReferenceViewOnce));
    }

    #[test]
    fn rich_diagnostics_isolate_edit_and_json_without_changing_viewonce() {
        use prost::Message as _;
        let payload = html_builder("Matter", "Control", "<p>HTML Matter visible</p>", None).build_message();
        let (normal, normal_profile) = prepare_rich_payload(payload.clone(), RichProbeMode::NORMAL).unwrap();
        let (initial, initial_profile) = prepare_rich_payload(payload.clone(), RichProbeMode::ViewOnceInitial).unwrap();
        let (sdk, sdk_profile) = prepare_rich_payload(payload.clone(), RichProbeMode::ViewOnceSdk).unwrap();
        assert_eq!(normal_profile, "MATTER_RICH_JSON");
        assert_eq!(initial_profile, normal_profile);
        assert_eq!(normal.encode_to_vec(), initial.encode_to_vec());
        assert_eq!(sdk_profile, "SDK_JSON");
        assert_eq!(sdk.encode_to_vec(), rich_transport_message(payload).encode_to_vec());
        assert!(normal.view_once_message.is_some() && initial.view_once_message.is_some() && sdk.view_once_message.is_some());
        assert!(!RichProbeMode::NORMAL.initial_only());
        assert!(RichProbeMode::ViewOnceInitial.initial_only() && RichProbeMode::ViewOnceSdk.initial_only());
        assert!(!RichProbeMode::Direct.initial_only());
    }

    #[test]
    fn matter_rich_presentation_exact_json_order_and_utf16_escape() {
        let expected = r#"{"response_id":"fixture","sections":[{"view_model":{"__typename":"GenAISingleLayoutViewModel","primitive":{"__typename":"FOAHtmlPrimitiveDemoDONOTUSE","trusted_sources":[],"payload":"<p>M\u00e9xico \ud83c\udf38</p>"}}},{"view_model":{"__typename":"GenAISingleLayoutViewModel","primitive":{"text":"Pie \u007f","__typename":"GenAIMetadataTextPrimitive"}}}]}"#;
        for url in [None, Some("")] {
            let builder = html_builder("Matter", "Pie \u{7f}", "<p>México 🌸</p>", url);
            let payload = builder.build_payload_value_with_id("fixture");
            let encoded = matter_rich_presentation_json(&payload).unwrap();
            assert_eq!(encoded, expected.as_bytes());
            let decoded: Value = serde_json::from_slice(&encoded).unwrap();
            assert_eq!(decoded["sections"][0]["view_model"]["primitive"]["payload"], "<p>México 🌸</p>");
        }
        let native = html_builder("Matter", "", "<p>Control</p>", Some("https://example.com"));
        let decoded: Value = serde_json::from_slice(&matter_rich_presentation_json(&native.build_payload_value()).unwrap()).unwrap();
        assert_eq!(decoded["sections"][0]["view_model"]["primitive"]["url"], "https://example.com");
    }

    #[test]
    fn matter_rich_text_control_preserves_fallback_and_html() {
        let builder = html_builder_with_text_control("Matter", "Control", "<p>Hola</p>");
        let message = matter_rich_presentation_message(&builder).unwrap();
        let rich = message.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap().rich_response_message.as_ref().unwrap();
        assert_eq!(rich.submessages.len(), 1);
        assert_eq!(rich.submessages[0].message_text.as_deref(), Some("Matter: alternativa textual de la prueba AIRich."));
        let payload: Value = serde_json::from_slice(rich.unified_response.as_ref().unwrap().data.as_ref().unwrap()).unwrap();
        assert_eq!(payload["sections"][0]["view_model"]["primitive"]["payload"], "<p>Hola</p>");
    }

    #[test]
    fn sdk_html_has_readable_fallback_without_forged_forwarding() {
        for url in [None, Some("https://example.com")] {
            let builder = html_builder("Matter", "Test", "<p>Visible Matter</p>", url);
            assert!(builder.to_plain_text().contains("Visible Matter"));
            let message = builder.build_message();
            let rich = message.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap().rich_response_message.as_ref().unwrap();
            assert!(rich.submessages.iter().any(|sub| sub.message_text.as_deref().is_some_and(|s| s.contains("Visible Matter"))));
            assert!(rich.context_info.as_ref().is_none_or(|ctx| ctx.is_forwarded != Some(true)));
            assert!(message.message_context_info.as_ref().unwrap().bot_metadata.as_ref().unwrap().invoker_jid.is_none());
        }
    }

    #[test]
    fn matter_rich_presentation_matches_observed_inline_shape() {
        let builder = html_builder("Matter title", "Matter footer", "<p>Control</p>", None);
        let message = matter_rich_presentation_message(&builder).unwrap();
        let context = message.message_context_info.as_ref().unwrap();
        assert_eq!(context.device_list_metadata_version, Some(2));
        let meta = context.bot_metadata.as_ref().unwrap();
        assert_eq!(meta.message_disclaimer_text.as_deref(), Some("Matter title"));
        assert!(meta.invoker_jid.is_none());
        let rich = message.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap().rich_response_message.as_ref().unwrap();
        let payload: Value = serde_json::from_slice(rich.unified_response.as_ref().unwrap().data.as_ref().unwrap()).unwrap();
        assert_eq!(payload.as_object().unwrap().len(), 2);
        assert_eq!(payload["sections"][0], json!({"view_model": {
            "__typename": "GenAISingleLayoutViewModel",
            "primitive": {"__typename": "FOAHtmlPrimitiveDemoDONOTUSE", "trusted_sources": [], "payload": "<p>Control</p>"}
        }}));
        assert_eq!(payload["sections"][1]["view_model"]["primitive"]["__typename"], "GenAIMetadataTextPrimitive");
        assert_eq!(meta.bot_response_id.as_deref(), payload["response_id"].as_str());
    }

    // Offline protobuf roundtrip. This proves serialization, not client rendering.
    #[test]
    fn html_profiles_preserve_payload_and_response_id_after_wire_roundtrip() {
        use prost::Message as _;
        let html = "<style>body{height:120px;color:#fff}</style><p>México 🌸</p>";
        let inline = html_builder("Matter", "Test", html, None);
        let native = html_builder("Matter", "Test", html, Some("https://example.com"));
        let messages = [
            (matter_rich_presentation_message(&inline).unwrap(), false),
            (matter_rich_presentation_message(&native).unwrap(), false),
            (embedded_sheet_message("Matter", "Test", html, "123@s.whatsapp.net").unwrap(), true),
        ];
        for (message, sheet) in messages {
            let decoded = baileys_rs::proto::Message::decode(message.encode_to_vec().as_slice()).unwrap();
            let rich = decoded.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap().rich_response_message.as_ref().unwrap();
            let data = rich.unified_response.as_ref().unwrap().data.as_ref().unwrap();
            let payload: Value = serde_json::from_slice(data).unwrap();
            let meta = decoded.message_context_info.as_ref().unwrap().bot_metadata.as_ref().unwrap();
            assert_eq!(meta.bot_response_id.as_deref(), payload["response_id"].as_str());
            let primitive = if sheet {
                &payload["embedded_screens"][0]["content"][0]["tabs"][0]["sections"][0]["view_model"]["primitive"]
            } else {
                &payload["sections"][0]["view_model"]["primitive"]
            };
            assert_eq!(primitive["payload"].as_str(), Some(html));
            assert_eq!(primitive["trusted_sources"], json!([]));
        }
    }

    #[test]
    fn embedded_sheet_control_is_bounded() {
        let config: Value =
            serde_json::from_str(include_str!("../rich/metadata.json")).unwrap();
        let revision = config["sdk_revision"].as_str().unwrap();
        assert!(include_str!("../Cargo.toml").contains(revision));
        assert_eq!(config["research"]["sheet"], "eval_experimental");
        let html = include_str!("../rich/assets/demo.html");
        assert!(html.len() <= eval_html_limit());
        let builder = AiRichBuilder::new()
            .bot_jid("")
            .add_markdown_section("Matter: control offline")
            .add_embedded_screen_html("Demo", "Control", html, "", Vec::new());
        let payload = builder.build_payload_value();
        assert_eq!(
            payload["sections"][0]["view_model"]["primitive"]["__typename"],
            config["types"]["markdown"]
        );
        assert_eq!(
            payload["embedded_screens"][0]["content"][0]["__typename"],
            config["types"]["sheet"]
        );
        assert_eq!(
            payload["embedded_screens"][0]["content"][0]["tabs"][0]["sections"][0]
                ["view_model"]["primitive"]["payload"],
            html
        );
        assert!(within_budget(&builder));
    }

    #[test]
    fn embedded_sheet_wire_payload_preserves_schema() {
        let message = embedded_sheet_message("Matter", "Test", "<p>Hola</p>", "123@s.whatsapp.net").unwrap();
        let rich = message.bot_forwarded_message.as_ref().unwrap().message.as_ref().unwrap().rich_response_message.as_ref().unwrap();
        let value: Value = serde_json::from_slice(rich.unified_response.as_ref().unwrap().data.as_ref().unwrap()).unwrap();
        assert_eq!(value["__typename"], "GenAIUnifiedResponse");
        assert_eq!(value["title"], "Matter");
        assert_eq!(value["sections"][0]["view_model"]["primitive"]["__typename"], "GenAIMarkdownTextUXPrimitive");
        let sheet = &value["embedded_screens"][0]["content"][0];
        assert_eq!(sheet["__typename"], "FOAIDNixelButtonSheets");
        let primitive = &sheet["tabs"][0]["sections"][0]["view_model"]["primitive"];
        assert_eq!(primitive["__typename"], "GenAIaeacdsnwHtmlPrimitive");
        assert_eq!(primitive["payload"], "<p>Hola</p>");
        assert_eq!(primitive["trusted_sources"], json!([]));
        assert_eq!(primitive["url"], "https://example.com");
        let meta = message.message_context_info.as_ref().unwrap().bot_metadata.as_ref().unwrap();
        assert_eq!(meta.bot_response_id.as_deref(), value["response_id"].as_str());
        assert!(embedded_sheet_message("Matter", "Test", "x", "").is_none());
        assert!(embedded_sheet_message("Matter", "Test", &"x".repeat(eval_html_limit()+1), "123@s.whatsapp.net").is_none());
    }

    #[test]
    fn sections_match_pinned_sdk_and_legacy_adapter_normalizes() {
        let html = "<p>Control</p>";
        for url in [None, Some("")] {
            let ours = html_builder("Test", "Matter", html, url).build_payload_value();
            let sdk = match url {
                None => AiRichBuilder::new().add_html_section(html, Vec::new()),
                Some(url) => AiRichBuilder::new().add_native_html_section(html, url, Vec::new()),
            }.build_payload_value();
            assert_eq!(ours["sections"], sdk["sections"]);
        }
        let canonical = html_section(html, None);
        assert_eq!(airich_html(&canonical), Some(html));
        let mut legacy = canonical.clone();
        legacy.as_object_mut().unwrap().remove("__typename");
        assert_eq!(airich_html(&legacy), Some(html));
        let mut invalid = canonical;
        invalid["view_model"]["primitive"]["trusted_sources"] = json!(["external"]);
        assert!(airich_html(&invalid).is_none());
        assert!(within_budget(&html_builder("Test", "Matter", html, None)));
        assert!(!within_budget(&html_builder("Test", "Matter", &"x".repeat(700001), None)));
    }
}
