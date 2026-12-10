/*
 * Base-Matter — synthetic authenticated Vault transport regression.
 * Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
 */
#![cfg(unix)]

use anyhow::{anyhow, ensure, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305, XNonce,
};
use matter_base::vault_ipc::VaultClient;
use serde_json::{json, Value};
use std::{
    fs,
    io::{Read, Write},
    os::unix::{
        fs::{DirBuilderExt, OpenOptionsExt},
        net::UnixListener,
    },
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

const OWNER: &str = "11111111111@s.whatsapp.net";
const KEY: [u8; 32] = [42; 32];

struct Temporary(PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture(
    record: &'static str,
    expected: Value,
    value: Option<&'static str>,
    ok: bool,
    authentic: bool,
    call: impl FnOnce(&VaultClient) -> Result<()>,
) -> Result<()> {
    let mut random = [0u8; 16];
    getrandom::fill(&mut random).map_err(|_| anyhow!("random unavailable"))?;
    let directory = Temporary(std::env::temp_dir().join(format!(
        "matter-vault-wire-{}",
        hex::encode(random)
    )));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&directory.0)?;
    let key_path = directory.0.join("key");
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&key_path)?
        .write_all(&KEY)?;
    let socket = directory.0.join("ipc.sock");
    let listener = UnixListener::bind(&socket)?;
    listener.set_nonblocking(true)?;
    let worker = thread::spawn(move || -> Result<()> {
        let started = Instant::now();
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    ensure!(started.elapsed() < Duration::from_secs(5), "no request");
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => return Err(error.into()),
            }
        };
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let mut wire = Vec::new();
        (&mut stream).take(8193).read_to_end(&mut wire)?;
        ensure!(wire.len() <= 8192);
        let packet: Value = serde_json::from_slice(&wire)?;
        ensure!(packet["version"] == 1);
        ensure!(packet["client_id"] == "fixture");
        let nonce = URL_SAFE_NO_PAD.decode(
            packet["nonce"]
                .as_str()
                .ok_or_else(|| anyhow!("missing nonce"))?,
        )?;
        ensure!(nonce.len() == 24);
        let encrypted = URL_SAFE_NO_PAD.decode(
            packet["ciphertext"]
                .as_str()
                .ok_or_else(|| anyhow!("missing ciphertext"))?,
        )?;
        let cipher = XChaCha20Poly1305::new_from_slice(&KEY)
            .map_err(|_| anyhow!("fixture cipher"))?;
        let clear = cipher
            .decrypt(
                XNonce::from_slice(&nonce),
                Payload {
                    msg: &encrypted,
                    aad: b"matter-vault-ipc-aead-v1:fixture:request",
                },
            )
            .map_err(|_| anyhow!("fixture request authentication"))?;
        let request: Value = serde_json::from_slice(&clear)?;
        ensure!(request["version"] == 1);
        ensure!(request["operation"] == "owner_check");
        ensure!(
            request["scope"]
                == json!({
                    "vault": "matter-vault", "tenant": "fixture-tenant",
                    "bot": "fixture-bot", "socket": "fixture-socket",
                    "kind": "configuration", "record": record
                })
        );
        let id = request["request_id"]
            .as_str()
            .ok_or_else(|| anyhow!("missing request ID"))?;
        ensure!(id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()));
        ensure!(request["expected_revision"].is_null());
        let raw = URL_SAFE_NO_PAD.decode(
            request["value"]
                .as_str()
                .ok_or_else(|| anyhow!("missing principal"))?,
        )?;
        let decoded = if record == "primary-owner-check-v1" {
            json!(std::str::from_utf8(&raw)?)
        } else {
            serde_json::from_slice(&raw)?
        };
        ensure!(decoded == expected);
        let response = serde_json::to_vec(&json!({
            "version": 1, "ok": ok, "revision": null,
            "value": value.map(|v| URL_SAFE_NO_PAD.encode(v)),
            "error": if ok { None } else { Some("denied") }
        }))?;
        let mut reply_nonce = [0u8; 24];
        getrandom::fill(&mut reply_nonce).map_err(|_| anyhow!("random unavailable"))?;
        let mut reply = cipher
            .encrypt(
                XNonce::from_slice(&reply_nonce),
                Payload {
                    msg: &response,
                    aad: b"matter-vault-ipc-aead-v1:fixture:response",
                },
            )
            .map_err(|_| anyhow!("fixture response encryption"))?;
        if !authentic {
            reply[0] ^= 1;
        }
        stream.write_all(&serde_json::to_vec(&json!({
            "version": 1, "client_id": "fixture",
            "nonce": URL_SAFE_NO_PAD.encode(reply_nonce),
            "ciphertext": URL_SAFE_NO_PAD.encode(reply)
        }))?)?;
        Ok(())
    });
    let client = VaultClient {
        socket_path: socket,
        client_id: "fixture".into(),
        client_key_file: key_path,
        tenant: "fixture-tenant".into(),
        bot: "fixture-bot".into(),
        socket: "fixture-socket".into(),
    };
    let result = call(&client);
    worker.join().map_err(|_| anyhow!("fixture panicked"))??;
    result
}

#[test]
fn global_owner_requires_authenticated_exact_marker() -> Result<()> {
    for (value, ok, authentic, allowed) in [
        (Some("global-owner:verified"), true, true, true),
        (Some("primary-owner:verified"), true, true, false),
        (Some("global-owner:verified"), false, true, false),
        (Some("global-owner:verified"), true, false, false),
        (None, true, true, false),
    ] {
        fixture(
            "global-owner-check-v2",
            json!({"platform": "whatsapp", "subject_id": OWNER}),
            value,
            ok,
            authentic,
            |client| {
                ensure!(client.require_global_owner(OWNER).is_ok() == allowed);
                Ok(())
            },
        )?;
    }
    Ok(())
}

#[test]
fn primary_owner_marker_is_not_interchangeable() -> Result<()> {
    for (value, allowed) in [
        ("primary-owner:verified", true),
        ("global-owner:verified", false),
    ] {
        fixture(
            "primary-owner-check-v1",
            json!(OWNER),
            Some(value),
            true,
            true,
            |client| {
                ensure!(client.require_primary_owner(OWNER).is_ok() == allowed);
                Ok(())
            },
        )?;
    }
    Ok(())
}
