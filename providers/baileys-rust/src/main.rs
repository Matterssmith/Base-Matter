//! Authenticated Baileys transport with normal chat routing and optional restricted pilot.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

mod command_alerts;

use anyhow::{anyhow, bail, Result};
use command_alerts::{Kind as AlertKind, Mode as AlertMode};
use baileys_rs::{
    signal::LibSignalRepository,
    socket::{MessagesRecvSocket, MessagesSocket, RecvEvent, WaSocket},
    types::{ConnectionState, SocketConfig, SocketEvent, WaMessage, WaMessageKey},
    utils::{
        fetch_latest_wa_web_version, use_multi_file_auth_state, AnyMessageContent,
        MessageGenerationOptions, ReactionInput,
    },
};
use matter_baileys_rust::{
    admission::{admit_text, message_text},
    classic_template,
    control::{Config, ControlAck, SessionLease},
    ipc::deliver,
    ping::{effective_ping_mode, matter_ping_message, ping_request, plain_ping_message, PingMode, PingTiming},
    rich_menu_fixture,
    session::{read_existing, verify_identity},
};
use std::{collections::VecDeque, env, path::PathBuf, sync::Arc, time::{Duration, Instant}};
use tokio::{net::TcpStream, time::timeout};

fn pilot_readonly(command: &str) -> bool {
    if ping_request(command).is_some() {
        return true;
    }
    let parts: Vec<_> = command.split_whitespace().collect();
    match parts.as_slice() {
        ["=/>anti"] | ["=/>anti", "--chat"] => true,
        ["=/>bot"] => true,
        ["=/>vault"] | ["=/>vault", "status"] => true,
        ["=/>status" | "=/>estado" | "=/>menu" | "=/>menú" | "=/>help" | "=/>h" | "=/>ayuda" | "=/>credits" | "=/>creditos" | "=/>créditos"] => true,
        ["=/>menu" | "=/>menú", "web" | "classic" | "matter" | "buttons" | "all" | "ia" | "anti" | "antis" | "config" | "downloads" | "economy" | "fun" | "gacha" | "games" | "group" | "info" | "links" | "main" | "mode" | "owner" | "profile" | "reactions" | "search" | "sockets" | "system" | "utils" | "set"] => true,
        ["=/>menu" | "=/>menú", "page", "1" | "2" | "3"] => true,
        ["=/>help" | "=/>h" | "=/>ayuda", name] => !name.is_empty() && name.len() <= 48 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)),
        _ => false,
    }
}

fn valid_test_group(jid: &str) -> bool {
    jid.strip_suffix("@g.us").is_some_and(|id| {
        !id.is_empty() && id.len() <= 100 && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')
    })
}

fn pilot_destination(raw: &str, from_me: bool, pn: &str, lid: Option<&str>, test_group: Option<&str>) -> Option<String> {
    if valid_test_group(raw) {
        return (test_group == Some(raw)).then(|| raw.to_owned());
    }
    if !from_me {
        return None;
    }
    let chat = matter_baileys_rust::admission::canonical_user(raw)?;
    (chat == pn || lid == Some(chat.as_str())).then_some(chat)
}

fn normal_destination(raw: &str, from_me: bool, pn: &str, lid: Option<&str>) -> Option<String> {
    if valid_test_group(raw) {
        return Some(raw.to_owned());
    }
    let chat = matter_baileys_rust::admission::canonical_user(raw)?;
    (!from_me || chat == pn || lid == Some(chat.as_str())).then_some(chat)
}

async fn send_pong(
    messages: &MessagesSocket,
    chat: &str,
    mode: PingMode,
    plain: bool,
    received_at: Instant,
    socket: Duration,
) -> Result<()> {
    let prepared_at = Instant::now();
    let process = prepared_at.duration_since(received_at).saturating_sub(socket);
    let body = match (mode, plain) {
        (PingMode::Quick, true) => plain_ping_message(socket, process),
        (PingMode::Quick, false) => matter_ping_message(socket, process),
        (_, true) => "Pong · midiendo".to_owned(),
        (_, false) => classic_template::expanded_layout("pong-pending").trim_end_matches('\n').to_owned(),
    };
    let send_started = Instant::now();
    let sent = timeout(
        Duration::from_secs(20),
        messages.send_message(chat, AnyMessageContent::Text(body), MessageGenerationOptions::default()),
    ).await?.map_err(|_| anyhow!("Baileys ping send rejected"))?;
    let send_finished = Instant::now();
    if mode == PingMode::Quick {
        return Ok(());
    }
    let timing = PingTiming {
        socket,
        process,
        anti: None,
        prepare: send_started.duration_since(prepared_at),
        send: send_finished.duration_since(send_started),
        total: send_finished.duration_since(received_at),
    };
    if sent.key.from_me != Some(true) || sent.key.remote_jid.as_deref() != Some(chat)
        || sent.key.id.as_deref().is_none_or(str::is_empty) {
        bail!("Baileys ping edit key is not verified");
    }
    let options = MessageGenerationOptions {
        edit: Some(sent.key),
        ..Default::default()
    };
    timeout(
        Duration::from_secs(20),
        messages.send_message(chat, AnyMessageContent::Text(timing.report(mode, plain)), options),
    ).await?.map_err(|_| anyhow!("Baileys ping edit rejected"))?;
    Ok(())
}

// Correlate only messages emitted by this pilot. Never print IDs or server error strings.
#[derive(Default)]
struct RichDiagnostics {
    pending: VecDeque<(String, String, &'static str)>,
}

impl RichDiagnostics {
    fn remember(&mut self, chat: &str, id: &str, kind: &'static str) {
        if id.is_empty() {
            return;
        }
        if self.pending.len() >= 128 {
            self.pending.pop_front();
        }
        self.pending.push_back((chat.to_owned(), id.to_owned(), kind));
    }

    fn lookup(&self, chat: Option<&str>, id: Option<&str>, from_me: Option<bool>) -> Option<&'static str> {
        if from_me != Some(true) {
            return None;
        }
        self.pending.iter().rev().find_map(|(c, i, kind)| {
            (Some(c.as_str()) == chat && Some(i.as_str()) == id).then_some(*kind)
        })
    }

    fn observe(&self, event: &RecvEvent) {
        let (key, state) = match event {
            RecvEvent::BadAck { key, .. } => (key, "SERVER_REJECTED"),
            RecvEvent::MessageStatusUpdate { key, status, .. } => {
                use baileys_rs::proto::web_message_info::Status;
                let state = match *status {
                    x if x == Status::ServerAck as i32 => "SERVER_ACK",
                    x if x == Status::DeliveryAck as i32 => "DELIVERY_ACK",
                    x if x == Status::Read as i32 => "READ_ACK",
                    x if x == Status::Played as i32 => "PLAYED_ACK",
                    _ => return,
                };
                (key, state)
            }
            RecvEvent::MessageReceiptUpdate { key, .. } => (key, "PARTICIPANT_RECEIPT"),
            _ => return,
        };
        if let Some(kind) = self.lookup(key.remote_jid.as_deref(), key.id.as_deref(), key.from_me) {
            println!("MATTER_BAILEYS_RICH={kind}:{state}; RENDER_UNVERIFIED");
        }
    }
}

// Only keys from authenticated original callbacks may receive command alerts.
fn reaction_target(message: &WaMessage, chat: &str) -> Option<WaMessageKey> {
    let key = &message.key;
    let raw = key.remote_jid.as_deref()?;
    let id = key.id.as_deref()?;
    key.from_me?;
    if id.is_empty() || id.len() > 256 || id.chars().any(char::is_control) {
        return None;
    }
    if chat.ends_with("@g.us") {
        if raw != chat || key.participant.as_deref().and_then(matter_baileys_rust::admission::canonical_user).is_none() {
            return None;
        }
    } else if matter_baileys_rust::admission::canonical_user(raw).as_deref() != Some(chat) {
        return None;
    }
    Some(key.clone())
}

async fn send_alert_reaction(messages: &MessagesSocket, chat: &str, key: &WaMessageKey, emoji: &str) -> bool {
    let content = AnyMessageContent::React(ReactionInput {
        key: key.clone(),
        text: emoji.to_owned(),
        sender_timestamp_ms: None,
    });
    let sent = matches!(
        timeout(Duration::from_secs(8), messages.send_message(chat, content, MessageGenerationOptions::default())).await,
        Ok(Ok(_))
    );
    println!("MATTER_BAILEYS_REACTION={}", if sent { "SDK_RETURNED" } else { "UNCONFIRMED" });
    sent
}

async fn command_alert(
    messages: &MessagesSocket,
    config: &Config,
    chat: &str,
    key: &WaMessageKey,
    kind: AlertKind,
    processing: &mut bool,
) {
    let mode = command_alerts::mode(&config.session_db, kind);
    println!("MATTER_BAILEYS_ALERT={kind:?}; MODE={mode:?}");
    if kind != AlertKind::Processing && mode != AlertMode::Reaction && *processing {
        let _ = send_alert_reaction(messages, chat, key, "").await;
        *processing = false;
    }
    match mode {
        AlertMode::Off => {}
        AlertMode::Reaction => {
            if send_alert_reaction(messages, chat, key, kind.emoji()).await {
                *processing = kind == AlertKind::Processing;
            }
        }
        AlertMode::Text => {
            let content = AnyMessageContent::Text(kind.message().to_owned());
            let _ = timeout(Duration::from_secs(8), messages.send_message(chat, content, MessageGenerationOptions::default())).await;
        }
    }
}

fn ipc_alert(error: &anyhow::Error) -> AlertKind {
    if error.to_string() == "Controller denied the operation" {
        AlertKind::Denied
    } else if error.downcast_ref::<tokio::time::error::Elapsed>().is_some() {
        AlertKind::Admission
    } else {
        AlertKind::Error
    }
}

async fn handle(
    messages: &MessagesSocket,
    config: &Config,
    message: WaMessage,
    is_offline: bool,
    html: bool,
    buttons: bool,
    test_group: Option<&str>,
    normal: bool,
    diagnostics: &mut RichDiagnostics,
) -> Result<()> {
    let received_at = Instant::now();
    if is_offline {
        return Ok(());
    }
    let creds = messages.socket.creds().await;
    let (pn, lid) = verify_identity(&creds, config)?;
    let Some(chat) = message.key.remote_jid.as_deref() else {
        return Ok(());
    };
    let Some(from_me) = message.key.from_me else {
        return Ok(());
    };
    let destination = if normal {
        normal_destination(chat, from_me, &pn, lid.as_deref())
    } else {
        pilot_destination(chat, from_me, &pn, lid.as_deref(), test_group)
    };
    let Some(chat) = destination else {
        return Ok(());
    };
    let Some(text) = message_text(&message) else {
        return Ok(());
    };
    if (!normal && !pilot_readonly(text)) || (chat.ends_with("@g.us") && text.split_whitespace().next() == Some("=/>vault")) {
        return Ok(());
    }
    let Some(frame) = admit_text(config, &message, false, &pn, lid.as_deref())? else {
        return Ok(());
    };
    let key = reaction_target(&message, &chat);
    let mut processing = false;
    let mut plain = false;
    let mut level = None;
    let ipc_started = Instant::now();
    let ack = match deliver(config.bridge_addr, &frame, None, Some(&mut plain), Some(&mut level)).await {
        Ok(ack) => ack,
        Err(error) => {
            if let Some(key) = &key {
                command_alert(messages, config, &chat, key, ipc_alert(&error), &mut processing).await;
            }
            return Err(error);
        }
    };
    let ipc_elapsed = ipc_started.elapsed();
    if matches!(&ack, ControlAck::Duplicate | ControlAck::Ignored) {
        return Ok(());
    }
    let is_alert_config = normal && frame.text.split_whitespace().take(2).eq(["=/>set", "alerts"]);
    // Ping is measured before any reaction traffic; other commands show processing after admission.
    if effective_ping_mode(text, level).is_none() && !is_alert_config {
        if let Some(key) = &key {
            command_alert(messages, config, &chat, key, AlertKind::Processing, &mut processing).await;
        }
    }
    let result: Result<AlertKind> = async {
        if is_alert_config {
            let body = command_alerts::configure(&config.session_db, &frame.text)?;
            timeout(Duration::from_secs(20), messages.send_message(&chat, AnyMessageContent::Text(body), MessageGenerationOptions::default())).await?.map_err(|_| anyhow!("Alert configuration reply rejected"))?;
            return Ok(AlertKind::Success);
        }
    if let Some(mode) = effective_ping_mode(text, level) {
        if matches!(ack, ControlAck::Applied) {
            send_pong(messages, &chat, mode, plain, received_at, ipc_elapsed).await?;
            return Ok(AlertKind::Success);
        }
        return Ok(AlertKind::Admission);
    }
    let (body, mode, items) = match ack {
        ControlAck::AppliedWithMessage(text) => (text, None, Vec::new()),
        ControlAck::AppliedWithMenuMode { message, mode } => (message, Some(mode), Vec::new()),
        ControlAck::AppliedWithMenuItems { message, mode, items } => (message, mode, items),
        _ => return Ok(AlertKind::Admission),
    };
    if normal && matches!(text.trim(), "=/>update" | "=/>restart" | "=/>reload") {
        let notice = "Mantenimiento autorizado; el supervisor Baileys aún no ejecuta esta operación. Usa la consola local.";
        timeout(Duration::from_secs(20), messages.send_message(&chat, AnyMessageContent::Text(notice.into()), MessageGenerationOptions::default())).await?.map_err(|_| anyhow!("Maintenance notice send rejected"))?;
        return Ok(AlertKind::Admission);
    }
    let explicit_classic = matches!(text.trim(), "=/>menu classic" | "=/>menú classic");
    if buttons && !explicit_classic && matches!(mode.as_deref(), Some("classic" | "matter" | "buttons")) {
        let cards = matter_baileys_rust::ui::navigation_cards(&body, mode.as_deref().unwrap_or("classic"), &items)?;
        for card in cards {
            let sent = timeout(
                Duration::from_secs(20),
                messages.send_message(&chat, AnyMessageContent::Raw(card), MessageGenerationOptions::default()),
            ).await?.map_err(|_| anyhow!("Baileys native menu send rejected"))?;
            if sent.key.from_me == Some(true) && sent.key.remote_jid.as_deref() == Some(chat.as_str()) {
                if let Some(id) = sent.key.id.as_deref() {
                    diagnostics.remember(&chat, id, "BUTTONS");
                }
            }
        }
        println!("MATTER_BAILEYS_BUTTONS=SDK_RETURNED_RENDER_UNVERIFIED");
        return Ok(AlertKind::Success);
    }
    // Normal mode attempts native HTML in any authorized chat; render is unverified.
    let wants_html = mode.as_deref() == Some("web") && html && (normal || !chat.ends_with("@g.us"));
    let content = if wants_html {
        let rich = rich_menu_fixture(&body).ok_or_else(|| anyhow!("HTML fixture rejected"))?;
        AnyMessageContent::Raw(rich)
    } else {
        AnyMessageContent::Text(body)
    };
    let sent = timeout(
        Duration::from_secs(20),
        messages.send_message(&chat, content, MessageGenerationOptions::default()),
    )
    .await?
    .map_err(|_| anyhow!("Baileys send rejected"))?;
    if wants_html {
        if sent.key.from_me == Some(true) && sent.key.remote_jid.as_deref() == Some(chat.as_str()) {
            if let Some(id) = sent.key.id.as_deref() {
                diagnostics.remember(&chat, id, "HTML");
            }
        }
        println!("MATTER_BAILEYS_HTML=SDK_RETURNED_RENDER_UNVERIFIED");
    } else {
        println!("MATTER_BAILEYS_TEXT=SDK_RETURNED");
    }
    Ok(if wants_html { AlertKind::HtmlUnverified } else { AlertKind::Success })
    }.await;
    if let Some(key) = &key {
        let kind = match &result {
            Ok(kind) => *kind,
            Err(error) if error.downcast_ref::<tokio::time::error::Elapsed>().is_some()
                && frame.text.split_whitespace().eq(["=/>menu", "web"]) => AlertKind::HtmlTimeout,
            Err(_) => AlertKind::Error,
        };
        command_alert(messages, config, &chat, key, kind, &mut processing).await;
    }
    result.map(|_| ())
}

async fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.as_slice() == ["--help"] {
        println!("Baileys-Rust Matter pilot: --check | --resume-only | --pair-code (explicit local code-only build)");
        return Ok(());
    }
    let check = args.as_slice() == ["--check"];
    let pair = args.as_slice() == ["--pair-code"];
    if !check && !pair && args.as_slice() != ["--resume-only"] {
        bail!("Explicit --check, --resume-only or --pair-code required");
    }
    let config = Config::from_env()?;
    let normal = env::var("MATTER_WA_BAILEYS_NORMAL").as_deref() == Ok("1");
    let test_group = match env::var("MATTER_WA_BAILEYS_TEST_GROUP") {
        Ok(value) if valid_test_group(&value) => Some(value),
        Err(env::VarError::NotPresent) => None,
        _ => bail!("Invalid Baileys pilot test group"),
    };
    let auth_dir = PathBuf::from(env::var_os("MATTER_WA_BAILEYS_AUTH_DIR").ok_or_else(|| anyhow!("Baileys auth path missing"))?);
    if config.session_db.starts_with(&auth_dir) {
        bail!("Baileys store must be separate from legacy session");
    }
    if pair {
        #[cfg(feature = "code-enrollment")]
        return matter_baileys_rust::enroll::run(&config, &auth_dir).await;
        #[cfg(not(feature = "code-enrollment"))]
        bail!("Code-only SDK overlay required");
    }
    let _ = read_existing(&auth_dir, &config)?;
    let auth_db = auth_dir.join("creds.json");
    SessionLease::check_available(&config.session_db)?;
    SessionLease::check_available(&auth_db)?;
    if check {
        println!("MATTER_BAILEYS_PREFLIGHT=STORED_IDENTITY_ONLY; no connection opened");
        return Ok(());
    }
    if !normal && env::var("MATTER_WA_BAILEYS_PILOT").as_deref() != Ok("1") {
        bail!("Explicit pilot opt-in missing");
    }
    let _shared = SessionLease::acquire(&config.session_db)?;
    let _own = SessionLease::acquire(&auth_db)?;
    let expected = read_existing(&auth_dir, &config)?;
    matter_baileys_rust::session::snapshot_auth(&auth_dir)?;
    println!("MATTER_BAILEYS_AUTH_SNAPSHOT=VERIFIED_PRIVATE");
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
    #[cfg(feature = "code-enrollment")]
    let (socket, initial_events) = WaSocket::connect_with_events(socket_config, auth.creds.clone()).await?;
    #[cfg(not(feature = "code-enrollment"))]
    let socket = WaSocket::connect(socket_config, auth.creds.clone()).await?;
    let signal = Arc::new(LibSignalRepository::new(Arc::clone(&auth), None));
    let messages = Arc::new(MessagesSocket::new(socket, Arc::clone(&auth), signal));
    let recv = Arc::new(MessagesRecvSocket::new(Arc::clone(&messages)));
    #[cfg(feature = "code-enrollment")]
    let mut socket_rx = initial_events;
    #[cfg(not(feature = "code-enrollment"))]
    let mut socket_rx = messages.socket.subscribe();
    let mut recv_rx = recv.subscribe();
    let html = env::var("MATTER_WA_BAILEYS_HTML_PILOT").as_deref() == Ok("1");
    let buttons = env::var("MATTER_WA_BAILEYS_BUTTONS_PILOT").as_deref() == Ok("1");
    let mut opened = false;
    let mut diagnostics = RichDiagnostics::default();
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
                                if normal {
                                    println!("MATTER_BAILEYS=CONNECTED_NORMAL");
                                } else if test_group.is_some() {
                                    println!("MATTER_BAILEYS_PILOT=CONNECTED_READONLY_SELF_AND_TEST_GROUP");
                                } else {
                                    println!("MATTER_BAILEYS_PILOT=CONNECTED_READONLY_SELF_CHAT");
                                }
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
                    let event = event?;
                    diagnostics.observe(&event);
                    if let RecvEvent::MessageUpsert { message, is_offline } = event {
                        if handle(&messages, &config, message, is_offline, html, buttons, test_group.as_deref(), normal, &mut diagnostics).await.is_err() {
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
    fn reaction_key_retains_original_participant_and_rejects_wrong_chat() {
        let group = "120363123456789@g.us";
        let mut message = WaMessage::default();
        message.key = WaMessageKey {
            remote_jid: Some(group.into()),
            id: Some("command-id".into()),
            from_me: Some(false),
            participant: Some("12345678901@lid".into()),
            ..Default::default()
        };
        assert_eq!(reaction_target(&message, group), Some(message.key.clone()));
        assert!(reaction_target(&message, "120363999999999@g.us").is_none());
        message.key.participant = None;
        assert!(reaction_target(&message, group).is_none());
        message.key.remote_jid = Some("12345678901:3@lid".into());
        assert_eq!(reaction_target(&message, "12345678901@lid"), Some(message.key.clone()));
        message.key.id = Some(String::new());
        assert!(reaction_target(&message, "12345678901@lid").is_none());
    }

    #[test]
    fn ipc_denial_and_transport_error_have_distinct_alerts() {
        assert_eq!(ipc_alert(&anyhow!("Controller denied the operation")), AlertKind::Denied);
        assert_eq!(ipc_alert(&anyhow!("Transport failed")), AlertKind::Error);
    }

    #[test]
    fn rich_diagnostics_are_bounded_and_match_own_destination() {
        let mut d = RichDiagnostics::default();
        d.remember("a", "id", "HTML");
        assert_eq!(d.lookup(Some("a"), Some("id"), Some(true)), Some("HTML"));
        assert_eq!(d.lookup(Some("b"), Some("id"), Some(true)), None);
        assert_eq!(d.lookup(Some("a"), Some("id"), Some(false)), None);
        assert_eq!(d.lookup(Some("a"), None, Some(true)), None);
        for i in 0..128 {
            d.remember("a", &i.to_string(), "BUTTONS");
        }
        assert_eq!(d.pending.len(), 128);
        assert_eq!(d.lookup(Some("a"), Some("id"), Some(true)), None);
        assert_eq!(d.lookup(Some("a"), Some("127"), Some(true)), Some("BUTTONS"));
    }

    #[test]
    fn pilot_rejects_mutations_and_global_operations() {
        for text in ["=/>set", "=/>restart", "=/>codex", "=/>bot off", "=/>menu web --debug"] {
            assert!(!pilot_readonly(text));
        }
        assert!(pilot_readonly("=/>menu web"));
        assert!(pilot_readonly("=/>status"));
        assert!(pilot_readonly("=/>anti"));
        assert!(pilot_readonly("=/>anti --chat"));
        assert!(pilot_readonly("=/>bot"));
        assert!(pilot_readonly("=/>vault status"));
        assert!(!pilot_readonly("=/>anti on"));
        assert!(!pilot_readonly("=/>anti --global"));
        assert!(!pilot_readonly("=/>vault test"));
        assert!(pilot_readonly("=/>menu ia"));
        assert!(pilot_readonly("=/>help ping"));
        assert!(pilot_readonly("=/>ping 1"));
        assert!(pilot_readonly("=/>ping 4"));
        assert!(!pilot_readonly("=/>ping 5"));
        assert!(!pilot_readonly("=/>help --quoted payload"));
        assert!(!pilot_readonly("=/>status --global"));
        assert!(!pilot_readonly("=/>menu owner extra"));
    }

    #[test]
    fn normal_destinations_accept_groups_and_incoming_private_chats() {
        let pn = "5215512345678@s.whatsapp.net";
        let group = "120363123456789@g.us";
        let other = "123456789@lid";
        assert_eq!(normal_destination(group, false, pn, None).as_deref(), Some(group));
        assert_eq!(normal_destination(group, true, pn, None).as_deref(), Some(group));
        assert_eq!(normal_destination(other, false, pn, None).as_deref(), Some(other));
        assert!(normal_destination(other, true, pn, None).is_none());
        assert!(normal_destination("status@broadcast", false, pn, None).is_none());
    }

    #[test]
    fn pilot_destinations_are_explicit_and_do_not_leak_to_other_chats() {
        let pn = "5215512345678@s.whatsapp.net";
        let lid = "987654321012345@lid";
        let group = "120363123456789@g.us";
        assert_eq!(pilot_destination(pn, true, pn, Some(lid), None).as_deref(), Some(pn));
        assert_eq!(pilot_destination(lid, true, pn, Some(lid), None).as_deref(), Some(lid));
        assert!(pilot_destination(pn, false, pn, Some(lid), Some(group)).is_none());
        assert!(pilot_destination(group, true, pn, Some(lid), None).is_none());
        assert_eq!(pilot_destination(group, false, pn, Some(lid), Some(group)).as_deref(), Some(group));
        assert!(pilot_destination("120363999999999@g.us", true, pn, Some(lid), Some(group)).is_none());
        assert!(pilot_destination("123456789@lid", true, pn, Some(lid), Some(group)).is_none());
        assert!(!valid_test_group("bad@g.us"));
        assert!(!valid_test_group("@g.us"));
        assert!(!valid_test_group("1@g.us@lid"));
    }
}
