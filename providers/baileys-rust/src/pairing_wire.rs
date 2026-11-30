//! Code-link cryptographic finish, separate from socket and persistence.
//! Protocol reference: LuferOS/Baileys-next 15b5391f95cdae75711f961a32224b6a9c4d8f33,
//! src/Socket/messages-recv.ts, link_code_companion_reg; MIT, see NOTICE-PAIRING.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use anyhow::{bail, Result};
use baileys_rs::{
    types::AuthenticationCreds,
    utils::{aes_decrypt_ctr, aes_encrypt_gcm, derive_pairing_code_key, hkdf, Curve},
};
use base64::{engine::general_purpose::STANDARD, Engine};
use rand::{rngs::OsRng, RngCore};
use zeroize::Zeroizing;

const BUNDLE_INFO: &[u8] = b"link_code_pairing_key_bundle_encryption_key";
const ADV_INFO: &[u8] = b"adv_secret";

/// No Debug/Serialize: the ADV secret is local and must never be sent as part
/// of the finish stanza or persisted before signed identity and Open checks.
pub struct FinishBundle {
    pub wrapped_key_bundle: Vec<u8>,
    pub companion_identity_public: Vec<u8>,
    pub pairing_ref: Vec<u8>,
    pub adv_secret: Zeroizing<String>,
}

/// Invoke only for the active, explicitly requested code attempt, on the
/// authenticated Noise transport. This does not mark credentials registered.
pub fn build_finish(
    creds: &AuthenticationCreds,
    primary_identity: &[u8],
    wrapped_ephemeral: &[u8],
    pairing_ref: &[u8],
) -> Result<FinishBundle> {
    let mut random = Zeroizing::new([0u8; 32]);
    let mut salt = [0u8; 32];
    let mut nonce = [0u8; 12];
    OsRng.try_fill_bytes(&mut *random)?;
    OsRng.try_fill_bytes(&mut salt)?;
    OsRng.try_fill_bytes(&mut nonce)?;
    derive_finish(creds, primary_identity, wrapped_ephemeral, pairing_ref, &random, &salt, &nonce)
}

fn derive_finish(
    creds: &AuthenticationCreds,
    primary_identity: &[u8],
    wrapped_ephemeral: &[u8],
    pairing_ref: &[u8],
    random: &[u8; 32],
    salt: &[u8; 32],
    nonce: &[u8; 12],
) -> Result<FinishBundle> {
    let Some(code) = creds.pairing_code.as_deref() else {
        bail!("No requested pairing code");
    };
    if creds.registered
        || creds.me.is_none()
        || code.len() != 8
        || !code.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        || primary_identity.len() != 32
        || wrapped_ephemeral.len() != 80
        || pairing_ref.is_empty()
        || pairing_ref.len() > 1024
        || creds.signed_identity_key.public.len() != 32
        || creds.signed_identity_key.private.len() != 32
        || creds.pairing_ephemeral_key_pair.private.len() != 32
    {
        bail!("Invalid code-link state or challenge");
    }
    let code_key = Zeroizing::new(derive_pairing_code_key(code, &wrapped_ephemeral[..32]));
    let primary_ephemeral = aes_decrypt_ctr(&wrapped_ephemeral[48..], &code_key, &wrapped_ephemeral[32..48])?;
    let shared = Zeroizing::new(Curve::shared_key(
        &creds.pairing_ephemeral_key_pair.private,
        &primary_ephemeral,
    )?);
    let identity_shared = Zeroizing::new(Curve::shared_key(
        &creds.signed_identity_key.private,
        primary_identity,
    )?);
    if shared.iter().all(|&byte| byte == 0) || identity_shared.iter().all(|&byte| byte == 0) {
        bail!("Invalid low-order pairing key");
    }
    let encryption_key = Zeroizing::new(hkdf(&shared, 32, Some(salt), BUNDLE_INFO)?);
    let mut payload = Zeroizing::new(Vec::with_capacity(96));
    payload.extend_from_slice(&creds.signed_identity_key.public);
    payload.extend_from_slice(primary_identity);
    payload.extend_from_slice(random);
    let encrypted = aes_encrypt_gcm(&payload, &encryption_key, nonce, &[])?;
    let mut wrapped = Vec::with_capacity(156);
    wrapped.extend_from_slice(salt);
    wrapped.extend_from_slice(nonce);
    wrapped.extend_from_slice(&encrypted);
    let mut identity_payload = Zeroizing::new(Vec::with_capacity(96));
    identity_payload.extend_from_slice(&shared);
    identity_payload.extend_from_slice(&identity_shared);
    identity_payload.extend_from_slice(random);
    let adv = Zeroizing::new(hkdf(&identity_payload, 32, None, ADV_INFO)?);
    Ok(FinishBundle {
        wrapped_key_bundle: wrapped,
        companion_identity_public: creds.signed_identity_key.public.clone(),
        pairing_ref: pairing_ref.to_vec(),
        adv_secret: Zeroizing::new(STANDARD.encode(&*adv)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baileys_rs::{
        types::{init_auth_creds, ContactInfo, KeyPair},
        utils::{aes_decrypt_gcm, aes_encrypt_ctr},
    };

    fn pending() -> AuthenticationCreds {
        let mut creds = init_auth_creds().unwrap();
        creds.pairing_code = Some("A1B2C3D4".into());
        creds.me = Some(ContactInfo {
            id: "5215555555555@s.whatsapp.net".into(),
            name: None,
            lid: None,
        });
        creds
    }

    fn challenge(primary_ephemeral: &KeyPair) -> Vec<u8> {
        let salt = [2u8; 32];
        let iv = [3u8; 16];
        let key = derive_pairing_code_key("A1B2C3D4", &salt);
        let mut bytes = salt.to_vec();
        bytes.extend_from_slice(&iv);
        bytes.extend(aes_encrypt_ctr(&primary_ephemeral.public, &key, &iv).unwrap());
        bytes
    }

    #[test]
    fn primary_can_decrypt_finish_and_derive_same_adv_secret() {
        let creds = pending();
        let primary_identity = Curve::generate_key_pair();
        let primary_ephemeral = Curve::generate_key_pair();
        let random = [4u8; 32];
        let salt = [5u8; 32];
        let nonce = [6u8; 12];
        let finish = derive_finish(
            &creds,
            &primary_identity.public,
            &challenge(&primary_ephemeral),
            b"reference",
            &random,
            &salt,
            &nonce,
        ).unwrap();
        assert_eq!(finish.wrapped_key_bundle.len(), 156);
        assert_eq!(finish.pairing_ref, b"reference");
        assert_eq!(finish.companion_identity_public, creds.signed_identity_key.public);
        let shared = Curve::shared_key(&primary_ephemeral.private, &creds.pairing_ephemeral_key_pair.public).unwrap();
        let key = hkdf(&shared, 32, Some(&salt), BUNDLE_INFO).unwrap();
        let decoded = aes_decrypt_gcm(&finish.wrapped_key_bundle[44..], &key, &nonce, &[]).unwrap();
        assert_eq!(&decoded[..32], creds.signed_identity_key.public.as_slice());
        assert_eq!(&decoded[32..64], primary_identity.public.as_slice());
        assert_eq!(&decoded[64..], &random);
        let identity_shared = Curve::shared_key(&primary_identity.private, &creds.signed_identity_key.public).unwrap();
        let payload = [shared.as_slice(), identity_shared.as_slice(), &random].concat();
        let expected = STANDARD.encode(hkdf(&payload, 32, None, ADV_INFO).unwrap());
        assert_eq!(finish.adv_secret.as_str(), expected);
        assert!(!creds.registered);
    }

    #[test]
    fn rejects_malformed_state_and_low_order_key() {
        let mut creds = pending();
        let identity = Curve::generate_key_pair();
        let wrapped = challenge(&Curve::generate_key_pair());
        assert!(build_finish(&creds, &identity.public, &wrapped[..79], b"ref").is_err());
        assert!(build_finish(&creds, &identity.public, &wrapped, b"").is_err());
        assert!(build_finish(&creds, &[0; 32], &wrapped, b"ref").is_err());
        creds.registered = true;
        assert!(build_finish(&creds, &identity.public, &wrapped, b"ref").is_err());
        creds.registered = false;
        creds.pairing_code = None;
        assert!(build_finish(&creds, &identity.public, &wrapped, b"ref").is_err());
    }
}
