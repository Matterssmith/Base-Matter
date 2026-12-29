/*
 * Base-Matter — authenticated loopback transport for Rust WhatsApp controls.
 *
 * Créditos:
 * Hecho por Lournyx Matterssmith [Lou-Nyx].
 */
use crate::control::DispatchResult;
use crate::control_style::{ControlTheme, ControlThemes};
use crate::multibranch_protocol::{
    ReplyPayload, ReplyStatus, RuntimeBranch, SignedEvent, SignedReply,
};
use crate::whatsapp_bridge::{WhatsAppBridgeOutcome, WhatsAppControlBridge, WhatsAppControlFrame};
use anyhow::{bail, Result};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream},
    sync::Arc,
    time::{Duration, Instant},
};
const MAX_FRAME_BYTES: usize = 16 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum ControlIpcOutcome {
    Applied,
    Ignored,
    Duplicate,
    Denied,
}
impl ControlIpcOutcome {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Applied => "applied",
            Self::Ignored => "ignored",
            Self::Duplicate => "duplicate",
            Self::Denied => "denied",
        }
    }
    pub fn permitted(&self) -> bool {
        !matches!(self, Self::Denied)
    }
}
pub struct WhatsAppControlIpc {
    bridge: Arc<WhatsAppControlBridge>,
    themes: Arc<ControlThemes>,
    console_rank: bool,
}
impl WhatsAppControlIpc {
    pub fn new(bridge: Arc<WhatsAppControlBridge>) -> Self {
        Self {
            bridge,
            themes: Arc::new(ControlThemes::new(
                ControlTheme::new("Base-Matter", "base-matter", "✦")
                    .expect("Static Matterssmith theme must be valid"),
            )),
            console_rank: false,
        }
    }

    /// Compatibility helper for changing only the fallback style.
    pub fn with_theme(mut self, theme: ControlTheme) -> Self {
        self.themes = Arc::new(ControlThemes::new(theme));
        self
    }

    /// Share the exact scoped registry with the menu command.
    /// This guarantees that status, menu, audit and policy replies use
    /// the same selected theme for their verified chat scope.
    pub fn with_themes(mut self, themes: Arc<ControlThemes>) -> Self {
        self.themes = themes;
        self
    }

    /// Local diagnostic metadata; not part of any chat reply or permission.
    pub fn with_console_rank(mut self, enabled: bool) -> Self {
        self.console_rank = enabled;
        self
    }

    pub fn dispatch(&self, input: &[u8]) -> ControlIpcOutcome {
        if input.is_empty() || input.len() > MAX_FRAME_BYTES {
            return ControlIpcOutcome::Denied;
        }
        let frame = serde_json::from_slice::<WhatsAppControlFrame>(input).ok();
        self.dispatch_with_message(input, frame.as_ref()).0
    }

    fn dispatch_with_message(
        &self,
        input: &[u8],
        ping_frame: Option<&WhatsAppControlFrame>,
    ) -> (ControlIpcOutcome, Option<String>) {
        if input.is_empty() || input.len() > MAX_FRAME_BYTES {
            return (ControlIpcOutcome::Denied, None);
        }
        let Some(frame) = ping_frame else {
            return (ControlIpcOutcome::Denied, None);
        };

        // Rank probes are signed by the provider and are diagnostic only.
        // They do not dispatch commands, claim replay IDs or grant authority.
        if let Some(frame) = ping_frame {
            if frame.text == "\u{001f}matter-ping-rank" {
                return if self.console_rank && self.bridge.is_ping_rank_probe(frame) {
                    (ControlIpcOutcome::Applied, None)
                } else {
                    (ControlIpcOutcome::Denied, None)
                };
            }
        }
        // Ping uses the same authenticated bridge, but its reply is generated
        // by the provider. Avoid constructing discarded controller replies
        // or running presentation logic in the controller.
        let is_ping = ping_frame.is_some_and(|frame| frame.text.split_whitespace().eq(["=/>ping"]));
        if is_ping {
            let outcome = match self.bridge.ingest(frame) {
                Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Inactive))
                | Ok(WhatsAppBridgeOutcome::Ignored) => ControlIpcOutcome::Ignored,
                Ok(WhatsAppBridgeOutcome::Dispatched(_))
                | Ok(WhatsAppBridgeOutcome::AntiObserved) => ControlIpcOutcome::Applied,
                Ok(WhatsAppBridgeOutcome::Duplicate) => ControlIpcOutcome::Duplicate,
                Err(_) => ControlIpcOutcome::Denied,
            };
            return (outcome, None);
        }
        let result = match self.bridge.ingest(frame) {
            // This is a machine authorization token, not a chat response.
            // The bridge has already verified Vault, chat policy and replay.
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Extension {
                command,
                output,
            })) if command == "eval"
                && frame.text.split_whitespace().next() == Some("=/>eval")
                && matches!(
                    output.as_str(),
                    "MATTER_EVAL_AUTHORIZED_V2_RUST" | "MATTER_EVAL_AUTHORIZED_V2_JS"
                )
                || command == "exec"
                    && frame.text.split_whitespace().next() == Some("=/>exec")
                    && output == "MATTER_EXEC_GLOBAL_AUTHORIZED_V3"
                || command == "capture"
                    && frame.text.split_whitespace().next() == Some("=/>capture")
                    && output == "MATTER_CAPTURE_PRIMARY_AUTHORIZED_V1"
                || command == "capture-status"
                    && matches!(
                        frame.text.split_whitespace().collect::<Vec<_>>().as_slice(),
                        ["=/>status", "capture"]
                    )
                    && matches!(
                        output.as_str(),
                        "MATTER_CAPTURE_STATUS_GLOBAL_V1" | "MATTER_CAPTURE_STATUS_PUBLIC_V1"
                    )
                || command == "stop"
                    && frame.text == "\u{001f}matter-runtime-power:stop"
                    && output == "MATTER_RUNTIME_STOP_AUTHORIZED_V2"
                || command == "suspend"
                    && frame.text == "\u{001f}matter-runtime-power:suspend"
                    && output == "MATTER_RUNTIME_SUSPEND_AUTHORIZED_V1"
                || command == "hibernate"
                    && frame.text == "\u{001f}matter-runtime-power:hibernate"
                    && output == "MATTER_RUNTIME_HIBERNATE_AUTHORIZED_V1"
                || command == "tasks-bot"
                    && frame.text == "\u{001f}matter-runtime-power:tasks-bot"
                    && output == "MATTER_RUNTIME_TASKS_BOT_AUTHORIZED_V1"
                || command == "tasks-server"
                    && frame.text == "\u{001f}matter-runtime-power:tasks-server"
                    && output == "MATTER_RUNTIME_TASKS_SERVER_AUTHORIZED_V1"
                || command == "link"
                    && frame.text == "=/>link"
                    && output == "MATTER_LINK_CURRENT_V1"
                || command == "official-register"
                    && frame.text.starts_with("=/>set oficial ")
                    && output == "MATTER_LINK_REGISTER_V1"
                || command == "link"
                    && frame.text.starts_with("\u{001f}matter-official:")
                    && output == "MATTER_OFFICIAL_SAVED_V1"
                || command == "device"
                    && frame.text == "=/>device"
                    && output == "MATTER_DEVICE_AUTHORIZED_V1"
                || command == "start"
                    && frame.text == "\u{001f}matter-runtime-power:start"
                    && output == "MATTER_RUNTIME_START_AUTHORIZED_V1"
                || command == "status"
                    && frame.text == "\u{001f}matter-runtime-power:status"
                    && output == "MATTER_RUNTIME_STATUS_AUTHORIZED_V1"
                || command == "bot"
                    && frame.text.starts_with("\u{001f}matter-group-bot:status-")
                    && matches!(output.as_str(), "MATTER_GROUP_BOT_WARNING_V1" | "MATTER_GROUP_BOT_DENIED_V1") =>
            {
                return (ControlIpcOutcome::Applied, Some(output));
            }
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Extension {
                output, ..
            })) => (ControlIpcOutcome::Applied, Some(output)),
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Status {
                enabled, source, ..
            })) => (
                ControlIpcOutcome::Applied,
                Some(format!(
                    "Estado del chat: BOT {} (origen: {source:?}). {}",
                    if enabled { "ACTIVADO" } else { "APAGADO" },
                    if source == crate::activation::ActivationSource::PoweredOff {
                        "El socket está apagado."
                    } else {
                        "La activación respeta la política de este chat."
                    }
                )),
            ),
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Control {
                powered, ..
            })) => (
                ControlIpcOutcome::Applied,
                Some(format!(
                    "Socket {}. La política de comandos es independiente.",
                    if powered { "encendido" } else { "apagado" }
                )),
            ),
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::BotGlobalStatus {
                socket_powered, ..
            })) if frame.chat_jid.ends_with("@g.us") => (
                ControlIpcOutcome::Applied,
                Some(format!(
                    "Socket: {}\nLas políticas internas se consultan en privado.",
                    if socket_powered { "ENCENDIDO" } else { "APAGADO" }
                )),
            ),
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::BotGlobalStatus {
                socket_powered, default_policy, group_policy,
                private_policy, channel_policy, community_policy,
            })) => (
                ControlIpcOutcome::Applied,
                Some(format!(
                    "Configuración global del socket\nSocket: {}\nPredeterminado: {}\nGrupos: {}\nPrivados externos: {}\nCanales: {}\nAvisos comunitarios: {} (requiere metadatos verificados)\nEstas políticas NO conceden rangos.",
                    if socket_powered { "ENCENDIDO" } else { "APAGADO" },
                    format_policy(default_policy),
                    format_surface_policy(group_policy),
                    format_surface_policy(private_policy),
                    format_surface_policy(channel_policy),
                    format_surface_policy(community_policy),
                )),
            ),
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::BotPolicyChanged {
                scope, policy,
            })) => (
                ControlIpcOutcome::Applied,
                Some(format!(
                    "Política del bot para {scope}: {}.",
                    match policy {
                        Some(true) => "activada",
                        Some(false) => "desactivada",
                        None => "heredar",
                    }
                )),
            ),
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::GroupPolicyChanged {
                policy, ..
            })) => (
                ControlIpcOutcome::Applied,
                Some(format!(
                    "Política de grupo {}.",
                    match policy {
                        Some(true) => "habilitada",
                        Some(false) => "deshabilitada",
                        None => "heredada",
                    }
                )),
            ),
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::GroupStatus {
                enabled, source, ..
            })) => (
                ControlIpcOutcome::Applied,
                Some(format!(
                    "Estado del grupo: BOT {} (origen: {source:?}). {}",
                    if enabled { "ACTIVADO" } else { "APAGADO" },
                    if source == crate::activation::ActivationSource::PoweredOff {
                        "El socket está apagado; una política de grupo no lo enciende."
                    } else {
                        "El bot respeta la política de este chat."
                    }
                )),
            ),
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::SocketRoleChanged {
                role_id,
                changed,
                ..
            })) => (
                ControlIpcOutcome::Applied,
                Some(format!(
                    "Rango {} {} localmente. No concede permisos operativos todavía; Vault-Matter aún no sincronizado.",
                    role_id,
                    if changed { "actualizado" } else { "sin cambios" }
                )),
            ),
            Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Inactive)) => {
                (ControlIpcOutcome::Ignored, None)
            }
            Ok(WhatsAppBridgeOutcome::Dispatched(_)) => (ControlIpcOutcome::Applied, None),
            Ok(WhatsAppBridgeOutcome::Ignored) => (ControlIpcOutcome::Ignored, None),
            Ok(WhatsAppBridgeOutcome::AntiObserved) => {
                (ControlIpcOutcome::Applied, None)
            }
            Ok(WhatsAppBridgeOutcome::Duplicate) => (ControlIpcOutcome::Duplicate, None),
            Err(_) => (ControlIpcOutcome::Denied, None),
        };
        let (outcome, message) = result;
        // We select a template from the chat identifier ONLY after the
        // bridge has accepted and authenticated the signed frame.
        let authenticated_chat = if matches!(&outcome, ControlIpcOutcome::Applied) {
            ping_frame.map(|frame| frame.chat_jid.clone())
        } else {
            None
        };
        let authenticated_actor = if matches!(&outcome, ControlIpcOutcome::Applied) {
            ping_frame.map(|frame| {
                if frame.from_me {
                    frame.owner_jid.clone()
                } else {
                    frame.actor_id.clone()
                }
            })
        } else {
            None
        };
        // The HMAC bridge has already authenticated, replay-checked and
        // authorized the menu before we inspect this frame again.
        // Actor/JID are never derived from a message body or display name.
        let verified_root = if matches!(&outcome, ControlIpcOutcome::Applied) {
            ping_frame
                .filter(|frame| {
                    matches!(
                        frame.text.as_str(),
                        "=/>menu"
                            | "=/>menú"
                            | "=/>menu page 1"
                            | "=/>menu page 2"
                            | "=/>menu page 3"
                    )
                })
                .and_then(|frame| {
                    let owner = frame.from_me;
                    let alias = if owner {
                        format!("@{}", frame.actor_id.chars().take(24).collect::<String>())
                    } else {
                        "@usuario".to_owned()
                    };
                    let socket_alias = if owner {
                        frame.socket_id.chars().take(32).collect::<String>()
                    } else {
                        "Privado".to_owned()
                    };
                    self.themes
                        .render_verified_chat_root_for(
                            authenticated_chat.as_deref(),
                            authenticated_actor.as_deref(),
                            crate::menu::MenuViewer {
                                user: &alias,
                                role: if owner { "Owner del socket" } else { "Usuario" },
                                status: "ACTIVADO",
                                socket: &socket_alias,
                                socket_owner: owner,
                            },
                        )
                        .ok()
                })
        } else {
            None
        };
        // All successful replies use the same per-chat renderer.
        // A menu preformatted through that registry is idempotent.
        // Re-render admitted menu/help with the verified caller's preferences.
        // Explicitly unsupported user scopes must retain their denial text.
        let validated = verified_root
            .or_else(|| {
                if !matches!(&outcome, ControlIpcOutcome::Applied) || message.is_none() {
                    return None;
                }
                let frame = ping_frame?;
                let mut words = frame.text.split_whitespace();
                let kind = match words.next()? {
                    "=/>menu" | "=/>menú" => "menu",
                    "=/>help" | "=/>ayuda" | "=/>h" => "help",
                    _ => return None,
                };
                let args: Vec<_> = words.collect();
                if args.iter().any(|arg| {
                    matches!(
                        *arg,
                        "--user" | "--chat" | "--socket" | "--mod" | "--global" | "--quoted"
                    )
                }) {
                    return None;
                }
                let section = format!("{kind} {}", args.join(" "));
                self.themes
                    .render_for(
                        authenticated_chat.as_deref(),
                        authenticated_actor.as_deref(),
                        section.trim_end(),
                    )
                    .ok()
            })
            .or(message)
            .map(|body| {
                if matches!(&outcome, ControlIpcOutcome::Applied)
                    && crate::whatsapp_bridge::full_status_text(&frame.text)
                {
                    format!("{body}\n{}", self.bridge.status_details(frame))
                } else {
                    body
                }
            })
            .and_then(|body| {
                let status = ping_frame.is_some_and(|frame| {
                    crate::whatsapp_bridge::full_status_text(&frame.text)
                        || matches!(
                            frame.text.split_whitespace().next(),
                            Some("=/>status" | "=/>estado")
                        )
                });
                if status {
                    self.themes
                        .decorate_status_for(
                            authenticated_chat.as_deref(),
                            authenticated_actor.as_deref(),
                            &body,
                        )
                        .ok()
                } else {
                    self.themes
                        .decorate_for(
                            authenticated_chat.as_deref(),
                            authenticated_actor.as_deref(),
                            &body,
                        )
                        .ok()
                }
            })
            .filter(|body| {
                !body.is_empty()
                    && body.len() <= 3800
                    && !body.chars().any(|c| c.is_control() && c != '\n')
            });
        (outcome, validated)
    }

    /// Process one authenticated event through this isolated runtime's existing
    /// bridge. The branch and SHA are fixed by the listener, not supplied by chat.
    pub fn dispatch_runtime_event(
        &self,
        event: &SignedEvent,
        expected_branch: RuntimeBranch,
        expected_runtime_sha: &str,
    ) -> Result<SignedReply> {
        let frame = match self.bridge.translate_multibranch_event(
            event,
            expected_branch,
            expected_runtime_sha,
        ) {
            Ok(frame) => frame,
            Err(error) if error.to_string() == "branch_command_not_supported" => {
                return self.bridge.sign_multibranch_reply(ReplyPayload {
                    protocol_version: crate::multibranch_protocol::PROTOCOL_VERSION,
                    event_id: event.payload.event_id.clone(),
                    branch: expected_branch,
                    runtime_sha: expected_runtime_sha.to_owned(),
                    status: ReplyStatus::Failure,
                    response_text: None,
                    error_code: Some("branch_command_not_supported".to_owned()),
                });
            }
            Err(error) => return Err(error),
        };
        let input = serde_json::to_vec(&frame)?;
        let (outcome, message) = self.dispatch_with_message(&input, Some(&frame));
        let (status, response_text, error_code) = match outcome {
            ControlIpcOutcome::Applied => (
                ReplyStatus::Success,
                Some(serde_json::json!({"outcome":"applied","message":message}).to_string()),
                None,
            ),
            ControlIpcOutcome::Ignored => (ReplyStatus::Ignored, None, None),
            ControlIpcOutcome::Duplicate => (ReplyStatus::Duplicate, None, None),
            ControlIpcOutcome::Denied => (ReplyStatus::Failure, None, Some("denied".to_owned())),
        };
        self.bridge.sign_multibranch_reply(ReplyPayload {
            protocol_version: crate::multibranch_protocol::PROTOCOL_VERSION,
            event_id: event.payload.event_id.clone(),
            branch: expected_branch,
            runtime_sha: expected_runtime_sha.to_owned(),
            status,
            response_text,
            error_code,
        })
    }

    /// Handle one authenticated runtime event over the new protocol. The listener
    /// fixes branch and SHA; callers cannot select a different runtime in payload.
    pub fn accept_runtime(
        &self,
        mut stream: TcpStream,
        branch: RuntimeBranch,
        runtime_sha: &str,
    ) -> Result<()> {
        stream.set_nodelay(true)?;
        stream.set_write_timeout(Some(Duration::from_secs(3)))?;
        let deadline = Instant::now() + Duration::from_secs(4);
        let mut request = Vec::with_capacity(2048);
        let mut chunk = [0_u8; 2048];
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                bail!("Runtime IPC request deadline exceeded");
            }
            stream.set_read_timeout(Some(remaining.min(Duration::from_secs(1))))?;
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    if request.len() + n > MAX_FRAME_BYTES {
                        bail!("Runtime IPC request exceeds limit");
                    }
                    request.extend_from_slice(&chunk[..n]);
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.into()),
            }
        }
        let event: SignedEvent = serde_json::from_slice(&request)?;
        let reply = self.dispatch_runtime_event(&event, branch, runtime_sha)?;
        let encoded = serde_json::to_vec(&reply)?;
        if encoded.len() > MAX_FRAME_BYTES {
            bail!("Runtime IPC reply exceeds limit");
        }
        stream.write_all(&encoded)?;
        Ok(())
    }

    /// Start one branch-specific controller listener on loopback only.
    pub fn serve_runtime(
        &self,
        addr: SocketAddrV4,
        branch: RuntimeBranch,
        runtime_sha: &str,
    ) -> Result<()> {
        if *addr.ip() != Ipv4Addr::LOCALHOST || addr.port() == 0 {
            bail!("Runtime IPC must bind explicitly to local loopback");
        }
        if runtime_sha.len() != 40 || !runtime_sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            bail!("Invalid runtime build SHA");
        }
        let listener = TcpListener::bind(addr)?;
        for stream in listener.incoming().flatten() {
            let _ = self.accept_runtime(stream, branch, runtime_sha);
        }
        Ok(())
    }

    /// The provider must close its write half after sending one JSON frame.
    /// No HTTP server or public network listener is ever created.
    pub fn accept(&self, mut stream: TcpStream) -> Result<()> {
        stream.set_nodelay(true)?;
        stream.set_write_timeout(Some(Duration::from_secs(3)))?;
        let deadline = Instant::now() + Duration::from_secs(4);
        let mut request = Vec::with_capacity(2048);
        let mut response_frame = None;
        let mut chunk = [0_u8; 2048];
        let (result, message) = loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break (ControlIpcOutcome::Denied, None);
            }
            stream.set_read_timeout(Some(remaining.min(Duration::from_secs(1))))?;
            match stream.read(&mut chunk) {
                Ok(0) => {
                    response_frame = serde_json::from_slice::<WhatsAppControlFrame>(&request).ok();
                    break self.dispatch_with_message(&request, response_frame.as_ref());
                }
                Ok(n) => {
                    if request.len() + n > MAX_FRAME_BYTES {
                        break (ControlIpcOutcome::Denied, None);
                    }
                    request.extend_from_slice(&chunk[..n]);
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break (ControlIpcOutcome::Denied, None),
            }
        };
        // Ping has no controller message or menu metadata. Preserve the
        // effective response style and the existing independent rank probe.
        if let Some(frame) = response_frame.as_ref() {
            if frame.text.split_whitespace().eq(["=/>ping"]) {
                let mut response = serde_json::json!({
                    "ok": result.permitted(),
                    "outcome": result.as_str(),
                });
                if matches!(result, ControlIpcOutcome::Applied) {
                    response["ping_level"] = self.bridge.default_ping_level().into();
                    let actor = if frame.from_me {
                        &frame.owner_jid
                    } else {
                        &frame.actor_id
                    };
                    if let Ok(preferences) = self
                        .themes
                        .effective_preferences_for(Some(&frame.chat_jid), Some(actor))
                    {
                        response["response_style"] = preferences.style.as_str().into();
                    }
                }
                let encoded = serde_json::to_vec(&response)?;
                stream.write_all(&encoded)?;
                return Ok(());
            }
        }
        // Only the authenticated, replay-checked root menu receives
        // typed presentation metadata. Other IPC outcomes remain unchanged.
        let menu_mode = if matches!(&result, ControlIpcOutcome::Applied) {
            response_frame
                .as_ref()
                .filter(|frame| matches!(frame.text.as_str(), "=/>menu" | "=/>menú"))
                .and_then(|frame| {
                    self.bridge
                        .device_menu_mode(frame)
                        .or_else(|| self.themes.current_menu_mode().ok())
                })
        } else {
            None
        };
        let menu_items = if matches!(&result, ControlIpcOutcome::Applied) {
            response_frame
                .as_ref()
                .filter(|frame| {
                    matches!(
                        frame.text.split_whitespace().next(),
                        Some("=/>menu" | "=/>menú")
                    )
                })
                .and_then(|frame| {
                    let options = self
                        .themes
                        .effective_preferences(Some(&frame.chat_jid))
                        .ok()?;
                    Some(crate::menu::button_menu_items(
                        &frame.text,
                        options.language,
                    ))
                })
        } else {
            None
        };
        let mut response = if let Some(message) = message {
            if let Some(mode) = menu_mode {
                serde_json::json!({
                    "ok":result.permitted(),"outcome":result.as_str(),
                    "message":message,"menu_mode":mode.as_str(),
                })
            } else {
                serde_json::json!({
                    "ok":result.permitted(),"outcome":result.as_str(),"message":message,
                })
            }
        } else {
            serde_json::json!({
                "ok":result.permitted(),"outcome":result.as_str(),
            })
        };
        if let Some(items) = menu_items {
            if response.get("message").is_some() {
                response["menu_items"] = serde_json::Value::Array(items);
            }
        }
        // Only admitted commands whose presentation is built by the provider
        // need the effective style as typed metadata; it grants no authority.
        if matches!(result, ControlIpcOutcome::Applied) {
            if let Some(frame) = response_frame.as_ref() {
                let mut words = frame.text.split_whitespace();
                let command = words.next();
                if matches!(
                    command,
                    Some(
                        "=/>menu"
                            | "=/>menú"
                            | "=/>ping"
                            | "=/>start"
                            | "=/>add++"
                            | "=/>update"
                            | "=/>restart"
                            | "=/>reload"
                            | "=/>codex"
                    )
                ) || (command == Some("=/>set")
                    && matches!(
                        words.next(),
                        None | Some("update" | "alerts" | "--mod" | "--socket" | "--chat")
                    ))
                {
                    let actor = if frame.from_me {
                        &frame.owner_jid
                    } else {
                        &frame.actor_id
                    };
                    if let Ok(preferences) = self
                        .themes
                        .effective_preferences_for(Some(&frame.chat_jid), Some(actor))
                    {
                        response["response_style"] = preferences.style.as_str().into();
                    }
                }
            }
        }
        // A command denial can still originate from an authenticated global
        // owner. Do not infer rank from the dispatch result. Ignored commands
        // also receive independent rank diagnostics; passive observations and
        // duplicates still do not.
        // Bare status also uses this verified bit to gate private Capture totals.
        let full_status = matches!(result, ControlIpcOutcome::Applied)
            && response_frame
                .as_ref()
                .is_some_and(|frame| crate::whatsapp_bridge::full_status_text(&frame.text));
        if (self.console_rank || full_status)
            && matches!(
                result,
                ControlIpcOutcome::Applied | ControlIpcOutcome::Denied | ControlIpcOutcome::Ignored
            )
            && response_frame.as_ref().is_some_and(|frame| {
                !frame.text.split_whitespace().eq(["=/>ping"])
                    && self.bridge.console_global_owner(frame)
            })
        {
            response["global_owner_verified"] = serde_json::Value::Bool(true);
        }
        let encoded = serde_json::to_vec(&response)?;
        stream.write_all(&encoded)?;
        Ok(())
    }

    /// Reject public binds; one sequential worker bounds memory and CPU.
    pub fn serve(&self, addr: SocketAddrV4) -> Result<()> {
        if *addr.ip() != Ipv4Addr::LOCALHOST || addr.port() == 0 {
            bail!("WhatsApp control must bind explicitly to local loopback");
        }
        let listener = TcpListener::bind(addr)?;
        for stream in listener.incoming().flatten() {
            // Refusals never expose frame contents or secret material.
            let _ = self.accept(stream);
        }
        Ok(())
    }
}
fn format_policy(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "activado",
        Some(false) => "apagado",
        None => "sin predeterminado (denegar si no hay excepción)",
    }
}

fn format_surface_policy(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "activado explícitamente",
        Some(false) => "apagado explícitamente",
        None => "APAGADO por defecto (requiere habilitación expresa)",
    }
}

// Créditos:
// Hecho por Lournyx Matterssmith [Lou-Nyx].
