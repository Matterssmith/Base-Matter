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
    mut options: MessageGenerationOptions,
) -> Result<WaMessageKey> {
    if !verified(key, chat) { bail!("Invalid outgoing text edit target"); }
    options.edit = Some(key.clone());
    options.message_id = None;
    let sent = timeout(SEND_LIMIT,
        messages.send_message(chat, AnyMessageContent::Text(body), options)).await?
        .map_err(|_| anyhow!("SDK rejected text edit"))?;
    if !verified(&sent.key, chat) { bail!("Unverified edit key"); }
    Ok(sent.key)
}

pub async fn new_page(
    messages: &MessagesSocket, chat: &str, body: String, options: MessageGenerationOptions,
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
    let wire = edit(messages, chat, &sent.key, body, options).await?;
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

pub struct Notice {
    key: WaMessageKey,
    wire: WaMessageKey,
    created: Instant,
    rejected: bool,
    page: u32,
    last_live_rollover: Option<Instant>,
}

impl Notice {
    pub async fn start(messages: &MessagesSocket, chat: &str, body: String, command: &str) -> Result<Self> {
        let (sent, wire) = new_page(messages, chat, body, MessageGenerationOptions::default()).await?;
        crate::response_help::remember(chat, command, &sent);
        Ok(Self { key: sent.key, wire, created: Instant::now(), rejected: false, page: 1, last_live_rollover: None })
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

    /// High-frequency Update edits remain serialized. Rate-limit new pages
    /// after a rejection or expired edit window; final reports still use finish.
    pub async fn publish_live_update(&mut self, messages: &MessagesSocket, chat: &str, body: &str) -> Result<()> {
        if !self.rejected && self.created.elapsed() < PAGE_AGE {
            let content = if self.page > 1 { format!("Continuación {}\n{body}", self.page) } else { body.to_owned() };
            match edit(messages, chat, &self.key, content, MessageGenerationOptions::default()).await {
                Ok(wire) => { self.wire = wire; return Ok(()); }
                Err(_) => { self.rejected = true; }
            }
        }
        if self.last_live_rollover.is_some_and(|at| at.elapsed() < Duration::from_secs(10)) {
            return Ok(());
        }
        self.last_live_rollover = Some(Instant::now());
        self.publish(messages, chat, body, "=/>update", true).await.map(|_| ())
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
    fn rejects_only_correlated_owned_ack() {
        let key = |id: &str| WaMessageKey { id: Some(id.into()), remote_jid: Some("chat".into()), from_me: Some(true), ..Default::default() };
        let mut notice = Notice { key: key("original"), wire: key("edit"), created: Instant::now(), rejected: false, page: 1, last_live_rollover: None };
        notice.observe_ack("chat", Some("other"), Some("edit"), Some("479"));
        notice.observe_ack("chat", Some("chat"), Some("wrong"), Some("479"));
        notice.observe_ack("chat", Some("chat"), Some("edit"), Some("0"));
        assert!(!notice.rejected);
        notice.observe_ack("chat", Some("chat"), Some("edit"), Some("479"));
        assert!(notice.rejected);
    }
}
