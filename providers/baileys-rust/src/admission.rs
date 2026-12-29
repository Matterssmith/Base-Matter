//! Adapter for authenticated Baileys event metadata. No network or permission grant.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use crate::control::{Config, Event, SignedFrame};
use crate::multibranch_runtime::RuntimeEvent;
use crate::ping::ping_request;
use anyhow::Result;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use baileys_rs::types::WaMessage;
use sha2::{Digest, Sha256};

// Canonicalize only device suffixes; never manufacture a PN/LID association.
pub fn canonical_user(jid: &str) -> Option<String> {
    let (account, domain) = jid.split_once('@')?;
    if !matches!(domain, "s.whatsapp.net" | "lid") {
        return None;
    }
    let user = if let Some((user, device)) = account.split_once(':') {
        if device.is_empty() || !device.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        user
    } else {
        account
    };
    if !(8..=20).contains(&user.len()) || !user.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(format!("{user}@{domain}"))
}

/// Extract only original, non-edited text.
pub fn message_text(message: &WaMessage) -> Option<&str> {
    let proto = message.message.as_ref()?;
    if proto.protocol_message.is_some() || proto.edited_message.is_some() {
        return None;
    }
    if crate::ui::response_content(proto).is_some() {
        return crate::ui::selected_command(proto);
    }
    proto.conversation.as_deref().or_else(|| {
        proto.extended_text_message.as_ref().and_then(|ext| ext.text.as_deref())
    })
}

/// The quoted participant selects the subject, never the caller or permissions.
pub fn role_reply_command(message: &WaMessage, text: &str, chat: &str) -> Option<String> {
    let words: Vec<_> = text.split_whitespace().collect();
    let (query, value) = match words.as_slice() {
        ["=/>role"] => (true, None),
        ["=/>set", "role", rank] => (false, Some(*rank)),
        _ => return None,
    };
    let Some(info) = message.message.as_ref()
        .and_then(|proto| proto.extended_text_message.as_ref())
        .and_then(|ext| ext.context_info.as_ref()) else {
        return Some(if query { "=/>role".into() } else { "=/>set role".into() });
    };
    if info.quoted_message.is_none() && info.stanza_id.is_none() && info.participant.is_none() {
        return Some(if query { "=/>role".into() } else { "=/>set role".into() });
    }
    let invalid = || Some("=/>role --invalid-quote".to_owned());
    if info.remote_jid.as_deref().is_some_and(|jid| jid != chat)
        || info.quoted_message.is_none()
        || !info.stanza_id.as_deref().is_some_and(|id| !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)) {
        return invalid();
    }
    let Some(target) = info.participant.as_deref().and_then(canonical_user) else {
        return invalid();
    };
    if query {
        Some(format!("=/>role {target}"))
    } else {
        Some(format!("=/>set role {target} {}", value?))
    }
}

/// A global rank can be reset after a member leaves. This exception only
/// selects a target for the existing Vault-authorized write; it grants no
/// authority and never allows promotion or external rank disclosure.
pub fn departed_role_reset(message: &WaMessage, raw_text: &str, chat: &str, target: &str) -> bool {
    chat.ends_with("@g.us")
        && raw_text.split_whitespace().eq(["=/>set", "role", "user"])
        && canonical_user(target).as_deref() == Some(target)
        && role_reply_command(message, raw_text, chat).as_deref()
            == Some(format!("=/>set role {target} user").as_str())
}

/// Status reads the quoted message's ID and participant without changing the actor.
pub fn status_quote(message: &WaMessage, chat: &str) -> Result<Option<(String, String)>> {
    let Some(info) = message.message.as_ref()
        .and_then(|proto| proto.extended_text_message.as_ref())
        .and_then(|ext| ext.context_info.as_ref()) else { return Ok(None); };
    if info.quoted_message.is_none() && info.stanza_id.is_none() && info.participant.is_none() {
        return Ok(None);
    }
    anyhow::ensure!(info.remote_jid.as_deref().is_none_or(|jid| jid == chat), "Foreign status quote");
    anyhow::ensure!(info.quoted_message.is_some(), "Missing quoted message");
    let id = info.stanza_id.as_deref().filter(|id| !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control))
        .ok_or_else(|| anyhow::anyhow!("Missing status quote ID"))?;
    let participant = info.participant.as_deref().and_then(canonical_user)
        .ok_or_else(|| anyhow::anyhow!("Missing status quote participant"))?;
    Ok(Some((id.to_owned(), participant)))
}

/// Explicit Eval replies use quoted code, never quoted identity or authority.
/// A command with inline code always wins; bare commands without a quote are help.
pub fn eval_reply_command(message: &WaMessage, text: &str, chat: &str) -> Result<Option<String>> {
    let words: Vec<_> = text.split_whitespace().collect();
    let engine = match words.as_slice() {
        ["=/>eval"] => "--default",
        ["=/>eval", "rust"] => "rust",
        ["=/>eval", "js" | "javascript"] => "js",
        _ => return Ok(None),
    };
    let Some(proto) = message.message.as_ref() else { return Ok(None); };
    let Some(context) = proto.extended_text_message.as_ref().and_then(|ext| ext.context_info.as_ref()) else {
        return Ok(None);
    };
    if context.quoted_message.is_none() && context.stanza_id.is_none() {
        return Ok(None);
    }
    if proto.protocol_message.is_some() || proto.edited_message.is_some()
        || context.remote_jid.as_deref().is_some_and(|remote| remote != chat)
        || !context.stanza_id.as_deref().is_some_and(|id| !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)) {
        anyhow::bail!("Cita Eval no válida en este chat");
    }
    let quoted = context.quoted_message.as_ref().ok_or_else(|| anyhow::anyhow!("Cita Eval sin código"))?;
    if quoted.protocol_message.is_some() || quoted.edited_message.is_some() || crate::ui::response_content(quoted).is_some() {
        anyhow::bail!("Eval requiere texto original, no una edición ni selección");
    }
    let content = quoted.conversation.as_deref().or_else(|| {
        quoted.extended_text_message.as_ref().and_then(|ext| ext.text.as_deref())
    }).ok_or_else(|| anyhow::anyhow!("Eval requiere un mensaje de texto con código"))?;
    let mut code = content.trim();
    // Optional WhatsApp triple-backtick monospace wrapper. The explicit engine
    // wins; only strip a recognized fence label, never infer an engine from it.
    if let Some(inner) = code.strip_prefix("\u{0060}\u{0060}\u{0060}").and_then(|s| s.strip_suffix("\u{0060}\u{0060}\u{0060}")) {
        code = inner.trim();
        if let Some((label, body)) = code.split_once('\n') {
            if matches!(label.trim(), "rust" | "rs" | "js" | "javascript") {
                code = body.trim();
            }
        }
    }
    if code.is_empty() || code.len() > 4000 || code.contains('\0') || code.starts_with("=/>") {
        anyhow::bail!("Cita Eval vacía, demasiado larga o no contiene código directo");
    }
    Ok(Some(format!("=/>eval {engine} {code}")))
}

/// Match the former whatsapp-rust help reply protocol. The quoted text
/// is metadata for help, never a command to execute.
pub fn help_from_quote(message: &WaMessage, text: &str, chat: &str) -> Option<String> {
    if !matches!(text.trim(), "=/>help" | "=/>h" | "=/>ayuda") {
        return None;
    }
    let proto = message.message.as_ref()?;
    if proto.protocol_message.is_some() { return None; }
    let context = proto.extended_text_message.as_ref()?.context_info.as_ref()?;
    if context.remote_jid.as_deref().is_some_and(|remote| remote != chat) {
        return None;
    }
    let quoted = context.quoted_message.as_ref()?;
    if quoted.protocol_message.is_some() { return None; }
    let content = quoted.conversation.as_deref().or_else(|| {
        quoted.extended_text_message.as_ref().and_then(|ext| ext.text.as_deref())
    })?;
    if content.is_empty() || content.len() > 1000 || content.contains('\0') {
        return None;
    }
    Some(format!("=/>help --quoted {}", URL_SAFE_NO_PAD.encode(content)))
}

/// Repeat only a same-chat original command. No authority is read from the quote.
pub fn execute_quote(message: &WaMessage, chat: &str) -> Result<String> {
    let proto = message.message.as_ref().ok_or_else(|| anyhow::anyhow!("Mensaje Execute inválido"))?;
    if proto.protocol_message.is_some() || proto.edited_message.is_some() { anyhow::bail!("Execute requiere un mensaje original"); }
    let ctx = proto.extended_text_message.as_ref().and_then(|ext| ext.context_info.as_ref())
        .ok_or_else(|| anyhow::anyhow!("Responde al mensaje de un comando con =/>execute"))?;
    if ctx.remote_jid.as_deref().is_some_and(|remote| remote != chat)
        || !ctx.stanza_id.as_deref().is_some_and(|id| !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)) {
        anyhow::bail!("Cita Execute no válida en este chat");
    }
    let quoted = ctx.quoted_message.as_ref().ok_or_else(|| anyhow::anyhow!("Cita Execute sin mensaje"))?;
    if quoted.protocol_message.is_some() || quoted.edited_message.is_some() || crate::ui::response_content(quoted).is_some() {
        anyhow::bail!("Execute requiere el mensaje original del comando");
    }
    let content = quoted.conversation.as_deref().or_else(|| quoted.extended_text_message.as_ref().and_then(|ext| ext.text.as_deref()))
        .ok_or_else(|| anyhow::anyhow!("Execute requiere texto de un comando"))?.trim();
    if quoted.extended_text_message.as_ref().and_then(|ext| ext.context_info.as_ref()).is_some_and(|info|
        info.quoted_message.is_some() || info.stanza_id.is_some() || !info.mentioned_jid.is_empty()) {
        anyhow::bail!("El comando depende de otra cita o mención; ejecútalo directamente");
    }
    let content = crate::command_grammar::normalize(content);
    validate_execute_command(content)?;
    Ok(content.to_owned())
}

fn validate_execute_command(code: &str) -> Result<()> {
    if code.len() > 4000 || code.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')) {
        anyhow::bail!("Comando citado inválido o demasiado largo");
    }
    let words: Vec<_> = code.split_whitespace().collect();
    if !words.first().is_some_and(|word| word.starts_with("=/>") && word.len() > 3)
        || matches!(words.as_slice(), ["=/>execute" | "=/>stop" | "=/>start" | "=/>capture", ..] | ["=/>help" | "=/>h" | "=/>ayuda", "--quoted", ..])
        || group_bot_command(code) {
        anyhow::bail!("Este comando requiere ejecución directa");
    }
    Ok(())
}

/// Recognize only exact group activation commands. The quoted text itself
/// never grants authority and can be an edited status or any other message.
pub fn group_bot_command(text: &str) -> bool {
    matches!(text.split_whitespace().collect::<Vec<_>>().as_slice(),
        ["=/>bot", "on" | "off" | "inherit" | "encender" | "apagar" | "heredar"])
}

/// None: foreign or invalid target, stay silent. Some(false): no reply.
/// Some(true): reply to the authenticated socket's PN or LID in this chat.
pub fn group_bot_reply_target(
    message: &WaMessage, chat: &str, pn: &str, lid: Option<&str>,
) -> Option<bool> {
    let proto = message.message.as_ref()?;
    let Some(info) = proto.extended_text_message.as_ref().and_then(|ext| ext.context_info.as_ref()) else {
        return Some(false);
    };
    let own = |jid: &str| canonical_user(jid).is_some_and(|id| id == pn || lid == Some(id.as_str()));
    if info.remote_jid.as_deref().is_some_and(|jid| jid != chat)
        || (!info.mentioned_jid.is_empty()
            && (info.mentioned_jid.len() != 1 || !own(&info.mentioned_jid[0])))
    {
        return None;
    }
    if info.quoted_message.is_none() && info.stanza_id.is_none() && info.participant.is_none() {
        return Some(false);
    }
    if info.quoted_message.is_some()
        && info.stanza_id.as_deref().is_some_and(|id| !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control))
        && info.participant.as_deref().is_some_and(own)
    {
        Some(true)
    } else {
        None
    }
}

/// Only a unique matching participant from fresh group metadata can attest
/// an administrator. No role is inferred from text, quotes or display names.
pub fn group_admin(sender: &str, participants: &[baileys_rs::types::GroupParticipant]) -> bool {
    if canonical_user(sender).as_deref() != Some(sender) { return false; }
    let mut matched = participants.iter().filter(|p| {
        [Some(p.id.as_str()), p.phone_number.as_deref(), p.lid.as_deref()]
            .into_iter().flatten().any(|jid| canonical_user(jid).as_deref() == Some(sender))
    });
    matches!((matched.next(), matched.next()), (Some(p), None)
        if matches!(p.admin.as_deref(), Some("admin" | "superadmin")))
}

/// Permit only a recent, original, bare status query from the SDK's offline
/// stream. The signer and controller still verify timestamp, HMAC and replay.
pub fn recent_offline_status(message: &WaMessage, now_seconds: u64) -> bool {
    if now_seconds == 0 || !message.message_timestamp.is_some_and(|ts| {
        now_seconds.abs_diff(ts) <= 120
    }) {
        return false;
    }
    let Some(proto) = message.message.as_ref() else { return false; };
    if crate::ui::response_content(proto).is_some() {
        return false;
    }
    message_text(message).is_some_and(|text| matches!(text.trim(), "=/>status" | "=/>estado"))
}

/// Caller must use identity from authenticated live socket credentials and
/// events from the decrypted receive stream, never external input.
/// Only a recent original bare Status can be admitted from offline history.
/// Other history, nontext, edited and opaque events are not commands.
pub fn admit_text(
    config: &Config,
    message: &WaMessage,
    is_offline: bool,
    session_pn: &str,
    session_lid: Option<&str>,
) -> Result<Option<SignedFrame>> {
    admit_text_with_help(config, message, is_offline, session_pn, session_lid, None)
}

/// A cached, verified outgoing response can select its help family.
/// The resulting frame remains a read-only help query with normal authorization.
pub fn admit_text_with_help(
    config: &Config,
    message: &WaMessage,
    is_offline: bool,
    session_pn: &str,
    session_lid: Option<&str>,
    response_family: Option<&str>,
) -> Result<Option<SignedFrame>> {
    admit_text_with_help_and_ui_probe(config, message, is_offline, session_pn, session_lid, response_family, false)
}

/// Only the four fixed test labels (including exact selector descriptions)
/// may be normalized, and only while the
/// caller has a live UI probe for this authenticated chat and sender.
pub fn ui_probe_text(text: &str) -> Option<&'static str> {
    match text {
        "Prueba A" => Some("=/>test ack ui a"),
        "Prueba B" => Some("=/>test ack ui b"),
        "Opción 1" | "Opción 1\nAcuse de la opción 1" | "Opción 1\r\nAcuse de la opción 1" => Some("=/>test ack ui one"),
        "Opción 2" | "Opción 2\nAcuse de la opción 2" | "Opción 2\r\nAcuse de la opción 2" => Some("=/>test ack ui two"),
        _ => None,
    }
}

pub fn admit_text_with_help_and_ui_probe(
    config: &Config,
    message: &WaMessage,
    is_offline: bool,
    session_pn: &str,
    session_lid: Option<&str>,
    response_family: Option<&str>,
    ui_probe_active: bool,
) -> Result<Option<SignedFrame>> {
    admit_effective_text(config, message, is_offline, session_pn, session_lid, response_family, ui_probe_active, None)
}

/// Use the fresh authenticated callback for every identity, scope, timestamp
/// and replay ID. Only the text is replaced, before the normal signer.
#[allow(clippy::too_many_arguments)]

/// Admit a live inbound message for the multibranch controller boundary.
/// This authenticates transport metadata only; Vault in the controller remains
/// the sole authority for global-owner privileges. Bot-originated messages are
/// never converted into Owner commands.
pub fn admit_multibranch_event(
    message: &WaMessage,
    session_pn: &str,
    session_lid: Option<&str>,
) -> Result<Option<RuntimeEvent>> {
    let Some(_pn) = canonical_user(session_pn).filter(|jid| jid.ends_with("@s.whatsapp.net")) else {
        return Ok(None);
    };
    let _lid = session_lid.and_then(canonical_user).filter(|jid| jid.ends_with("@lid"));
    if message.key.from_me.unwrap_or(false) {
        return Ok(None);
    }
    let Some(raw_chat) = message.key.remote_jid.as_deref() else {
        return Ok(None);
    };
    let is_group = raw_chat.ends_with("@g.us");
    let chat = if is_group {
        let Some(group_id) = raw_chat.strip_suffix("@g.us") else {
            return Ok(None);
        };
        if group_id.is_empty()
            || group_id.len() > 64
            || !group_id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Ok(None);
        }
        raw_chat.to_owned()
    } else if let Some(jid) = canonical_user(raw_chat) {
        jid
    } else {
        return Ok(None);
    };
    let sender = if is_group {
        let Some(jid) = message.key.participant.as_deref().and_then(canonical_user) else {
            return Ok(None);
        };
        jid
    } else {
        chat.clone()
    };
    let Some(message_id) = message.key.id.as_deref() else {
        return Ok(None);
    };
    if message_id.is_empty()
        || message_id.len() > 256
        || message_id.bytes().any(|byte| byte.is_ascii_control())
    {
        return Ok(None);
    }
    let Some(timestamp) = message.message_timestamp.and_then(|value| u64::try_from(value).ok()) else {
        return Ok(None);
    };
    let Some(received_at_unix_ms) = timestamp.checked_mul(1000) else {
        return Ok(None);
    };
    let Some(raw_text) = message_text(message) else {
        return Ok(None);
    };
    let text = crate::command_grammar::normalize(raw_text);
    if text.len() > crate::multibranch_protocol::MAX_TEXT_BYTES || text.contains('\0') {
        return Ok(None);
    }
    let mut digest = Sha256::new();
    digest.update(b"Matter-WhatsApp-Multibranch-Event-v1\0");
    digest.update(chat.as_bytes());
    digest.update([0]);
    digest.update(message_id.as_bytes());
    let event_id = format!("evt-{}", hex::encode(digest.finalize()));
    Ok(Some(RuntimeEvent {
        event_id,
        message_id: message_id.to_owned(),
        chat_jid: chat,
        sender_jid: sender,
        text: text.to_owned(),
        from_me: false,
        received_at_unix_ms,
    }))
}

pub fn admit_effective_text(
    config: &Config,
    message: &WaMessage,
    is_offline: bool,
    session_pn: &str,
    session_lid: Option<&str>,
    response_family: Option<&str>,
    ui_probe_active: bool,
    replay: Option<&str>,
) -> Result<Option<SignedFrame>> {
    if is_offline {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        if replay.is_some() || !recent_offline_status(message, now) {
            return Ok(None);
        }
    }
    let Some(pn) = canonical_user(session_pn).filter(|jid| jid.ends_with("@s.whatsapp.net")) else {
        return Ok(None);
    };
    let lid = session_lid.and_then(canonical_user).filter(|jid| jid.ends_with("@lid"));
    let Some(raw_chat) = message.key.remote_jid.as_deref() else {
        return Ok(None);
    };
    let is_group = raw_chat.ends_with("@g.us");
    let chat = if is_group {
        raw_chat.to_owned()
    } else if let Some(jid) = canonical_user(raw_chat) {
        jid
    } else {
        return Ok(None);
    };
    let Some(from_me) = message.key.from_me else {
        return Ok(None);
    };
    let sender = if is_group {
        let Some(jid) = message.key.participant.as_deref().and_then(canonical_user) else {
            return Ok(None);
        };
        jid
    } else if from_me {
        pn.clone()
    } else {
        chat.clone()
    };
    let Some(id) = message.key.id.as_deref() else {
        return Ok(None);
    };
    let Some(timestamp) = message.message_timestamp.and_then(|t| i64::try_from(t).ok()) else {
        return Ok(None);
    };
    let Some(text) = message_text(message) else {
        return Ok(None);
    };
    let text = if let Some(replay) = replay {
        if text.trim() != "=/>execute" { return Ok(None); }
        validate_execute_command(replay)?;
        replay
    } else if ui_probe_active { ui_probe_text(text).unwrap_or(text) } else { text };
    let text = crate::command_grammar::normalize(text);
    // Broadcast Ping must originate in a fresh live group command. Other
    // all commands are reserved until their socket dispatch is implemented.
    let words: Vec<_> = text.split_whitespace().collect();
    if words.first() == Some(&"=/>all") && (!is_group || replay.is_some() || ping_request(text).is_none()) {
        return Ok(None);
    }
    // Baileys only exposes family-scoped ACKs and the canonical HTML name.
    if matches!(words.as_slice(), ["=/>test", "html", "nativo"] | ["=/>test", "ack", "a" | "b" | "one" | "two" | "audio" | "mp4" | "link"]) {
        return Ok(None);
    }
    // Ping levels are local presentation choices. Sign only the existing
    // canonical read-only command; keep the original text for local rendering.
    let help = response_family.filter(|_| matches!(text.trim(), "=/>help" | "=/>h" | "=/>ayuda"))
        .map(|family| format!("=/>help --quoted {}", URL_SAFE_NO_PAD.encode(family)))
        .or_else(|| if replay.is_none() { help_from_quote(message, text, &chat) } else { None });
    // Fixed Rich probes share the existing signed read-only HTML admission.
    // Normalize BEFORE the public allowlist; retain the original event identity.
    // The socket still checks the controller's global-owner ACK before sending.
    let rich_probe = crate::rich_metadata::matter_rich_probe_mode(text).is_some();
    if rich_probe && (!is_group || replay.is_some() || is_offline) {
        return Ok(None);
    }
    let text = if matches!(text, "=/>status server" | "=/>status vault" | "=/>status device") {
        "=/>status"
    } else if text == "=/>status bot" {
        "=/>status chat"
    } else if rich_probe {
        "=/>test html"
    } else if full_menus_request(text) {
        "=/>menu buttons"
    } else if ping_request(text).is_some() {
        "=/>ping"
    } else {
        help.as_deref().unwrap_or(text)
    };
    let role = if replay.is_none() { role_reply_command(message, text, &chat) } else { None };
    let text = role.as_deref().unwrap_or(text);
    let event = Event {
        chat_jid: &chat,
        sender_jid: &sender,
        message_id: id,
        text,
        from_me,
        is_group,
        timestamp,
    };
    if from_me {
        config.signed_verified_control(&event, Some(&pn), lid.as_deref())
    } else {
        config.signed_public_readonly(&event, Some(&pn), lid.as_deref())
    }
}

/// The single full menus command shares the existing read-only authorization.
/// Keep all reserved for socket scope and preserve the menu all catalog.
pub fn full_menus_request(text: &str) -> bool {
    text.split_whitespace().eq(["=/>full", "menus"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multibranch_admission_preserves_external_sender_and_rejects_bot_origin() {
        use baileys_rs::{proto::Message, types::WaMessageKey};
        use std::time::{SystemTime, UNIX_EPOCH};
        let pn = "5215512345678@s.whatsapp.net";
        let sender = "5215587654321@s.whatsapp.net";
        let chat = "120363-123456789@g.us";
        let make = |from_me| WaMessage {
            key: WaMessageKey {
                remote_jid: Some(chat.into()),
                participant: Some(sender.into()),
                id: Some("3EB0A1B2C3D4E5F6".into()),
                from_me,
                ..Default::default()
            },
            message: Some(Message {
                conversation: Some("=/>status".into()),
                ..Default::default()
            }.into()),
            message_timestamp: Some(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()),
            ..Default::default()
        };
        let admitted = admit_multibranch_event(&make(Some(false)), pn, None).unwrap().unwrap();
        assert_eq!(admitted.chat_jid, chat);
        assert_eq!(admitted.sender_jid, sender);
        assert!(!admitted.from_me);
        assert!(admitted.event_id.starts_with("evt-"));
        let signed = crate::multibranch_protocol::SignedEvent::sign(
            crate::multibranch_protocol::EventPayload {
                protocol_version: crate::multibranch_protocol::PROTOCOL_VERSION,
                event_id: admitted.event_id,
                message_id: admitted.message_id,
                from_me: admitted.from_me,
                branch: crate::multibranch_protocol::RuntimeBranch::Alpha,
                runtime_sha: "0123456789abcdef0123456789abcdef01234567".into(),
                chat_jid: admitted.chat_jid,
                sender_jid: admitted.sender_jid,
                text: admitted.text,
                received_at_unix_ms: admitted.received_at_unix_ms,
            },
            &[7_u8; 32],
        ).unwrap();
        assert!(signed.verify(
            &[7_u8; 32],
            crate::multibranch_protocol::RuntimeBranch::Alpha,
            "0123456789abcdef0123456789abcdef01234567",
        ).is_ok());
        assert!(admit_multibranch_event(&make(Some(true)), pn, None).unwrap().is_none());
        assert!(admit_multibranch_event(&make(None), pn, None).unwrap().is_some());
    }

    #[test]
    fn offline_status_is_recent_exact_and_read_only() {
        use baileys_rs::proto::Message;
        let event = |text: &str, timestamp| WaMessage {
            message: Some(Message {
                conversation: Some(text.into()),
                ..Default::default()
            }.into()),
            message_timestamp: timestamp,
            ..Default::default()
        };
        let now = 10_000;
        assert!(recent_offline_status(&event("=/>status", Some(now)), now));
        assert!(recent_offline_status(&event("=/>estado", Some(now - 120)), now));
        assert!(!recent_offline_status(&event("=/>status", Some(now - 121)), now));
        assert!(!recent_offline_status(&event("=/>status", Some(now + 121)), now));
        assert!(!recent_offline_status(&event("=/>status", None), now));
        assert!(!recent_offline_status(&event("=/>status", Some(now)), 0));
        for text in ["=/>start", "=/>stop", "=/>stop full", "=/>eval 1", "=/>exec cargo test", "=/>update", "=/>status capture", "=/>status extra"] {
            assert!(!recent_offline_status(&event(text, Some(now)), now));
        }
    }

    #[test]
    fn rich_diagnostics_reach_signed_public_admission_without_granting_owner() {
        use baileys_rs::{proto::Message, types::WaMessageKey};
        use std::{net::{Ipv4Addr, SocketAddrV4}, time::{SystemTime, UNIX_EPOCH}};
        let pn = "5215512345678@s.whatsapp.net";
        let sender = "12345678901234@lid";
        let chat = "120363123456789@g.us";
        let config = Config {
            phone: "5215512345678".into(), owner_jid: pn.into(),
            socket_id: "test-socket".into(), actor_id: "test-owner".into(),
            session_db: std::path::PathBuf::new(),
            bridge_addr: SocketAddrV4::new(Ipv4Addr::LOCALHOST, 12345),
            bridge_key: zeroize::Zeroizing::new([1; 32]),
            runtime_registry: crate::multibranch_runtime::RuntimeRegistry::from_reader(|_| None).unwrap(),
        };
        let event = |text: &str, remote: &str| WaMessage {
            key: WaMessageKey { remote_jid: Some(remote.into()), participant: Some(sender.into()),
                id: Some("test-id".into()), from_me: Some(false), ..Default::default() },
            message: Some(Message { conversation: Some(text.into()), ..Default::default() }.into()),
            message_timestamp: Some(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()),
            ..Default::default()
        };
        for command in ["=/>test html direct", "=/>test html direct viewonce",
            "=/>test html direct viewonce initial", "=/>test html direct viewonce sdk",
            "=/>test html direct initial", "=/>test html direct sdk",
            "=/>test html direct viewonce inner", "=/>test html direct viewonce v2",
            "=/>test html inner", "=/>test html v2", "=/>test html leaf",
            "=/>test html inline", "=/>test html inline viewonce"] {
            let msg = event(command, chat);
            let frame = admit_text(&config, &msg, false, pn, None).unwrap().unwrap();
            assert_eq!(frame.text, "=/>test html");
            assert_eq!(frame.actor_id, sender);
            assert_eq!(frame.chat_jid, chat);
            assert_eq!(frame.message_id, "test-id");
            assert!(!frame.from_me);
            assert!(!frame.signature.is_empty());
            assert!(admit_text(&config, &msg, true, pn, None).unwrap().is_none());
            assert!(admit_text(&config, &event(command, sender), false, pn, None).unwrap().is_none());
            assert!(admit_effective_text(&config, &event("=/>execute", chat), false,
                pn, None, None, false, Some(command)).unwrap().is_none());
        }
        assert!(admit_text(&config, &event("=/>test html direct other", chat), false, pn, None).unwrap().is_none());
    }

    #[test]
    fn full_menus_is_exact_and_distinct_from_socket_scope() {
        assert!(full_menus_request("=/>full menus"));
        for text in ["=/>full menu", "=/>all menus", "=/>all menu", "=/>menu all", "=/>more menus", "=/>full menus extra", "=/>all ping"] {
            assert!(!full_menus_request(text));
        }
    }

    #[test]
    fn group_control_quote_is_bound_to_own_identity_and_chat() {
        use baileys_rs::proto::{Message, ContextInfo, message::ExtendedTextMessage};
        let chat = "120363123456789@g.us";
        let pn = "5215512345678@s.whatsapp.net";
        let lid = "12345678901234@lid";
        let quote = |participant: &str, remote: &str, id: &str| WaMessage {
            message: Some(Message {
                extended_text_message: Some(ExtendedTextMessage {
                    text: Some("=/>bot on".into()),
                    context_info: Some(ContextInfo {
                        participant: Some(participant.into()),
                        remote_jid: Some(remote.into()),
                        stanza_id: Some(id.into()),
                        quoted_message: Some(Message {
                            conversation: Some("Estado del grupo: BOT APAGADO".into()),
                            ..Default::default()
                        }.into()),
                        ..Default::default()
                    }.into()),
                    ..Default::default()
                }.into()),
                ..Default::default()
            }.into()),
            ..Default::default()
        };
        assert_eq!(group_bot_reply_target(&quote(pn, chat, "msg"), chat, pn, Some(lid)), Some(true));
        assert_eq!(group_bot_reply_target(&quote(lid, chat, "msg"), chat, pn, Some(lid)), Some(true));
        assert_eq!(group_bot_reply_target(&quote("12345678901@lid", chat, "msg"), chat, pn, Some(lid)), None);
        assert_eq!(group_bot_reply_target(&quote(pn, "other@g.us", "msg"), chat, pn, Some(lid)), None);
        assert_eq!(group_bot_reply_target(&quote(pn, chat, ""), chat, pn, Some(lid)), None);
        assert!(group_bot_command("=/>bot on"));
        assert!(!group_bot_command("=/>bot on extra"));
        assert!(!group_bot_command("=/>status"));
    }

    #[test]
    fn role_reply_targets_quote_without_changing_sender() {
        use baileys_rs::proto::{ContextInfo, message::ExtendedTextMessage, Message};
        let chat = "123456789012@g.us";
        let mut message = WaMessage {
            message: Some(Message {
                extended_text_message: Some(ExtendedTextMessage {
                    context_info: Some(ContextInfo {
                        participant: Some("123456789012:3@lid".into()),
                        remote_jid: Some(chat.into()),
                        stanza_id: Some("quoted".into()),
                        quoted_message: Some(Message { conversation: Some("hola".into()), ..Default::default() }.into()),
                        ..Default::default()
                    }.into()),
                    ..Default::default()
                }.into()),
                ..Default::default()
            }.into()),
            ..Default::default()
        };
        assert_eq!(status_quote(&message, chat).unwrap(), Some(("quoted".into(), "123456789012@lid".into())));
        assert!(status_quote(&message, "999999999999@g.us").is_err());
        assert_eq!(role_reply_command(&message, "=/>role", chat).as_deref(), Some("=/>role 123456789012@lid"));
        assert_eq!(role_reply_command(&message, "=/>set role admin", chat).as_deref(), Some("=/>set role 123456789012@lid admin"));
        assert_eq!(role_reply_command(&message, "=/>role", "999999999999@g.us").as_deref(), Some("=/>role --invalid-quote"));
        let target = "123456789012@lid";
        assert!(departed_role_reset(&message, "=/>set role user", chat, target));
        assert!(!departed_role_reset(&message, "=/>set role admin", chat, target));
        assert!(!departed_role_reset(&message, "=/>role", chat, target));
        assert!(!departed_role_reset(&message, "=/>set role user", "999999999999@g.us", target));
        assert!(!departed_role_reset(&message, "=/>set role user", chat, "123456789013@lid"));
        assert!(!departed_role_reset(&message, "=/>set role 123456789012@lid user", chat, target));
        message.message = None;
        assert!(!departed_role_reset(&message, "=/>set role user", chat, target));
        assert_eq!(status_quote(&message, chat).unwrap(), None);
        assert_eq!(role_reply_command(&message, "=/>set role admin", chat).as_deref(), Some("=/>set role"));
    }

    #[test]
    fn group_admin_requires_unique_matching_verified_role() {
        use baileys_rs::types::GroupParticipant;
        let sender = "12345678901234@lid";
        let mut participant = GroupParticipant {
            id: "5215512345678@s.whatsapp.net".into(), phone_number: None,
            lid: Some(sender.into()), username: None, admin: Some("admin".into()),
        };
        assert!(group_admin(sender, &[participant.clone()]));
        assert!(!group_admin(sender, &[participant.clone(), participant.clone()]));
        assert!(!group_admin("12345678909999@lid", &[participant.clone()]));
        participant.admin = None;
        assert!(!group_admin(sender, &[participant]));
    }

    #[test]
    fn eval_replies_preserve_engine_and_code_without_granting_authority() {
        use baileys_rs::proto::{Message, ContextInfo, message::ExtendedTextMessage};
        let chat = "120363123456789@g.us";
        let message = |quoted: &str, remote: &str, id: &str| WaMessage {
            message: Some(Message {
                extended_text_message: Some(ExtendedTextMessage {
                    text: Some("=/>eval".into()),
                    context_info: Some(ContextInfo {
                        remote_jid: Some(remote.into()),
                        stanza_id: Some(id.into()),
                        quoted_message: Some(Message {
                            conversation: Some(quoted.into()),
                            ..Default::default()
                        }.into()),
                        ..Default::default()
                    }.into()),
                    ..Default::default()
                }.into()),
                ..Default::default()
            }.into()),
            ..Default::default()
        };
        let original = message("let x = 2;\nx + 2", chat, "code-1");
        assert_eq!(eval_reply_command(&original, "=/>eval", chat).unwrap().as_deref(), Some("=/>eval --default let x = 2;\nx + 2"));
        assert_eq!(eval_reply_command(&original, "=/>eval rust", chat).unwrap().as_deref(), Some("=/>eval rust let x = 2;\nx + 2"));
        assert_eq!(eval_reply_command(&original, "=/>eval js", chat).unwrap().as_deref(), Some("=/>eval js let x = 2;\nx + 2"));
        assert_eq!(eval_reply_command(&original, "=/>eval javascript", chat).unwrap().as_deref(), Some("=/>eval js let x = 2;\nx + 2"));
        assert!(eval_reply_command(&original, "=/>eval js 2+2", chat).unwrap().is_none());
        assert!(eval_reply_command(&original, "=/>eval engines", chat).unwrap().is_none());
        assert!(eval_reply_command(&original, "=/>exec", chat).unwrap().is_none());
        assert!(eval_reply_command(&WaMessage::default(), "=/>eval", chat).unwrap().is_none());
        assert!(eval_reply_command(&original, "=/>eval", "other@g.us").is_err());
        assert!(eval_reply_command(&message("2+2", chat, ""), "=/>eval", chat).is_err());
        assert!(eval_reply_command(&message("=/>restart", chat, "id"), "=/>eval", chat).is_err());
        assert!(eval_reply_command(&message(&"x".repeat(4001), chat, "id"), "=/>eval", chat).is_err());
        let fenced = "\u{0060}\u{0060}\u{0060}js\nreturn 4;\n\u{0060}\u{0060}\u{0060}";
        assert_eq!(eval_reply_command(&message(fenced, chat, "id"), "=/>eval js", chat).unwrap().as_deref(), Some("=/>eval js return 4;"));
    }

    #[test]
    fn execute_quote_keeps_arguments_and_rejects_nested_or_cross_chat() {
        use baileys_rs::proto::{Message, ContextInfo, message::ExtendedTextMessage};
        let chat = "120363123456789@g.us";
        let message = |quoted: &str, remote: &str, id: &str| WaMessage {
            message: Some(Message {
                extended_text_message: Some(ExtendedTextMessage {
                    text: Some("=/>execute".into()),
                    context_info: Some(ContextInfo {
                        remote_jid: Some(remote.into()), stanza_id: Some(id.into()),
                        quoted_message: Some(Message { conversation: Some(quoted.into()), ..Default::default() }.into()),
                        ..Default::default()
                    }.into()), ..Default::default()
                }.into()), ..Default::default()
            }.into()), ..Default::default()
        };
        assert_eq!(execute_quote(&message("=/>ping 4", chat, "id"), chat).unwrap(), "=/>ping 4");
        assert_eq!(execute_quote(&message("=/>eval rust let x = 2;\nx + 2", chat, "id"), chat).unwrap(), "=/>eval rust let x = 2;\nx + 2");
        for invalid in ["=/>execute", "=/>help --quoted abc", "ordinary text", "=/>bot off"] {
            assert!(execute_quote(&message(invalid, chat, "id"), chat).is_err());
        }
        assert!(execute_quote(&message("=/>ping", "other@g.us", "id"), chat).is_err());
        assert!(execute_quote(&message("=/>ping", chat, ""), chat).is_err());
    }

    #[test]
    fn help_quote_is_readonly_bounded_and_chat_scoped() {
        use baileys_rs::proto::{Message, ContextInfo, message::ExtendedTextMessage};
        let chat = "120363123456789@g.us";
        let message = |quoted: &str, remote: &str| WaMessage {
            message: Some(Message {
                extended_text_message: Some(ExtendedTextMessage {
                    text: Some("=/>help".into()),
                    context_info: Some(ContextInfo {
                        remote_jid: Some(remote.into()),
                        quoted_message: Some(Message {
                            conversation: Some(quoted.into()),
                            ..Default::default()
                        }.into()),
                        ..Default::default()
                    }.into()),
                    ..Default::default()
                }.into()),
                ..Default::default()
            }.into()),
            ..Default::default()
        };
        let original = message("=/>set anti link add t.me", chat);
        let query = help_from_quote(&original, "=/>help", chat).unwrap();
        assert!(query.starts_with("=/>help --quoted "));
        assert_eq!(URL_SAFE_NO_PAD.decode(query.split_whitespace().last().unwrap()).unwrap(), b"=/>set anti link add t.me");
        assert!(help_from_quote(&original, "=/>restart", chat).is_none());
        assert!(help_from_quote(&original, "=/>help ping", chat).is_none());
        assert!(help_from_quote(&original, "=/>help", "other@g.us").is_none());
        assert!(help_from_quote(&message(&"x".repeat(1001), chat), "=/>help", chat).is_none());
        assert!(help_from_quote(&message("=/>ping", chat), "=/>h", chat).is_some());
    }

    #[test]
    fn ui_probe_labels_are_exact_and_read_only() {
        assert_eq!(ui_probe_text("Opción 1"), Some("=/>test ack ui one"));
        assert_eq!(ui_probe_text("Opción 2"), Some("=/>test ack ui two"));
        assert_eq!(ui_probe_text("Prueba A"), Some("=/>test ack ui a"));
        assert_eq!(ui_probe_text("Prueba B"), Some("=/>test ack ui b"));
        assert_eq!(ui_probe_text("Opción 1\nAcuse de la opción 1"), Some("=/>test ack ui one"));
        assert_eq!(ui_probe_text("Opción 2\r\nAcuse de la opción 2"), Some("=/>test ack ui two"));
        for other in ["Opción 10", " Opción 1", "=/>restart", "Audio", "MP4",
            "Opción 1\nAcuse de la opción 2", "Opción 2\n=/>restart"] {
            assert!(ui_probe_text(other).is_none());
        }
    }

    #[test]
    fn device_suffix_normalization_is_strict() {
        assert_eq!(canonical_user("123456789:2@s.whatsapp.net").as_deref(), Some("123456789@s.whatsapp.net"));
        assert_eq!(canonical_user("123456789@lid").as_deref(), Some("123456789@lid"));
        assert!(canonical_user("123456789:bad@lid").is_none());
        assert!(canonical_user("123456789@g.us").is_none());
        assert!(canonical_user("123456789@lid@other").is_none());
    }
}
