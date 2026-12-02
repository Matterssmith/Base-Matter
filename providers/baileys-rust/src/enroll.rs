//! Local explicit enrollment, compiled only against the verified code-only SDK overlay.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::{
    admission::canonical_user,
    control::{Config, SessionLease},
    pairing_gate::CodeEnrollment,
    pairing_wire::{build_finish, FinishBundle},
    session::{read_existing, verify_identity},
};
use anyhow::{anyhow, bail, Result};
use baileys_rs::{
    socket::WaSocket,
    types::{init_auth_creds, AuthenticationCreds, ConnectionState, DisconnectReason, SocketConfig, SocketEvent},
    utils::{build_ack_stanza, fetch_latest_wa_web_version},
    wa_binary::{assert_node_error_free, get_binary_node_child, get_binary_node_children, BinaryNode, BinaryNodeAttributes, BinaryNodeData, S_WHATSAPP_NET},
};
use std::{env, fs, io::{IsTerminal, Write}, path::Path, time::{Duration, Instant}};
use tokio::{sync::broadcast, time::timeout};

type Events = broadcast::Receiver<SocketEvent>;

fn expected_account(creds: &AuthenticationCreds, config: &Config) -> Result<()> {
    verify_identity(creds, config)?;
    if creds.pairing_code.is_some() || creds.account.as_ref().is_none_or(Vec::is_empty) {
        bail!("Signed device identity is missing or pairing is incomplete");
    }
    Ok(())
}

fn child_bytes<'a>(node: &'a BinaryNode, tag: &str) -> Result<&'a [u8]> {
    let children = get_binary_node_children(Some(node), tag);
    if children.len() != 1 {
        bail!("Missing or repeated code challenge field");
    }
    match &children[0].content {
        Some(BinaryNodeData::Bytes(bytes)) => Ok(bytes),
        _ => bail!("Invalid code challenge field"),
    }
}

fn challenge<'a>(node: &'a BinaryNode, config: &Config) -> Result<Option<&'a BinaryNode>> {
    if node.tag != "notification" || node.attrs.get("type").map(String::as_str) != Some("link_code_companion_reg") {
        return Ok(None);
    }
    let expected_pn = format!("{}@s.whatsapp.net", config.phone);
    let from = node.attrs.get("from").ok_or_else(|| anyhow!("Missing challenge origin"))?;
    if from != S_WHATSAPP_NET && canonical_user(from).as_deref() != Some(expected_pn.as_str())
        && canonical_user(from).as_deref() != Some(config.owner_jid.as_str())
    {
        bail!("Unexpected challenge origin");
    }
    if node.attrs.get("id").is_none_or(String::is_empty) {
        bail!("Missing challenge ID");
    }
    let children = get_binary_node_children(Some(node), "link_code_companion_reg");
    if children.len() != 1 {
        bail!("Invalid code challenge");
    }
    Ok(Some(children[0]))
}

fn finish_node(jid: &str, bundle: &FinishBundle) -> BinaryNode {
    let field = |tag: &str, data: &[u8]| BinaryNode {
        tag: tag.into(),
        attrs: BinaryNodeAttributes::new(),
        content: Some(BinaryNodeData::Bytes(data.to_vec())),
    };
    BinaryNode {
        tag: "iq".into(),
        attrs: BinaryNodeAttributes::from([
            ("to".into(), S_WHATSAPP_NET.into()),
            ("type".into(), "set".into()),
            ("xmlns".into(), "md".into()),
        ]),
        content: Some(BinaryNodeData::List(vec![BinaryNode {
            tag: "link_code_companion_reg".into(),
            attrs: BinaryNodeAttributes::from([
                ("jid".into(), jid.into()),
                ("stage".into(), "companion_finish".into()),
            ]),
            content: Some(BinaryNodeData::List(vec![
                field("link_code_pairing_wrapped_key_bundle", &bundle.wrapped_key_bundle),
                field("companion_identity_public", &bundle.companion_identity_public),
                field("link_code_pairing_ref", &bundle.pairing_ref),
            ])),
        }])),
    }
}

async fn wait_ready(events: &mut Events) -> Result<()> {
    loop {
        match events.recv().await? {
            SocketEvent::Node(node) if node.tag == "iq" && get_binary_node_child(Some(&node), "pair-device").is_some() => return Ok(()),
            SocketEvent::ConnectionUpdate(update) if update.qr.is_some() || matches!(update.connection, Some(ConnectionState::Close | ConnectionState::Open)) => bail!("Unexpected registration readiness"),
            _ => {}
        }
    }
}

enum Registration {
    Open(AuthenticationCreds),
    Restart(AuthenticationCreds),
}

async fn register(socket: &WaSocket, events: &mut Events, config: &Config, gate: &mut CodeEnrollment) -> Result<Registration> {
    timeout(Duration::from_secs(20), wait_ready(events)).await??;
    let code = zeroize::Zeroizing::new(socket.request_pairing_code(&config.phone, None).await?);
    if !gate.code_acknowledged(Instant::now(), code.as_str()) {
        bail!("Invalid code response");
    }
    {
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        if !out.is_terminal() {
            bail!("Pairing code requires local terminal");
        }
        writeln!(out, "Código de vinculación: {}", code.as_str())?;
        out.flush()?;
    }
    drop(code);
    let mut finish_sent = false;
    let mut registered = false;
    loop {
        match events.recv().await? {
            SocketEvent::Node(node) => {
                let Some(ch) = challenge(&node, config)? else { continue };
                if finish_sent || registered {
                    bail!("Repeated code challenge");
                }
                let creds = socket.creds().await;
                let bundle = build_finish(
                    &creds,
                    child_bytes(ch, "primary_identity_pub")?,
                    child_bytes(ch, "link_code_pairing_wrapped_primary_ephemeral_pub")?,
                    child_bytes(ch, "link_code_pairing_ref")?,
                )?;
                let me = creds.me.as_ref().ok_or_else(|| anyhow!("Missing pending account"))?;
                let jid = format!("{}@s.whatsapp.net", config.phone);
                if canonical_user(&me.id).as_deref() != Some(jid.as_str()) {
                    bail!("Pending account changed");
                }
                socket.authorize_code_finish(bundle.adv_secret.as_str().to_owned()).await?;
                let response = socket.query(finish_node(&jid, &bundle), Some(10_000)).await?;
                assert_node_error_free(&response)?;
                socket.send_node(&build_ack_stanza(&node, None, &jid))?;
                finish_sent = true;
                println!("MATTER_BAILEYS_ENROLL=CODE_EXCHANGE_ACKNOWLEDGED");
            }
            SocketEvent::CredsUpdate(creds) if creds.registered && !registered => {
                if !finish_sent {
                    bail!("Unsolicited registration");
                }
                expected_account(&creds, config)?;
                if !gate.registered(Instant::now(), true) {
                    bail!("Code registration expired");
                }
                registered = true;
                println!("MATTER_BAILEYS_ENROLL=SIGNED_IDENTITY_VERIFIED");
            }
            SocketEvent::ConnectionUpdate(update) => {
                if update.qr.is_some() {
                    gate.reject();
                    bail!("QR is forbidden");
                }
                match update.connection {
                    Some(ConnectionState::Open) => {
                        if !registered {
                            bail!("Open before verified registration");
                        }
                        let creds = socket.creds().await;
                        expected_account(&creds, config)?;
                        return Ok(Registration::Open(creds));
                    }
                    Some(ConnectionState::Close) => {
                        let status = update.last_disconnect.and_then(|d| d.status_code);
                        eprintln!("MATTER_BAILEYS_ENROLL_CLOSE=registered:{registered}; code:{}", status.unwrap_or(0));
                        if !registered || status != Some(DisconnectReason::RestartRequired as u16) {
                            bail!("Enrollment transport closed");
                        }
                        let creds = socket.creds().await;
                        expected_account(&creds, config)?;
                        println!("MATTER_BAILEYS_ENROLL=RESTART_REQUIRED");
                        return Ok(Registration::Restart(creds));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

async fn verify_restart(config: &Config, socket_config: SocketConfig, original: AuthenticationCreds) -> Result<AuthenticationCreds> {
    let (socket, mut events) = WaSocket::connect_matter_with_events(socket_config, original.clone()).await?;
    let result: Result<AuthenticationCreds> = async {
        loop {
            match events.recv().await? {
                SocketEvent::ConnectionUpdate(update) => {
                    if update.qr.is_some() {
                        bail!("QR is forbidden");
                    }
                    match update.connection {
                        Some(ConnectionState::Open) => {
                            let creds = socket.creds().await;
                            expected_account(&creds, config)?;
                            if creds.account != original.account {
                                bail!("Signed account changed on restart");
                            }
                            return Ok(creds);
                        }
                        Some(ConnectionState::Close) => {
                            let status = update.last_disconnect.and_then(|d| d.status_code);
                            eprintln!("MATTER_BAILEYS_ENROLL_REOPEN_CLOSE_CODE={}", status.unwrap_or(0));
                            bail!("Registered device did not reopen");
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }.await;
    socket.end(None, None).await;
    result
}

#[cfg(unix)]
fn persist_new(dir: &Path, creds: &AuthenticationCreds, config: &Config) -> Result<()> {
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    // create_dir fails if anything already exists; never overwrite a store.
    fs::DirBuilder::new().mode(0o700).create(dir)?;
    let result: Result<()> = (|| {
        let bytes = zeroize::Zeroizing::new(serde_json::to_vec(creds)?);
        let mut file = fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(dir.join("creds.json"))?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        fs::File::open(dir)?.sync_all()?;
        fs::File::open(dir.parent().ok_or_else(|| anyhow!("Missing auth parent"))?)?.sync_all()?;
        if read_existing(dir, config)? != *creds {
            bail!("Credential readback mismatch");
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(dir.join("creds.json"));
        let _ = fs::remove_dir(dir);
    }
    result
}

#[cfg(not(unix))]
fn persist_new(_: &Path, _: &AuthenticationCreds, _: &Config) -> Result<()> {
    bail!("Enrollment requires Unix private storage")
}

#[cfg(unix)]
fn validate_destination(dir: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let parent = dir.parent().ok_or_else(|| anyhow!("Missing auth parent"))?;
    let meta = fs::symlink_metadata(parent)?;
    if !dir.is_absolute() || dir.file_name().and_then(|n| n.to_str()) != Some("baileys-auth")
        || fs::canonicalize(parent)? != parent || !meta.is_dir() || meta.permissions().mode() & 0o077 != 0
    {
        bail!("Unsafe person/session credential directory");
    }
    match fs::symlink_metadata(dir) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        _ => bail!("Auth destination already exists; never overwrite"),
    }
}

#[cfg(not(unix))]
fn validate_destination(_: &Path) -> Result<()> {
    bail!("Enrollment requires Unix private storage")
}

pub async fn run(config: &Config, dir: &Path) -> Result<()> {
    if env::var("MATTER_WA_BAILEYS_PAIR_CODE").as_deref() != Ok("1")
        || !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal()
    {
        bail!("Explicit local terminal enrollment required");
    }
    validate_destination(dir)?;
    let _shared = SessionLease::acquire(&config.session_db)?;
    let _own = SessionLease::acquire(&dir.parent().unwrap().join("baileys-enrollment"))?;
    validate_destination(dir)?;
    let mut gate = CodeEnrollment::new(Instant::now(), true).ok_or_else(|| anyhow!("Missing opt-in"))?;
    let version = fetch_latest_wa_web_version(Some(10_000)).await;
    let socket_config = SocketConfig { version: version.version, sync_full_history: false, mark_online_on_connect: false, generate_qr: false, ..Default::default() };
    let (socket, mut events) = timeout(Duration::from_secs(20), WaSocket::connect_matter_with_events(socket_config.clone(), init_auth_creds()?)).await??;
    let result = timeout(Duration::from_secs(120), register(&socket, &mut events, config, &mut gate)).await;
    socket.end(None, None).await;
    let registration = match result {
        Ok(Ok(value)) => value,
        Ok(Err(error)) => {
            eprintln!("MATTER_BAILEYS_ENROLL=REGISTRATION_REFUSED");
            return Err(error);
        }
        Err(error) => {
            eprintln!("MATTER_BAILEYS_ENROLL=REGISTRATION_TIMEOUT");
            return Err(error.into());
        }
    };
    let creds = match registration {
        Registration::Open(creds) => creds,
        Registration::Restart(creds) => {
            println!("MATTER_BAILEYS_ENROLL=REOPENING_SIGNED_SESSION");
            match timeout(Duration::from_secs(20), verify_restart(config, socket_config, creds)).await {
                Ok(Ok(value)) => value,
                Ok(Err(error)) => {
                    eprintln!("MATTER_BAILEYS_ENROLL=REOPEN_REFUSED");
                    return Err(error);
                }
                Err(error) => {
                    eprintln!("MATTER_BAILEYS_ENROLL=REOPEN_TIMEOUT");
                    return Err(error.into());
                }
            }
        }
    };
    println!("MATTER_BAILEYS_ENROLL=AUTHENTICATED_OPEN");
    if !gate.authenticated_open(Instant::now(), true) {
        eprintln!("MATTER_BAILEYS_ENROLL=OPEN_DEADLINE_EXPIRED");
        bail!("Enrollment expired before authenticated Open");
    }
    validate_destination(dir)?;
    if let Err(error) = persist_new(dir, &creds, config) {
        eprintln!("MATTER_BAILEYS_ENROLL=PERSISTENCE_REFUSED");
        return Err(error);
    }
    println!("MATTER_BAILEYS_ENROLL=REGISTERED_AND_OPEN_VERIFIED");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finish_wire_never_contains_local_adv_secret() {
        let bundle = FinishBundle {
            wrapped_key_bundle: vec![7; 156],
            companion_identity_public: vec![8; 32],
            pairing_ref: vec![9; 16],
            adv_secret: zeroize::Zeroizing::new("local-only".into()),
        };
        let node = finish_node("5215555555555@s.whatsapp.net", &bundle);
        let finish = get_binary_node_child(Some(&node), "link_code_companion_reg").unwrap();
        assert_eq!(finish.attrs.get("stage").map(String::as_str), Some("companion_finish"));
        assert_eq!(child_bytes(finish, "link_code_pairing_wrapped_key_bundle").unwrap().len(), 156);
        assert!(child_bytes(finish, "adv_secret").is_err());
    }
}
