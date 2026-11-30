//! Adapter for authenticated Baileys event metadata. No network or permission grant.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use crate::control::{Config, Event, SignedFrame};
use anyhow::Result;
use baileys_rs::types::WaMessage;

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

/// Caller must use identity from authenticated live socket credentials and
/// events from the decrypted receive stream, never external input.
/// Offline/history, nontext, edited and opaque events are not commands.
pub fn admit_text(
    config: &Config,
    message: &WaMessage,
    is_offline: bool,
    session_pn: &str,
    session_lid: Option<&str>,
) -> Result<Option<SignedFrame>> {
    if is_offline {
        return Ok(None);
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
    let Some(proto) = message.message.as_ref() else {
        return Ok(None);
    };
    if proto.protocol_message.is_some() {
        return Ok(None);
    }
    let Some(text) = proto.conversation.as_deref().or_else(|| {
        proto.extended_text_message.as_ref().and_then(|ext| ext.text.as_deref())
    }) else {
        return Ok(None);
    };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_suffix_normalization_is_strict() {
        assert_eq!(canonical_user("123456789:2@s.whatsapp.net").as_deref(), Some("123456789@s.whatsapp.net"));
        assert_eq!(canonical_user("123456789@lid").as_deref(), Some("123456789@lid"));
        assert!(canonical_user("123456789:bad@lid").is_none());
        assert!(canonical_user("123456789@g.us").is_none());
        assert!(canonical_user("123456789@lid@other").is_none());
    }
}
