//! Versioned, authenticated envelopes for the offline multibranch IPC boundary.
//! This module does not open sockets, start runtimes, access Vault, or send WhatsApp.

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::fmt;

type HmacSha256 = Hmac<Sha256>;

pub const PROTOCOL_VERSION: u16 = 1;
pub const MAX_ENVELOPE_BYTES: usize = 16 * 1024;
pub const MAX_TEXT_BYTES: usize = 8 * 1024;
pub const MAX_REPLY_BYTES: usize = 8 * 1024;
pub const MIN_KEY_BYTES: usize = 32;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeBranch {
    Stable,
    Beta,
    Alpha,
}

impl RuntimeBranch {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
            Self::Alpha => "alpha",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct EventPayload {
    pub protocol_version: u16,
    pub event_id: String,
    /// Original WhatsApp message ID used by the controller replay store.
    pub message_id: String,
    /// Authenticated callback direction; never inferred from the sender JID.
    pub from_me: bool,
    pub branch: RuntimeBranch,
    pub runtime_sha: String,
    pub chat_jid: String,
    pub sender_jid: String,
    pub text: String,
    pub received_at_unix_ms: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct SignedEvent {
    pub payload: EventPayload,
    pub signature_hex: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyStatus {
    Success,
    Ignored,
    Duplicate,
    Failure,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct ReplyPayload {
    pub protocol_version: u16,
    pub event_id: String,
    pub branch: RuntimeBranch,
    pub runtime_sha: String,
    pub status: ReplyStatus,
    pub response_text: Option<String>,
    pub error_code: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct SignedReply {
    pub payload: ReplyPayload,
    pub signature_hex: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProtocolError(pub &'static str);

impl fmt::Display for ProtocolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for ProtocolError {}

fn validate_key(key: &[u8]) -> Result<(), ProtocolError> {
    if key.len() < MIN_KEY_BYTES {
        return Err(ProtocolError("hmac_key_too_short"));
    }
    Ok(())
}

fn valid_token(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:".contains(&byte))
}

fn valid_sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn valid_jid(value: &str, allow_group: bool) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && local.len() <= 64
        && local.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || (allow_group && domain == "g.us" && byte == b'-')
        })
        && (domain == "s.whatsapp.net" || domain == "lid" || (allow_group && domain == "g.us"))
}

impl EventPayload {
    pub fn validate_for(
        &self,
        expected_branch: RuntimeBranch,
        expected_runtime_sha: &str,
    ) -> Result<(), ProtocolError> {
        if self.protocol_version != PROTOCOL_VERSION {
            return Err(ProtocolError("unsupported_protocol_version"));
        }
        if self.branch != expected_branch {
            return Err(ProtocolError("wrong_runtime_branch"));
        }
        if !valid_sha(&self.runtime_sha)
            || !valid_sha(expected_runtime_sha)
            || !self.runtime_sha.eq_ignore_ascii_case(expected_runtime_sha)
        {
            return Err(ProtocolError("runtime_sha_mismatch"));
        }
        if !valid_token(&self.event_id, 128) {
            return Err(ProtocolError("invalid_event_id"));
        }
        if !valid_token(&self.message_id, 256) {
            return Err(ProtocolError("invalid_message_id"));
        }
        if !valid_jid(&self.chat_jid, true) || !valid_jid(&self.sender_jid, false) {
            return Err(ProtocolError("invalid_jid"));
        }
        if self.text.len() > MAX_TEXT_BYTES || self.text.contains('\0') {
            return Err(ProtocolError("invalid_event_text"));
        }
        if self.received_at_unix_ms == 0 {
            return Err(ProtocolError("invalid_received_timestamp"));
        }
        Ok(())
    }
}

impl SignedEvent {
    pub fn sign(payload: EventPayload, key: &[u8]) -> Result<Self, ProtocolError> {
        validate_key(key)?;
        payload.validate_for(payload.branch, &payload.runtime_sha)?;
        let signature_hex = sign_value(&payload, key)?;
        let envelope = Self {
            payload,
            signature_hex,
        };
        check_size(&envelope)?;
        Ok(envelope)
    }

    pub fn verify(
        &self,
        key: &[u8],
        expected_branch: RuntimeBranch,
        expected_runtime_sha: &str,
    ) -> Result<(), ProtocolError> {
        validate_key(key)?;
        check_size(self)?;
        self.payload
            .validate_for(expected_branch, expected_runtime_sha)?;
        verify_value(&self.payload, &self.signature_hex, key)
    }
}

impl ReplyPayload {
    pub fn validate_for(
        &self,
        expected_event_id: &str,
        expected_branch: RuntimeBranch,
        expected_runtime_sha: &str,
    ) -> Result<(), ProtocolError> {
        if self.protocol_version != PROTOCOL_VERSION {
            return Err(ProtocolError("unsupported_protocol_version"));
        }
        if !valid_token(&self.event_id, 128) || self.event_id != expected_event_id {
            return Err(ProtocolError("reply_event_mismatch"));
        }
        if self.branch != expected_branch {
            return Err(ProtocolError("reply_branch_mismatch"));
        }
        if !valid_sha(&self.runtime_sha)
            || !valid_sha(expected_runtime_sha)
            || !self.runtime_sha.eq_ignore_ascii_case(expected_runtime_sha)
        {
            return Err(ProtocolError("reply_runtime_sha_mismatch"));
        }
        match self.status {
            ReplyStatus::Success => {
                if self
                    .response_text
                    .as_ref()
                    .is_none_or(|text| text.len() > MAX_REPLY_BYTES || text.contains('\0'))
                    || self.error_code.is_some()
                {
                    return Err(ProtocolError("invalid_success_reply"));
                }
            }
            ReplyStatus::Ignored | ReplyStatus::Duplicate => {
                if self.response_text.is_some() || self.error_code.is_some() {
                    return Err(ProtocolError("invalid_empty_reply_status"));
                }
            }
            ReplyStatus::Failure => {
                if self.response_text.is_some()
                    || self
                        .error_code
                        .as_ref()
                        .is_none_or(|code| !valid_token(code, 64))
                {
                    return Err(ProtocolError("invalid_failure_reply"));
                }
            }
        }
        Ok(())
    }
}

impl SignedReply {
    pub fn sign(payload: ReplyPayload, key: &[u8]) -> Result<Self, ProtocolError> {
        validate_key(key)?;
        payload.validate_for(&payload.event_id, payload.branch, &payload.runtime_sha)?;
        let signature_hex = sign_value(&payload, key)?;
        let envelope = Self {
            payload,
            signature_hex,
        };
        check_size(&envelope)?;
        Ok(envelope)
    }

    pub fn verify(
        &self,
        key: &[u8],
        expected_event_id: &str,
        expected_branch: RuntimeBranch,
        expected_runtime_sha: &str,
    ) -> Result<(), ProtocolError> {
        validate_key(key)?;
        check_size(self)?;
        self.payload
            .validate_for(expected_event_id, expected_branch, expected_runtime_sha)?;
        verify_value(&self.payload, &self.signature_hex, key)
    }
}

fn sign_value<T: Serialize>(value: &T, key: &[u8]) -> Result<String, ProtocolError> {
    let bytes = serde_json::to_vec(value).map_err(|_| ProtocolError("serialization_failed"))?;
    if bytes.len() >= MAX_ENVELOPE_BYTES {
        return Err(ProtocolError("envelope_too_large"));
    }
    let mut mac = HmacSha256::new_from_slice(key).map_err(|_| ProtocolError("invalid_hmac_key"))?;
    mac.update(&bytes);
    Ok(hex::encode(mac.finalize().into_bytes()))
}

fn verify_value<T: Serialize>(
    value: &T,
    signature_hex: &str,
    key: &[u8],
) -> Result<(), ProtocolError> {
    let signature =
        hex::decode(signature_hex).map_err(|_| ProtocolError("invalid_signature_encoding"))?;
    let bytes = serde_json::to_vec(value).map_err(|_| ProtocolError("serialization_failed"))?;
    if bytes.len() >= MAX_ENVELOPE_BYTES {
        return Err(ProtocolError("envelope_too_large"));
    }
    let mut mac = HmacSha256::new_from_slice(key).map_err(|_| ProtocolError("invalid_hmac_key"))?;
    mac.update(&bytes);
    mac.verify_slice(&signature)
        .map_err(|_| ProtocolError("signature_verification_failed"))
}

fn check_size<T: Serialize>(value: &T) -> Result<(), ProtocolError> {
    let bytes = serde_json::to_vec(value).map_err(|_| ProtocolError("serialization_failed"))?;
    if bytes.len() >= MAX_ENVELOPE_BYTES {
        return Err(ProtocolError("envelope_too_large"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &[u8] = b"matter-multibranch-test-key-32-bytes-minimum";
    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    fn event() -> EventPayload {
        EventPayload {
            protocol_version: PROTOCOL_VERSION,
            event_id: "evt-20261227-001".into(),
            message_id: "3EB0A1B2C3D4E5F6".into(),
            from_me: false,
            branch: RuntimeBranch::Beta,
            runtime_sha: SHA.into(),
            chat_jid: "120363000000000000@g.us".into(),
            sender_jid: "5215512345678@s.whatsapp.net".into(),
            text: "status".into(),
            received_at_unix_ms: 1_798_430_400_000,
        }
    }

    fn reply() -> ReplyPayload {
        ReplyPayload {
            protocol_version: PROTOCOL_VERSION,
            event_id: "evt-20261227-001".into(),
            branch: RuntimeBranch::Beta,
            runtime_sha: SHA.into(),
            status: ReplyStatus::Success,
            response_text: Some("〔B〕OK".into()),
            error_code: None,
        }
    }

    #[test]
    fn signed_event_roundtrips_and_checks_runtime_identity() {
        let envelope = SignedEvent::sign(event(), KEY).unwrap();
        assert!(envelope.verify(KEY, RuntimeBranch::Beta, SHA).is_ok());
        assert_eq!(
            envelope.verify(KEY, RuntimeBranch::Alpha, SHA),
            Err(ProtocolError("wrong_runtime_branch"))
        );
        assert_eq!(
            envelope.verify(KEY, RuntimeBranch::Beta, &"f".repeat(40)),
            Err(ProtocolError("runtime_sha_mismatch"))
        );
    }

    #[test]
    fn event_payload_tampering_invalidates_hmac() {
        let mut envelope = SignedEvent::sign(event(), KEY).unwrap();
        envelope.payload.text = "altered command".into();
        assert_eq!(
            envelope.verify(KEY, RuntimeBranch::Beta, SHA),
            Err(ProtocolError("signature_verification_failed"))
        );
    }

    #[test]
    fn wrong_or_short_hmac_key_is_rejected() {
        let envelope = SignedEvent::sign(event(), KEY).unwrap();
        assert_eq!(
            envelope.verify(b"short", RuntimeBranch::Beta, SHA),
            Err(ProtocolError("hmac_key_too_short"))
        );
        assert!(SignedEvent::sign(event(), b"short").is_err());
    }

    #[test]
    fn malformed_signature_encoding_is_rejected() {
        let mut envelope = SignedEvent::sign(event(), KEY).unwrap();
        envelope.signature_hex = "not-hex".into();
        assert_eq!(
            envelope.verify(KEY, RuntimeBranch::Beta, SHA),
            Err(ProtocolError("invalid_signature_encoding"))
        );
    }

    #[test]
    fn event_rejects_invalid_jids_and_event_ids() {
        let mut payload = event();
        payload.sender_jid = "attacker@example.com".into();
        assert_eq!(
            payload.validate_for(RuntimeBranch::Beta, SHA),
            Err(ProtocolError("invalid_jid"))
        );
        let mut payload = event();
        payload.event_id = "bad event id".into();
        assert_eq!(
            payload.validate_for(RuntimeBranch::Beta, SHA),
            Err(ProtocolError("invalid_event_id"))
        );
    }

    #[test]
    fn event_rejects_unsupported_versions_empty_timestamps_and_oversized_text() {
        let mut payload = event();
        payload.protocol_version = 99;
        assert_eq!(
            payload.validate_for(RuntimeBranch::Beta, SHA),
            Err(ProtocolError("unsupported_protocol_version"))
        );
        let mut payload = event();
        payload.received_at_unix_ms = 0;
        assert_eq!(
            payload.validate_for(RuntimeBranch::Beta, SHA),
            Err(ProtocolError("invalid_received_timestamp"))
        );
        let mut payload = event();
        payload.text = "x".repeat(MAX_TEXT_BYTES + 1);
        assert_eq!(
            payload.validate_for(RuntimeBranch::Beta, SHA),
            Err(ProtocolError("invalid_event_text"))
        );
    }

    #[test]
    fn signed_reply_is_bound_to_event_branch_and_runtime_sha() {
        let envelope = SignedReply::sign(reply(), KEY).unwrap();
        assert!(envelope
            .verify(KEY, "evt-20261227-001", RuntimeBranch::Beta, SHA)
            .is_ok());
        assert_eq!(
            envelope.verify(KEY, "evt-other", RuntimeBranch::Beta, SHA),
            Err(ProtocolError("reply_event_mismatch"))
        );
        assert_eq!(
            envelope.verify(KEY, "evt-20261227-001", RuntimeBranch::Alpha, SHA),
            Err(ProtocolError("reply_branch_mismatch"))
        );
        assert_eq!(
            envelope.verify(
                KEY,
                "evt-20261227-001",
                RuntimeBranch::Beta,
                &"f".repeat(40)
            ),
            Err(ProtocolError("reply_runtime_sha_mismatch"))
        );
    }

    #[test]
    fn reply_payload_tampering_invalidates_hmac() {
        let mut envelope = SignedReply::sign(reply(), KEY).unwrap();
        envelope.payload.response_text = Some("forged".into());
        assert_eq!(
            envelope.verify(KEY, "evt-20261227-001", RuntimeBranch::Beta, SHA),
            Err(ProtocolError("signature_verification_failed"))
        );
    }

    #[test]
    fn reply_status_fields_are_mutually_exclusive() {
        let mut payload = reply();
        payload.error_code = Some("unexpected".into());
        assert_eq!(
            payload.validate_for("evt-20261227-001", RuntimeBranch::Beta, SHA),
            Err(ProtocolError("invalid_success_reply"))
        );
        let mut payload = reply();
        payload.status = ReplyStatus::Failure;
        payload.response_text = None;
        payload.error_code = Some("runtime_unavailable".into());
        assert!(payload
            .validate_for("evt-20261227-001", RuntimeBranch::Beta, SHA)
            .is_ok());
    }

    #[test]
    fn group_and_private_chat_jids_are_accepted_but_untrusted_domains_are_not() {
        let mut payload = event();
        payload.chat_jid = "5215512345678@s.whatsapp.net".into();
        assert!(payload.validate_for(RuntimeBranch::Beta, SHA).is_ok());
        payload.chat_jid = "120363-000000000000@g.us".into();
        payload.sender_jid = "123456789@lid".into();
        assert!(payload.validate_for(RuntimeBranch::Beta, SHA).is_ok());
        payload.sender_jid = "123456789@evil.test".into();
        assert_eq!(
            payload.validate_for(RuntimeBranch::Beta, SHA),
            Err(ProtocolError("invalid_jid"))
        );
    }
}
