/*
 * Base-Matter — authenticated in-process loopback server regressions.
 *
 * Créditos:
 * Hecho por Lournyx Matterssmith [Lou-Nyx].
 */
use anyhow::Result;
use hmac::{Hmac, Mac};
use matter_base::{
    activation::SocketActivationStore,
    control::ControlDispatcher,
    multibranch_protocol::{
        EventPayload, ReplyStatus, RuntimeBranch, SignedEvent, SignedReply, PROTOCOL_VERSION,
    },
    BotRegistry, CommandAuthorizer, CommandInvocation, CommandRouter, ControlIpcOutcome,
    InboundReplayStore, WhatsAppBridgeConfig, WhatsAppControlBridge, WhatsAppControlIpc,
};
use sha2::Sha256;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, Shutdown, SocketAddrV4, TcpListener, TcpStream},
    sync::Arc,
};
use time::OffsetDateTime;
const JID: &str = "5215555550000@s.whatsapp.net";
const KEY: [u8; 32] = [7; 32];
struct DenyBot;
impl CommandAuthorizer for DenyBot {
    fn authorize(&self, _: &CommandInvocation) -> Result<()> {
        anyhow::bail!("Bot not available")
    }
}

const RUNTIME_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
fn runtime_event(event_id: &str, message_id: &str, text: &str, from_me: bool) -> SignedEvent {
    let timestamp = OffsetDateTime::now_utc().unix_timestamp() as u64 * 1000;
    SignedEvent::sign(
        EventPayload {
            protocol_version: PROTOCOL_VERSION,
            event_id: event_id.into(),
            message_id: message_id.into(),
            from_me,
            branch: RuntimeBranch::Alpha,
            runtime_sha: RUNTIME_SHA.into(),
            chat_jid: JID.into(),
            sender_jid: JID.into(),
            text: text.into(),
            received_at_unix_ms: timestamp,
        },
        &KEY,
    )
    .unwrap()
}

#[test]
fn multibranch_runtime_adapter_preserves_original_replay_identity() {
    let (service, _) = make();
    let event = runtime_event("evt-runtime-1", "wa-message-1", "=/>status", false);
    let first = service
        .dispatch_runtime_event(&event, RuntimeBranch::Alpha, RUNTIME_SHA)
        .unwrap();
    first
        .verify(&KEY, "evt-runtime-1", RuntimeBranch::Alpha, RUNTIME_SHA)
        .unwrap();
    assert_eq!(first.payload.status, ReplyStatus::Success);
    let second = service
        .dispatch_runtime_event(&event, RuntimeBranch::Alpha, RUNTIME_SHA)
        .unwrap();
    assert_eq!(second.payload.status, ReplyStatus::Duplicate);
}


#[test]
fn multibranch_runtime_rejects_bot_originated_events_as_owner_commands() {
    let (service, _) = make();
    let event = runtime_event("evt-bot-origin", "wa-bot-message", "=/>status", true);
    assert!(service
        .dispatch_runtime_event(&event, RuntimeBranch::Alpha, RUNTIME_SHA)
        .is_err());
}

#[test]
fn multibranch_runtime_adapter_rejects_branch_sha_and_hmac_mismatches() {
    let (service, _) = make();
    let event = runtime_event("evt-runtime-2", "wa-message-2", "=/>status", false);
    assert!(service
        .dispatch_runtime_event(&event, RuntimeBranch::Beta, RUNTIME_SHA)
        .is_err());
    assert!(service
        .dispatch_runtime_event(&event, RuntimeBranch::Alpha, &"f".repeat(40))
        .is_err());
    let mut tampered = event;
    tampered.payload.text = "=/>exec destructive".into();
    assert!(service
        .dispatch_runtime_event(&tampered, RuntimeBranch::Alpha, RUNTIME_SHA)
        .is_err());
}

#[test]
fn multibranch_runtime_listener_accepts_one_signed_event_and_returns_correlated_reply() {
    let (service, _) = make();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = match listener.local_addr().unwrap() {
        std::net::SocketAddr::V4(value) => value,
        std::net::SocketAddr::V6(_) => unreachable!(),
    };
    let worker = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        service
            .accept_runtime(stream, RuntimeBranch::Alpha, RUNTIME_SHA)
            .unwrap();
    });
    let mut client = TcpStream::connect(address).unwrap();
    let event = runtime_event("evt-runtime-tcp", "wa-message-tcp", "=/>status", false);
    client
        .write_all(&serde_json::to_vec(&event).unwrap())
        .unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    let mut bytes = Vec::new();
    client.read_to_end(&mut bytes).unwrap();
    worker.join().unwrap();
    let reply: SignedReply = serde_json::from_slice(&bytes).unwrap();
    reply
        .verify(&KEY, "evt-runtime-tcp", RuntimeBranch::Alpha, RUNTIME_SHA)
        .unwrap();
    assert_eq!(reply.payload.status, ReplyStatus::Success);
}

#[test]
fn multibranch_runtime_listener_refuses_public_bind_addresses() {
    let (service, _) = make();
    let address = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 19003);
    assert!(service
        .serve_runtime(address, RuntimeBranch::Alpha, RUNTIME_SHA)
        .is_err());
}

fn make() -> (WhatsAppControlIpc, Arc<SocketActivationStore>) {
    let activation = Arc::new(SocketActivationStore::open(":memory:").unwrap());
    activation.provision("socket-a", "alice").unwrap();
    let router = Arc::new(CommandRouter::new(vec!["#".into()], Arc::new(DenyBot)).unwrap());
    let dispatch = Arc::new(
        ControlDispatcher::new(
            activation.clone(),
            Arc::new(BotRegistry::in_memory()),
            router,
            None,
        )
        .with_unified_live_controls(),
    );
    let bridge = Arc::new(
        WhatsAppControlBridge::new(
            WhatsAppBridgeConfig {
                socket_id: "socket-a".into(),
                owner_actor_id: "alice".into(),
                owner_jid: JID.into(),
            },
            KEY,
            Arc::new(InboundReplayStore::in_memory([8; 32]).unwrap()),
            dispatch,
        )
        .unwrap(),
    );
    (WhatsAppControlIpc::new(bridge), activation)
}
fn signed(id: &str, text: &str) -> Vec<u8> {
    let timestamp = OffsetDateTime::now_utc().unix_timestamp();
    let values = ["1", "socket-a", "alice", JID, JID, id, text];
    let mut mac = Hmac::<Sha256>::new_from_slice(&KEY).unwrap();
    mac.update(b"Base-Matter:WhatsApp-Control:v1\0");
    for value in values {
        let bytes = value.as_bytes();
        mac.update(&(bytes.len() as u32).to_be_bytes());
        mac.update(bytes);
    }
    mac.update(&[1]);
    mac.update(&timestamp.to_be_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    serde_json::to_vec(&serde_json::json!({
        "version":1,"socket_id":"socket-a","actor_id":"alice",
        "owner_jid":JID,"chat_jid":JID,"message_id":id,
        "text":text,"from_me":true,"timestamp":timestamp,"signature":signature,
    }))
    .unwrap()
}
#[test]
fn authenticated_wire_changes_socket_only_once() {
    let (service, activation) = make();
    assert_eq!(
        service.dispatch(&signed("disabled-on", "=/>bot on")),
        ControlIpcOutcome::Ignored
    );
    activation
        .set_live_bot_policy("socket-a", "alice", Some("kind:self"), Some(true))
        .unwrap();
    let message = signed("one", "=/>bot on");
    assert_eq!(service.dispatch(&message), ControlIpcOutcome::Applied);
    assert_eq!(service.dispatch(&message), ControlIpcOutcome::Duplicate);
    assert_eq!(
        service.dispatch(&signed("two", "=/>status")),
        ControlIpcOutcome::Applied
    );
    assert_eq!(
        service.dispatch(&signed("three", "=/>bot off")),
        ControlIpcOutcome::Applied
    );
    assert!(
        !activation
            .resolve_persisted("socket-a", None)
            .unwrap()
            .enabled
    );
}
#[test]
fn invalid_frames_are_denied_and_authenticated_ping_is_readonly() {
    let (service, activation) = make();
    assert_eq!(
        service.dispatch(&signed("disabled-ping", "=/>ping")),
        ControlIpcOutcome::Ignored
    );
    activation
        .set_live_bot_policy("socket-a", "alice", Some("kind:self"), Some(true))
        .unwrap();
    assert_eq!(service.dispatch(b"{"), ControlIpcOutcome::Denied);
    assert_eq!(
        service.dispatch(&signed("rank-disabled", "\u{001f}matter-ping-rank")),
        ControlIpcOutcome::Denied
    );
    assert_eq!(
        service.dispatch(&vec![b'a'; 16385]),
        ControlIpcOutcome::Denied
    );
    let mut forged = signed("one", "=/>bot on");
    let i = forged.iter().position(|byte| *byte == b'a').unwrap_or(0);
    forged[i] = b'z';
    assert_eq!(service.dispatch(&forged), ControlIpcOutcome::Denied);
    assert_eq!(
        service.dispatch(&signed("two", "=/>ping")),
        ControlIpcOutcome::Applied
    );
    assert_eq!(
        service.dispatch(&signed("two", "=/>ping")),
        ControlIpcOutcome::Duplicate
    );
    assert_eq!(
        service.dispatch(&signed("ping-extra", "=/>ping extra")),
        ControlIpcOutcome::Denied
    );
    assert_eq!(
        service.dispatch(&signed("old-on", "=/>on")),
        ControlIpcOutcome::Denied
    );
    assert_eq!(
        service.dispatch(&signed("old-off", "=/>off")),
        ControlIpcOutcome::Denied
    );
    assert_eq!(
        service.dispatch(&signed("three", "#ping")),
        ControlIpcOutcome::Ignored
    );
}
#[test]
fn external_private_default_does_not_disable_owner_self_chat_and_self_off_is_silent() {
    use matter_base::ControlExtensionRegistry;
    let activation = Arc::new(SocketActivationStore::open(":memory:").unwrap());
    activation.provision("socket-a", "alice").unwrap();
    let router = Arc::new(CommandRouter::new(vec!["#".into()], Arc::new(DenyBot)).unwrap());
    let extensions = Arc::new(ControlExtensionRegistry::new());
    extensions
        .register("menu", &[], |_, _| Ok("menu".to_owned()))
        .unwrap();
    let control = Arc::new(
        ControlDispatcher::new(
            Arc::clone(&activation),
            Arc::new(BotRegistry::in_memory()),
            router,
            None,
        )
        .with_control_extensions(extensions)
        .with_silent_bot_commands()
        .with_unified_live_controls(),
    );
    let bridge = Arc::new(
        WhatsAppControlBridge::new(
            WhatsAppBridgeConfig {
                socket_id: "socket-a".into(),
                owner_actor_id: "alice".into(),
                owner_jid: JID.into(),
            },
            KEY,
            Arc::new(InboundReplayStore::in_memory([8; 32]).unwrap()),
            control,
        )
        .unwrap(),
    );
    let service = WhatsAppControlIpc::new(bridge);
    assert_eq!(
        service.dispatch(&signed("m-1", "=/>menu")),
        ControlIpcOutcome::Ignored
    );
    assert_eq!(
        service.dispatch(&signed("s-1", "=/>status")),
        ControlIpcOutcome::Applied
    );
    activation
        .set_live_bot_policy("socket-a", "alice", None, Some(true))
        .unwrap();
    assert_eq!(
        service.dispatch(&signed("b-1", "=/>bot --mod on")),
        ControlIpcOutcome::Applied
    );

    assert_eq!(
        service.dispatch(&signed("m-2", "=/>menu")),
        ControlIpcOutcome::Applied
    );
    // "private" is the default for *external* private chats only.
    // It must not disable the paired owner's self-chat control surface.
    assert_eq!(
        service.dispatch(&signed("b-2", "=/>bot private off")),
        ControlIpcOutcome::Applied
    );
    assert_eq!(
        service.dispatch(&signed("m-3", "=/>menu")),
        ControlIpcOutcome::Applied
    );
    assert_eq!(
        service.dispatch(&signed("s-2", "=/>status")),
        ControlIpcOutcome::Applied
    );
    // An explicit self-chat override CAN disable its ordinary menu.
    assert_eq!(
        service.dispatch(&signed("b-3", "=/>bot off")),
        ControlIpcOutcome::Applied
    );
    assert_eq!(
        service.dispatch(&signed("m-4", "=/>menu")),
        ControlIpcOutcome::Ignored
    );
    // Status alone stays reachable while self-chat is off.
    assert_eq!(
        service.dispatch(&signed("s-3", "=/>status")),
        ControlIpcOutcome::Applied
    );
    assert_eq!(
        service.dispatch(&signed("b-4", "=/>bot inherit")),
        ControlIpcOutcome::Ignored
    );
    activation
        .set_live_bot_policy("socket-a", "alice", Some("kind:self"), None)
        .unwrap();
    assert_eq!(
        service.dispatch(&signed("m-5", "=/>menu")),
        ControlIpcOutcome::Applied
    );
}

#[test]
fn cannot_bind_public_network_address() {
    let (service, _) = make();
    assert!(service.serve("0.0.0.0:12345".parse().unwrap()).is_err());
    assert!(service.serve("127.0.0.1:0".parse().unwrap()).is_err());
}

#[test]
fn local_tcp_loopback_roundtrip_rejects_replay_before_second_effect() {
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener, TcpStream};
    let (service, activation) = make();
    activation
        .set_live_bot_policy("socket-a", "alice", Some("kind:self"), Some(true))
        .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        for _ in 0..3 {
            let (stream, _) = listener.accept().unwrap();
            service.accept(stream).unwrap();
        }
    });
    let frames = [
        (signed("network-a", "=/>bot on"), "applied"),
        (signed("network-a", "=/>bot on"), "duplicate"),
        (signed("network-b", "=/>bot off"), "applied"),
    ];
    // Keep the integration assertion aligned with the actual control
    // template; the whitespace between frame glyphs is presentation, not
    // an IPC contract. Still validate frame, content, and actual newlines.
    // The runtime normalizes checked-out templates to LF on Windows.
    // Compare with the same canonical newlines in this integration test.
    let template = matter_base::classic_template::expanded_layout("control");
    let (frame_prefix, frame_suffix) = template.split_once("{{BODY}}").unwrap();
    for (frame, outcome) in frames {
        let mut client = TcpStream::connect(addr).unwrap();
        client.write_all(&frame).unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        let mut bytes = Vec::new();
        client.read_to_end(&mut bytes).unwrap();
        let response: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(response["ok"], true);
        assert_eq!(response["outcome"], outcome);
        if outcome == "applied" {
            assert!(
                response["message"].as_str().is_some_and(|text| {
                    text.starts_with(frame_prefix)
                        && text.ends_with(frame_suffix)
                        && text.contains("Política del bot para")
                        && text.contains('\n')
                        && !text.contains("\\n")
                }),
                "Authenticated IPC response does not match the configured control frame"
            );
        } else {
            assert!(response.get("message").is_none());
        }
        assert!(!bytes.windows(7).any(|window| window == b"socket-"));
    }
    server.join().unwrap();
    assert!(
        !activation
            .resolve_persisted("socket-a", None)
            .unwrap()
            .enabled
    );
}

#[test]
fn incomplete_or_oversized_tcp_frames_fail_closed() {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::time::{Duration, Instant};

    let (service, activation) = make();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let worker = std::thread::spawn(move || {
        for _ in 0..2 {
            let (stream, _) = listener.accept().unwrap();
            service.accept(stream).unwrap();
        }
    });

    let mut partial = TcpStream::connect(address).unwrap();
    partial.write_all(b"{").unwrap();
    partial
        .set_read_timeout(Some(Duration::from_secs(6)))
        .unwrap();
    let since = Instant::now();
    let mut response = Vec::new();
    partial.read_to_end(&mut response).unwrap();
    assert!(since.elapsed() < Duration::from_secs(6));
    let response: serde_json::Value = serde_json::from_slice(&response).unwrap();
    assert_eq!(response["ok"], false);
    assert_eq!(response["outcome"], "denied");
    drop(partial);

    let mut oversized = TcpStream::connect(address).unwrap();
    oversized.write_all(&vec![b'x'; 16 * 1024 + 1]).unwrap();
    oversized.shutdown(std::net::Shutdown::Write).unwrap();
    let mut response = Vec::new();
    oversized.read_to_end(&mut response).unwrap();
    let response: serde_json::Value = serde_json::from_slice(&response).unwrap();
    assert_eq!(response["ok"], false);
    assert_eq!(response["outcome"], "denied");
    worker.join().unwrap();
    assert!(
        !activation
            .resolve_persisted("socket-a", None)
            .unwrap()
            .enabled
    );
}

#[test]
fn eval_without_vault_is_denied_at_ipc_even_for_socket_owner() {
    let (service, activation) = make();
    activation
        .set_live_bot_policy("socket-a", "alice", Some("kind:self"), Some(true))
        .unwrap();
    assert_eq!(
        service.dispatch(&signed("eval-no-vault", "=/>eval 2+2")),
        ControlIpcOutcome::Denied
    );
}

#[test]
fn set_eval_without_vault_is_denied_even_for_socket_owner() {
    let (service, activation) = make();
    activation
        .set_live_bot_policy("socket-a", "alice", Some("kind:self"), Some(true))
        .unwrap();
    for (index, command) in ["=/>set eval", "=/>set eval rust", "=/>set eval js"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            service.dispatch(&signed(&format!("set-eval-no-vault-{index}"), command)),
            ControlIpcOutcome::Denied
        );
    }
}

#[test]
fn bare_status_keeps_chat_state_and_reports_unverified_vault_without_granting_rank() {
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener, TcpStream};
    let (service, _) = make();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let worker = std::thread::spawn(move || {
        for _ in 0..2 {
            let (stream, _) = listener.accept().unwrap();
            service.accept(stream).unwrap();
        }
    });
    for (id, command) in [
        ("status-full", "=/>status"),
        ("status-chat", "=/>status chat"),
    ] {
        let mut client = TcpStream::connect(addr).unwrap();
        client.write_all(&signed(id, command)).unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        let mut bytes = Vec::new();
        client.read_to_end(&mut bytes).unwrap();
        let response: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(response["outcome"], "applied");
        let body = response["message"].as_str().unwrap();
        assert!(body.contains("Estado del chat: BOT"));
        if command == "=/>status" {
            assert!(body.contains("Vault-Matter: No configurado"));
            assert!(body.contains("Rango: user (efectivo; asignación no verificada)"));
            assert!(body.contains("Antis: no disponibles"));
        } else {
            assert!(!body.contains("Vault-Matter:"));
        }
        assert_ne!(response["global_owner_verified"], true);
    }
    worker.join().unwrap();
}
