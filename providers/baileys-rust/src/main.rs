//! Authenticated Baileys transport with normal chat routing and optional restricted pilot.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

mod command_alerts;
mod runtime_pause;
mod console;
mod maintenance_report;
mod response_help;
mod eval;
mod terminal;
mod live_progress;
mod link_preview;
mod reconnect_targets;
mod role_mentions;
mod capture;
mod status_report;
use live_progress::send_text;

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
    admission::{admit_effective_text, admit_multibranch_event, message_text, ui_probe_text},
    multibranch::{self, BranchResult, RuntimeOutcome, Target},
    classic_template,
    control::{Config, ControlAck, SessionLease},
    ipc::deliver,
    ping::{effective_ping_mode, matter_ping_message, ping_request, plain_ping_message, PingMode, PingTiming},
    html_probe, native_menu_builder, rich_metadata, sdk_html_probe_builder, HtmlProbe,
    social_mati, social_mati_menu_builders, social_mati_probe_actions,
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
        ["=/>test"] | ["=/>test", "ui" | "row" | "html"] | ["=/>test", "html", "native" | "rich"] | ["=/>test", "legacy"] => true,
        ["=/>test", "row", "legacy"] => true,
        ["=/>test", "ack", "row" | "ui" | "legacy"]
        | ["=/>test", "ack", "row" | "legacy", "audio" | "mp4" | "link"]
        | ["=/>test", "ack", "ui", "a" | "b" | "one" | "two"] => true,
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
    text: &str,
    received_at: Instant,
    socket: Duration,
    trace: &console::Trace,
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
    let sent = if mode == PingMode::Quick {
        trace.send("TEXTO", Duration::from_secs(20),
            send_text(messages, chat, AnyMessageContent::Text(body), MessageGenerationOptions::default()))
            .await?.map_err(|_| anyhow!("Baileys ping send rejected"))?
    } else {
        trace.send("TEXTO", Duration::from_secs(20),
            messages.send_message(chat, AnyMessageContent::Text("\u{2800}".into()), MessageGenerationOptions::default()))
            .await?.map_err(|_| anyhow!("Baileys ping initial send rejected"))?
    };
    let send_finished = Instant::now();
    let effective = if text.split_whitespace().count() == 1 {
        match mode {
            PingMode::Quick => "=/>ping quick",
            PingMode::Total => "=/>ping 1",
            PingMode::General => "=/>ping 2",
            PingMode::Advanced => "=/>ping 3",
            PingMode::Detail => "=/>ping 4",
        }
    } else { text };
    response_help::remember(chat, effective, &sent);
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
    trace.send(
        "EDICIÓN", Duration::from_secs(20),
        send_text(messages, chat, AnyMessageContent::Text(timing.report(mode, plain)), options),
    ).await?.map_err(|_| anyhow!("Baileys ping edit rejected"))?;
    Ok(())
}

// Correlate only our outgoing messages. Never print IDs or untrusted raw error strings.
fn rich_error_code(error: &str) -> &str {
    if !error.is_empty() && error.len() <= 8 && error.bytes().all(|b| b.is_ascii_digit()) {
        error
    } else {
        "UNKNOWN"
    }
}
#[derive(Default)]
struct RichDiagnostics {
    pending: VecDeque<(String, String, &'static str)>,
    probe_acks: VecDeque<(String, String)>,
    ui_probes: VecDeque<(String, String, Instant)>,
    capture_cache: capture::Cache,
    capture_bots: capture::BotObservations,
}

impl RichDiagnostics {
    fn remember_ui_probe(&mut self, chat: &str, sender: &str, now: Instant) {
        if sender.is_empty() { return; }
        self.ui_probes.retain(|(c, s, at)| now.saturating_duration_since(*at) < Duration::from_secs(180) && !(c == chat && s == sender));
        if self.ui_probes.len() >= 128 { self.ui_probes.pop_front(); }
        self.ui_probes.push_back((chat.to_owned(), sender.to_owned(), now));
    }

    fn ui_probe_active(&self, chat: &str, sender: &str, now: Instant) -> bool {
        self.ui_probes.iter().any(|(c, s, at)| c == chat && s == sender && now.saturating_duration_since(*at) < Duration::from_secs(180))
    }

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

    fn observe(&mut self, event: &RecvEvent) -> Option<(String, String)> {
        if let RecvEvent::MessageAck { key, status, .. } = event {
            if *status != baileys_rs::proto::web_message_info::Status::ServerAck as i32 {
                return None;
            }
            let chat = key.remote_jid.as_deref()?;
            let id = key.id.as_deref()?;
            let kind = self.lookup(Some(chat), Some(id), key.from_me)?;
            let label = match kind {
                "HTML_TEST" => "HTML experimental",
                "HTML_NATIVE" => "HTML nativo",
                "RICH_CONTROL" => "Control AI Rich sin HTML",
                label if label.starts_with("RICH ") => label,
                _ => return None,
            };
            if self.probe_acks.iter().any(|(c, i)| c == chat && i == id) {
                return None;
            }
            if self.probe_acks.len() >= 128 { self.probe_acks.pop_front(); }
            self.probe_acks.push_back((chat.to_owned(), id.to_owned()));
            return Some((chat.to_owned(), format!("{label} · ACK del servidor confirmado. Esto no demuestra que el cliente muestre la tarjeta.")));
        }
        let (key, state) = match event {
            // Older SDKs emit BadAck even when the error attribute is empty or zero.
            RecvEvent::BadAck { key, error } if error.is_empty() || error == "0" => {
                (key, "SERVER_ACK")
            }
            RecvEvent::BadAck { key, error } => {
                let chat = key.remote_jid.as_deref()?;
                let id = key.id.as_deref()?;
                let kind = self.lookup(Some(chat), Some(id), key.from_me)?;
                let code = rich_error_code(error);
                println!("MATTER_BAILEYS_RICH={kind}:SERVER_REJECTED; CODE={code}; RENDER_UNVERIFIED");
                // Consume only this correlated failure so duplicates cannot send repeated notices.
                self.pending.retain(|(c, i, _)| c != chat || i != id);
                let label = match kind {
                    "HTML_TEST" => "HTML experimental",
                    "HTML_NATIVE" => "HTML nativo",
                    "RICH_CONTROL" => "Control AI Rich sin HTML",
                    "HTML_SHEET" => "Pantalla HTML embebida",
                    "HTML_MENU" => "Menú web",
                    "BUTTONS" => "Botones nativos",
                    "UI_TEST" => "Prueba UI nativa",
                    "ROW_TEST" => "Prueba ButtonsRow clásica",
                    "ROW_NATIVE" => "Prueba de tres botones NativeFlow",
                    label if label.starts_with("RICH ") => label,
                    _ => return None,
                };
                return Some((
                    chat.to_owned(),
                    format!("{label} · WhatsApp rechazó el envío (ACK: {code})."),
                ));
            }
            RecvEvent::MessageStatusUpdate { key, status, .. } => {
                use baileys_rs::proto::web_message_info::Status;
                let state = match *status {
                    x if x == Status::ServerAck as i32 => "SERVER_ACK",
                    x if x == Status::DeliveryAck as i32 => "DELIVERY_ACK",
                    x if x == Status::Read as i32 => "READ_ACK",
                    x if x == Status::Played as i32 => "PLAYED_ACK",
                    _ => return None,
                };
                (key, state)
            }
            RecvEvent::MessageReceiptUpdate { key, .. } => (key, "PARTICIPANT_RECEIPT"),
            _ => return None,
        };
        if let Some(kind) = self.lookup(key.remote_jid.as_deref(), key.id.as_deref(), key.from_me) {
            println!("MATTER_BAILEYS_RICH={kind}:{state}; RENDER_UNVERIFIED");
        }
        None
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

async fn send_alert_reaction(messages: &MessagesSocket, chat: &str, key: &WaMessageKey, emoji: &str, trace: Option<&console::Trace>) -> bool {
    let content = AnyMessageContent::React(ReactionInput {
        key: key.clone(),
        text: emoji.to_owned(),
        sender_timestamp_ms: None,
    });
    let future = messages.send_message(chat, content, MessageGenerationOptions::default());
    let label = if emoji.is_empty() { "REACCIÓN" .to_owned() } else { format!("REACCIÓN {emoji}") };
    let result = if let Some(trace) = trace {
        trace.send(&label, Duration::from_secs(8), future).await
    } else {
        timeout(Duration::from_secs(8), future).await
    };
    let sent = matches!(result, Ok(Ok(_)));
    if trace.is_none() { println!("MATTER_BAILEYS_REACTION={}", if sent { "SDK_RETURNED" } else { "UNCONFIRMED" }); }
    sent
}

async fn command_alert(
    messages: &MessagesSocket,
    config: &Config,
    chat: &str,
    key: &WaMessageKey,
    kind: AlertKind,
    processing: &mut bool,
    trace: Option<&console::Trace>,
) {
    let mode = command_alerts::mode(&config.session_db, kind);
    if trace.is_none() { println!("MATTER_BAILEYS_ALERT={kind:?}; MODE={mode:?}"); }
    if kind != AlertKind::Processing && mode != AlertMode::Reaction && *processing {
        let _ = send_alert_reaction(messages, chat, key, "", trace).await;
        *processing = false;
    }
    match mode {
        AlertMode::Off => {}
        AlertMode::Reaction => {
            if send_alert_reaction(messages, chat, key, kind.emoji(), trace).await {
                *processing = kind == AlertKind::Processing;
            }
        }
        AlertMode::Text => {
            let content = AnyMessageContent::Text(kind.message().to_owned());
            let future = send_text(messages, chat, content, MessageGenerationOptions::default());
            if let Some(trace) = trace { let _ = trace.send("AVISO", Duration::from_secs(8), future).await; }
            else { let _ = timeout(Duration::from_secs(8), future).await; }
        }
    }
}

fn maintenance_ipc_reason(error: &anyhow::Error) -> (&'static str, &'static str) {
    match ipc_alert(error) {
        AlertKind::Denied => ("DENIED", "El controlador denegó la solicitud; verifica Owner global y autoridad Vault."),
        AlertKind::Admission => ("TIMEOUT", "Tiempo de espera agotado al consultar el controlador o Vault."),
        _ if error.downcast_ref::<std::io::Error>().is_some() => ("TRANSPORT", "Conexión local al controlador fallida."),
        _ => ("INVALID_REPLY", "Respuesta del controlador no disponible o inválida."),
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

// The local supervisor accepts only fixed maintenance operations after authenticated IPC.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct MaintenanceTarget {
    chat: String,
    key: WaMessageKey,
    processing: bool,
    #[serde(default)]
    plain: bool,
    #[serde(default)]
    operation: String,
    #[serde(default)]
    previous: String,
    #[serde(default)]
    started_ms: u64,
}

// Separate sidecar preserves the old pending.json wire schema for rollback
// to a verified provider which rejects unknown JSON fields.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DeferredUpdate {
    started_ms: u64,
    previous: String,
    chat: String,
    message_id: String,
    body: String,
    #[serde(default)]
    candidate: Option<String>,
    #[serde(default)]
    announced_before_restart: bool,
}

fn deferred_update_matches(update: &DeferredUpdate, target: &MaintenanceTarget) -> bool {
    update.started_ms == target.started_ms
        && update.previous == target.previous
        && update.chat == target.chat
        && Some(update.message_id.as_str()) == target.key.id.as_deref()
        && update.candidate.as_deref().is_none_or(valid_revision)
        && update.body.len() <= 2400
        && !update.body.chars().any(|c| c.is_control() && c != '\n')
}

fn save_deferred_update(config: &Config, target: &MaintenanceTarget, body: String, candidate: String) -> Result<()> {
    use std::io::Write;
    let dir = maintenance_dir(config)?;
    let path = dir.join("update-report.json");
    let temporary = dir.join("update-report.tmp");
    let update = DeferredUpdate {
        started_ms: target.started_ms,
        previous: target.previous.clone(),
        chat: target.chat.clone(),
        message_id: target.key.id.clone().ok_or_else(|| anyhow!("Missing maintenance key"))?,
        body,
        candidate: Some(candidate),
        announced_before_restart: true,
    };
    if !deferred_update_matches(&update, target) { bail!("Invalid deferred Update"); }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let bytes = serde_json::to_vec(&update)?;
    let mut file = options.open(&temporary)?;
    if let Err(error) = file.write_all(&bytes).and_then(|_| file.sync_all()).and_then(|_| std::fs::rename(&temporary, &path)) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error.into());
    }
    Ok(())
}

fn read_deferred_update(dir: &std::path::Path, target: &MaintenanceTarget) -> Option<DeferredUpdate> {
    let path = dir.join("update-report.json");
    let meta = std::fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > 8192 { return None; }
    let update: DeferredUpdate = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    deferred_update_matches(&update, target).then_some(update)
}

struct UpdateJob {
    target: MaintenanceTarget,
    notice: live_progress::UpdateNotice,
    task: tokio::task::JoinHandle<Result<UpdateReport>>,
    phase: PathBuf,
    last_phase: String,
    phase_started: Instant,
    metadata_root: Option<PathBuf>,
    metadata_task: Option<tokio::task::JoinHandle<Result<UpdateReport>>>,
    live_report: Option<UpdateReport>,
    policy: String,
    started: std::time::SystemTime,
}

struct DeveloperJob {
    target: MaintenanceTarget,
    engine: Option<&'static str>,
    sender: String,
    notice: live_progress::Notice,
    title: &'static str,
    command: &'static str,
    task: tokio::task::JoinHandle<Result<eval::Outcome>>,
    progress: tokio::sync::mpsc::Receiver<String>,
    lines: Vec<String>,
    full_page: bool,
    pages: usize,
    omitted: usize,
    roll_pending: bool,
    published_lines: usize,
    send_failures: u8,
    progress_failed: bool,
    completed: Option<(Result<eval::Outcome>, u64)>,
}

impl DeveloperJob {
    fn line_limit(&self) -> usize {
        if self.command == "=/>exec" { 16 } else { 10 }
    }

    fn page_limit(&self) -> usize {
        if self.command == "=/>exec" { 256 } else { 20 }
    }

    fn collect(&mut self) {
        let limit = self.line_limit();
        while self.lines.len() < limit {
            match self.progress.try_recv() {
                Ok(line) => self.lines.push(line),
                Err(_) => break,
            }
        }
    }

    fn ready_to_finish(&self) -> bool {
        self.completed.is_some() && self.progress.is_empty()
            && (self.progress_failed || (!self.roll_pending && self.published_lines == self.lines.len()))
    }

    fn body(&self, state: &str) -> String {
        let elapsed = self.completed.as_ref().map(|(_, elapsed)| *elapsed)
            .unwrap_or_else(|| unix_ms().saturating_sub(self.target.started_ms));
        let mut body = format!("Estado: {state}\nDuración: {:.1}s", elapsed as f64 / 1000.0);
        body = eval::report_with_engine(self.engine, &body);
        if !self.lines.is_empty() {
            body.push_str("\nProgreso:");
            for line in &self.lines { body.push_str("\n"); body.push_str(line); }
        }
        body
    }

    async fn tick(&mut self, messages: &MessagesSocket) {
        if self.progress_failed || (self.full_page && self.pages >= self.page_limit()) {
            while self.progress.try_recv().is_ok() { self.omitted += 1; }
            return;
        }
        if self.full_page && !self.progress.is_empty() {
            self.lines.clear();
            self.published_lines = 0;
            self.full_page = false;
            self.roll_pending = true;
        }
        self.collect();
        if !self.roll_pending && self.published_lines == self.lines.len() {
            return;
        }
        let state = if self.completed.is_some() { "Enviando resultados" } else { "Ejecutando" };
        let sent = match maintenance_report::styled(self.title, &self.body(state), false) {
            Ok(body) => self.notice.publish(messages, &self.target.chat, &body, self.command, self.roll_pending).await.is_ok(),
            Err(_) => false,
        };
        if sent {
            if self.roll_pending { self.pages += 1; }
            self.roll_pending = false;
            self.published_lines = self.lines.len();
            self.full_page = self.lines.len() >= self.line_limit();
            self.send_failures = 0;
        } else {
            self.send_failures = self.send_failures.saturating_add(1);
            if self.send_failures >= 3 {
                self.omitted += self.lines.len().saturating_sub(self.published_lines);
                self.progress_failed = true;
                self.roll_pending = false;
            }
        }
    }
}

async fn finish_developer(messages: &MessagesSocket, config: &Config,
    diagnostics: &mut RichDiagnostics, mut job: DeveloperJob, outcome: Result<eval::Outcome>, elapsed_ms: u64) {
    // Completion is called only after the queued progress has been sent or
    // explicitly counted as omitted. Keep the real worker duration.
    let (result, mut kind) = match outcome {
        Ok(outcome) => {
            let kind = if let Some((sent, family)) = outcome.sent {
                if sent.key.from_me == Some(true) && sent.key.remote_jid.as_deref() == Some(job.target.chat.as_str()) {
                    if let Some(id) = sent.key.id.as_deref() { diagnostics.remember(&job.target.chat, id, family); }
                    if family == "HTML_SHEET" {
                        println!("MATTER_BAILEYS_RICH=HTML_SHEET:SDK_RETURNED; RENDER_UNVERIFIED");
                    }
                    if family == "UI_TEST" { diagnostics.remember_ui_probe(&job.target.chat, &job.sender, Instant::now()); }
                }
                AlertKind::HtmlUnverified
            } else { AlertKind::Success };
            (outcome.report, kind)
        }
        Err(error) => (format!("Estado: Error\nResultado: {}", eval::bounded(&error.to_string())), AlertKind::Error),
    };
    let mut body = format!("{}\nDuración: {:.2}s",
        eval::report_with_engine(job.engine, &result), elapsed_ms as f64 / 1000.0);
    if job.omitted > 0 {
        body.push_str(&format!("\nEventos adicionales no mostrados: {} (registro privado)", job.omitted));
    }
    let mut with_progress = body.clone();
    if job.command != "=/>exec" && !job.lines.is_empty() {
        with_progress.push_str("\nProgreso de esta página:");
        for line in &job.lines { with_progress.push('\n'); with_progress.push_str(line); }
    }
    let sent = match maintenance_report::styled(job.title, &with_progress, false) {
        Ok(report) if job.command == "=/>exec" && !job.lines.is_empty() =>
            job.notice.publish(messages, &job.target.chat, &report, job.command, true).await.is_ok(),
        Ok(report) => job.notice.finish(messages, &job.target.chat, &report, job.command).await.is_ok(),
        Err(_) => match maintenance_report::styled(job.title, &body, false) {
            Ok(report) => job.notice.publish(messages, &job.target.chat, &report, job.command, true).await.is_ok(),
            Err(_) => false,
        },
    };
    if !sent { kind = AlertKind::Error; }
    command_alert(messages, config, &job.target.chat, &job.target.key, kind, &mut job.target.processing, None).await;
}

// The SDK returning a generated message does not mean WhatsApp accepted it.
// Keep the supervisor request uncreated until a correlated server ACK arrives.
struct PendingActivation {
    target: MaintenanceTarget,
    update_body: String,
    candidate: String,
    notice_id: String,
    code: u8,
    deadline: tokio::time::Instant,
    final_message: String,
    continued: bool,
}

fn maintenance_ack(
    chat: &str, id: &str, tag: &str, class: Option<&str>,
    from: Option<&str>, received_id: Option<&str>, error: Option<&str>,
) -> Option<bool> {
    if tag != "ack" || class != Some("message") || from != Some(chat) || received_id != Some(id) {
        return None;
    }
    Some(matches!(error, None | Some("" | "0")))
}

fn maintenance_dir(config: &Config) -> Result<PathBuf> {
    if env::var("MATTER_WA_BAILEYS_MAINTENANCE").as_deref() != Ok("1") {
        bail!("Baileys maintenance supervisor unavailable");
    }
    let path = config.session_db.parent().ok_or_else(|| anyhow!("Missing state"))?.join("baileys-runtime-recovery");
    let meta = std::fs::symlink_metadata(&path)?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        bail!("Unsafe maintenance directory");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o077 != 0 {
            bail!("Unsafe maintenance permissions");
        }
    }
    Ok(path)
}

struct UpdateReport {
    before: String,
    after: String,
    commits: u64,
    files: maintenance_report::FileChanges,
    changes: Vec<String>,
    elapsed: Duration,
}

fn valid_revision(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn active_revision() -> String {
    env::var("MATTER_WA_BAILEYS_REVISION").ok().filter(|s| valid_revision(s)).unwrap_or_else(|| "desconocida".into())
}

fn short_revision(value: &str) -> &str {
    if valid_revision(value) { &value[..7] } else { "desconocida" }
}

fn unix_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis().min(u64::MAX as u128) as u64).unwrap_or(0)
}

fn fixed_command(program: &str, root: &std::path::Path) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    command.current_dir(root).env_clear();
    for name in ["HOME", "PATH", "USER", "LOGNAME", "LANG", "CARGO_HOME", "RUSTUP_HOME", "SSH_AUTH_SOCK"] {
        if let Some(value) = env::var_os(name) { command.env(name, value); }
    }
    command.env("GIT_TERMINAL_PROMPT", "0");
    command
}

fn git_report(root: &std::path::Path, args: &[&str]) -> Result<String> {
    let out = fixed_command("git", root).args(args).output()?;
    if !out.status.success() { bail!("Git report unavailable"); }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

// Compare committed descriptors, not commit subjects or the mutable worktree.
// Run only after a verified activation; failure to read the catalog never
// changes the maintenance result or the authenticated connection.
fn revision_command_catalog(root: &std::path::Path, revision: &str) -> Result<maintenance_report::CommandCatalog> {
    if !valid_revision(revision) {
        bail!("Invalid catalog revision");
    }
    let paths = git_report(root, &["ls-tree", "-r", "--name-only", revision, "--", "src/menu.rs", "src/menu/"])?;
    let objects: Vec<String> = paths.lines().filter(|path| {
        path.ends_with(".rs")
            && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/_.-".contains(&b))
    }).map(|path| format!("{revision}:{path}")).collect();
    if objects.is_empty() || objects.len() > 256 {
        bail!("Catalog unavailable");
    }
    let mut args = vec!["--no-pager", "show", "--no-ext-diff", "--no-textconv"];
    args.extend(objects.iter().map(String::as_str));
    let source = git_report(root, &args)?;
    let usages = maintenance_report::implemented_usages(&source);
    if usages.is_empty() {
        bail!("Catalog has no implemented usages");
    }
    let optional_source = |path: &str| -> Result<String> {
        let found = git_report(root, &["ls-tree", "--name-only", revision, "--", path])?;
        if found.trim() != path { return Ok(String::new()); }
        git_report(root, &["--no-pager", "show", "--no-ext-diff", "--no-textconv", &format!("{revision}:{path}")])
    };
    let aliases = maintenance_report::declared_aliases(&optional_source("providers/baileys-rust/src/command_grammar.rs")?);
    let behavior = maintenance_report::behavior_notes(&optional_source("docs/COMMAND_BEHAVIOR.tsv")?);
    Ok(maintenance_report::CommandCatalog { usages, aliases, behavior })
}

fn revision_files(root: &std::path::Path, previous: &str, active: &str) -> Result<maintenance_report::FileChanges> {
    if !valid_revision(previous) || !valid_revision(active) { bail!("Invalid file metadata revisions"); }
    let diff = git_report(root, &["diff", "--name-status", "-z", "--no-renames", "--no-ext-diff", previous, active, "--"])?;
    let tree = git_report(root, &["ls-tree", "-r", "--name-only", "-z", previous])?;
    maintenance_report::tracked_file_changes(&diff, &tree)
}

fn new_revision_details(root: &std::path::Path, previous: &str, active: &str) -> Result<(Option<maintenance_report::CommandChanges>, Option<maintenance_report::FileChanges>)> {
    if !root.is_absolute() || std::fs::canonicalize(root)? != root
        || !valid_revision(previous) || !valid_revision(active) || previous == active
        || !fixed_command("git", root).args(["merge-base", "--is-ancestor", previous, active]).status()?.success() {
        bail!("Unverified update report range");
    }
    let commands = revision_command_catalog(root, previous).and_then(|before| {
        revision_command_catalog(root, active).map(|after| maintenance_report::compare_commands(&before, &after))
    }).ok();
    let files = revision_files(root, previous, active).ok();
    Ok((commands, files))
}

#[derive(Debug)]
struct StageFailure {
    phase: &'static str,
    code: Option<i32>,
    candidate: Option<String>,
    detail: Option<String>,
}

impl std::fmt::Display for StageFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Verified update failed ({})", self.phase)
    }
}
impl std::error::Error for StageFailure {}

fn update_error_detail(value: &str, phase: &str) -> Option<String> {
    match (phase, value) {
        ("Integridad / snapshot", "EVAL_BUNDLE") => return Some("No se pudo preparar el conjunto de bibliotecas de Eval".into()),
        ("Pruebas / compilación", "CARGO") => return Some("Cargo falló sin diagnóstico Rust estructurado".into()),
        ("Pruebas / compilación", "RUSTC:NONE") => return Some("Error de compilación Rust sin código específico".into()),
        ("Pruebas / compilación", _) => {}
        _ => return None,
    }
    if let Some(code) = value.strip_prefix("RUSTC:") {
        if code.len() == 5 && code.starts_with('E') && code.as_bytes()[1..].iter().all(u8::is_ascii_digit) {
            return Some(format!("Error del compilador Rust {code}"));
        }
    }
    if let Some((count, test)) = value.strip_prefix("TEST:").and_then(|rest| rest.split_once(':')) {
        if count.is_empty() || count.len() > 6 || !count.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        let count = count.parse::<u32>().ok().filter(|count| *count > 0)?;
        return match test {
            "CLASSIC_TEMPLATE" => Some(format!("{count} prueba(s) fallida(s); classic_template::tests::maintenance_reports_use_the_compact_matter_design")),
            "OTHER" => Some(format!("{count} prueba(s) fallida(s); consulta el registro privado")),
            _ => None,
        };
    }
    None
}

fn update_test_context(value: &str) -> Option<String> {
    let (cause, names) = value.strip_prefix("TEST:")?.split_once(':')?;
    let cause = match cause {
        "ASSERTION" => "Una aserción no coincide con el resultado esperado",
        "PANIC" => "Una prueba produjo un panic",
        "UNKNOWN" => "Causa específica no clasificada",
        _ => return None,
    };
    let names = names.split(',').collect::<Vec<_>>();
    if names.is_empty() || names.len() > 3 || names.iter().any(|name| {
        name.is_empty() || name.len() > 96 || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || !name.as_bytes()[0].is_ascii_alphabetic() && name.as_bytes()[0] != b'_'
    }) { return None; }
    let tests = if names == ["UNKNOWN"] { "No identificado".to_owned() } else { names.join(", ") };
    Some(format!("Prueba(s): {tests}\nCausa: {cause}"))
}

fn parse_stage_failure(stderr: &[u8], code: Option<i32>) -> StageFailure {
    let mut failure = StageFailure { phase: "Preflight / verificación", code, candidate: None, detail: None };
    let text = String::from_utf8_lossy(stderr);
    for line in text.lines() {
        let Some(value) = line.strip_prefix("MATTER_UPDATE_FAILURE=") else { continue; };
        let Some((phase, candidate)) = value.split_once(':') else { continue; };
        failure.phase = match phase {
            "PREFLIGHT" => "Preflight / verificación",
            "FETCH" => "Git / descarga",
            "BUILD" => "Pruebas / compilación",
            "SNAPSHOT" => "Integridad / snapshot",
            "STAGE" => "Preparación / activación",
            _ => continue,
        };
        failure.candidate = valid_revision(candidate).then(|| candidate.to_owned());
    }
    if failure.candidate.is_some() {
        failure.detail = text.lines().filter_map(|line| line.strip_prefix("MATTER_UPDATE_DETAIL="))
            .filter_map(|value| update_error_detail(value, failure.phase)).last();
        if failure.phase == "Pruebas / compilación" && failure.detail.as_deref().is_some_and(|d| d.contains("prueba(s) fallida(s)")) {
            if let Some(context) = text.lines().filter_map(|line| line.strip_prefix("MATTER_UPDATE_CONTEXT=")).filter_map(update_test_context).last() {
                if let Some(detail) = &mut failure.detail {
                    detail.push('\n');
                    detail.push_str(&context);
                }
            }
        }
    }
    failure
}

fn stage_update(root: PathBuf) -> Result<UpdateReport> {
    let started = Instant::now();
    // Never interpolate command text into a process or pass bridge/Vault secrets.
    let helper = root.join("scripts/matter-baileys-maintenance.sh");
    if !root.is_absolute() || std::fs::canonicalize(&root)? != root
        || !std::fs::symlink_metadata(&helper)?.is_file() {
        bail!("Unsafe maintenance source");
    }
    let output = fixed_command("bash", &root).arg(&helper).arg("--stage-report").output()?;
    if !output.status.success() {
        return Err(parse_stage_failure(&output.stderr, output.status.code()).into());
    }
    let value = std::str::from_utf8(&output.stdout)?;
    let mut revisions = value.lines();
    let source_before = revisions.next().filter(|s| valid_revision(s)).ok_or_else(|| anyhow!("Missing source revision"))?;
    let after = revisions.next().filter(|s| valid_revision(s)).ok_or_else(|| anyhow!("Missing prepared revision"))?;
    if revisions.next().is_some() { bail!("Unexpected staged output"); }
    // The checkout may already contain rejected changes from a previous
    // update. Report all changes since the actual running verified version.
    let running = active_revision();
    let before = if valid_revision(&running) {
        if !fixed_command("git", &root).args(["merge-base", "--is-ancestor", running.as_str(), after]).status()?.success() {
            bail!("Active revision is not an ancestor of candidate");
        }
        running.as_str()
    } else {
        source_before
    };
    collect_update_report(&root, before, after, started)
}

fn collect_update_report(root: &std::path::Path, before: &str, after: &str, started: Instant) -> Result<UpdateReport> {
    let range = format!("{before}..{after}");
    let commits = git_report(root, &["rev-list", "--count", &range])?.trim().parse()?;
    let files = revision_files(root, before, after)?;
    let changes = git_report(root, &["--no-pager", "log", "--format=%h %cs %s", "-n", "5", &range])?.lines().map(|line| {
        line.chars().filter(|c| !c.is_control() && !matches!(*c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}')).take(96).collect::<String>()
    }).filter(|s| !s.is_empty()).enumerate().map(|(index, line)| {
        if index == 0 { format!("Último commit: {line}") } else { line }
    }).collect();
    Ok(UpdateReport { before: before.into(), after: after.into(), commits, files, changes, elapsed: started.elapsed() })
}

fn live_update_report(root: PathBuf, before: String) -> Result<UpdateReport> {
    let started = Instant::now();
    if !root.is_absolute() || std::fs::canonicalize(&root)? != root || !valid_revision(&before) {
        bail!("Unverified update metadata source");
    }
    let after = git_report(&root, &["rev-parse", "HEAD"])?;
    let after = after.trim();
    if !valid_revision(after) || !fixed_command("git", &root).args(["merge-base", "--is-ancestor", before.as_str(), after]).status()?.success() {
        bail!("Unverified update metadata revision");
    }
    collect_update_report(&root, &before, after, started)
}

fn request_maintenance(config: &Config, target: &MaintenanceTarget) -> Result<()> {
    use std::io::Write;
    let dir = maintenance_dir(config)?;
    if dir.join("result").exists() {
        bail!("Previous maintenance result pending");
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let path = dir.join("pending.json");
    let mut file = options.open(&path)?;
    let bytes = serde_json::to_vec(target)?;
    if let Err(error) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
        let _ = std::fs::remove_file(path);
        return Err(error.into());
    }
    Ok(())
}

async fn maintenance_send(messages: &MessagesSocket, chat: &str, body: String, command: &str) -> Result<WaMessageKey> {
    let sent = timeout(Duration::from_secs(20), live_progress::send_presented_text(messages, chat, body, MessageGenerationOptions::default(), command)).await?
        .map_err(|_| anyhow!("Maintenance report send rejected"))?;
    response_help::remember(chat, command, &sent);
    Ok(sent.key)
}

async fn maintenance_reply(messages: &MessagesSocket, chat: &str, body: String, command: &str) -> Result<()> {
    maintenance_send(messages, chat, body, command).await.map(|_| ())
}

async fn report_text(messages: &MessagesSocket, chat: &str, title: &str, body: &str, plain: bool) -> Result<()> {
    // Maintenance has its own official Matter frame, independent of menu style.
    let plain = plain && !matches!(title, "Update" | "Restart" | "Reload");
    let text = maintenance_report::styled(title, body, plain)?;
    let command = match title {
        "Update" => "=/>update", "Restart" => "=/>restart", "Reload" => "=/>reload",
        "Stop" => "=/>stop", "Start" => "=/>start",
        "Set Update" => "=/>set update", "Exec" => "=/>exec", "Eval" => "=/>eval", "Capture" => "=/>capture", _ => "",
    };
    maintenance_reply(messages, chat, text, command).await
}

fn clear_pending(config: &Config) {
    if let Ok(dir) = maintenance_dir(config) {
        let _ = std::fs::remove_file(dir.join("pending.json"));
        let _ = std::fs::remove_file(dir.join("update-report.json"));
    }
}

async fn activation_failed(messages: &MessagesSocket, config: &Config, mut target: MaintenanceTarget, reason: &'static str) {
    let title = if target.operation == "reload" { "Reload" } else { "Restart" };
    let body = format!("Estado: Fallido\nActivación: no iniciada\nMotivo: {reason}\nCódigo: preparado; reintenta =/>update");
    let _ = report_text(messages, &target.chat, title, &body, false).await;
    command_alert(messages, config, &target.chat, &target.key, AlertKind::Error, &mut target.processing, None).await;
}

async fn authorize_activation(messages: &MessagesSocket, config: &Config, pending: PendingActivation) -> u8 {
    let PendingActivation { target, update_body, candidate, code, .. } = pending;
    if request_maintenance(config, &target).is_err() {
        activation_failed(messages, config, target, "Estado privado de mantenimiento no disponible.").await;
        return 0;
    }
    if save_deferred_update(config, &target, update_body, candidate).is_err() {
        clear_pending(config);
        activation_failed(messages, config, target, "No se pudo conservar el informe de Update.").await;
        return 0;
    }
    println!("MATTER_BAILEYS_UPDATE_REPORT=SERVER_ACK");
    code
}

async fn finish_update(messages: &MessagesSocket, config: &Config, mut target: MaintenanceTarget, mut notice: live_progress::UpdateNotice, result: Result<UpdateReport>, last_phase: &str) -> Option<PendingActivation> {
    let active = active_revision();
    let mut activate = 0;
    let mut deferred_body = None;
    let mut terminal_notice = String::new();
    let (body, kind) = match result {
        Ok(report) => {
            let pending = report.after != active;
            let policy = maintenance_report::update_policy(&config.session_db);
            let action = match (pending, policy.as_deref()) {
                (true, Ok("restart")) => {
                    activate = 75;
                    maintenance_report::UpdateAction::Restart(format!(
                        "Estado: Reiniciando\nVersión anterior: {}\nVersión preparada: {}\nSesión: conservada.\nActivación: pendiente de reconexión",
                        short_revision(&active), short_revision(&report.after)
                    ))
                }
                (true, Ok("reload")) => {
                    activate = 77;
                    maintenance_report::UpdateAction::Reload(format!(
                        "Estado: Recargando\nÁmbito: socket actual\nVersión activa: {}\nSesión: conservada.\nCódigo nuevo: pendiente de =/>restart",
                        short_revision(&active)
                    ))
                }
                (true, Ok("manual")) => maintenance_report::UpdateAction::Note("Cambios de código: preparados, pendientes de activación\nReinicio: no realizado (manual)\nActivar: =/>restart".into()),
                (true, _) => maintenance_report::UpdateAction::Note("Cambios de código: preparados, pendientes de activación\nReinicio: bloqueado por política no disponible".into()),
                _ => maintenance_report::UpdateAction::Note("Cambios: versión preparada ya activa\nReinicio: no necesario".into()),
            };
            if activate == 0 {
                terminal_notice = if pending {
                    format!("Estado: Preparación completada\nVersión preparada: {}\nActivación: pendiente", short_revision(&report.after))
                } else {
                    format!("Estado: Actualización completada\nVersión activa: {}", short_revision(&active))
                };
            }
            let mut lines = vec![
                format!("Estado: {}", if report.commits > 0 { "Código actualizado" } else if pending { "Sin actualizaciones" } else { "Actualizado" }),
                "Rama: alpha".into(),
                maintenance_report::update_progress_bar(100),
                format!("Versión: {} → {}", short_revision(&report.before), short_revision(&report.after)),
                format!("Commits aplicados: {}", report.commits),
                report.files.summary(),
                format!("Versión en ejecución: {}", short_revision(&active)),
            ];
            if !report.changes.is_empty() {
                lines.push("Cambios (máx. 5):".into());
                lines.extend(report.changes.iter().map(|line| format!("• {line}")));
            }
            lines.push("Compilación: verificada".into());
            lines.push("Sesión: conservada".into());
            lines.push(format!("Duración: {}", maintenance_report::update_duration(report.elapsed.as_millis().min(u64::MAX as u128) as u64)));
            lines.push("Bot: Activo".into());
            let update_body = lines.join("\n");
            if activate != 0 { deferred_body = Some((update_body.clone(), report.after.clone())); }
            let text = maintenance_report::update_message(&update_body, Some("Integridad: OK\nPruebas: OK"), &action, false);
            (text, AlertKind::Success)
        }
        Err(error) => {
            let failure = error.downcast_ref::<StageFailure>();
            let phase = failure.map(|failure| failure.phase).unwrap_or("Preflight / verificación");
            terminal_notice = format!("Estado: Fallido\nEtapa: {phase}\nVersión activa: {}\nSesión: conservada\nConsulta el informe Update para el diagnóstico.", short_revision(&active));
            let mut lines = vec![
                "Estado: Fallido".to_owned(),
                maintenance_report::update_progress_bar(maintenance_report::update_phase_percent(last_phase).unwrap_or(0).max(maintenance_report::update_failure_percent(phase))),
                "Progreso interrumpido (hito alcanzado)".to_owned(),
                "Recuperación: versión activa conservada".to_owned(),
                "Sesión: conservada".to_owned(),
                format!("Versión activa: {}", short_revision(&active)),
                format!("Etapa: {phase}"),
            ];
            if let Some(failure) = failure {
                if let Some(code) = failure.code {
                    lines.push(format!("Código de salida: {code}"));
                }
                if let Some(candidate) = &failure.candidate {
                    lines.push(format!("Versión rechazada: {}", short_revision(candidate)));
                }
                if let Some(detail) = &failure.detail {
                    lines.push(format!("Detalle: {detail}"));
                } else {
                    lines.push("Detalle: sin diagnóstico estructurado; consulta update.log".into());
                }
            }
            lines.push("Registro privado: update.log".into());
            lines.push(format!("Duración: {}", maintenance_report::update_duration(unix_ms().saturating_sub(target.started_ms))));
            lines.push("Bot: Activo".into());
            let action = maintenance_report::UpdateAction::Note("Activación: cancelada".into());
            (maintenance_report::update_message(&lines.join("\n"), Some("Nueva versión: no verificada\nReinicio: no iniciado"), &action, false), AlertKind::Error)
        }
    };
    if activate != 0 {
        target.operation = if activate == 75 { "restart".into() } else { "reload".into() };
        target.plain = false;
        target.previous = active;
        // The main event loop remains live while we wait for the actual
        // message ACK. Do not persist pending.json or disconnect on SDK return.
        if let (Some((update_body, candidate)), Ok(message)) = (deferred_body, body) {
            if let Ok((key, fresh)) = notice.terminal(messages, &target.chat, &message).await {
                if key.from_me == Some(true) && key.remote_jid.as_deref() == Some(target.chat.as_str()) {
                    if let Some(notice_id) = key.id.filter(|id| !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)) {
                        println!("MATTER_BAILEYS_UPDATE_REPORT=WAITING_SERVER_ACK");
                        return Some(PendingActivation {
                            target, update_body, candidate, notice_id, code: activate,
                            deadline: tokio::time::Instant::now() + Duration::from_secs(20),
                            final_message: message, continued: fresh,
                        });
                    }
                }
            }
        }
        activation_failed(messages, config, target, "No se pudo verificar el envío del informe Update.").await;
        return None;
    }
    let (sent, fresh) = match body {
        Ok(body) => match notice.finish(messages, &target.chat, &body).await {
            Ok((_, fresh)) => (true, fresh),
            Err(_) => (false, false),
        },
        Err(_) => (false, false),
    };
    if activate == 0 {
        // A fresh full report already notifies the group. Otherwise send one
        // short independent notice, without a blank placeholder or edit.
        let notified = fresh || (!terminal_notice.is_empty() &&
            match maintenance_report::styled("Update", &terminal_notice, false) {
                Ok(body) => live_progress::update_message(messages, &target.chat, &body).await.is_ok(),
                Err(_) => false,
            });
        println!("MATTER_BAILEYS_UPDATE_NOTIFICATION={}", if notified { "SDK_RETURNED" } else { "UNCONFIRMED" });
        command_alert(messages, config, &target.chat, &target.key, if sent { kind } else { AlertKind::Error }, &mut target.processing, None).await;
    }
    println!("MATTER_BAILEYS_UPDATE_REPORT={}", if sent { "SDK_RETURNED" } else { "UNCONFIRMED" });
    None
}

async fn report_restart(messages: &MessagesSocket, config: &Config) -> Result<()> {
    let dir = maintenance_dir(config)?;
    let revision = env::var("MATTER_WA_BAILEYS_REVISION")?;
    if revision.len() != 40 || !revision.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("Invalid active revision");
    }
    let connected = dir.join("connected");
    if !connected.exists() {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&connected)?;
        file.write_all(revision.as_bytes())?;
        file.sync_all()?;
    }
    let pending = dir.join("pending.json");
    let result = dir.join("result");
    if !pending.exists() || !result.exists() {
        return Ok(());
    }
    for path in [&pending, &result] {
        let meta = std::fs::symlink_metadata(path)?;
        if !meta.is_file() || meta.len() > 4096 {
            bail!("Unsafe maintenance report");
        }
    }
    let mut target: MaintenanceTarget = serde_json::from_slice(&std::fs::read(&pending)?)?;
    let mut message = WaMessage::default();
    message.key = target.key.clone();
    if reaction_target(&message, &target.chat).is_none() {
        bail!("Invalid maintenance report target");
    }
    let state = std::fs::read_to_string(&result)?;
    let (mut label, mut kind) = match state.trim() {
        "restarted" => ("Estado: Completado", AlertKind::Success),
        "reloaded" => ("Estado: Recargado", AlertKind::Success),
        "recovered" | "failed" => ("Estado: Fallido\nRecuperación: versión anterior verificada", AlertKind::Error),
        "interrupted" => ("Estado: Interrumpido\nRecuperación: conexión actual", AlertKind::Admission),
        _ => bail!("Unknown maintenance result"),
    };
    let update = read_deferred_update(&dir, &target);
    let activation = update.as_ref().map(|report| maintenance_report::activation_result(state.trim(), report.candidate.as_deref(), &revision));
    if activation.is_some_and(|(_, verified)| !verified) && matches!(state.trim(), "restarted" | "reloaded") {
        label = "Estado: Activación sin confirmar";
        kind = AlertKind::Admission;
    }
    // Consume before sending: never replay an uncertain report automatically.
    std::fs::remove_file(&pending)?;
    std::fs::remove_file(&result)?;
    let _ = std::fs::remove_file(dir.join("update-report.json"));
    let title = if target.operation == "reload" || state.trim() == "reloaded" { "Reload" } else { "Restart" };
    let scope = if title == "Reload" { "Socket actual" } else { "Runtime Matter" };
    let duration = if target.started_ms > 0 { format!("\nDuración: {:.2}s", unix_ms().saturating_sub(target.started_ms) as f64 / 1000.0) } else { String::new() };
    let activation_line = activation.map(|(line, _)| format!("\n{line}")).unwrap_or_default();
    let body = format!("{label}\nÁmbito: {scope}\nControlador: activo\nWhatsApp: conectado\nSesión: conservada.\nVersión anterior: {}\nVersión activa: {}{activation_line}\nVerificación: conexión autenticada{duration}", short_revision(&target.previous), short_revision(&revision));
    let sent = if let Some(update) = update {
        if update.announced_before_restart {
            let (confirmation, verified) = maintenance_report::short_activation_confirmation(
                state.trim(), update.candidate.as_deref(), &revision, &target.previous, &target.operation,
            );
            kind = if verified { AlertKind::Success } else if matches!(state.trim(), "failed" | "recovered") { AlertKind::Error } else { AlertKind::Admission };
            let rendered = if verified && state.trim() == "restarted" && target.operation == "restart" {
                let previous = target.previous.clone();
                let active = revision.clone();
                let details = match env::var_os("MATTER_WA_BAILEYS_ROOT") {
                    Some(root) => {
                        let task = tokio::task::spawn_blocking(move || new_revision_details(&PathBuf::from(root), &previous, &active));
                        match timeout(Duration::from_secs(4), task).await {
                            Ok(Ok(Ok(commands))) => Some(commands),
                            _ => None,
                        }
                    }
                    None => None,
                };
                let (commands, files) = details.unwrap_or_default();
                maintenance_report::completed_update(commands.as_ref(), files.as_ref())
            } else {
                maintenance_report::styled(title, confirmation, false)
            };
            match rendered {
                Ok(report) => maintenance_reply(messages, &target.chat, report, "=/>update").await.is_ok(),
                Err(_) => false,
            }
        } else {
        // Compatibility with an in-flight update produced by an older build,
        // which did not announce the joined report before restarting.
        let action = if title == "Reload" {
            maintenance_report::UpdateAction::Reload(body)
        } else {
            maintenance_report::UpdateAction::Restart(body)
        };
        let update_body = if matches!(state.trim(), "restarted" | "reloaded") {
            update.body
        } else {
            // Distinguish a verified build from a failed activation.
            update.body.replacen("Estado: Código actualizado", "Estado: Fallido", 1)
        };
        match maintenance_report::update_message(&update_body, Some("Integridad: OK\nPruebas: OK"), &action, false) {
            Ok(message) => maintenance_reply(messages, &target.chat, message, "=/>update").await.is_ok(),
            Err(_) => false,
        }
        }
    } else {
        report_text(messages, &target.chat, title, &body, target.plain).await.is_ok()
    };
    let kind = if sent { kind } else { AlertKind::Error };
    command_alert(messages, config, &target.chat, &target.key, kind, &mut target.processing, None).await;
    Ok(())
}

fn visual_probe_status(label: &str) -> String {
    format!("{label}: SDK aceptó el envío; ACK y visualización sin verificar.")
}


async fn send_multibranch_results(
    messages: &MessagesSocket,
    chat: &str,
    quoted: &WaMessage,
    user_jid: Option<String>,
    results: Vec<BranchResult>,
) {
    for result in results {
        let branch_name = match result.branch {
            matter_baileys_rust::multibranch::Branch::Stable => "Stable",
            matter_baileys_rust::multibranch::Branch::Beta => "Beta",
            matter_baileys_rust::multibranch::Branch::Alpha => "Alpha",
        };
        let body = match result.outcome {
            RuntimeOutcome::Success(response) => {
                let Some(message) = serde_json::from_str::<serde_json::Value>(&response)
                    .ok()
                    .and_then(|value| value.get("message").and_then(serde_json::Value::as_str).map(str::to_owned))
                else {
                    continue;
                };
                if message.trim().is_empty() {
                    continue;
                }
                format!("{}{}", result.branch.marker(), message)
            }
            RuntimeOutcome::Failure(error) if error == "branch_command_not_supported" => {
                format!("{}Ese comando no está disponible en la rama {branch_name}.", result.branch.marker())
            }
            RuntimeOutcome::Failure(_) => {
                format!("{}Runtime {branch_name} no disponible.", result.branch.marker())
            }
            RuntimeOutcome::Ignored | RuntimeOutcome::Duplicate => continue,
        };
        let options = MessageGenerationOptions {
            quoted: Some(Box::new(quoted.clone())),
            user_jid: user_jid.clone(),
            ..Default::default()
        };
        match timeout(
            Duration::from_secs(10),
            send_text(messages, chat, AnyMessageContent::Text(body), options),
        )
        .await
        {
            Ok(Ok(_)) => {}
            _ => eprintln!("MATTER_MULTIBRANCH_REPLY_SEND=FAILED; BRANCH={branch_name}"),
        }
    }
}

async fn handle(
    messages: &Arc<MessagesSocket>,
    config: &Config,
    message: WaMessage,
    is_offline: bool,
    html: bool,
    buttons: bool,
    test_group: Option<&str>,
    normal: bool,
    diagnostics: &mut RichDiagnostics,
    update: &mut Option<UpdateJob>,
    developer: &mut Option<DeveloperJob>,
    activation_pending: bool,
    restart: &mut u8,
) -> Result<()> {
    let received_at = Instant::now();
    let status_probe = message_text(&message)
        .is_some_and(|text| runtime_pause::status_request(text) || text.trim() == "=/>start");
    let incoming_rich = message_text(&message).and_then(rich_metadata::matter_rich_probe_mode);
    if let Some(mode) = incoming_rich {
        println!("MATTER_BAILEYS_RICH_RECEIVED={}; MODE={}", if is_offline { "OFFLINE" } else { "LIVE" }, mode.label());
    }
    if is_offline {
        if !normal || !matter_baileys_rust::admission::recent_offline_status(&message, unix_ms() / 1000) {
            if status_probe { eprintln!("MATTER_BAILEYS_STATUS_ADMISSION=OFFLINE_HISTORY"); }
            if incoming_rich.is_some() { eprintln!("MATTER_BAILEYS_RICH_ADMISSION=OFFLINE_HISTORY"); }
            return Ok(());
        }
        println!("MATTER_BAILEYS_STATUS_ADMISSION=RECENT_OFFLINE_STATUS");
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
        if status_probe { eprintln!("MATTER_BAILEYS_STATUS_ADMISSION=DESTINATION_REJECTED"); }
        if incoming_rich.is_some() { eprintln!("MATTER_BAILEYS_RICH_ADMISSION=DESTINATION_REJECTED"); }
        return Ok(());
    };
    let sender = if chat.ends_with("@g.us") {
        message.key.participant.as_deref().and_then(matter_baileys_rust::admission::canonical_user).unwrap_or_default()
    } else if from_me { lid.clone().unwrap_or_else(|| pn.clone()) } else { chat.clone() };
    if normal && !is_offline && !runtime_pause::paused(&config.session_db) {
        diagnostics.capture_cache.observe(&chat, &message);
        // Observe incoming live messages before the Matter command filter.
        // Archive recognized source with chat scope, Rich structure and useful menus; never fetch links or execute code.
        if !from_me && !activation_pending {
            if let Some(prepared) = diagnostics.capture_bots.prepare(&chat, &sender, &message) {
                if let Some(key) = reaction_target(&message, &chat) {
                    // Deduplicate before sending any reaction. A repeated
                    // capture is a silent no-op, never a pink alert.
                    let state = capture::save(config, prepared).unwrap_or(capture::State::Error);
                    if let Some(emoji) = state.automatic_reaction() {
                        let detected = timeout(Duration::from_secs(2), send_alert_reaction(messages, &chat, &key, capture::State::Detected.emoji(), None)).await.unwrap_or(false);
                        let final_reaction = timeout(Duration::from_secs(2), send_alert_reaction(messages, &chat, &key, emoji, None)).await.unwrap_or(false);
                        println!("MATTER_CAPTURE_AUTO_STATE={state:?}; DETECTED_SDK={detected}; FINAL_SDK={final_reaction}");
                    }
                }
            }
        }
    }
    let Some(raw_text) = message_text(&message) else {
        return Ok(());
    };
    let raw_text = matter_baileys_rust::command_grammar::normalize(raw_text);
    let selection = if normal { multibranch::parse(raw_text) } else { None };
    let routed_command = selection
        .as_ref()
        .map(|selection| format!("=/>{}", selection.command));
    let pause_command = routed_command.as_deref().unwrap_or(raw_text);
    let suspended = normal && runtime_pause::paused(&config.session_db);
    let paused_status = suspended && runtime_pause::status_request(pause_command);
    let direct_power = if normal { runtime_pause::direct_action(pause_command) } else { None };
    if suspended && !runtime_pause::allows_command(pause_command) {
        if incoming_rich.is_some() { eprintln!("MATTER_BAILEYS_RICH_ADMISSION=RUNTIME_PAUSED"); }
        return Ok(());
    }
    if let Some(selection) = selection {
        if from_me {
            // The connected WhatsApp account is the bot transport, never proof
            // that the human global Owner issued a command.
            return Ok(());
        }
        if !is_offline {

                let tokens: Vec<_> = selection.command.split_whitespace().collect();
                if tokens.first() == Some(&"set") && tokens.get(1) == Some(&"branch") {
                    if selection.target == Target::All {
                        let warning = "C=/> no puede cambiar la configuración global; usa =/>set branch stable|beta|alpha.";
                        let _ = send_text(messages, &chat, AnyMessageContent::Text(warning.to_owned()), MessageGenerationOptions::default()).await;
                        return Ok(());
                    }
                    let branch = match tokens.as_slice() {
                        ["set", "branch", value] => matter_baileys_rust::multibranch::Branch::parse_name(value),
                        _ => None,
                    };
                    let Some(branch) = branch else {
                        let warning = "Uso: =/>set branch stable|beta|alpha";
                        let _ = send_text(messages, &chat, AnyMessageContent::Text(warning.to_owned()), MessageGenerationOptions::default()).await;
                        return Ok(());
                    };
                    let Some(mut event) = admit_multibranch_event(&message, &pn, lid.as_deref())? else {
                        return Ok(());
                    };
                    event.text = format!("=/>set branch {}", branch.as_str());
                    let reply = match config.runtime_registry.dispatch_control(
                        matter_baileys_rust::multibranch::Branch::Alpha,
                        event,
                    ).await {
                        Ok(reply) => reply,
                        Err(_) => {
                            let warning = "El plano de control Alpha no está disponible.";
                            let options = MessageGenerationOptions {
                                quoted: Some(Box::new(message.clone())),
                                user_jid: creds.me.as_ref().map(|me| me.id.clone()),
                                ..Default::default()
                            };
                            let _ = send_text(messages, &chat, AnyMessageContent::Text(warning.to_owned()), options).await;
                            return Ok(());
                        }
                    };
                    let token = reply.response_text
                        .as_deref()
                        .and_then(|response| serde_json::from_str::<serde_json::Value>(response).ok())
                        .and_then(|value| value.get("message").and_then(serde_json::Value::as_str).map(str::to_owned));
                    let expected = format!("MATTER_BRANCH_DEFAULT_SET_V1:{}", branch.as_str());
                    let body = if reply.status == matter_baileys_rust::multibranch_protocol::ReplyStatus::Success
                        && token.as_deref() == Some(expected.as_str())
                    {
                        config.runtime_registry.set_default_branch(branch)?;
                        format!("Rama predeterminada actualizada: {}.", branch.as_str())
                    } else {
                        "Vault-Matter no autorizó o no pudo guardar el cambio de rama.".to_owned()
                    };
                    let options = MessageGenerationOptions {
                        quoted: Some(Box::new(message.clone())),
                        user_jid: creds.me.as_ref().map(|me| me.id.clone()),
                        ..Default::default()
                    };
                    let _ = send_text(messages, &chat, AnyMessageContent::Text(body), options).await;
                    return Ok(());
                }
            let enabled = config.runtime_registry.enabled_branches()?;
            if enabled.is_empty() {
                if selection.target != Target::Default || !runtime_pause::status_request(pause_command) {
                    return Ok(());
                }
                // Global status remains available while all branch runtimes are disabled.
            } else {
                if selection.target == Target::All && !multibranch::fanout_safe(pause_command) {
                    let warning = "C=/> solo admite consultas de lectura; usa una rama individual para operaciones que modifican estado.";
                    let _ = send_text(messages, &chat, AnyMessageContent::Text(warning.to_owned()), MessageGenerationOptions::default()).await;
                    return Ok(());
                }
                let Some(mut event) = admit_multibranch_event(&message, &pn, lid.as_deref())? else {
                    return Ok(());
                };
                event.text = pause_command.to_owned();
                let results = config.runtime_registry.dispatch(selection.target, event).await?;
                send_multibranch_results(
                    messages,
                    &chat,
                    &message,
                    creds.me.as_ref().map(|me| me.id.clone()),
                    results,
                )
                .await;
                return Ok(());
            }
        }
    }
    let ui_probe_active = diagnostics.ui_probe_active(&chat, &sender, received_at);
    let text_fallback = ui_probe_active.then(|| ui_probe_text(raw_text)).flatten();
    let replay = if normal && raw_text.trim() == "=/>execute" {
        match matter_baileys_rust::admission::execute_quote(&message, &chat) {
            Ok(command) => Some(command),
            Err(error) => {
                let _ = send_text(messages, &chat, AnyMessageContent::Text(error.to_string()), MessageGenerationOptions::default()).await;
                return Ok(());
            }
        }
    } else { None };
    let text = replay.as_deref().unwrap_or_else(|| text_fallback.unwrap_or(raw_text));
    if text_fallback.is_some() {
        println!("MATTER_BAILEYS_SELECTION=UI_TEXT_FALLBACK_UNVERIFIED");
    }
    if (!normal && (!pilot_readonly(text) || text.split_whitespace().next() == Some("=/>all"))) || (chat.ends_with("@g.us") && text.split_whitespace().next() == Some("=/>vault")) {
        return Ok(());
    }
    let contextual_help = if replay.is_none() { response_help::lookup(&message, text, &chat) } else { None };
    let Some(mut frame) = admit_effective_text(config, &message, is_offline, &pn, lid.as_deref(),
        contextual_help.as_ref().map(|context| context.family), ui_probe_active, replay.as_deref())? else {
        if status_probe { eprintln!("MATTER_BAILEYS_STATUS_ADMISSION=FRAME_NOT_ADMITTED"); }
        if incoming_rich.is_some() { eprintln!("MATTER_BAILEYS_RICH_ADMISSION=FRAME_NOT_ADMITTED"); }
        return Ok(());
    };
    // Group role reads and grants are bound to current roster metadata.
    // Only a same-chat quoted reset to user may target a departed member;
    // the controller and Vault still independently verify global ownership.
    if normal && chat.ends_with("@g.us") {
        let words: Vec<_> = frame.text.split_whitespace().collect();
        let role_family = matches!(words.as_slice(),
            ["=/>roles", ..] | ["=/>ranking", ..] | ["=/>role", ..] | ["=/>set", "role", ..]);
        if role_family {
            let command = match words.as_slice() {
                ["=/>ranking", "on" | "off"] => frame.text.clone(),
                ["=/>roles"] | ["=/>roles", _] | ["=/>ranking"] | ["=/>ranking", _] => {
                    let verb = words[0];
                    let page = if words.len() == 1 { Some(1usize) } else { words[1].parse::<usize>().ok().filter(|n| (1..=1000).contains(n)) };
                    if words.as_slice() == ["=/>roles", "--global"] {
                        "=/>roles --global".to_owned()
                    } else if let Some(page) = page {
                        match timeout(Duration::from_secs(2), messages.socket.group_metadata(&chat)).await {
                            Ok(Ok(metadata)) if metadata.id == chat => {
                                let mut members: Vec<String> = metadata.participants.iter()
                                    .filter_map(|p| matter_baileys_rust::admission::canonical_user(p.lid.as_deref().unwrap_or(p.id.as_str())))
                                    .collect();
                                members.sort();
                                members.dedup();
                                let pages = members.len().div_ceil(20).max(1);
                                if page > pages { format!("{verb} --invalid-page") } else {
                                    let ids = members.iter().skip((page - 1) * 20).take(20).cloned().collect::<Vec<_>>().join(" ");
                                    format!("{verb} --members {page} {pages} {ids}")
                                }
                            }
                            _ => format!("{verb} --unverified"),
                        }
                    } else { format!("{verb} --invalid-page") }
                }
                ["=/>role", target] | ["=/>set", "role", target, _] => {
                    let departed_reset = replay.is_none()
                        && words.as_slice() == ["=/>set", "role", *target, "user"]
                        && matter_baileys_rust::admission::departed_role_reset(&message, raw_text, &chat, target);
                    match timeout(Duration::from_secs(2), messages.socket.group_metadata(&chat)).await {
                        Ok(Ok(metadata)) if metadata.id == chat => {
                            let mut matches = metadata.participants.iter().filter(|p| {
                                [Some(p.id.as_str()), p.phone_number.as_deref(), p.lid.as_deref()]
                                    .into_iter().flatten().any(|id| matter_baileys_rust::admission::canonical_user(id).as_deref() == Some(*target))
                            });
                            match (matches.next(), matches.next()) {
                                (Some(p), None) => {
                                    if let Some(id) = matter_baileys_rust::admission::canonical_user(p.lid.as_deref().unwrap_or(p.id.as_str())) {
                                        if words.len() == 2 { format!("=/>role {id}") } else { format!("=/>set role {id} {}", words[3]) }
                                    } else { "=/>role --unverified".to_owned() }
                                }
                                (None, None) if departed_reset => frame.text.clone(),
                                _ => "=/>role --unverified".to_owned(),
                            }
                        }
                        // An unavailable roster cannot grant or disclose roles.
                        // The exact quoted identity can only be reset by Vault.
                        Err(_) | Ok(Err(_)) if departed_reset => frame.text.clone(),
                        _ => "=/>role --unverified".to_owned(),
                    }
                }
                ["=/>role"] | ["=/>set", "role"] => frame.text.clone(),
                _ => "=/>roles --invalid-page".to_owned(),
            };
            frame.text = command;
            frame.signature = matter_baileys_rust::control::sign_frame(&frame, &config.bridge_key)?;
        }
    } else if frame.text.split_whitespace().take(2).eq(["=/>roles", "--members"]) {
        return Ok(());
    }
    if let Some(action) = direct_power {
        frame.text = format!("\u{001f}matter-runtime-power:{action}");
        frame.signature = matter_baileys_rust::control::sign_frame(&frame, &config.bridge_key)?;
        let ack = deliver(config.bridge_addr, &frame, None, None, None).await;
        let token = match action {
            "stop" => "MATTER_RUNTIME_STOP_AUTHORIZED_V2",
            "suspend" => "MATTER_RUNTIME_SUSPEND_AUTHORIZED_V1",
            "hibernate" => "MATTER_RUNTIME_HIBERNATE_AUTHORIZED_V1",
            "tasks-bot" => "MATTER_RUNTIME_TASKS_BOT_AUTHORIZED_V1",
            "tasks-server" => "MATTER_RUNTIME_TASKS_SERVER_AUTHORIZED_V1",
            _ => "MATTER_RUNTIME_START_AUTHORIZED_V1",
        };
        if !matches!(ack, Ok(ControlAck::AppliedWithMessage(value)) if value == token) {
            // Suspended runtime stays silent for unauthorized requests.
            return Ok(());
        }
        let options = MessageGenerationOptions { quoted: Some(Box::new(message.clone())), user_jid: creds.me.as_ref().map(|m| m.id.clone()), ..Default::default() };
        if matches!(action, "tasks-bot" | "tasks-server") {
            let body = if action == "tasks-bot" {
                let build = update.as_ref().map_or("Inactivo", |job| if job.task.is_finished() { "Finalizando" } else { "En curso" });
                let dev = developer.as_ref().map_or("Inactivo", |job| if job.task.is_finished() { "Finalizando" } else { job.title });
                format!("Tasks · Bot\nRuntime: {}\nUpdate: {build}\nEval / Exec: {dev}\nActivación: {}\nWhatsApp: conectado\nCapture: {}\nControl de conexión: activo", runtime_pause::state_label(&config.session_db), if activation_pending { "Pendiente" } else { "Inactiva" }, if suspended { "Pausado" } else { "Automático" })
            } else { server_tasks() };
            let _ = timeout(Duration::from_secs(10), messages.send_message(&chat, AnyMessageContent::Text(body), options)).await;
            return Ok(());
        }
        if update.is_some() || developer.is_some() || activation_pending {
            let _ = timeout(Duration::from_secs(10), messages.send_message(&chat, AnyMessageContent::Text("Estado: Bloqueado\nOperación de mantenimiento o desarrollo en curso.".into()), options)).await;
            return Ok(());
        }
        let body = match action {
            "stop" => {
                runtime_pause::set_stopped(&config.session_db, true)?;
                runtime_pause::set(&config.session_db, true)?;
                runtime_pause::set_hibernation(&config.session_db, false)?;
                *diagnostics = RichDiagnostics::default();
                "Stop\nEstado: Detenido (STOP)\nConexión de diagnóstico: conservada\nComandos normales: bloqueados\nStatus: disponible\nReactivar: =/>start\nStop y stop full: Owner principal."
            }
            "suspend" => {
                runtime_pause::set(&config.session_db, true)?;
                runtime_pause::set_hibernation(&config.session_db, false)?;
                runtime_pause::set_stopped(&config.session_db, false)?;
                "Suspend\nEstado: Suspendido\nConexión: conservada\nComandos: bloqueados\nReactivar: =/>start"
            }
            "hibernate" => {
                runtime_pause::set(&config.session_db, true)?;
                runtime_pause::set_hibernation(&config.session_db, true)?;
                runtime_pause::set_stopped(&config.session_db, false)?;
                *diagnostics = RichDiagnostics::default();
                "Hibernate\nEstado: Hibernando\nCaches de diagnóstico: liberadas\nConexión mínima: conservada\nReactivar: =/>start\nServidor: no suspendido"
            }
            _ => {
                runtime_pause::set_hibernation(&config.session_db, false)?;
                runtime_pause::set(&config.session_db, false)?;
                runtime_pause::set_stopped(&config.session_db, false)?;
                "Start\nEstado: Activo\nConexión: conservada\nComandos: permisos habituales"
            }
        };
        let _ = timeout(Duration::from_secs(10), messages.send_message(&chat, AnyMessageContent::Text(body.into()), options)).await;
        println!("MATTER_BAILEYS_RUNTIME_ACTION={action}");
        return Ok(());
    }
    // Bind quoted code to the authenticated sender's signed command before IPC.
    // Invalid quote errors are reported only after the normal Eval authorization.
    let eval_reply = if normal && replay.is_none() {
        matter_baileys_rust::admission::eval_reply_command(&message, text, &chat)
    } else { Ok(None) };
    if let Ok(Some(resolved)) = &eval_reply {
        frame.text = resolved.clone();
        frame.signature = matter_baileys_rust::control::sign_frame(&frame, &config.bridge_key)?;
    }
    // Group power is reaction-only, scoped to a quoted message of this socket.
    let group_power = normal && chat.ends_with("@g.us")
        && matter_baileys_rust::admission::group_bot_command(text);
    if group_power {
        let target = matter_baileys_rust::admission::group_bot_reply_target(
            &message, &chat, &pn, lid.as_deref()
        );
        let valid = target == Some(true);
        let kind = if !valid {
            "status-invalid"
        } else if frame.from_me {
            "status-owner"
        } else {
            match timeout(Duration::from_secs(2), messages.socket.group_metadata(&chat)).await {
                Ok(Ok(metadata)) if metadata.id == chat =>
                    if matter_baileys_rust::admission::group_admin(&sender, &metadata.participants) {
                        "status-admin"
                    } else { "status-member" },
                _ => "status-unverified",
            }
        };
        let command = text.split_whitespace().collect::<Vec<_>>().join(" ");
        frame.text = format!("\u{001f}matter-group-bot:{kind}:{command}");
        frame.signature = matter_baileys_rust::control::sign_frame(&frame, &config.bridge_key)?;
    }
    // Sign only a provider-resolved status subject. The original actor and
    // message ID remain intact for permissions, replay protection and Capture.
    let full_status = normal && runtime_pause::bare_status_request(&frame.text);
    let mut status_device = capture::device_label(message.key.id.as_deref());
    let mut status_subject = "Ejecutor";
    if full_status && replay.is_none() {
        match matter_baileys_rust::admission::status_quote(&message, &chat) {
            Ok(None) => {}
            Ok(Some((id, participant))) => {
                status_device = capture::device_label(Some(&id));
                let own = participant == pn || lid.as_deref() == Some(participant.as_str());
                status_subject = if own { "Mensaje citado · cuenta del bot" } else { "Mensaje citado" };
                let target = if own && !chat.ends_with("@g.us") {
                    Some(pn.clone())
                } else if chat.ends_with("@g.us") {
                    // Match only a unique member; never query an arbitrary ID.
                    match timeout(Duration::from_secs(2), messages.socket.group_metadata(&chat)).await {
                        Ok(Ok(metadata)) if metadata.id == chat => {
                            let mut matches = metadata.participants.iter().filter(|p| {
                                [Some(p.id.as_str()), p.phone_number.as_deref(), p.lid.as_deref()]
                                    .into_iter().flatten().any(|jid| matter_baileys_rust::admission::canonical_user(jid).as_deref() == Some(participant.as_str()))
                            });
                            match (matches.next(), matches.next()) {
                                (Some(p), None) => matter_baileys_rust::admission::canonical_user(p.lid.as_deref().unwrap_or(p.id.as_str())),
                                _ => None,
                            }
                        }
                        _ => None,
                    }
                } else if participant == chat { Some(participant) } else { None };
                frame.text = format!("\u{001f}matter-status-reply:{}", target.as_deref().unwrap_or("unverified"));
                frame.signature = matter_baileys_rust::control::sign_frame(&frame, &config.bridge_key)?;
            }
            Err(_) => {
                status_device = "Desconocido";
                status_subject = "Mensaje citado · no verificado";
                frame.text = "\u{001f}matter-status-reply:unverified".to_owned();
                frame.signature = matter_baileys_rust::control::sign_frame(&frame, &config.bridge_key)?;
            }
        }
    }
    // Bare unquoted Capture is help, not a primary-owner archival request.
    if normal && replay.is_none() && frame.text.trim() == "=/>capture" && !capture::has_quote(&message) {
        frame.text = "=/>capture help".to_owned();
        frame.signature = matter_baileys_rust::control::sign_frame(&frame, &config.bridge_key)?;
    }
    // Fixed Rich diagnostics were canonicalized before signing by admission.
    // Keep the original text for local dispatch; never sign a second frame.
    if normal && replay.is_none() && rich_metadata::matter_rich_probe_mode(text).is_some() {
        println!("MATTER_BAILEYS_RICH_ADMISSION=SIGNED_HTML_TEST");
    }
    let trace = console::Trace::new(received_at);
    let key = reaction_target(&message, &chat);
    let mut global_owner = false;
    let mut buttons_sent = false;
    let mut processing = false;
    let mut plain = false;
    let mut level = None;
    let ipc_started = Instant::now();
    let ack = match deliver(config.bridge_addr, &frame, Some(&mut global_owner), Some(&mut plain), Some(&mut level)).await {
        Ok(ack) => ack,
        Err(error) => {
            let ipc_elapsed_on_error = ipc_started.elapsed().as_millis();
            if group_power {
                if !frame.text.starts_with("\u{001f}matter-group-bot:status-invalid:") {
                    if let Some(key) = &key {
                        let emoji = if matches!(ipc_alert(&error), AlertKind::Denied) { "❌" } else { "⚠️" };
                        let _ = send_alert_reaction(messages, &chat, key, emoji, Some(&trace)).await;
                    }
                }
                return Ok(());
            }
            // A fresh, signed live bare Status can report only local runtime
            // availability when the controller cannot supply the full report.
            // Historical requests never fall back without its replay claim.
            if full_status && !is_offline {
                let body = format!("Status\nRuntime global: {}\nConexión WhatsApp: activa\nControlador / Vault: consulta completa no disponible\nRango y configuración: no verificados", runtime_pause::state_label(&config.session_db));
                let options = MessageGenerationOptions { quoted: Some(Box::new(message.clone())), user_jid: creds.me.as_ref().map(|m| m.id.clone()), ..Default::default() };
                let _ = timeout(Duration::from_secs(20), send_text(messages, &chat, AnyMessageContent::Text(body), options)).await;
                eprintln!("MATTER_BAILEYS_STATUS_ADMISSION=LIMITED_LOCAL");
                return Ok(());
            }
            // No text fallback or status disclosure before Capture authorization.
            if frame.text.split_whitespace().next() == Some("=/>capture") || capture::is_status(&frame.text) {
                if frame.text.split_whitespace().next() == Some("=/>capture")
                    && (!capture::is_capture(&frame.text) || capture::is_help(&frame.text, capture::has_quote(&message))) {
                    if let Ok(body) = maintenance_report::styled("Capture", "Estado: Bloqueado\nMotivo: autorización de Vault-Matter o controlador no disponible.\nNo se mostró contenido.", false) {
                        let _ = timeout(Duration::from_secs(10), messages.send_message(&chat, AnyMessageContent::Text(body), MessageGenerationOptions::default())).await;
                    }
                }
                return Err(error);
            }
            if normal && (frame.text.split_whitespace().next() == Some("=/>link") || frame.text.split_whitespace().take(2).eq(["=/>set", "oficial"])) {
                let options = MessageGenerationOptions { quoted: Some(Box::new(message.clone())), user_jid: creds.me.as_ref().map(|m| m.id.clone()), ..Default::default() };
                let _ = timeout(Duration::from_secs(10), messages.send_message(&chat, AnyMessageContent::Text("Link\nConsulta no autorizada o Vault-Matter no disponible. No se mostró ningún enlace privado.".into()), options)).await;
                return Ok(());
            }
            if normal && matches!(frame.text.trim(), "=/>update" | "=/>restart" | "=/>reload") {
                let title = match frame.text.trim() { "=/>update" => "Update", "=/>reload" => "Reload", _ => "Restart" };
                let (category, reason) = maintenance_ipc_reason(&error);
                eprintln!("MATTER_MAINTENANCE_ADMISSION={category}; IPC_MS={ipc_elapsed_on_error}");
                let body = format!("Estado: Bloqueado\nMotivo: {reason}\nIPC: {ipc_elapsed_on_error} ms\nNo se inició el mantenimiento.");
                let _ = report_text(messages, &chat, title, &body, false).await;
            }
            if normal && matches!(frame.text.split_whitespace().next(), Some("=/>exec" | "=/>eval")) {
                let exec = frame.text.split_whitespace().next() == Some("=/>exec");
                let title = if exec { "Exec" } else { "Eval" };
                let body = if exec {
                    "Estado: Bloqueado\nMotivo: autorización de Owner global o controlador no disponible.\nNo se ejecutó ninguna orden."
                } else {
                    "Estado: Bloqueado\nMotivo: autorización de Owner global o co-owner del ámbito actual, o controlador no disponible.\nNo se ejecutó código."
                };
                let body = eval::report_with_engine(eval::command_engine(&frame.text, false), body);
                if report_text(messages, &chat, title, &body, plain).await.is_err() {
                    eprintln!("MATTER_DEVELOPER_DENIAL_REPORT=SDK_FAILED");
                } else {
                    eprintln!("MATTER_DEVELOPER_DENIAL_REPORT=SDK_RETURNED");
                }
            }
            if let Some(key) = &key {
                command_alert(messages, config, &chat, key, ipc_alert(&error), &mut processing, Some(&trace)).await;
            }
            let state = match ipc_alert(&error) { AlertKind::Denied => "DENEGADO", AlertKind::Admission => "INCIERTO", _ => "FALLO" };
            let ipc = format!("FALLÓ {}ms", ipc_elapsed_on_error);
            trace.finish(&messages.socket, &message, text, &chat, &sender, global_owner, frame.from_me, &ipc, state, false).await;
            return Err(error);
        }
    };
    if normal && replay.is_none() && matches!(&ack, ControlAck::AppliedWithMessage(token) if matches!(token.as_str(), "MATTER_LINK_CURRENT_V1" | "MATTER_LINK_REGISTER_V1")) {
        let register = matches!(&ack, ControlAck::AppliedWithMessage(token) if token == "MATTER_LINK_REGISTER_V1");
        let body = if chat.ends_with("@g.us") {
            match timeout(Duration::from_secs(5), messages.socket.group_invite_code(&chat)).await {
                Ok(Ok(Some(code))) if (6..=100).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)) => {
                    let url = format!("https://chat.whatsapp.com/{code}");
                    let name = if register { frame.text.split_whitespace().nth(2).unwrap_or("-") } else { "-" };
                    // Distinct replay key; this internal request binds a fresh SDK
                    // result to the original authenticated group and owner.
                    let mut save = frame.clone();
                    save.text = format!("\u{001f}matter-official:{name}:{url}");
                    save.message_id = format!("{}:official", frame.message_id);
                    let saved = if save.message_id.len() <= 256 {
                        save.signature = matter_baileys_rust::control::sign_frame(&save, &config.bridge_key)?;
                        matches!(deliver(config.bridge_addr, &save, None, None, None).await, Ok(ControlAck::AppliedWithMessage(token)) if token == "MATTER_OFFICIAL_SAVED_V1")
                    } else { false };
                    if register && !saved { "Link\nNo se confirmó el registro en Vault-Matter.".into() }
                    else if register { format!("Link · Oficial\nNombre: {name}\n{url}\nGuardado en Vault-Matter.") }
                    else { format!("Link · Grupo actual\n{url}{}", if saved { "" } else { "\nSin confirmación de sincronización del directorio." }) }
                }
                _ => "Link\nInvitación no disponible. El bot necesita acceso y permiso para consultar el enlace.".into(),
            }
        } else if register {
            "Link\nPara Business o canales, registra un enlace corto oficial explícito.".into()
        } else {
            match timeout(Duration::from_secs(5), messages.socket.get_business_profile(&chat)).await {
                Ok(Ok(Some(_))) => "Link · Business\nEnlace corto no disponible. No se mostrará el número. Registra el enlace oficial https://wa.me/message/… con =/>set oficial NOMBRE URL.".into(),
                Ok(Ok(None)) => match chat.strip_suffix("@s.whatsapp.net").filter(|value| (8..=20).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_digit())) {
                    Some(phone) => format!("Link · Chat privado\nhttps://wa.me/{phone}"),
                    None => "Link\nNo hay enlace público verificable para esta identidad.".into(),
                },
                _ => "Link\nTipo de cuenta no verificable. No se mostrará un número ni se inventará un enlace.".into(),
            }
        };
        let options = MessageGenerationOptions { quoted: Some(Box::new(message.clone())), user_jid: creds.me.as_ref().map(|m| m.id.clone()), ..Default::default() };
        let _ = timeout(Duration::from_secs(10), messages.send_message(&chat, AnyMessageContent::Text(body), options)).await;
        return Ok(());
    }
    if normal && replay.is_none() && frame.text == "=/>device" {
        if !matches!(&ack, ControlAck::AppliedWithMessage(token) if token == "MATTER_DEVICE_AUTHORIZED_V1") { return Ok(()); }
        let (device, scope) = match matter_baileys_rust::admission::status_quote(&message, &chat) {
            Ok(Some((id, _))) => (capture::device_label(Some(&id)), "Mensaje citado"),
            Ok(None) => (capture::device_label(message.key.id.as_deref()), "Mensaje del comando"),
            Err(_) => ("Desconocido", "Cita no verificable"),
        };
        let body = format!("Device\nConsulta: {scope}\nDispositivo estimado: {device}\nMétodo: formato del identificador de mensaje; no verifica hardware ni sistema operativo.");
        let options = MessageGenerationOptions { quoted: Some(Box::new(message.clone())), user_jid: creds.me.as_ref().map(|m| m.id.clone()), ..Default::default() };
        let _ = timeout(Duration::from_secs(10), messages.send_message(&chat, AnyMessageContent::Text(body), options)).await;
        return Ok(());
    }
    let ipc_elapsed = ipc_started.elapsed();
    let ipc = format!("OK {}ms", ipc_elapsed.as_millis());
    if matches!(&ack, ControlAck::Duplicate | ControlAck::Ignored) {
        let state = if matches!(&ack, ControlAck::Duplicate) { "DUPLICADO" } else { "IGNORADO" };
        trace.finish(&messages.socket, &message, text, &chat, &sender, global_owner, frame.from_me, state, state, false).await;
        return Ok(());
    }
    if group_power {
        let emoji = match &ack {
            ControlAck::AppliedWithMessage(value) if value == "MATTER_GROUP_BOT_WARNING_V1" => "⚠️",
            ControlAck::AppliedWithMessage(value) if value == "MATTER_GROUP_BOT_DENIED_V1" => "❌",
            ControlAck::AppliedWithMessage(_) => "✅",
            _ => "⚠️",
        };
        if let Some(key) = &key {
            let _ = send_alert_reaction(messages, &chat, key, emoji, Some(&trace)).await;
        }
        trace.finish(&messages.socket, &message, text, &chat, &sender, global_owner, frame.from_me, &ipc, "CONTROL BOT · REACCIÓN", false).await;
        return Ok(());
    }
    if normal && capture::is_status(&frame.text) {
        let detailed = match &ack {
            ControlAck::AppliedWithMessage(value) if value == "MATTER_CAPTURE_STATUS_PUBLIC_V1" => false,
            ControlAck::AppliedWithMessage(value) if value == "MATTER_CAPTURE_STATUS_GLOBAL_V1" => true,
            _ => return Ok(()),
        };
        // Explicit authorized queries respond in the originating chat only.
        let body = capture::status_report(config, detailed, paused_status);
        let _ = report_text(messages, &chat, "Status", &body, plain).await;
        return Ok(());
    }
    // Full status combines the admitted controller report with live local
    // state. STOP never discards the chat configuration or starts capture.
    let ack = if full_status {
        match ack {
            ControlAck::AppliedWithMessage(body) => {
                let runtime = runtime_pause::state_label(&config.session_db);
                let commands = if suspended { "Suspendidos globalmente" } else { "Según política del chat y rango" };
                let capture = capture::status_report(config, global_owner, suspended);
                let details = format!("Runtime global: {runtime}\nComandos: {commands}\nConexión WhatsApp: activa\nConsulta: {status_subject}\nDevice (estimado por formato): {status_device}\n{capture}");
                let report = match text {
                    "=/>status server" => format!("Status · Runtime\nRuntime global: {runtime}\nComandos: {commands}\nConexión WhatsApp: activa"),
                    "=/>status device" => format!("Status · Device\nConsulta: {status_subject}\nDevice (estimado por formato): {status_device}"),
                    "=/>status vault" => {
                        let health = body.lines().find_map(|line| line.split_once("Vault-Matter:").map(|(_, value)| value.trim()))
                            .unwrap_or("No verificado");
                        format!("Status · Vault-Matter\nVault-Matter: {health}")
                    }
                    _ => status_report::render(&body, &details),
                };
                ControlAck::AppliedWithMessage(report)
            }
            other => other,
        }
    } else {
        ack
    };
    // STOP suspends work, not authenticated read-only status.
    if paused_status {
        let body = match ack {
            ControlAck::AppliedWithMessage(body) => body,
            ControlAck::Applied => "Consulta disponible.".to_owned(),
            _ => return Ok(()),
        };
        if full_status {
            let _ = maintenance_reply(messages, &chat, body, raw_text).await;
        } else {
            let body = format!("{body}\nRuntime: {}", runtime_pause::state_label(&config.session_db));
            let _ = maintenance_reply(messages, &chat, body, raw_text).await;
        }
        return Ok(());
    }
    if normal && replay.is_none() && frame.text.split_whitespace().next() == Some("=/>capture") {
        if !matches!(&ack, ControlAck::AppliedWithMessage(value) if value == "MATTER_CAPTURE_PRIMARY_AUTHORIZED_V1") {
            return Ok(());
        }
        let Some(key) = &key else { return Ok(()); };
        if capture::is_capture(&frame.text) && !capture::is_help(&frame.text, capture::has_quote(&message)) {
            let state = match capture::prepare(&chat, &message, &frame.text, &diagnostics.capture_cache) {
                Ok(prepared) => {
                    let _ = send_alert_reaction(messages, &chat, key, capture::State::Detected.emoji(), Some(&trace)).await;
                    capture::save(config, prepared).unwrap_or(capture::State::Error)
                }
                Err(_) => capture::State::Warning,
            };
            // Capture has a dedicated reaction-only protocol independent of
            // other alert settings. Never send a text fallback on failure.
            let _ = send_alert_reaction(messages, &chat, key, state.emoji(), Some(&trace)).await;
            println!("MATTER_CAPTURE_STATE={state:?}");
        } else {
            // Explicit queries may show bounded metadata in the originating chat, never source.
            match capture::run_query(config, &chat, &frame.text) {
                Ok(body) => {
                    // Direct text: no empty placeholder, no dependency on edits.
                    // Source pages bypass decorative rendering to preserve code.
                    let rendered = if capture::is_source_query(&frame.text) { Ok(body) } else { maintenance_report::styled("Capture", &body, plain) };
                    let sent = match rendered {
                        Ok(text) => matches!(timeout(Duration::from_secs(10), messages.send_message(&chat, AnyMessageContent::Text(text), MessageGenerationOptions::default())).await, Ok(Ok(_))),
                        Err(_) => false,
                    };
                    println!("MATTER_CAPTURE_QUERY={}", if sent { "SDK_RETURNED" } else { "REPORT_FAILED" });
                    let state = if sent { capture::State::Notice } else { capture::State::Error };
                    let _ = send_alert_reaction(messages, &chat, key, state.emoji(), Some(&trace)).await;
                }
                Err(error) => {
                    // Only fixed categories, never filesystem paths, source or raw errors.
                    let reason = capture::query_error_reason(&error);
                    println!("MATTER_CAPTURE_QUERY=FAILED; REASON={reason}");
                    let body = format!("Estado: Fallido\nMotivo: {reason}\nNo se muestra contenido capturado.");
                    if let Ok(text) = maintenance_report::styled("Capture", &body, plain) {
                        let _ = timeout(Duration::from_secs(10), messages.send_message(&chat, AnyMessageContent::Text(text), MessageGenerationOptions::default())).await;
                    }
                    let _ = send_alert_reaction(messages, &chat, key, capture::State::Error.emoji(), Some(&trace)).await;
                }
            }
        }
        return Ok(());
    }
    let is_alert_config = normal && frame.text.split_whitespace().take(2).eq(["=/>set", "alerts"]);
    // Update must send its styled start notice before reaction traffic or
    // starting Git/build. Ping is measured before reaction traffic as well.
    let is_update = normal && frame.text.trim() == "=/>update";
    let is_developer = normal && matches!(frame.text.split_whitespace().next(), Some("=/>exec" | "=/>eval"));
    if effective_ping_mode(text, level).is_none() && !is_alert_config && !is_update && !is_developer {
        if let Some(key) = &key {
            command_alert(messages, config, &chat, key, AlertKind::Processing, &mut processing, Some(&trace)).await;
        }
    }
    if normal && matches!(frame.text.trim(), "=/>update" | "=/>restart" | "=/>reload") {
        let outcome: Result<()> = async {
            maintenance_dir(config)?;
            if update.is_some() || activation_pending || developer.is_some() {
                bail!("Maintenance busy");
            }
            let key = key.clone().ok_or_else(|| anyhow!("Missing original maintenance target"))?;
            let operation = frame.text.trim().trim_start_matches("=/>");
            let mut target = MaintenanceTarget { chat: chat.clone(), key, processing, plain, operation: operation.to_owned(), previous: active_revision(), started_ms: unix_ms() };
            if is_update {
                let root = PathBuf::from(env::var_os("MATTER_WA_BAILEYS_ROOT").ok_or_else(|| anyhow!("Missing maintenance source"))?);
                // No Git, compile, or processing reaction can precede this notice.
                // If sending fails, never start an invisible maintenance job.
                let policy = maintenance_report::update_policy(&config.session_db).unwrap_or_default();
                let body = maintenance_report::update_start(short_revision(&target.previous), &policy)?;
                let notice = live_progress::UpdateNotice::start(messages, &chat, body).await?;
                println!("MATTER_BAILEYS_UPDATE_START=SDK_RETURNED");
                command_alert(messages, config, &chat, &target.key, AlertKind::Processing, &mut target.processing, Some(&trace)).await;
                let phase = maintenance_dir(config)?.join("update.phase");
                let started = std::time::SystemTime::now();
                let metadata_root = Some(root.clone());
                let task = tokio::task::spawn_blocking(move || stage_update(root));
                *update = Some(UpdateJob { target, notice, task, phase, last_phase: String::new(), phase_started: Instant::now(), metadata_root, metadata_task: None, live_report: None, policy, started });
            } else {
                request_maintenance(config, &target)?;
                let (title, body, code) = if operation == "reload" {
                    ("Reload", "Estado: Autorizado\nÁmbito: socket actual\nSe reconectará con la misma versión.\nSesión: conservada.", 77)
                } else {
                    ("Restart", "Estado: Autorizado\nSe activará la versión verificada pendiente.\nSesión: conservada.", 75)
                };
                if let Err(error) = report_text(messages, &chat, title, body, plain).await {
                    clear_pending(config);
                    return Err(error);
                }
                *restart = code;
            }
            Ok(())
        }.await;
        if outcome.is_err() {
            let title = match frame.text.trim() { "=/>update" => "Update", "=/>reload" => "Reload", _ => "Restart" };
            let _ = report_text(messages, &chat, title, "Estado: Bloqueado\nMotivo: supervisor, operación pendiente o envío no disponible.\nNo se inició otra operación.", plain).await;
            if let Some(key) = &key {
                command_alert(messages, config, &chat, key, AlertKind::Admission, &mut processing, Some(&trace)).await;
            }
        }
        trace.finish(&messages.socket, &message, text, &chat, &sender, global_owner, frame.from_me, &ipc, if outcome.is_ok() { "AUTORIZADO" } else { "FALLO" }, false).await;
        return outcome;
    }
    if is_developer {
        let exec = terminal::is_exec(frame.text.split_whitespace().next());
        let default_js = matches!(&ack, ControlAck::AppliedWithMessage(value) if value == "MATTER_EVAL_AUTHORIZED_V2_JS");
        let engine = eval::command_engine(&frame.text, default_js);
        let (title, command) = if exec { ("Exec", "=/>exec") } else { ("Eval", "=/>eval") };
        let authorized = if exec {
            matches!(&ack, ControlAck::AppliedWithMessage(value) if value == "MATTER_EXEC_GLOBAL_AUTHORIZED_V3")
        } else {
            matches!(&ack, ControlAck::AppliedWithMessage(value) if matches!(value.as_str(), "MATTER_EVAL_AUTHORIZED_V2_RUST" | "MATTER_EVAL_AUTHORIZED_V2_JS"))
        };
        if !authorized {
            let body = if exec {
                "Estado: Bloqueado\nMotivo: falta autorización verificada de Owner global.\nNo se ejecutó ninguna orden."
            } else {
                "Estado: Bloqueado\nMotivo: falta autorización verificada de Owner global o co-owner del ámbito actual.\nNo se ejecutó código."
            };
            let body = eval::report_with_engine(engine, body);
            if report_text(messages, &chat, title, &body, plain).await.is_err() {
                eprintln!("MATTER_DEVELOPER_DENIAL_REPORT=SDK_FAILED");
            } else {
                eprintln!("MATTER_DEVELOPER_DENIAL_REPORT=SDK_RETURNED");
            }
            if let Some(key) = &key { command_alert(messages, config, &chat, key, AlertKind::Denied, &mut processing, Some(&trace)).await; }
            return Ok(());
        }
        if update.is_some() || activation_pending || developer.is_some() {
            let body = eval::report_with_engine(engine, "Estado: Bloqueado\nMotivo: otra operación pendiente");
            report_text(messages, &chat, title, &body, false).await?;
            if let Some(key) = &key { command_alert(messages, config, &chat, key, AlertKind::Admission, &mut processing, Some(&trace)).await; }
            return Ok(());
        }
        let key = key.clone().ok_or_else(|| anyhow!("Missing developer command target"))?;
        let initial = eval::report_with_engine(engine, "Estado: Preparando\nAislamiento: obligatorio\nResultado: pendiente");
        let body = maintenance_report::styled(title, &initial, false)?;
        let notice = live_progress::Notice::start(messages, &chat, body, command).await?;
        command_alert(messages, config, &chat, &key, AlertKind::Processing, &mut processing, Some(&trace)).await;
        let (tx, rx) = tokio::sync::mpsc::channel(if exec { terminal::EXEC_EVENT_LIMIT + 1 } else { 256 });
        let task = if exec {
            let arguments = frame.text.split_whitespace().skip(1).map(str::to_owned).collect::<Vec<_>>();
            tokio::task::spawn_blocking(move || terminal::run(&arguments, tx)
                .map(|report| eval::Outcome { report, sent: None }))
        } else {
            let code = frame.text.strip_prefix("=/>eval").unwrap_or_default().trim().to_owned();
            let messages = Arc::clone(messages);
            let chat = chat.clone();
            let message = message.clone();
            tokio::spawn(async move {
                // Do not fall back to help or execute another message when the quote is invalid.
                eval_reply?;
                eval::run(&messages, &chat, &message, &code, html, buttons, tx, default_js).await
            })
        };
        *developer = Some(DeveloperJob {
            target: MaintenanceTarget { chat: chat.clone(), key, processing, plain, operation: command.into(), previous: active_revision(), started_ms: unix_ms() },
            sender: sender.clone(), notice, title, command, task, progress: rx, engine,
            lines: Vec::new(), full_page: false, pages: 1, omitted: 0,
            roll_pending: false, published_lines: 0, send_failures: 0,
            progress_failed: false, completed: None,
        });
        trace.finish(&messages.socket, &message, text, &chat, &sender, global_owner, frame.from_me, &ipc, "EN CURSO", false).await;
        return Ok(());
    }
    let result: Result<AlertKind> = async {
        if normal && frame.text.split_whitespace().take(2).eq(["=/>set", "update"]) {
            if update.is_some() || activation_pending { bail!("Maintenance busy"); }
            let body = maintenance_report::set_update(&config.session_db, &frame.text)?;
            let report = maintenance_report::styled("Set Update", &body, plain)?;
            maintenance_reply(messages, &chat, report, text).await?;
            return Ok(AlertKind::Success);
        }
        if is_alert_config {
            let words: Vec<_> = frame.text.split_whitespace().collect();
            let body = if words.get(2) == Some(&"reconnect") {
                command_alerts::configure_reconnect(&config.session_db, &chat, &frame.text)?
            } else {
                let body = command_alerts::configure(&config.session_db, &frame.text)?;
                format!("{body}\n{}", command_alerts::reconnect_summary(&config.session_db, &chat)?)
            };
            response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20), send_text(messages, &chat, AnyMessageContent::Text(body), MessageGenerationOptions::default())).await?.map_err(|_| anyhow!("Alert configuration reply rejected"))?;
            return Ok(AlertKind::Success);
        }
    if let Some(mode) = effective_ping_mode(text, level) {
        if matches!(ack, ControlAck::Applied) {
            send_pong(messages, &chat, mode, plain, text, received_at, ipc_elapsed, &trace).await?;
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

    if normal && matter_baileys_rust::admission::full_menus_request(text) && frame.text == "=/>menu buttons" {
        // One admitted root menu snapshot, no settings changes or fabricated
        // IPC requests. The first menu and terminal diagnostic quote the command.
        let quote_options = || MessageGenerationOptions {
            user_jid: creds.me.as_ref().map(|me| me.id.clone()),
            quoted: Some(Box::new(message.clone())),
            ..Default::default()
        };
        let mut report = Vec::new();
        let mut failed = false;
        let classic = response_help::send(&trace, &chat, text, "MENU CLASSIC", Duration::from_secs(5),
            live_progress::send_presented_text(messages, &chat, body.clone(), quote_options(), text)).await;
        if matches!(classic, Ok(Ok(_))) {
            report.push("Classic: envío aceptado por SDK");
        } else {
            failed = true;
            report.push("Classic: envío no confirmado");
        }
        if html {
            let rich = creds.me.as_ref().and_then(|me| native_menu_builder(&body)
                .map(|builder| builder.bot_jid(me.id.clone()).wrap_bot_forwarded(true)));
            if let Some(builder) = rich {
                match response_help::send(&trace, &chat, text, "MENU WEB", Duration::from_secs(20),
                    rich_metadata::send_rich(messages, &chat, builder.build_message(), MessageGenerationOptions {
                        user_jid: creds.me.as_ref().map(|me| me.id.clone()), ..Default::default()
                    })).await {
                    Ok(Ok(sent)) => {
                        if sent.key.from_me == Some(true) && sent.key.remote_jid.as_deref() == Some(chat.as_str()) {
                            if let Some(id) = sent.key.id.as_deref() { diagnostics.remember(&chat, id, "HTML_MENU"); }
                        }
                        report.push("Web: envío aceptado; visualización sin verificar");
                    }
                    _ => { failed = true; report.push("Web: envío no confirmado"); }
                }
            } else {
                failed = true;
                report.push("Web: construcción no disponible");
            }
        } else {
            report.push("Web: desactivado en este socket");
        }
        let mut accepted_cards = 0usize;
        let mut card_count = 0usize;
        if buttons {
            if let Ok(cards) = matter_baileys_rust::ui::navigation_cards(&body, "buttons", &items) {
                card_count = cards.len();
                for card in cards {
                    match response_help::send(&trace, &chat, text, "MENU BUTTONS", Duration::from_secs(3),
                        messages.send_message(&chat, AnyMessageContent::Raw(card), MessageGenerationOptions {
                            user_jid: creds.me.as_ref().map(|me| me.id.clone()), ..Default::default()
                        })).await {
                        Ok(Ok(sent)) => {
                            accepted_cards += 1;
                            if sent.key.from_me == Some(true) && sent.key.remote_jid.as_deref() == Some(chat.as_str()) {
                                if let Some(id) = sent.key.id.as_deref() { diagnostics.remember(&chat, id, "BUTTONS"); }
                            }
                        }
                        _ => { failed = true; }
                    }
                }
            }
            if card_count == 0 || accepted_cards != card_count { failed = true; }
        }
        let buttons_report = if buttons {
            format!("Buttons: {accepted_cards}/{card_count} tarjetas aceptadas; visualización sin verificar")
        } else {
            "Buttons: desactivado en este socket".into()
        };
        report.push(&buttons_report);
        let summary = format!("Menús disponibles\n{}\nConfiguración predeterminada: sin cambios.", report.join("\n"));
        response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(5),
            live_progress::send_presented_text(messages, &chat, summary, quote_options(), text)).await?
            .map_err(|_| anyhow!("Full menus summary rejected"))?;
        buttons_sent = accepted_cards > 0;
        return Ok(if failed { AlertKind::Error } else if html { AlertKind::HtmlUnverified } else { AlertKind::Success });
    }

    if let Some(context) = contextual_help {
        let report = context.render(&body);
        response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20),
            live_progress::send_presented_text(messages, &chat, report, MessageGenerationOptions::default(), text))
            .await?.map_err(|_| anyhow!("Contextual help send rejected"))?;
        return Ok(AlertKind::Success);
    }

    // A manual text ACK is not evidence of a button press. Confirm source
    // only from a recognized protocol response, after signed IPC admission.
    if let ["=/>test", "ack", family, selection] = frame.text.split_whitespace().collect::<Vec<_>>().as_slice() {
        if matter_baileys_rust::ui::valid_test_ack(family, selection) {
            let interactive = message.message.as_ref()
                .and_then(|proto| matter_baileys_rust::ui::selected_command(proto))
                .is_some_and(|command| command == frame.text.as_str());
            let origin = if interactive { "Pulsación interactiva recibida y autorizada." }
                else if text_fallback.is_some() { "Selección recibida como texto durante la prueba UI; pulsación nativa sin verificar." }
                else { "Prueba manual autorizada; no demuestra una pulsación." };
            let report = format!("🧪 ACK {} {selection}\n{origin}", family.to_uppercase());
            response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20), send_text(messages, &chat,
                AnyMessageContent::Text(report), MessageGenerationOptions::default())).await?.map_err(|_| anyhow!("Test ACK send rejected"))?;
            return Ok(AlertKind::Success);
        }
    }

    // Only a successful controller ACK with a response reaches this branch.
    let native_test = text.split_whitespace().eq(["=/>test", "ui"]);
    let row_test = text.split_whitespace().eq(["=/>test", "row"]);
    let legacy_row = text.split_whitespace().eq(["=/>test", "row", "legacy"]);
    if native_test || row_test || legacy_row {
        if !buttons {
            response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20), send_text(messages, &chat,
                AnyMessageContent::Text("Botones nativos desactivados en la configuración del socket.".into()),
                MessageGenerationOptions::default())).await?.map_err(|_| anyhow!("UI diagnostic rejected"))?;
            return Ok(AlertKind::Admission);
        }
        let (label, kind, payload) = if legacy_row {
            ("ROW LEGACY", "ROW_TEST", matter_baileys_rust::ui::legacy_row_probe())
        } else if row_test {
            ("ROW NATIVA", "ROW_NATIVE", matter_baileys_rust::ui::native_row_probe())
        } else {
            ("UI NATIVA", "UI_TEST", matter_baileys_rust::ui::native_ui_probe())
        };
        let sent = match response_help::send(&trace, &chat, text, label, Duration::from_secs(20), messages.send_message(
            &chat, AnyMessageContent::Raw(payload),
            MessageGenerationOptions::default(),
        )).await {
            Ok(Ok(sent)) => sent,
            outcome => {
                let reason = if matches!(outcome, Err(_)) { "tiempo de espera agotado; envío incierto" } else { "el SDK rechazó el envío" };
                let _ = response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20), send_text(messages, &chat,
                    AnyMessageContent::Text(format!("{label}: {reason}.")), MessageGenerationOptions::default())).await;
                return Ok(AlertKind::Error);
            }
        };
        if sent.key.from_me == Some(true) && sent.key.remote_jid.as_deref() == Some(chat.as_str()) {
            if let Some(id) = sent.key.id.as_deref() {
                diagnostics.remember(&chat, id, kind);
            }
        }
        if native_test {
            diagnostics.remember_ui_probe(&chat, &sender, Instant::now());
        }
        // A visual probe never advertises manual ACK commands automatically.
        // Explicit test ack <family> and contextual help remain available.
        let _ = response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20), send_text(messages, &chat,
            AnyMessageContent::Text(visual_probe_status(label)),
            MessageGenerationOptions::default())).await;
        buttons_sent = true;
        return Ok(AlertKind::Success);
    }
    if let Some(probe_mode) = rich_metadata::matter_rich_probe_mode(text) {
        if !normal || replay.is_some() || is_offline || frame.text != "=/>test html" || !global_owner || !valid_test_group(&chat) || !html {
            println!("MATTER_BAILEYS_RICH_ADMISSION=DENIED");
            let _ = response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20),
                send_text(messages, &chat, AnyMessageContent::Text("Prueba Rich: requiere Owner global, grupo y HTML activo.".into()), MessageGenerationOptions::default())).await;
            return Ok(AlertKind::Admission);
        }
        let own_jid = creds.me.as_ref().map(|me| me.id.clone()).ok_or_else(|| anyhow!("Missing authenticated bot identity"))?;
        let options = MessageGenerationOptions { user_jid: Some(own_jid.clone()), quoted: Some(Box::new(message.clone())), ..Default::default() };
        let label = probe_mode.label();
        println!("MATTER_BAILEYS_RICH_ADMISSION=AUTHORIZED; MODE={label}");
        let result = response_help::send(&trace, &chat, text, label, Duration::from_secs(20),
            rich_metadata::send_matter_rich_probe(messages, &chat, &own_jid, options, probe_mode)).await;
        let (report, kind) = match result {
            Ok(Ok(sent)) => {
                if sent.key.from_me == Some(true) && sent.key.remote_jid.as_deref() == Some(chat.as_str()) {
                    if let Some(id) = sent.key.id.as_deref() { diagnostics.remember(&chat, id, label); }
                }
                ("SDK aceptó; visualización sin verificar", AlertKind::HtmlUnverified)
            }
            Ok(Err(_)) => ("SDK rechazó la prueba", AlertKind::Error),
            Err(_) => ("Tiempo de espera agotado", AlertKind::HtmlTimeout),
        };
        let _ = response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20),
            send_text(messages, &chat, AnyMessageContent::Text(format!("{label} · {report}")), MessageGenerationOptions::default())).await;
        return Ok(kind);
    }
    let probe = html_probe(text);
    let explicit_web = matches!(text.trim(), "=/>menu web" | "=/>menú web");
    let wants_html = probe.is_some() || explicit_web || mode.as_deref() == Some("web");
    if wants_html {
        if !html {
            let _ = response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20), send_text(messages, &chat, AnyMessageContent::Text("HTML desactivado en la configuración del socket.".into()), MessageGenerationOptions::default())).await;
            return Ok(AlertKind::Admission);
        }
        // Preserve the SDK's authenticated transport. Only presentation and
        // the owner-approved welcome/card order change.
        let own_jid = creds.me.as_ref().map(|me| me.id.clone())
            .ok_or_else(|| anyhow!("Missing authenticated bot identity"))?;
        let (primary, secondary, variant, diagnostic) = match probe {
            Some(probe) => {
                let (variant, diagnostic) = match probe {
                    HtmlProbe::Experimental => ("HTML TEST", "HTML_TEST"),
                    HtmlProbe::Native => ("HTML NATIVO", "HTML_NATIVE"),
                    HtmlProbe::Rich => ("RICH CONTROL", "RICH_CONTROL"),
                };
                let primary = sdk_html_probe_builder(probe, &own_jid);
                let secondary = social_mati_probe_actions(probe, &own_jid);
                if probe != HtmlProbe::Rich && secondary.is_none() {
                    bail!("Social Mati actions rejected");
                }
                (primary, secondary, variant, diagnostic)
            }
            None => {
                let (first, second) = social_mati_menu_builders(&body)
                    .ok_or_else(|| anyhow!("HTML menu rejected"))?;
                (first.bot_jid(own_jid.clone()).wrap_bot_forwarded(true),
                 Some(second.bot_jid(own_jid.clone()).wrap_bot_forwarded(true)),
                 "HTML MENU", "HTML_MENU")
            }
        };
        if !rich_metadata::within_budget(&primary) {
            bail!("Rich budget exceeded");
        }
        // The greeting follows Matter's normal blank-then-edit text path.
        // The Rich-only diagnostic remains exactly one non-HTML message.
        if secondary.is_some() {
            response_help::send(
                &trace, &chat, text, "TEXTO", Duration::from_secs(20),
                send_text(messages, &chat, AnyMessageContent::Text(social_mati::WELCOME.into()),
                    MessageGenerationOptions {
                        user_jid: Some(own_jid.clone()), ..Default::default()
                    }),
            ).await?.map_err(|_| anyhow!("Social Mati welcome rejected"))?;
        }
        let mut label = "SDK aceptó el envío; ACK del servidor pendiente; visualización sin verificar.";
        let mut kind = AlertKind::HtmlUnverified;
        for (index, builder) in std::iter::once(primary).chain(secondary).enumerate() {
            let options = MessageGenerationOptions {
                user_jid: Some(own_jid.clone()),
                quoted: (index == 0).then(|| Box::new(message.clone())),
                ..Default::default()
            };
            match response_help::send(
                &trace, &chat, text, variant, Duration::from_secs(20),
                rich_metadata::send_rich(messages, &chat, builder.build_message(), options),
            ).await {
                Ok(Ok(sent)) => {
                    if sent.key.from_me == Some(true) && sent.key.remote_jid.as_deref() == Some(chat.as_str()) {
                        if let Some(id) = sent.key.id.as_deref() {
                            diagnostics.remember(&chat, id, diagnostic);
                        }
                    }
                }
                Ok(Err(_)) => {
                    label = "El SDK rechazó un envío HTML; la secuencia puede estar incompleta.";
                    kind = AlertKind::Error;
                    break;
                }
                Err(_) => {
                    label = "Tiempo de espera agotado; secuencia HTML no confirmada.";
                    kind = AlertKind::HtmlTimeout;
                    break;
                }
            }
        }
        // A probe always returns a diagnostic; the menu has no extra status on SDK success.
        if probe.is_some() || kind != AlertKind::HtmlUnverified {
            let variant = match probe { Some(HtmlProbe::Experimental) => "HTML experimental", Some(HtmlProbe::Native) => "HTML nativo", Some(HtmlProbe::Rich) => "Control AI Rich sin HTML", None => "Menú web" };
            let report = format!("{variant} · {label}");
            let _ = response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20), send_text(messages, &chat, AnyMessageContent::Text(report), MessageGenerationOptions::default())).await;
        }
        return Ok(kind);
    }
    let explicit_classic = matches!(text.trim(), "=/>menu classic" | "=/>menú classic");
    let explicit_buttons = matches!(text.trim(), "=/>menu buttons" | "=/>menú buttons");
    if buttons && !explicit_classic && (explicit_buttons || mode.as_deref() == Some("buttons")) {
        let cards = matter_baileys_rust::ui::navigation_cards(&body, mode.as_deref().unwrap_or("classic"), &items)?;
        for (index, card) in cards.into_iter().enumerate() {
            let sent = response_help::send(&trace, &chat, text, 
                "BOTONES", Duration::from_secs(20),
                messages.send_message(&chat, AnyMessageContent::Raw(card), MessageGenerationOptions {
                    quoted: (index == 0).then(|| Box::new(message.clone())),
                    user_jid: creds.me.as_ref().map(|m| m.id.clone()), ..Default::default()
                }),
            ).await?.map_err(|_| anyhow!("Baileys native menu send rejected"))?;
            if sent.key.from_me == Some(true) && sent.key.remote_jid.as_deref() == Some(chat.as_str()) {
                if let Some(id) = sent.key.id.as_deref() {
                    diagnostics.remember(&chat, id, "BUTTONS");
                }
            }
        }

        buttons_sent = true;
        return Ok(AlertKind::Success);
    }
    // Only the signed, roster-bound roles page can create these mentions.
    let (body, mentions) = if normal && chat.ends_with("@g.us") {
        role_mentions::render(body, &frame.text)
    } else {
        (body, Vec::new())
    };
    let options = MessageGenerationOptions { mentions, quoted: Some(Box::new(message.clone())), user_jid: creds.me.as_ref().map(|m| m.id.clone()), ..Default::default() };
    response_help::send(&trace, &chat, text, "TEXTO", Duration::from_secs(20), live_progress::send_presented_text(messages, &chat, body, options, text)).await?.map_err(|_| anyhow!("Baileys send rejected"))?;
    Ok(AlertKind::Success)
    }.await;
    if let Some(key) = &key {
        let kind = match &result {
            Ok(kind) => *kind,
            Err(error) if error.downcast_ref::<tokio::time::error::Elapsed>().is_some()
                && frame.text.split_whitespace().eq(["=/>menu", "web"]) => AlertKind::HtmlTimeout,
            Err(_) => AlertKind::Error,
        };
        command_alert(messages, config, &chat, key, kind, &mut processing, Some(&trace)).await;
    }
    let (state, client) = match &result {
        Ok(AlertKind::Success) if buttons_sent => ("BOTONES SIN VERIFICAR", true),
        Ok(AlertKind::Success) => ("ACEPTADO", true),
        Ok(AlertKind::HtmlUnverified) => ("HTML SIN VERIFICAR", true),
        Ok(AlertKind::HtmlTimeout) => ("INCIERTO", false),
        Ok(AlertKind::Admission | AlertKind::Denied) => ("INCIERTO", false),
        Err(error) if error.downcast_ref::<tokio::time::error::Elapsed>().is_some() => ("INCIERTO", false),
        _ => ("FALLO", false),
    };
    trace.finish(&messages.socket, &message, text, &chat, &sender, global_owner, frame.from_me, &ipc, state, client).await;
    result.map(|_| ())
}

async fn run() -> Result<u8> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.as_slice() == ["--help"] {
        println!("Baileys-Rust Matter pilot: --check | --resume-only | --pair-code (explicit local code-only build)");
        return Ok(0);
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
        return matter_baileys_rust::enroll::run(&config, &auth_dir).await.map(|_| 0);
        #[cfg(not(feature = "code-enrollment"))]
        bail!("Code-only SDK overlay required");
    }
    let _ = read_existing(&auth_dir, &config)?;
    let auth_db = auth_dir.join("creds.json");
    SessionLease::check_available(&config.session_db)?;
    SessionLease::check_available(&auth_db)?;
    if check {
        println!("MATTER_BAILEYS_PREFLIGHT=STORED_IDENTITY_ONLY; no connection opened");
        return Ok(0);
    }
    if config.runtime_registry.has_control_target(matter_baileys_rust::multibranch::Branch::Alpha) {
        config.runtime_registry.sync_default_from_vault(&config.owner_jid).await?;
    }
    if !normal && env::var("MATTER_WA_BAILEYS_PILOT").as_deref() != Ok("1") {
        bail!("Explicit pilot opt-in missing");
    }
    let _shared = SessionLease::acquire(&config.session_db)?;
    let _own = SessionLease::acquire(&auth_db)?;
    let expected = read_existing(&auth_dir, &config)?;
    if normal && capture::prune_profiles(&config).is_err() {
        eprintln!("MATTER_CAPTURE_MIGRATION=STORAGE_UNAVAILABLE");
    }
    matter_baileys_rust::session::snapshot_auth(&auth_dir)?;
    println!("MATTER_BAILEYS_AUTH_SNAPSHOT=VERIFIED_PRIVATE");
    timeout(Duration::from_secs(3), TcpStream::connect(config.bridge_addr)).await??;
    let auth = Arc::new(use_multi_file_auth_state(&auth_dir).await?);
    if auth.creds != expected {
        bail!("Credential store changed during load");
    }
    // Keep inbound ratchets durable until supervisor signal shutdown is validated.
    auth.set_write_behind(false);
    println!("MATTER_BAILEYS_SDK_VERSION=0.2.0; SIGNAL_PERSISTENCE=SYNC");
    let version = fetch_latest_wa_web_version(Some(10_000)).await;
    let socket_config = SocketConfig {
        version: version.version,
        sync_full_history: false,
        mark_online_on_connect: false,
        generate_qr: false,
        ..Default::default()
    };
    #[cfg(feature = "code-enrollment")]
    let (socket, initial_events) = WaSocket::connect_matter_with_events(socket_config, auth.creds.clone()).await?;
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
    // Default on; honor explicit local opt-out. The launcher mirrors the
    // canonical UI flags into the provider-specific flags.
    let html = !matches!(env::var("MATTER_WA_BAILEYS_HTML_PILOT").as_deref(), Ok("0" | "off" | "false"));
    let buttons = !matches!(env::var("MATTER_WA_BAILEYS_BUTTONS_PILOT").as_deref(), Ok("0" | "off" | "false"));
    let mut recent = reconnect_targets::Recent::load(&config.session_db).unwrap_or_default();
    let mut opened = false;
    let mut update_job: Option<UpdateJob> = None;
    let mut developer_job: Option<DeveloperJob> = None;
    let mut health_tick = tokio::time::interval_at(
        tokio::time::Instant::now() + Duration::from_secs(30), Duration::from_secs(30));
    health_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut health_failures = 0u8;
    let mut progress_tick = tokio::time::interval(Duration::from_millis(maintenance_report::UPDATE_PROGRESS_INTERVAL_MS));
    progress_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut developer_tick = tokio::time::interval(Duration::from_secs(1));
    developer_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut pending_activation: Option<PendingActivation> = None;
    let mut restart_code = 0u8;
    let mut diagnostics = RichDiagnostics::default();
    let deadline = tokio::time::sleep(Duration::from_secs(60));
    tokio::pin!(deadline);
    let (node_tx, mut node_rx) = tokio::sync::mpsc::channel(512);
    let processor = Arc::clone(&recv);
    let mut worker = tokio::spawn(async move {
        while let Some(node) = node_rx.recv().await {
            match timeout(Duration::from_secs(30), processor.process_node(&node)).await {
                Ok(Ok(())) => {}
                Ok(Err(_)) => return Err(anyhow!("Baileys node processing failed")),
                Err(_) => {
                    eprintln!("MATTER_BAILEYS_EXIT_REASON=NODE_PROCESSING_TIMEOUT");
                    return Err(anyhow!("Baileys node processing timed out"));
                }
            }
        }
        Ok::<(), anyhow::Error>(())
    });
    let result: Result<()> = async {
        loop {
            tokio::select! {
                _ = &mut deadline, if !opened => {
                    eprintln!("MATTER_BAILEYS_EXIT_REASON=AUTH_OPEN_TIMEOUT");
                    restart_code = 79;
                    break Ok(());
                },
                _ = health_tick.tick(), if opened => {
                    // Server round-trip, not absence of user traffic. The SDK
                    // owns query cleanup; let its internal timeout finish.
                    let healthy = messages.socket.ping_ms(Some(3000)).await.is_ok();
                    health_failures = health_failure_count(health_failures, healthy);
                    if health_failures != 0 {
                        eprintln!("MATTER_BAILEYS_HEALTH=PING_FAILED; CONSECUTIVE={health_failures}");
                    }
                    if health_failures >= 3 {
                        eprintln!("MATTER_BAILEYS_EXIT_REASON=HEALTH_PING_TIMEOUT");
                        restart_code = 79;
                        break Ok(());
                    }
                },
                _ = developer_tick.tick(), if opened && developer_job.is_some() => {
                    if let Some(job) = developer_job.as_mut() { job.tick(&messages).await; }
                    if developer_job.as_ref().is_some_and(DeveloperJob::ready_to_finish) {
                        if let Some(mut job) = developer_job.take() {
                            if let Some((outcome, elapsed)) = job.completed.take() {
                                finish_developer(&messages, &config, &mut diagnostics, job, outcome, elapsed).await;
                            }
                        }
                    }
                },
                _ = progress_tick.tick(), if opened && update_job.is_some() => {
                    if let Some(job) = update_job.as_mut() {
                        let phase = std::fs::symlink_metadata(&job.phase).ok()
                            .filter(|m| m.is_file() && m.len() <= 32)
                            .and_then(|m| m.modified().ok())
                            .filter(|modified| *modified >= job.started)
                            .and_then(|_| std::fs::read_to_string(&job.phase).ok())
                            .unwrap_or_default();
                        // A transient empty phase file must not rewind a live progress bar.
                        if phase.trim() != job.last_phase && maintenance_report::update_phase_percent(phase.trim()).is_some_and(|percent|
                            percent >= maintenance_report::update_phase_percent(&job.last_phase).unwrap_or(0)) {
                            job.last_phase = phase.trim().to_owned();
                            job.phase_started = Instant::now();
                        }
                        if maintenance_report::update_phase_percent(&job.last_phase).unwrap_or(0) >= 20 {
                            if let Some(root) = job.metadata_root.take() {
                                let active = job.target.previous.clone();
                                job.metadata_task = Some(tokio::task::spawn_blocking(move || live_update_report(root, active)));
                            }
                        }
                        if job.metadata_task.as_ref().is_some_and(|task| task.is_finished()) {
                            if let Some(task) = job.metadata_task.take() {
                                job.live_report = task.await.ok().and_then(Result::ok);
                            }
                        }
                        let details = job.live_report.as_ref().map(|r| maintenance_report::UpdateDetails {
                            candidate: short_revision(&r.after), commits: r.commits, files: &r.files, changes: &r.changes,
                        });
                        if let Ok(body) = maintenance_report::update_progress(short_revision(&job.target.previous), &job.policy, &job.last_phase, unix_ms().saturating_sub(job.target.started_ms), job.phase_started.elapsed().as_millis().min(u64::MAX as u128) as u64, details) {
                            let _ = job.notice.publish_live_update(&messages, &job.target.chat, &body).await;
                        }
                    }
                }
                finished = async {
                    match developer_job.as_mut() {
                        Some(job) if job.completed.is_none() => (&mut job.task).await,
                        _ => std::future::pending().await,
                    }
                } => {
                    if let Some(job) = developer_job.as_mut() {
                        let outcome = finished.unwrap_or_else(|_| Err(anyhow!("Developer worker failed")));
                        let elapsed = unix_ms().saturating_sub(job.target.started_ms);
                        job.completed = Some((outcome, elapsed));
                    }
                }
                finished = async {
                    match update_job.as_mut() {
                        Some(job) => (&mut job.task).await,
                        None => std::future::pending().await,
                    }
                } => {
                    if let Some(job) = update_job.take() {
                        let result = finished.unwrap_or_else(|_| Err(anyhow!("Update worker failed")));
                        pending_activation = finish_update(&messages, &config, job.target, job.notice, result, &job.last_phase).await;
                    }
                }
                _ = async {
                    match pending_activation.as_ref() {
                        Some(pending) => tokio::time::sleep_until(pending.deadline).await,
                        None => std::future::pending().await,
                    }
                } => {
                    if let Some(pending) = pending_activation.take() {
                        println!("MATTER_BAILEYS_UPDATE_REPORT=ACK_TIMEOUT");
                        activation_failed(&messages, &config, pending.target, "ACK del informe no confirmado por WhatsApp.").await;
                    }
                }
                result = &mut worker => {
                    eprintln!("MATTER_BAILEYS_EXIT_REASON=NODE_WORKER; JOIN_FAILED={}", result.is_err());
                    restart_code = 79;
                    break Ok(());
                }
                event = socket_rx.recv() => match match event {
                    Ok(value) => value,
                    Err(error) => { let _ = event_receive_error("SOCKET", error); restart_code = 79; break Ok(()); }
                } {
                    SocketEvent::ConnectionUpdate(update) => {
                        if update.qr.is_some() {
                            eprintln!("MATTER_BAILEYS_EXIT_REASON=UNEXPECTED_PAIRING");
                            restart_code = 78;
                            break Ok(());
                        }
                        match update.connection {
                            Some(ConnectionState::Open) => {
                                verify_identity(&messages.socket.creds().await, &config)?;
                                let first_open = !opened;
                                opened = true;
                                if first_open && normal {
                                    // The SDK sends its own active IQ but discards the result.
                                    // Explicitly verify delivery activation once after Open.
                                    match timeout(Duration::from_secs(10), messages.socket.send_passive_iq(true)).await {
                                        Ok(Ok(_)) => println!("MATTER_BAILEYS_DELIVERY_ACTIVE=CONFIRMED"),
                                        _ => eprintln!("MATTER_BAILEYS_DELIVERY_ACTIVE=UNCONFIRMED"),
                                    }
                                }
                                if normal {
                                    println!("MATTER_BAILEYS=CONNECTED_NORMAL");
                                    if first_open && !runtime_pause::paused(&config.session_db) {
                                        let targets = command_alerts::reconnect_targets(&config.session_db);
                                        let reactions = if command_alerts::reconnect_reaction_allowed(&config.session_db) {
                                            recent.targets(unix_ms())
                                        } else { Vec::new() };
                                        if !targets.is_empty() || !reactions.is_empty() {
                                            let messages = Arc::clone(&messages);
                                            let session = config.session_db.clone();
                                            tokio::spawn(async move {
                                                let emoji = classic_template::alert_emoji("reconnect");
                                                for (chat, key) in reactions {
                                                    if runtime_pause::paused(&session) || !command_alerts::reconnect_reaction_allowed(&session) { break; }
                                                    let _ = send_alert_reaction(&messages, &chat, &key, emoji, None).await;
                                                }
                                                for chat in targets {
                                                    if runtime_pause::paused(&session) || !command_alerts::reconnect_allowed(&session, &chat) { continue; }
                                                    let result = send_text(&messages, &chat,
                                                        AnyMessageContent::Text(emoji.to_owned()),
                                                        MessageGenerationOptions::default()).await;
                                                    if result.is_ok() {
                                                        println!("MATTER_BAILEYS_RECONNECT_NOTICE=SDK_RETURNED; RENDER_UNVERIFIED");
                                                    } else {
                                                        eprintln!("MATTER_BAILEYS_RECONNECT_NOTICE=FAILED_OR_UNCONFIRMED");
                                                    }
                                                }
                                            });
                                        }
                                    }
                                    if env::var("MATTER_WA_BAILEYS_MAINTENANCE").as_deref() == Ok("1") {
                                        if !matches!(timeout(Duration::from_secs(20), report_restart(&messages, &config)).await, Ok(Ok(()))) {
                                            eprintln!("MATTER_BAILEYS_MAINTENANCE=REPORT_UNCONFIRMED");
                                        }
                                    }
                                } else if test_group.is_some() {
                                    println!("MATTER_BAILEYS_PILOT=CONNECTED_READONLY_SELF_AND_TEST_GROUP");
                                } else {
                                    println!("MATTER_BAILEYS_PILOT=CONNECTED_READONLY_SELF_CHAT");
                                }
                            }
                            Some(ConnectionState::Close) => {
                                let code = update.last_disconnect.as_ref().and_then(|reason| reason.status_code);
                                eprintln!("MATTER_BAILEYS_EXIT_REASON=CONNECTION_CLOSE; CODE={}", code.map_or_else(|| "UNKNOWN".to_owned(), |v| v.to_string()));
                                restart_code = disconnect_exit_code(code);
                                break Ok(());
                            },
                            _ => {}
                        }
                    }
                    SocketEvent::CredsUpdate(creds) => {
                        verify_identity(&creds, &config)?;
                        auth.write_creds(&creds).await?;
                    }
                    SocketEvent::Node(node) => {
                        if node.tag == "ack" && node.attrs.get("class").map(String::as_str) == Some("message") {
                            let from = node.attrs.get("from").map(String::as_str);
                            let id = node.attrs.get("id").map(String::as_str);
                            let error = node.attrs.get("error").map(String::as_str);
                            if let Some(job) = update_job.as_mut() { job.notice.observe_ack(&job.target.chat, from, id, error); }
                            if let Some(job) = developer_job.as_mut() { job.notice.observe_ack(&job.target.chat, from, id, error); }
                        }
                        // The pinned SDK emits only BadAck for errors; successful
                        // message ACKs are visible on the raw authenticated socket.
                        let acknowledgement = pending_activation.as_ref().and_then(|p| maintenance_ack(
                            &p.target.chat, &p.notice_id, &node.tag,
                            node.attrs.get("class").map(String::as_str),
                            node.attrs.get("from").map(String::as_str),
                            node.attrs.get("id").map(String::as_str),
                            node.attrs.get("error").map(String::as_str),
                        ));
                        if let Some(accepted) = acknowledgement {
                            if let Some(pending) = pending_activation.take() {
                                if accepted {
                                    restart_code = authorize_activation(&messages, &config, pending).await;
                                    if restart_code != 0 { break Ok(()); }
                                } else if !pending.continued {
                                    let mut pending = pending;
                                    match live_progress::update_message(&messages, &pending.target.chat, &pending.final_message).await {
                                        Ok(wire) => {
                                            if let Some(id) = wire.id {
                                                pending.notice_id = id;
                                                pending.continued = true;
                                                pending.deadline = tokio::time::Instant::now() + Duration::from_secs(20);
                                                pending_activation = Some(pending);
                                            } else {
                                                activation_failed(&messages, &config, pending.target, "Continuación sin clave verificable.").await;
                                            }
                                        }
                                        Err(_) => activation_failed(&messages, &config, pending.target, "WhatsApp rechazó el informe y la continuación no pudo enviarse.").await,
                                    }
                                } else {
                                    println!("MATTER_BAILEYS_UPDATE_REPORT=ACK_REJECTED");
                                    activation_failed(&messages, &config, pending.target, "WhatsApp rechazó el informe Update.").await;
                                }
                            }
                        }
                        match timeout(Duration::from_secs(2), node_tx.send(node)).await {
                            Ok(Ok(())) => {}
                            Ok(Err(_)) => {
                                eprintln!("MATTER_BAILEYS_EXIT_REASON=NODE_QUEUE_CLOSED");
                                restart_code = 79;
                                break Ok(());
                            }
                            Err(_) => {
                                eprintln!("MATTER_BAILEYS_EXIT_REASON=NODE_QUEUE_SATURATED");
                                restart_code = 79;
                                break Ok(());
                            }
                        }
                    }
                },
                event = recv_rx.recv(), if opened => {
                    let event = match event {
                        Ok(value) => value,
                        Err(error) => { let _ = event_receive_error("MESSAGES", error); restart_code = 79; break Ok(()); }
                    };
                    if let Some((chat, report)) = diagnostics.observe(&event).filter(|_| !normal || !runtime_pause::paused(&config.session_db)) {
                        // Correlated probe ACK or failure; ordinary menus have no success notice.
                        // No HTML retry, no classic-menu fallback, no raw server payload.
                        let _ = timeout(
                            Duration::from_secs(5),
                            send_text(&messages, &chat, AnyMessageContent::Text(report), MessageGenerationOptions::default()),
                        ).await;
                    }
                    if let RecvEvent::MessageUpsert { message, is_offline } = event {
                        if message_text(&message).is_some_and(|text| runtime_pause::status_request(text) || text.trim() == "=/>start") {
                            println!("MATTER_BAILEYS_STATUS_RECEIVED={}", if is_offline { "OFFLINE" } else { "LIVE" });
                        }
                        // Original incoming text only; never store command bodies, offline history,
                        // our own edits, reactions, status broadcasts or unverified keys.
                        let target = if normal && !runtime_pause::paused(&config.session_db) && !is_offline && message.key.from_me == Some(false)
                            && message_text(&message).is_some_and(|text| !text.trim().is_empty() && text != "\u{2800}") {
                            let raw = message.key.remote_jid.as_deref().unwrap_or_default();
                            let chat = if valid_test_group(raw) { Some(raw.to_owned()) }
                                else { matter_baileys_rust::admission::canonical_user(raw) };
                            chat.and_then(|chat| reaction_target(&message, &chat).map(|key| (chat, key)))
                        } else { None };
                        match timeout(Duration::from_secs(60), handle(&messages, &config, message, is_offline, html, buttons, test_group.as_deref(), normal, &mut diagnostics, &mut update_job, &mut developer_job, pending_activation.is_some(), &mut restart_code)).await {
                            Ok(Ok(())) => {}
                            Ok(Err(_)) => eprintln!("MATTER_BAILEYS_COMMAND=REJECTED_OR_UNCERTAIN"),
                            Err(_) => {
                                eprintln!("MATTER_BAILEYS_EXIT_REASON=COMMAND_PROCESSING_TIMEOUT; NO_COMMAND_REPLAY");
                                restart_code = 79;
                                break Ok(());
                            }
                        }
                        if let Some((chat, key)) = target.filter(|_| !runtime_pause::paused(&config.session_db)) {
                            recent.observe(&chat, &key, unix_ms());
                            if recent.save(&config.session_db).is_err() {
                                eprintln!("MATTER_BAILEYS_RECONNECT_TARGET=NOT_PERSISTED");
                            }
                        }
                        if restart_code != 0 { break Ok(()); }
                    }
                }
            }
        }
    }.await;
    if !worker.is_finished() {
        worker.abort();
        let _ = worker.await;
    }
    let _ = timeout(Duration::from_secs(10), messages.socket.end(None, None)).await;
    let flushed = auth.flush().await;
    if flushed.is_err() {
        eprintln!("MATTER_BAILEYS_SIGNAL_FLUSH=FAILED");
    } else {
        println!("MATTER_BAILEYS_SIGNAL_FLUSH=OK");
    }
    if let Some(job) = update_job { let _ = job.task.await; }
    if let Some(job) = developer_job { job.task.abort(); }
    flushed?;
    result.map(|_| if restart_code == 80 { 0 } else { restart_code })
}

// Read-only Linux inventory, no command lines, environment or arbitrary shell.
fn server_tasks() -> String {
    let Ok(entries) = std::fs::read_dir("/proc") else { return "Tasks · Server\nInventario no disponible".into(); };
    let mut rows = Vec::new();
    for entry in entries.filter_map(|e| e.ok()).take(4096) {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else { continue; };
        let Ok(status) = std::fs::read_to_string(entry.path().join("status")) else { continue; };
        let field = |key: &str| status.lines().find_map(|line| line.strip_prefix(key)).map(str::trim);
        let Some(name) = field("Name:") else { continue; };
        let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')).take(24).collect();
        if name.is_empty() { continue; }
        let state = field("State:").and_then(|v| v.chars().next()).filter(|c| c.is_ascii_alphabetic()).unwrap_or('?');
        let rss = field("VmRSS:").and_then(|v| v.split_whitespace().next()).and_then(|n| n.parse::<u64>().ok()).unwrap_or(0);
        rows.push((rss, pid, state, name));
    }
    rows.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut body = format!("Tasks · Server\nProcesos observados: {}\nPrincipales por RAM residente:", rows.len());
    for (rss, pid, state, name) in rows.into_iter().take(12) {
        body.push_str(&format!("\n{pid} · {name} · {state} · {:.1} MiB", rss as f64 / 1024.0));
    }
    body.push_str("\nConsulta de solo lectura; no se modificaron procesos.");
    body
}

fn health_failure_count(previous: u8, healthy: bool) -> u8 {
    if healthy { 0 } else { previous.saturating_add(1) }
}

// Recover with the existing authenticated session; never clear credentials
// or request pairing on a server/transport failure. Explicit logout,
// forbidden, multi-device mismatch and replaced connections stay terminal.
fn disconnect_exit_code(code: Option<u16>) -> u8 {
    match code {
        Some(401 | 403 | 411 | 440) => 78,
        Some(408 | 428 | 500 | 502 | 503 | 504 | 515) => 79,
        _ => 1,
    }
}

// Lost protocol events require a controlled restart, not silent skipping.
fn event_receive_error(stream: &str, error: tokio::sync::broadcast::error::RecvError) -> anyhow::Error {
    use tokio::sync::broadcast::error::RecvError;
    match error {
        RecvError::Lagged(count) => eprintln!("MATTER_BAILEYS_EXIT_REASON=EVENT_LAG; STREAM={stream}; LOST={count}"),
        RecvError::Closed => eprintln!("MATTER_BAILEYS_EXIT_REASON=EVENT_STREAM_CLOSED; STREAM={stream}"),
    }
    anyhow!("Baileys event stream unavailable")
}

// Use all logical CPUs available to this process, without a fixed worker cap.
fn runtime_workers(available: Option<usize>) -> usize {
    available.unwrap_or(1).max(1)
}

fn main() -> std::process::ExitCode {
    let available = std::thread::available_parallelism().ok().map(|n| n.get());
    let workers = runtime_workers(available);
    // A legacy fixed worker setting must not silently defeat automatic selection.
    if env::var_os("MATTER_BAILEYS_TOKIO_WORKERS").is_some() {
        eprintln!("MATTER_BAILEYS_TOKIO_LEGACY_OVERRIDE=IGNORED");
    }
    if available.is_none() {
        eprintln!("MATTER_BAILEYS_TOKIO_CPU_DETECTION=UNAVAILABLE; using one worker");
    }
    eprintln!("MATTER_BAILEYS_TOKIO_MODE=AUTO");
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(workers)
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => {
            eprintln!("MATTER_BAILEYS_TOKIO=RUNTIME_FAILED");
            return std::process::ExitCode::FAILURE;
        }
    };
    eprintln!("MATTER_BAILEYS_TOKIO_WORKERS={}", runtime.metrics().num_workers());
    match runtime.block_on(run()) {
        Ok(code) => std::process::ExitCode::from(code),
        Err(_) => {
            eprintln!("MATTER_BAILEYS=FAILED; no automatic pairing");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_failure_budget_resets_on_success() {
        assert_eq!(health_failure_count(0, false), 1);
        assert_eq!(health_failure_count(2, false), 3);
        assert_eq!(health_failure_count(2, true), 0);
        assert_eq!(health_failure_count(u8::MAX, false), u8::MAX);
    }

    #[test]
    fn disconnect_recovery_preserves_session_and_retries_server_500() {
        for code in [408, 428, 500, 502, 503, 504, 515] {
            assert_eq!(disconnect_exit_code(Some(code)), 79);
        }
        for code in [401, 403, 411, 440] {
            assert_eq!(disconnect_exit_code(Some(code)), 78);
        }
        assert_eq!(disconnect_exit_code(None), 1);
    }

    #[test]
    fn tokio_workers_use_all_available_parallelism_without_a_fixed_cap() {
        assert_eq!(runtime_workers(None), 1);
        assert_eq!(runtime_workers(Some(0)), 1);
        for count in [1, 2, 4, 8, 16, 64, 128, 256] {
            assert_eq!(runtime_workers(Some(count)), count);
        }
    }

    #[test]
    fn tokio_runtime_uses_the_selected_worker_count() {
        for count in [1, 2, 4, 8] {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(runtime_workers(Some(count)))
                .enable_all()
                .build()
                .unwrap();
            assert_eq!(runtime.metrics().num_workers(), count);
        }
    }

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
        assert_eq!(maintenance_ipc_reason(&anyhow!("Controller denied the operation")).0, "DENIED");
        assert_eq!(maintenance_ipc_reason(&std::io::Error::from(std::io::ErrorKind::ConnectionRefused).into()).0, "TRANSPORT");
    }

    #[test]
    fn ui_text_probe_is_sender_chat_scoped_and_expires() {
        let now = Instant::now();
        let mut diagnostics = RichDiagnostics::default();
        diagnostics.remember_ui_probe("group-a", "sender-a", now);
        assert!(diagnostics.ui_probe_active("group-a", "sender-a", now));
        assert!(!diagnostics.ui_probe_active("group-b", "sender-a", now));
        assert!(!diagnostics.ui_probe_active("group-a", "sender-b", now));
        assert!(!diagnostics.ui_probe_active("group-a", "sender-a", now + Duration::from_secs(180)));
    }

    #[test]
    fn visual_probe_status_never_lists_manual_ack_commands() {
        for label in ["UI NATIVA", "ROW NATIVA", "ROW LEGACY"] {
            let status = visual_probe_status(label);
            assert_eq!(status, format!("{label}: SDK aceptó el envío; ACK y visualización sin verificar."));
            assert!(!status.contains("=/>test ack"));
            assert!(!status.contains("Pruebas manuales"));
            assert_eq!(status.lines().count(), 1);
        }
    }

    #[test]
    fn maintenance_ack_requires_exact_message_destination_and_id() {
        let ack = |tag, class, from, id, error| maintenance_ack("chat@g.us", "report", tag, class, from, id, error);
        assert_eq!(ack("ack", Some("message"), Some("chat@g.us"), Some("report"), None), Some(true));
        assert_eq!(ack("ack", Some("message"), Some("chat@g.us"), Some("report"), Some("0")), Some(true));
        assert_eq!(ack("ack", Some("message"), Some("chat@g.us"), Some("report"), Some("479")), Some(false));
        assert_eq!(ack("ack", Some("message"), Some("other@g.us"), Some("report"), None), None);
        assert_eq!(ack("ack", Some("message"), Some("chat@g.us"), Some("other"), None), None);
        assert_eq!(ack("ack", Some("receipt"), Some("chat@g.us"), Some("report"), None), None);
        assert_eq!(ack("receipt", Some("message"), Some("chat@g.us"), Some("report"), None), None);
    }

    #[test]
    fn stage_failure_only_accepts_bounded_metadata() {
        let candidate = "a".repeat(40);
        let input = format!("private text\nMATTER_UPDATE_FAILURE=BUILD:{candidate}\n");
        let failure = parse_stage_failure(input.as_bytes(), Some(17));
        assert_eq!(failure.phase, "Pruebas / compilación");
        assert_eq!(failure.code, Some(17));
        assert_eq!(failure.candidate.as_deref(), Some(candidate.as_str()));
        let input = format!("MATTER_UPDATE_FAILURE=BUILD:{candidate}\nMATTER_UPDATE_DETAIL=TEST:1:CLASSIC_TEMPLATE\nMATTER_UPDATE_DETAIL=RUSTC:/secret\n");
        let detailed = parse_stage_failure(input.as_bytes(), Some(101));
        assert!(detailed.detail.as_deref().unwrap().contains("maintenance_reports_use_the_compact_matter_design"));
        assert_eq!(update_error_detail("RUSTC:E0308", "Pruebas / compilación").as_deref(), Some("Error del compilador Rust E0308"));
        assert!(update_error_detail("TEST:1:/private/path", "Pruebas / compilación").is_none());
        assert!(update_test_context("TEST:ASSERTION:status_works_while_off_and_global_defaults_are_not_masked_by_power").unwrap().contains("aserción"));
        assert!(update_test_context("TEST:PANIC:/private/path").is_none());
        let input = format!("MATTER_UPDATE_FAILURE=BUILD:{candidate}\nMATTER_UPDATE_DETAIL=TEST:1:OTHER\nMATTER_UPDATE_CONTEXT=TEST:ASSERTION:status_works_while_off_and_global_defaults_are_not_masked_by_power\n");
        assert!(parse_stage_failure(input.as_bytes(), Some(101)).detail.unwrap().contains("Prueba(s): status_works_while_off"));
        assert!(update_error_detail("RUSTC:E0308", "Integridad / snapshot").is_none());
        let failure = parse_stage_failure(b"MATTER_UPDATE_FAILURE=BUILD:/private/file", Some(1));
        assert!(failure.candidate.is_none());
    }

    #[test]
    fn rich_rejection_reports_only_bounded_codes_and_consumes_matching_failure() {
        let mut d = RichDiagnostics::default();
        d.remember("a", "id", "HTML_TEST");
        let ack = |chat: &str, from_me, error: &str| RecvEvent::BadAck {
            key: WaMessageKey {
                remote_jid: Some(chat.into()),
                id: Some("id".into()),
                from_me: Some(from_me),
                ..Default::default()
            },
            error: error.into(),
        };
        assert!(d.observe(&ack("b", true, "479")).is_none());
        assert!(d.observe(&ack("a", false, "479")).is_none());
        assert!(d.observe(&ack("a", true, "0")).is_none());
        assert_eq!(
            d.observe(&ack("a", true, "479")),
            Some(("a".into(), "HTML experimental · WhatsApp rechazó el envío (ACK: 479).".into()))
        );
        assert!(d.observe(&ack("a", true, "479")).is_none());
        d.remember("a", "id", "HTML_SHEET");
        assert_eq!(d.observe(&ack("a", true, "479")), Some(("a".into(), "Pantalla HTML embebida · WhatsApp rechazó el envío (ACK: 479).".into())));
        assert_eq!(rich_error_code("secret\n"), "UNKNOWN");
        assert_eq!(rich_error_code("123456789"), "UNKNOWN");
    }

    #[test]
    fn explicit_rich_probe_reports_correlated_server_ack_once() {
        let mut d = RichDiagnostics::default();
        d.remember("a", "id", "RICH_CONTROL");
        let ack = |chat: &str, from_me| RecvEvent::MessageAck {
            key: WaMessageKey {
                remote_jid: Some(chat.into()),
                id: Some("id".into()),
                from_me: Some(from_me),
                ..Default::default()
            },
            status: baileys_rs::proto::web_message_info::Status::ServerAck as i32,
            timestamp: None,
            phash: None,
        };
        assert!(d.observe(&ack("b", true)).is_none());
        assert!(d.observe(&ack("a", false)).is_none());
        assert!(d.observe(&ack("a", true)).unwrap().1.contains("ACK del servidor confirmado"));
        assert!(d.observe(&ack("a", true)).is_none());
        let mut variant = RichDiagnostics::default();
        variant.remember("a", "id", "RICH VIEWONCE INNER");
        assert!(variant.observe(&ack("a", true)).unwrap().1.starts_with("RICH VIEWONCE INNER · ACK"));
        assert!(variant.observe(&ack("a", true)).is_none());
        d.remember("a", "id", "HTML_MENU");
        assert!(d.observe(&ack("a", true)).is_none());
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
