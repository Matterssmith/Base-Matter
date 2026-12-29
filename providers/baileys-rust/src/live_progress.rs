//! Text pages and bounded live command progress.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{anyhow, bail, Result};
use baileys_rs::{
    socket::MessagesSocket,
    types::{SocketEvent, WaMessage, WaMessageKey},
    utils::{AnyMessageContent, MessageGenerationOptions},
};
use std::time::{Duration, Instant};
use tokio::{sync::broadcast, time::timeout};

const PAGE_AGE: Duration = Duration::from_secs(10 * 60);
const SEND_LIMIT: Duration = Duration::from_secs(10);

pub fn verified(key: &WaMessageKey, chat: &str) -> bool {
    key.from_me == Some(true) && key.remote_jid.as_deref() == Some(chat)
        && key.id.as_deref().is_some_and(|id| !id.is_empty() && id.len() <= 256
            && !id.chars().any(char::is_control))
}

async fn edit(
    messages: &MessagesSocket, chat: &str, key: &WaMessageKey, body: String,
    options: MessageGenerationOptions,
) -> Result<WaMessageKey> {
    edit_content(messages, chat, key, AnyMessageContent::Text(body), options).await
}

async fn edit_content(
    messages: &MessagesSocket, chat: &str, key: &WaMessageKey, content: AnyMessageContent,
    mut options: MessageGenerationOptions,
) -> Result<WaMessageKey> {
    if !verified(key, chat) { bail!("Invalid outgoing text edit target"); }
    options.edit = Some(key.clone());
    options.message_id = None;
    let sent = timeout(SEND_LIMIT,
        messages.send_message(chat, content, options)).await?
        .map_err(|_| anyhow!("SDK rejected text edit"))?;
    if !verified(&sent.key, chat) { bail!("Unverified edit key"); }
    Ok(sent.key)
}

pub async fn new_page(
    messages: &MessagesSocket, chat: &str, body: String, options: MessageGenerationOptions,
) -> Result<(WaMessage, WaMessageKey)> {
    new_page_content(messages, chat, AnyMessageContent::Text(body), options).await
}

async fn new_page_content(
    messages: &MessagesSocket, chat: &str, content: AnyMessageContent, options: MessageGenerationOptions,
) -> Result<(WaMessage, WaMessageKey)> {
    // The initial text is visually blank, not an empty wire payload.
    // Edits and metadata remain observable to WhatsApp and other clients.
    let mut initial_options = options.clone();
    // The blank placeholder must not mention anyone; only the edited text does.
    initial_options.mentions.clear();
    if let Some(context) = initial_options.context_info.as_mut() {
        context.mentioned_jid.clear();
    }
    let sent = timeout(SEND_LIMIT,
        messages.send_message(chat, AnyMessageContent::Text("\u{2800}".into()), initial_options)).await?
        .map_err(|_| anyhow!("SDK rejected initial text page"))?;
    let wire = edit_content(messages, chat, &sent.key, content, options).await?;
    Ok((sent, wire))
}

/// All ordinary text responses share the same two-step transport. Existing
/// edits keep their original target. Non-text protocol types are not rewritten.
pub async fn send_text(
    messages: &MessagesSocket, chat: &str, content: AnyMessageContent,
    options: MessageGenerationOptions,
) -> Result<WaMessage> {
    match content {
        AnyMessageContent::Text(body) if options.edit.is_none() => {
            let (sent, _) = new_page(messages, chat, body, options).await?;
            Ok(sent)
        }
        content => messages.send_message(chat, content, options).await
            .map_err(|_| anyhow!("SDK rejected message")),
    }
}

/// Opt-in preview is applied only to the final edit of an ordinary text page.
/// No retry or separate image message is introduced.
pub async fn send_presented_text(
    messages: &MessagesSocket, chat: &str, body: String, options: MessageGenerationOptions,
    command: &str,
) -> Result<WaMessage> {
    let content = crate::link_preview::presented_text(chat, command, body, &options);
    match content {
        AnyMessageContent::Text(_) => send_text(messages, chat, content, options).await,
        content => {
            let (sent, _) = new_page_content(messages, chat, content, options).await?;
            Ok(sent)
        }
    }
}

pub struct Notice {
    key: WaMessageKey,
    wire: WaMessageKey,
    created: Instant,
    rejected: bool,
    page: u32,
}

impl Notice {
    pub async fn start(messages: &MessagesSocket, chat: &str, body: String, command: &str) -> Result<Self> {
        let (sent, wire) = new_page(messages, chat, body, MessageGenerationOptions::default()).await?;
        crate::response_help::remember(chat, command, &sent);
        Ok(Self { key: sent.key, wire, created: Instant::now(), rejected: false, page: 1 })
    }

    pub fn observe_ack(&mut self, chat: &str, from: Option<&str>, id: Option<&str>, error: Option<&str>) {
        if from == Some(chat) && error.is_some_and(|e| !e.is_empty() && e != "0")
            && (id == self.wire.id.as_deref() || id == self.key.id.as_deref()) {
            self.rejected = true;
        }
    }

    pub async fn publish(&mut self, messages: &MessagesSocket, chat: &str, body: &str,
                         command: &str, force_new: bool) -> Result<WaMessageKey> {
        if !force_new && !self.rejected && self.created.elapsed() < PAGE_AGE {
            let content = if self.page > 1 { format!("Continuación {}\n{body}", self.page) } else { body.to_owned() };
            if let Ok(wire) = edit(messages, chat, &self.key, content, MessageGenerationOptions::default()).await {
                self.wire = wire.clone();
                return Ok(wire);
            }
        }
        // A known rejection, elapsed edit window, full page or synchronous SDK
        // error rolls over once. Never keep editing an expired target.
        self.page = self.page.saturating_add(1);
        let (sent, wire) = new_page(messages, chat, format!("Continuación {}\n{body}", self.page),
            MessageGenerationOptions::default()).await?;
        crate::response_help::remember(chat, command, &sent);
        self.key = sent.key;
        self.wire = wire.clone();
        self.created = Instant::now();
        self.rejected = false;
        Ok(wire)
    }

    pub async fn finish(&mut self, messages: &MessagesSocket, chat: &str,
                        body: &str, command: &str) -> Result<WaMessageKey> {
        let mut events = messages.socket.subscribe();
        let key = self.publish(messages, chat, body, command, false).await?;
        if matches!(wait_ack(&mut events, chat, &key).await, Some(false)) {
            return self.publish(messages, chat, body, command, true).await;
        }
        Ok(key)
    }
}

/// Update must never create a blank placeholder or a continuation during
/// progress. Fresh text is reserved for the initial and terminal notices.
pub async fn update_message(messages: &MessagesSocket, chat: &str, body: &str) -> Result<WaMessageKey> {
    let options = MessageGenerationOptions::default();
    let content = crate::link_preview::presented_text(chat, "=/>update", body.to_owned(), &options);
    let sent = timeout(SEND_LIMIT, messages.send_message(chat, content,
        options)).await?.map_err(|_| anyhow!("SDK rejected Update message"))?;
    if !verified(&sent.key, chat) { bail!("Unverified Update message"); }
    crate::response_help::remember(chat, "=/>update", &sent);
    Ok(sent.key)
}

async fn edit_update_preview(
    messages: &MessagesSocket, chat: &str, key: &WaMessageKey, body: &str,
) -> Result<WaMessageKey> {
    let options = MessageGenerationOptions::default();
    let content = crate::link_preview::presented_text(chat, "=/>update", body.to_owned(), &options);
    edit_content(messages, chat, key, content, options).await
}

const UPDATE_ACK_LIMIT: Duration = Duration::from_secs(5);

#[derive(Debug, PartialEq, Eq)]
enum UpdateEditState {
    Ready,
    Awaiting { id: String, since: Instant },
    Frozen,
}

impl UpdateEditState {
    fn can_edit(&mut self, now: Instant) -> bool {
        if matches!(self, Self::Awaiting { since, .. } if now.saturating_duration_since(*since) >= UPDATE_ACK_LIMIT) {
            *self = Self::Frozen;
        }
        matches!(self, Self::Ready)
    }

    fn observe(&mut self, chat: &str, from: Option<&str>, id: Option<&str>, error: Option<&str>) {
        if let Self::Awaiting { id: expected, .. } = self {
            if from == Some(chat) && id == Some(expected.as_str()) {
                *self = if matches!(error, None | Some("" | "0")) { Self::Ready } else { Self::Frozen };
            }
        }
    }
}

/// Separate policy from paged Eval/Exec: no new progress messages, no
/// overlapping edits, and no retries after a rejection or missing ACK.
pub struct UpdateNotice {
    key: WaMessageKey,
    created: Instant,
    state: UpdateEditState,
}

impl UpdateNotice {
    pub async fn start(messages: &MessagesSocket, chat: &str, body: String) -> Result<Self> {
        let key = update_message(messages, chat, &body).await?;
        let id = key.id.clone().ok_or_else(|| anyhow!("Missing Update key"))?;
        let now = Instant::now();
        Ok(Self { key, created: now, state: UpdateEditState::Awaiting { id, since: now } })
    }

    pub fn observe_ack(&mut self, chat: &str, from: Option<&str>, id: Option<&str>, error: Option<&str>) {
        self.state.observe(chat, from, id, error);
    }

    fn can_edit(&mut self) -> bool {
        if self.created.elapsed() >= PAGE_AGE { self.state = UpdateEditState::Frozen; }
        self.state.can_edit(Instant::now())
    }

    pub async fn publish_live_update(&mut self, messages: &MessagesSocket, chat: &str, body: &str) -> Result<()> {
        if !self.can_edit() { return Ok(()); }
        match edit_update_preview(messages, chat, &self.key, body).await {
            Ok(wire) => {
                let id = wire.id.ok_or_else(|| anyhow!("Missing Update edit key"))?;
                self.state = UpdateEditState::Awaiting { id, since: Instant::now() };
                Ok(())
            }
            Err(error) => {
                self.state = UpdateEditState::Frozen;
                eprintln!("MATTER_UPDATE_LIVE=EDIT_FROZEN");
                Err(error)
            }
        }
    }

    /// Return whether the terminal report was sent as a new message. The
    /// caller can use it as the notification and avoid redundant messages.
    pub async fn terminal(&mut self, messages: &MessagesSocket, chat: &str, body: &str) -> Result<(WaMessageKey, bool)> {
        if self.can_edit() {
            if let Ok(key) = edit_update_preview(messages, chat, &self.key, body).await {
                return Ok((key, false));
            }
        }
        self.state = UpdateEditState::Frozen;
        Ok((update_message(messages, chat, body).await?, true))
    }

    pub async fn finish(&mut self, messages: &MessagesSocket, chat: &str, body: &str) -> Result<(WaMessageKey, bool)> {
        let mut events = messages.socket.subscribe();
        let (key, fresh) = self.terminal(messages, chat, body).await?;
        if !fresh && wait_ack(&mut events, chat, &key).await != Some(true) {
            return Ok((update_message(messages, chat, body).await?, true));
        }
        Ok((key, fresh))
    }
}

async fn wait_ack(events: &mut broadcast::Receiver<SocketEvent>, chat: &str, key: &WaMessageKey) -> Option<bool> {
    timeout(Duration::from_secs(3), async {
        loop {
            let event = events.recv().await.ok()?;
            if let SocketEvent::Node(node) = event {
                if let Some(accepted) = crate::maintenance_ack(
                    chat, key.id.as_deref()?, &node.tag,
                    node.attrs.get("class").map(String::as_str),
                    node.attrs.get("from").map(String::as_str),
                    node.attrs.get("id").map(String::as_str),
                    node.attrs.get("error").map(String::as_str),
                ) { return Some(accepted); }
            }
        }
    }).await.ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn update_edit_gate_never_reopens_after_rejection_or_timeout() {
        let now = Instant::now();
        let mut state = UpdateEditState::Awaiting { id: "initial".into(), since: now };
        assert!(!state.can_edit(now));
        state.observe("group", Some("other"), Some("initial"), None);
        state.observe("group", Some("group"), Some("wrong"), None);
        assert!(!state.can_edit(now));
        state.observe("group", Some("group"), Some("initial"), None);
        assert!(state.can_edit(now));
        state = UpdateEditState::Awaiting { id: "edit".into(), since: now };
        state.observe("group", Some("group"), Some("edit"), Some("479"));
        for _ in 0..1000 { assert!(!state.can_edit(now)); }
        state.observe("group", Some("group"), Some("edit"), None);
        assert_eq!(state, UpdateEditState::Frozen);
        state = UpdateEditState::Awaiting { id: "lost".into(), since: now };
        assert!(!state.can_edit(now + UPDATE_ACK_LIMIT));
        state.observe("group", Some("group"), Some("lost"), None);
        assert_eq!(state, UpdateEditState::Frozen);
    }

    #[test]
    fn rejects_only_correlated_owned_ack() {
        let key = |id: &str| WaMessageKey { id: Some(id.into()), remote_jid: Some("chat".into()), from_me: Some(true), ..Default::default() };
        let mut notice = Notice { key: key("original"), wire: key("edit"), created: Instant::now(), rejected: false, page: 1 };
        notice.observe_ack("chat", Some("other"), Some("edit"), Some("479"));
        notice.observe_ack("chat", Some("chat"), Some("wrong"), Some("479"));
        notice.observe_ack("chat", Some("chat"), Some("edit"), Some("0"));
        assert!(!notice.rejected);
        notice.observe_ack("chat", Some("chat"), Some("edit"), Some("479"));
        assert!(notice.rejected);
    }
}
