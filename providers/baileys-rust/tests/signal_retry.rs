//! Offline regression: a peer changes its Signal identity; the replacement
//! session must survive identity invalidation and encrypt to the new device.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use baileys_rs::{
    signal::LibSignalRepository,
    types::{E2ESession, E2ESessionSignedPreKey},
    utils::{crypto::generate_signal_pub_key, use_multi_file_auth_state},
};
use std::sync::Arc;

#[tokio::test]
async fn rotating_peer_identity_keeps_new_session_open() {
    let root = std::env::temp_dir().join(format!(
        "matter-signal-retry-{}-{}",
        std::process::id(), rand::random::<u64>()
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
    repo.inject_e2e_session(jid, &bundle(&old.creds)).await.unwrap();
    assert!(repo.validate_session(jid).await.exists);
    repo.inject_e2e_session(jid, &bundle(&new.creds)).await.unwrap();
    assert!(repo.validate_session(jid).await.exists);
    let encrypted = repo.encrypt_message(jid, b"retry recovery").await.unwrap();
    let decrypted = peer.decrypt_message("5215598765432:3@s.whatsapp.net", encrypted.cipher_type, &encrypted.ciphertext).await.unwrap();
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
    use baileys_rs::socket::{encrypt_participant_nodes, mark_sender_key_memory, prepare_sender_key_memory};
    use std::collections::HashMap;
    let root = std::env::temp_dir().join(format!(
        "matter-signal-distribution-{}-{}",
        std::process::id(), rand::random::<u64>()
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
        &recipients, &msg, &Default::default(), None, own, None, &repo,
    ).await.unwrap();
    assert_eq!(result.nodes.len(), 1);
    let mut memory = HashMap::from([(good.clone(), true), (bad.clone(), true)]);
    assert!(prepare_sender_key_memory(&mut memory, own));
    assert!(!memory.contains_key(&bad));
    assert!(mark_sender_key_memory(&mut memory, &recipients, &result.nodes));
    assert_eq!(memory.get(&good), Some(&true));
    assert!(!memory.contains_key(&bad));
    assert!(!prepare_sender_key_memory(&mut memory, own));
    assert_eq!(memory.get(&good), Some(&true));
    assert!(prepare_sender_key_memory(&mut memory, "1234567:1@lid"));
    assert!(!memory.contains_key(&good));
    sender.flush().await.unwrap();
    drop(repo);
    drop(sender);
    drop(peer);
    std::fs::remove_dir_all(root).unwrap();
}
