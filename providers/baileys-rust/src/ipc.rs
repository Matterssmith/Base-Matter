//! Local IPC transport, same deadlines and bounds as the existing provider.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use crate::control::{parse_control_ack_with_ping_level, ControlAck, SignedFrame};
use anyhow::{bail, Result};
use std::time::Duration;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};



use crate::multibranch_protocol::{ReplyPayload, RuntimeBranch, SignedEvent, SignedReply, MAX_ENVELOPE_BYTES};

/// Deliver one authenticated event to one isolated runtime and verify its correlated reply.
/// The caller owns branch selection, durable deduplication and response sending.
pub async fn deliver_runtime(
    address: std::net::SocketAddrV4,
    event: &SignedEvent,
    runtime_key: &[u8],
    expected_branch: RuntimeBranch,
    expected_runtime_sha: &str,
) -> Result<ReplyPayload> {
    event.verify(runtime_key, expected_branch, expected_runtime_sha)?;
    let body = serde_json::to_vec(event)?;
    if body.len() >= MAX_ENVELOPE_BYTES {
        bail!("Runtime event exceeds limit");
    }
    let transport = async {
        let mut stream = TcpStream::connect(address).await?;
        stream.set_nodelay(true)?;
        stream.write_all(&body).await?;
        stream.shutdown().await?;
        let mut response = Vec::new();
        stream
            .take((MAX_ENVELOPE_BYTES + 1) as u64)
            .read_to_end(&mut response)
            .await?;
        if response.len() > MAX_ENVELOPE_BYTES {
            bail!("Runtime reply exceeds limit");
        }
        let reply: SignedReply = serde_json::from_slice(&response)?;
        reply.verify(runtime_key, &event.payload.event_id, expected_branch, expected_runtime_sha)?;
        Ok(reply.payload)
    };
    timeout(Duration::from_secs(12), transport).await?
}

#[cfg(test)]
mod multibranch_transport_tests {
    use super::*;
    use crate::multibranch_protocol::{EventPayload, ReplyStatus, PROTOCOL_VERSION};
    use std::net::{Ipv4Addr, SocketAddr};
    use tokio::net::TcpListener;

    const KEY: &[u8] = b"matter-runtime-transport-test-key-32-bytes";
    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    fn signed_event() -> SignedEvent {
        SignedEvent::sign(EventPayload {
            protocol_version: PROTOCOL_VERSION,
            event_id: "transport-event-1".into(),
            message_id: "3EB0A1B2C3D4E5F6".into(),
            from_me: false,
            branch: RuntimeBranch::Alpha,
            runtime_sha: SHA.into(),
            chat_jid: "5215512345678@s.whatsapp.net".into(),
            sender_jid: "5215512345678@s.whatsapp.net".into(),
            text: "status".into(),
            received_at_unix_ms: 1_798_430_400_000,
        }, KEY).unwrap()
    }

    async fn listener() -> (TcpListener, std::net::SocketAddrV4) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let address = match listener.local_addr().unwrap() {
            SocketAddr::V4(value) => value,
            SocketAddr::V6(_) => unreachable!(),
        };
        (listener, address)
    }

    #[tokio::test]
    async fn runtime_transport_verifies_and_returns_correlated_reply() {
        let (listener, address) = listener().await;
        let key = KEY.to_vec();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut bytes = Vec::new();
            stream.read_to_end(&mut bytes).await.unwrap();
            let event: SignedEvent = serde_json::from_slice(&bytes).unwrap();
            event.verify(&key, RuntimeBranch::Alpha, SHA).unwrap();
            let reply = SignedReply::sign(ReplyPayload {
                protocol_version: PROTOCOL_VERSION,
                event_id: event.payload.event_id,
                branch: RuntimeBranch::Alpha,
                runtime_sha: SHA.into(),
                status: ReplyStatus::Success,
                response_text: Some("alpha ok".into()),
                error_code: None,
            }, &key).unwrap();
            stream.write_all(&serde_json::to_vec(&reply).unwrap()).await.unwrap();
        });
        let result = deliver_runtime(address, &signed_event(), KEY, RuntimeBranch::Alpha, SHA).await.unwrap();
        server.await.unwrap();
        assert_eq!(result.response_text.as_deref(), Some("alpha ok"));
    }

    #[tokio::test]
    async fn runtime_transport_rejects_reply_for_another_event() {
        let (listener, address) = listener().await;
        let key = KEY.to_vec();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut bytes = Vec::new();
            stream.read_to_end(&mut bytes).await.unwrap();
            let _event: SignedEvent = serde_json::from_slice(&bytes).unwrap();
            let reply = SignedReply::sign(ReplyPayload {
                protocol_version: PROTOCOL_VERSION,
                event_id: "wrong-event".into(),
                branch: RuntimeBranch::Alpha,
                runtime_sha: SHA.into(),
                status: ReplyStatus::Success,
                response_text: Some("forged correlation".into()),
                error_code: None,
            }, &key).unwrap();
            stream.write_all(&serde_json::to_vec(&reply).unwrap()).await.unwrap();
        });
        let result = deliver_runtime(address, &signed_event(), KEY, RuntimeBranch::Alpha, SHA).await;
        server.await.unwrap();
        assert!(result.is_err());
    }
}

pub async fn deliver(
    address: std::net::SocketAddrV4,
    frame: &SignedFrame,
    verified_rank: Option<&mut bool>,
    plain_style: Option<&mut bool>,
    ping_level: Option<&mut Option<u8>>,
) -> Result<ControlAck> {
    let body = serde_json::to_vec(frame)?;
    if body.len() >= 16 * 1024 {
        bail!("Control frame exceeds limit");
    }
    let transport = async {
        let mut stream = TcpStream::connect(address).await?;
        stream.set_nodelay(true)?;
        stream.write_all(&body).await?;
        stream.shutdown().await?;
        let mut response = Vec::new();
        stream.take(8193).read_to_end(&mut response).await?;
        if response.len() > 8192 {
            bail!("Invalid bridge reply length");
        }
        let (ack, rank, plain, level) = parse_control_ack_with_ping_level(&response);
        if let Some(ping_level) = ping_level {
            *ping_level = level;
        }
        if let Some(plain_style) = plain_style {
            *plain_style = plain;
        }
        if let Some(verified_rank) = verified_rank {
            *verified_rank = rank;
        }
        ack
    };
    let deadline = if frame.from_me
        && frame.text.starts_with("=/>matter ")
        && !frame.chat_jid.ends_with("@g.us")
    {
        Duration::from_secs(83)
    } else if (matches!(
        frame.text.split_whitespace().next(),
        Some("=/>vault" | "=/>codex")
    ) || frame.text.starts_with("=/>set role owner --global"))
        && !frame.chat_jid.ends_with("@g.us")
    {
        // Both owner-linked and external verified-owner private messages
        // require a private Vault authority check before any command.
        Duration::from_secs(12)
    } else if matches!(
        frame.text.split_whitespace().next(),
        Some("=/>update" | "=/>restart" | "=/>reload" | "=/>capture" | "=/>exec")
    ) || frame.text.split_whitespace().eq(["=/>status", "capture"])
        || frame.text.starts_with("\u{001f}matter-runtime-power:")
        || frame.text.split_whitespace().next() == Some("=/>link")
        || frame.text.starts_with("\u{001f}matter-official:")
    {
        // Vault's authorization may take up to five seconds per operation.
        // The transport must not expire before the authority can respond.
        Duration::from_secs(15)
    } else if matches!(
        frame.text.split_whitespace().collect::<Vec<_>>().as_slice(),
        ["=/>status" | "=/>estado"]
    ) {
        // Full status has bounded authenticated health, rank and presentation reads.
        Duration::from_secs(30)
    } else if frame.text.split_whitespace().next() == Some("=/>eval") {
        Duration::from_secs(30)
    } else if frame.text == "=/>set"
        || frame.text.starts_with("=/>set ")
        || frame.text.starts_with("\u{001f}matter-group-style:")
    {
        Duration::from_secs(30)
    } else {
        Duration::from_secs(4)
    };
    timeout(deadline, transport).await?
}
