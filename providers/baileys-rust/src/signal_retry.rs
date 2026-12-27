//! Matter-owned regression helpers for Signal retry and sender-key delivery memory.
//! These helpers mirror the SDK overlay's state contract; the live relay fix is
//! applied to the pinned SDK by scripts/patch-baileys-socket.py.

use baileys_rs::{
    proto::{message::protocol_message, Message},
    signal::SenderKeyDistributionMessage,
    wa_binary::BinaryNode,
};
use std::collections::HashSet;

/// Identifies a sender-key generation. Iteration is deliberately excluded:
/// it advances while the same distribution key remains valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SenderKeyGeneration {
    sender: String,
    key_id: u32,
    signing_key: Vec<u8>,
}

impl SenderKeyGeneration {
    pub fn from_distribution_message(sender: &str, serialized: &[u8]) -> Option<Self> {
        if sender.is_empty() || sender.len() > 256 {
            return None;
        }
        let message = SenderKeyDistributionMessage::from_serialized(serialized).ok()?;
        Some(Self {
            sender: sender.to_owned(),
            key_id: message.get_id(),
            signing_key: message.get_signature_key().to_vec(),
        })
    }
}

/// Explicit generation + confirmed recipient state; no sentinel keys in a map.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SenderKeyMemory {
    generation: Option<SenderKeyGeneration>,
    recipients: HashSet<String>,
}

impl SenderKeyMemory {
    /// Returns true only when the generation changed and prior recipients were invalidated.
    pub fn prepare(&mut self, generation: SenderKeyGeneration) -> bool {
        if self.generation.as_ref() == Some(&generation) {
            return false;
        }
        self.generation = Some(generation);
        self.recipients.clear();
        true
    }

    /// Records only JIDs present on successfully encrypted participant nodes.
    /// Returns true when at least one new confirmed recipient was added.
    pub fn mark_nodes(&mut self, nodes: &[BinaryNode]) -> bool {
        let mut changed = false;
        for node in nodes {
            if node.tag != "to" {
                continue;
            }
            let Some(jid) = node.attrs.get("jid") else {
                continue;
            };
            if valid_recipient(jid) {
                changed |= self.recipients.insert(jid.clone());
            }
        }
        changed
    }

    pub fn contains(&self, jid: &str) -> bool {
        self.recipients.contains(jid)
    }

    pub fn len(&self) -> usize {
        self.recipients.len()
    }

    pub fn is_empty(&self) -> bool {
        self.recipients.is_empty()
    }
}

fn valid_recipient(jid: &str) -> bool {
    !jid.is_empty()
        && jid.len() <= 256
        && !jid.chars().any(char::is_control)
        && (jid.ends_with("@s.whatsapp.net")
            || jid.ends_with("@lid")
            || jid.ends_with("@hosted")
            || jid.ends_with("@hosted.lid"))
}

/// Preserve edit semantics across retries; blank/invisible text is not an edit.
pub fn retry_edit_attribute(message: &Message) -> Option<&'static str> {
    let protocol = message.protocol_message.as_ref()?;
    if protocol.r#type != Some(protocol_message::Type::MessageEdit as i32) {
        return None;
    }
    let edited = protocol.edited_message.as_ref()?;
    let normalized = baileys_rs::utils::normalize_message_content(edited);
    let visible_text = normalized.conversation.as_deref().is_some_and(|text| {
        text.chars().any(|ch| {
            !ch.is_whitespace()
                && !matches!(
                    ch,
                    '\u{2800}' | '\u{200b}' | '\u{2060}' | '\u{feff}'
                )
        })
    });
    let has_payload = visible_text
        || normalized.image_message.is_some()
        || normalized.video_message.is_some()
        || normalized.audio_message.is_some()
        || normalized.sticker_message.is_some()
        || normalized.document_message.is_some()
        || normalized.contact_message.is_some()
        || normalized.contacts_array_message.is_some()
        || normalized.live_location_message.is_some()
        || normalized.list_message.is_some()
        || normalized.list_response_message.is_some()
        || normalized.buttons_response_message.is_some()
        || normalized.order_message.is_some()
        || normalized.product_message.is_some()
        || normalized.interactive_response_message.is_some()
        || normalized.group_invite_message.is_some()
        || normalized.poll_creation_message.is_some()
        || normalized.poll_creation_message_v2.is_some()
        || normalized.poll_creation_message_v3.is_some()
        || normalized.poll_update_message.is_some()
        || normalized.reaction_message.is_some()
        || normalized.enc_reaction_message.is_some()
        || normalized.event_message.is_some();
    has_payload.then_some("1")
}

#[cfg(test)]
mod tests {
    use super::*;
    use baileys_rs::{
        proto::message::ProtocolMessage,
        wa_binary::{BinaryNodeAttributes, BinaryNodeData},
    };

    fn node(jid: &str) -> BinaryNode {
        BinaryNode {
            tag: "to".to_owned(),
            attrs: BinaryNodeAttributes::from([("jid".to_owned(), jid.to_owned())]),
            content: Some(BinaryNodeData::List(Vec::new())),
        }
    }

    #[test]
    fn generation_ignores_iteration_and_tracks_key_rotation() {
        let sender = "5215598765432:1@s.whatsapp.net";
        let first = SenderKeyDistributionMessage::new(17, 0, vec![1; 32], vec![2; 33]);
        let next = SenderKeyDistributionMessage::new(17, 5, vec![3; 32], vec![2; 33]);
        let rotated = SenderKeyDistributionMessage::new(18, 0, vec![4; 32], vec![5; 33]);

        let first_generation =
            SenderKeyGeneration::from_distribution_message(sender, first.serialize()).unwrap();
        let next_generation =
            SenderKeyGeneration::from_distribution_message(sender, next.serialize()).unwrap();
        let rotated_generation =
            SenderKeyGeneration::from_distribution_message(sender, rotated.serialize()).unwrap();

        assert_eq!(first_generation, next_generation);
        assert_ne!(first_generation, rotated_generation);
        assert!(SenderKeyGeneration::from_distribution_message("", first.serialize()).is_none());
    }

    #[test]
    fn only_successfully_encrypted_nodes_enter_memory() {
        let mut memory = SenderKeyMemory::default();
        let key = SenderKeyDistributionMessage::new(17, 0, vec![1; 32], vec![2; 33]);
        let generation = SenderKeyGeneration::from_distribution_message(
            "5215598765432:1@s.whatsapp.net",
            key.serialize(),
        )
        .unwrap();

        assert!(memory.prepare(generation.clone()));
        assert!(memory.mark_nodes(&[node("5215512345678:2@s.whatsapp.net")]));
        assert!(memory.contains("5215512345678:2@s.whatsapp.net"));
        assert!(!memory.contains("5215512345679:3@s.whatsapp.net"));
        assert!(!memory.mark_nodes(&[node("5215512345678:2@s.whatsapp.net")]));
        assert!(!memory.prepare(generation));

        let rotated = SenderKeyGeneration::from_distribution_message(
            "5215598765432:1@s.whatsapp.net",
            SenderKeyDistributionMessage::new(18, 0, vec![4; 32], vec![5; 33]).serialize(),
        )
        .unwrap();
        assert!(memory.prepare(rotated));
        assert!(memory.is_empty());
    }

    #[test]
    fn edit_classification_requires_protocol_edit_with_visible_payload() {
        let blank = Message {
            conversation: Some("\u{2800}".to_owned()),
            ..Default::default()
        };
        let edited = Message {
            protocol_message: Some(
                ProtocolMessage {
                    r#type: Some(protocol_message::Type::MessageEdit as i32),
                    edited_message: Some(
                        Message {
                            conversation: Some("visible".to_owned()),
                            ..Default::default()
                        }
                        .into(),
                    ),
                    ..Default::default()
                }
                .into(),
            ),
            ..Default::default()
        };
        let empty_edit = Message {
            protocol_message: Some(
                ProtocolMessage {
                    r#type: Some(protocol_message::Type::MessageEdit as i32),
                    ..Default::default()
                }
                .into(),
            ),
            ..Default::default()
        };
        let invisible_edit = Message {
            protocol_message: Some(
                ProtocolMessage {
                    r#type: Some(protocol_message::Type::MessageEdit as i32),
                    edited_message: Some(
                        Message {
                            conversation: Some("\u{2800}".to_owned()),
                            ..Default::default()
                        }
                        .into(),
                    ),
                    ..Default::default()
                }
                .into(),
            ),
            ..Default::default()
        };

        assert_eq!(retry_edit_attribute(&blank), None);
        assert_eq!(retry_edit_attribute(&Message::default()), None);
        assert_eq!(retry_edit_attribute(&empty_edit), None);
        assert_eq!(retry_edit_attribute(&invisible_edit), None);
        assert_eq!(retry_edit_attribute(&edited), Some("1"));
    }
}
