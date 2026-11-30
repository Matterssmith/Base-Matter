//! Isolated, read-only self-chat transport pilot. Not the production launcher.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use anyhow::{anyhow, bail, Result};
use baileys_rs::{
    signal::LibSignalRepository,
    socket::{MessagesRecvSocket, MessagesSocket, RecvEvent, WaSocket},
    types::{ConnectionState, SocketConfig, SocketEvent, WaMessage},
    utils::{
        fetch_latest_wa_web_version, use_multi_file_auth_state, AnyMessageContent,
        MessageGenerationOptions,
    },
};
use matter_baileys_rust::{
    admission::admit_text,
    control::{Config, ControlAck, SessionLease},
    ipc::deliver,
    rich_menu_fixture,
    session::{read_existing, verify_identity},
};
use std::{env, path::PathBuf, sync::Arc, time::Duration};
use tokio::{net::TcpStream, time::timeout};

fn pilot_readonly(command: &str) -> bool {
    matches!(
        command,
        "=/>status" | "=/>estado" | "=/>menu" | "=/>menú" | "=/>menu web"
            | "=/>menu classic" | "=/>help" | "=/>credits" | "=/>créditos"
    )
}

async fn handle(
    messages: &MessagesSocket,
    config: &Config,
    message: WaMessage,
    is_offline: bool,
    html: bool,
) -> Result<()> {
    if is_offline || message.key.from_me != Some(true) {
        return Ok(());
    }
    let creds = messages.socket.creds().await;
    let (pn, lid) = verify_identity(&creds, config)?;
    let Some(chat) = message.key.remote_jid.as_deref() else {
        return Ok(());
    };
    let Some(chat) = matter_baileys_rust::admission::canonical_user(chat) else {
        return Ok(());
    };
    if chat != pn && lid.as_deref() != Some(chat.as_str()) {
        return Ok(());
    }
    let Some(frame) = admit_text(config, &message, false, &pn, lid.as_deref())? else {
        return Ok(());
    };
    if !pilot_readonly(&frame.text) {
        return Ok(());
    }
    let ack = deliver(config.bridge_addr, &frame, None, None, None).await?;
    let (body, mode) = match ack {
        ControlAck::AppliedWithMessage(text) => (text, None),
        ControlAck::AppliedWithMenuMode { message, mode } => (message, Some(mode)),
        ControlAck::AppliedWithMenuItems { message, mode, .. } => (message, mode),
        _ => return Ok(()),
    };
    let wants_html = mode.as_deref() == Some("web") && html;
    let content = if wants_html {
        let rich = rich_menu_fixture(&body).ok_or_else(|| anyhow!("HTML fixture rejected"))?;
        AnyMessageContent::Raw(rich)
    } else {
        AnyMessageContent::Text(body)
    };
    timeout(
        Duration::from_secs(20),
        messages.send_message(&chat, content, MessageGenerationOptions::default()),
    )
    .await?
    .map_err(|_| anyhow!("Baileys send rejected"))?;
    if wants_html {
        println!("MATTER_BAILEYS_HTML=SDK_RETURNED_RENDER_UNVERIFIED");
    } else {
        println!("MATTER_BAILEYS_TEXT=SDK_RETURNED");
    }
    Ok(())
}

async fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.as_slice() == ["--help"] {
        println!("Baileys-Rust Matter pilot: --check | --resume-only (explicit opt-in, no pairing)");
        return Ok(());
    }
    let check = args.as_slice() == ["--check"];
    if !check && args.as_slice() != ["--resume-only"] {
        bail!("Explicit --check or --resume-only required");
    }
    let config = Config::from_env()?;
    let auth_dir = PathBuf::from(env::var_os("MATTER_WA_BAILEYS_AUTH_DIR").ok_or_else(|| anyhow!("Baileys auth path missing"))?);
    if config.session_db.starts_with(&auth_dir) {
        bail!("Baileys store must be separate from legacy session");
    }
    let _ = read_existing(&auth_dir, &config)?;
    let auth_db = auth_dir.join("creds.json");
    SessionLease::check_available(&config.session_db)?;
    SessionLease::check_available(&auth_db)?;
    if check {
        println!("MATTER_BAILEYS_PREFLIGHT=STORED_IDENTITY_ONLY; no connection opened");
        return Ok(());
    }
    if env::var("MATTER_WA_BAILEYS_PILOT").as_deref() != Ok("1") {
        bail!("Explicit pilot opt-in missing");
    }
    let _shared = SessionLease::acquire(&config.session_db)?;
    let _own = SessionLease::acquire(&auth_db)?;
    let expected = read_existing(&auth_dir, &config)?;
    timeout(Duration::from_secs(3), TcpStream::connect(config.bridge_addr)).await??;
    let auth = Arc::new(use_multi_file_auth_state(&auth_dir).await?);
    if auth.creds != expected {
        bail!("Credential store changed during load");
    }
    let version = fetch_latest_wa_web_version(Some(10_000)).await;
    let socket_config = SocketConfig {
        version: version.version,
        sync_full_history: false,
        mark_online_on_connect: false,
        ..Default::default()
    };
    let socket = WaSocket::connect(socket_config, auth.creds.clone()).await?;
    let signal = Arc::new(LibSignalRepository::new(Arc::clone(&auth), None));
    let messages = Arc::new(MessagesSocket::new(socket, Arc::clone(&auth), signal));
    let recv = Arc::new(MessagesRecvSocket::new(Arc::clone(&messages)));
    let mut socket_rx = messages.socket.subscribe();
    let mut recv_rx = recv.subscribe();
    let html = env::var("MATTER_WA_BAILEYS_HTML_PILOT").as_deref() == Ok("1");
    let mut opened = false;
    let deadline = tokio::time::sleep(Duration::from_secs(60));
    tokio::pin!(deadline);
    let (node_tx, mut node_rx) = tokio::sync::mpsc::channel(128);
    let processor = Arc::clone(&recv);
    let mut worker = tokio::spawn(async move {
        while let Some(node) = node_rx.recv().await {
            if processor.process_node(&node).await.is_err() {
                return Err(anyhow!("Baileys node processing failed"));
            }
        }
        Ok::<(), anyhow::Error>(())
    });
    let result: Result<()> = async {
        loop {
            tokio::select! {
                _ = &mut deadline, if !opened => bail!("No authenticated Open event"),
                result = &mut worker => {
                    result??;
                    bail!("Baileys node worker stopped");
                }
                event = socket_rx.recv() => match event? {
                    SocketEvent::ConnectionUpdate(update) => {
                        if update.qr.is_some() {
                            bail!("Unexpected pairing request; refusing");
                        }
                        match update.connection {
                            Some(ConnectionState::Open) => {
                                verify_identity(&messages.socket.creds().await, &config)?;
                                opened = true;
                                println!("MATTER_BAILEYS_PILOT=CONNECTED_READONLY_SELF_CHAT");
                            }
                            Some(ConnectionState::Close) => bail!("Baileys connection closed"),
                            _ => {}
                        }
                    }
                    SocketEvent::CredsUpdate(creds) => {
                        verify_identity(&creds, &config)?;
                        auth.write_creds(&creds).await?;
                    }
                    SocketEvent::Node(node) => {
                        node_tx.try_send(node).map_err(|_| anyhow!("Baileys node queue unavailable"))?;
                    }
                },
                event = recv_rx.recv(), if opened => {
                    if let RecvEvent::MessageUpsert { message, is_offline } = event? {
                        if handle(&messages, &config, message, is_offline, html).await.is_err() {
                            eprintln!("MATTER_BAILEYS_COMMAND=REJECTED_OR_UNCERTAIN");
                        }
                    }
                }
            }
        }
    }.await;
    worker.abort();
    messages.socket.end(None, None).await;
    result
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    if run().await.is_ok() {
        std::process::ExitCode::SUCCESS
    } else {
        eprintln!("MATTER_BAILEYS_PILOT=FAILED; no automatic pairing or fallback");
        std::process::ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pilot_rejects_mutations_and_global_operations() {
        for text in ["=/>set", "=/>restart", "=/>codex", "=/>bot off", "=/>menu web --debug"] {
            assert!(!pilot_readonly(text));
        }
        assert!(pilot_readonly("=/>menu web"));
        assert!(pilot_readonly("=/>status"));
    }
}
