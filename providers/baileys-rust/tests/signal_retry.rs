//! Offline regression: a peer changes its Signal identity; the replacement
//! session must survive identity invalidation and encrypt to the new device.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use baileys_rs::{
    signal::LibSignalRepository,
    types::{E2ESession, E2ESessionSignedPreKey},
    utils::{crypto::generate_signal_pub_key, use_multi_file_auth_state},
};
use matter_baileys_rust::signal_retry::{
    retry_edit_attribute, SenderKeyGeneration, SenderKeyMemory,
};
use std::sync::Arc;

#[tokio::test]
async fn rotating_peer_identity_keeps_new_session_open() {
    let root = std::env::temp_dir().join(format!(
        "matter-signal-retry-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let sender = Arc::new(use_multi_file_auth_state(root.join("sender")).await.unwrap());
    let old = use_multi_file_auth_state(root.join("old")).await.unwrap();
    let new = Arc::new(use_multi_file_auth_state(root.join("new")).await.unwrap());
    sender.set_write_behind(false);
    new.set_write_behind(false);

    let bundle = |creds: &baileys_rs::types::AuthenticationCreds| E2ESession {
        registration_id: creds.registration_id,
        identity_key: generate_signal_pub_key(&creds.signed_identity_key.public),
        signed_pre_key: E2ESessionSignedPreKey {
            key_id: creds.signed_pre_key.key_id,
            public_key: generate_signal_pub_key(&creds.signed_pre_key.key_pair.public),
            signature: creds.signed_pre_key.signature.clone(),
        },
        pre_key: None,
    };
    let repo = LibSignalRepository::new(Arc::clone(&sender), None);
    let peer = LibSignalRepository::new(Arc::clone(&new), None);
    let jid = "5215512345678:2@s.whatsapp.net";

    repo.inject_e2e_session(jid, &bundle(&old.creds))
        .await
        .unwrap();
    assert!(repo.validate_session(jid).await.exists);
    repo.inject_e2e_session(jid, &bundle(&new.creds))
        .await
        .unwrap();
    assert!(repo.validate_session(jid).await.exists);

    let encrypted = repo.encrypt_message(jid, b"retry recovery").await.unwrap();
    let decrypted = peer
        .decrypt_message(
            "5215598765432:3@s.whatsapp.net",
            encrypted.cipher_type,
            &encrypted.ciphertext,
        )
        .await
        .unwrap();
    assert_eq!(decrypted, b"retry recovery");

    sender.flush().await.unwrap();
    new.flush().await.unwrap();
    drop(repo);
    drop(peer);
    drop(sender);
    drop(old);
    drop(new);
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn partial_group_distribution_does_not_mark_failed_device() {
    use baileys_rs::{signal::SenderKeyDistributionMessage, socket::encrypt_participant_nodes};

    let root = std::env::temp_dir().join(format!(
        "matter-signal-distribution-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let sender = Arc::new(use_multi_file_auth_state(root.join("sender")).await.unwrap());
    let peer = use_multi_file_auth_state(root.join("peer")).await.unwrap();
    let repo = LibSignalRepository::new(Arc::clone(&sender), None);
    let good = "5215512345678:2@s.whatsapp.net".to_string();
    let bad = "5215512345679:3@s.whatsapp.net".to_string();

    let bundle = E2ESession {
        registration_id: peer.creds.registration_id,
        identity_key: generate_signal_pub_key(&peer.creds.signed_identity_key.public),
        signed_pre_key: E2ESessionSignedPreKey {
            key_id: peer.creds.signed_pre_key.key_id,
            public_key: generate_signal_pub_key(&peer.creds.signed_pre_key.key_pair.public),
            signature: peer.creds.signed_pre_key.signature.clone(),
        },
        pre_key: None,
    };
    repo.inject_e2e_session(&good, &bundle).await.unwrap();

    let own = "5215598765432:1@s.whatsapp.net";
    let recipients = vec![good.clone(), bad.clone()];
    let msg = Default::default();
    let result = encrypt_participant_nodes(
        &recipients,
        &msg,
        &Default::default(),
        None,
        own,
        None,
        &repo,
    )
    .await
    .unwrap();
    assert_eq!(result.nodes.len(), 1);

    let distribution = SenderKeyDistributionMessage::new(17, 0, vec![1; 32], vec![2; 33]);
    let generation =
        SenderKeyGeneration::from_distribution_message(own, distribution.serialize()).unwrap();
    let mut memory = SenderKeyMemory::default();
    assert!(memory.prepare(generation));
    assert!(memory.mark_nodes(&result.nodes));
    assert!(memory.contains(&good));
    assert!(!memory.contains(&bad));
    assert_eq!(memory.len(), 1);

    sender.flush().await.unwrap();
    drop(repo);
    drop(sender);
    drop(peer);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn group_delivery_memory_tracks_key_generation_not_iteration() {
    use baileys_rs::signal::SenderKeyDistributionMessage;
    use baileys_rs::wa_binary::{BinaryNode, BinaryNodeAttributes};

    let sender = "5215598765432:1@s.whatsapp.net";
    let first = SenderKeyDistributionMessage::new(17, 0, vec![1; 32], vec![2; 33]);
    let next = SenderKeyDistributionMessage::new(17, 5, vec![3; 32], vec![2; 33]);
    let rotated = SenderKeyDistributionMessage::new(18, 0, vec![4; 32], vec![5; 33]);
    let first_gen =
        SenderKeyGeneration::from_distribution_message(sender, first.serialize()).unwrap();
    let next_gen =
        SenderKeyGeneration::from_distribution_message(sender, next.serialize()).unwrap();
    let rotated_gen =
        SenderKeyGeneration::from_distribution_message(sender, rotated.serialize()).unwrap();

    assert_eq!(first_gen, next_gen);
    assert_ne!(first_gen, rotated_gen);

    let mut memory = SenderKeyMemory::default();
    assert!(memory.prepare(first_gen));
    let delivered = BinaryNode {
        tag: "to".to_owned(),
        attrs: BinaryNodeAttributes::from([(
            "jid".to_owned(),
            "5215512345678:2@s.whatsapp.net".to_owned(),
        )]),
        content: None,
    };
    assert!(memory.mark_nodes(&[delivered]));
    assert!(!memory.prepare(next_gen));
    assert!(memory.prepare(rotated_gen));
    assert!(memory.is_empty());
}

#[test]
fn retry_preserves_edit_classification_without_reclassifying_blank() {
    use baileys_rs::proto::{message::protocol_message, Message, message::ProtocolMessage};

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
    assert_eq!(retry_edit_attribute(&edited), Some("1"));
    assert_eq!(retry_edit_attribute(&empty_edit), None);
    assert_eq!(retry_edit_attribute(&invisible_edit), None);
    assert_eq!(retry_edit_attribute(&Message::default()), None);
}
