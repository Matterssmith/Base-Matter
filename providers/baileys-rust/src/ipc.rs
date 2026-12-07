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
