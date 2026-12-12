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
