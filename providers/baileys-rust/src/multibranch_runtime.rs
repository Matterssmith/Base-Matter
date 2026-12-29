//! Runtime registry and concurrent fan-out for isolated WhatsApp controllers.
//! Configuration is fail-closed: no runtime is enabled unless explicitly enabled.

use crate::{
    ipc::deliver_runtime,
    multibranch::{Branch, BranchPolicy, BranchResult, RuntimeOutcome, Target},
    multibranch_protocol::{
        EventPayload, ReplyStatus, RuntimeBranch, SignedEvent, PROTOCOL_VERSION,
    },
};
use anyhow::{anyhow, bail, Result};
use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    sync::{Arc, RwLock},
};
use tokio::task::JoinSet;
use zeroize::Zeroizing;

#[derive(Clone, Debug)]
pub struct RuntimeTarget {
    pub address: SocketAddrV4,
    pub runtime_sha: String,
    key: Arc<Zeroizing<[u8; 32]>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeEvent {
    pub event_id: String,
    pub message_id: String,
    pub chat_jid: String,
    pub sender_jid: String,
    pub text: String,
    pub from_me: bool,
    pub received_at_unix_ms: u64,
}

pub struct RuntimeRegistry {
    policy: RwLock<BranchPolicy>,
    targets: [Option<RuntimeTarget>; 3],
}

impl RuntimeRegistry {
    pub fn from_reader(mut get: impl FnMut(&str) -> Option<String>) -> Result<Self> {
        let default_branch = match get("MATTER_WA_MULTIBRANCH_DEFAULT")
            .unwrap_or_else(|| "stable".to_owned())
            .to_ascii_lowercase()
            .as_str()
        {
            "stable" => Branch::Stable,
            "beta" => Branch::Beta,
            "alpha" => Branch::Alpha,
            _ => bail!("Invalid multibranch default"),
        };
        let mut policy = BranchPolicy::default();
        policy.set_default_branch(default_branch);
        let mut targets: [Option<RuntimeTarget>; 3] = [None, None, None];
        for (branch, suffix) in [
            (Branch::Stable, "STABLE"),
            (Branch::Beta, "BETA"),
            (Branch::Alpha, "ALPHA"),
        ] {
            let enabled_name = format!("MATTER_WA_MULTIBRANCH_{suffix}_ENABLED");
            let enabled = match get(&enabled_name).as_deref() {
                None | Some("0") => false,
                Some(value) if value.eq_ignore_ascii_case("false") || value.eq_ignore_ascii_case("off") => false,
                Some("1") => true,
                Some(value) if value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("on") => true,
                _ => bail!("Invalid multibranch enabled flag"),
            };
            let address_name = format!("MATTER_WA_MULTIBRANCH_{suffix}_ADDR");
            let sha_name = format!("MATTER_WA_MULTIBRANCH_{suffix}_SHA");
            let key_name = format!("MATTER_WA_MULTIBRANCH_{suffix}_KEY_HEX");
            let address_value = get(&address_name);
            let sha_value = get(&sha_name);
            let key_value = get(&key_name);
            let configured = [address_value.is_some(), sha_value.is_some(), key_value.is_some()]
                .into_iter()
                .filter(|present| *present)
                .count();
            if configured == 0 && !enabled {
                continue;
            }
            if configured != 3 {
                bail!("A configured runtime requires address, SHA and HMAC key");
            }
            let address: SocketAddr = address_value.expect("configured address is present")
                .parse()
                .map_err(|_| anyhow!("Invalid runtime address"))?;
            let SocketAddr::V4(address) = address else {
                bail!("Runtime address must be IPv4 loopback");
            };
            if *address.ip() != Ipv4Addr::LOCALHOST || address.port() == 0 {
                bail!("Runtime address must be IPv4 loopback with a nonzero port");
            }
            let runtime_sha = sha_value.expect("configured runtime SHA is present");
            if runtime_sha.len() != 40
                || !runtime_sha.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                bail!("Invalid runtime SHA");
            }
            let key_hex = key_value.expect("configured runtime key is present");
            if key_hex.len() != 64 || !key_hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                bail!("Invalid runtime HMAC key");
            }
            let mut key = [0_u8; 32];
            hex::decode_to_slice(key_hex.as_bytes(), &mut key)
                .map_err(|_| anyhow!("Invalid runtime HMAC key"))?;
            if key.iter().all(|byte| *byte == 0) {
                bail!("Runtime HMAC key cannot be zero");
            }
            if targets.iter().flatten().any(|target| {
                target.address == address
                    || target.key[..] == key[..]
                    || target.runtime_sha.eq_ignore_ascii_case(&runtime_sha)
            }) {
                bail!("Runtime addresses, build SHAs and HMAC keys must be unique");
            }
            targets[Self::index(branch)] = Some(RuntimeTarget {
                address,
                runtime_sha: runtime_sha.to_ascii_lowercase(),
                key: Arc::new(Zeroizing::new(key)),
            });
            if enabled {
                policy.set_enabled(branch, true);
            }
        }
        if !policy.resolve(Target::All).is_empty() && targets[Self::index(Branch::Alpha)].is_none() {
            bail!("Alpha control plane target is required when any branch runtime is enabled");
        }
        Ok(Self {
            policy: RwLock::new(policy),
            targets,
        })
    }


    pub fn has_control_target(&self, branch: Branch) -> bool {
        self.targets[Self::index(branch)].is_some()
    }

    /// Deliver a management event to a configured controller even when its
    /// branch is disabled. This is reserved for Vault-authorized global policy.
    pub async fn dispatch_control(&self, branch: Branch, event: RuntimeEvent) -> Result<crate::multibranch_protocol::ReplyPayload> {
        let runtime = self.targets[Self::index(branch)]
            .clone()
            .ok_or_else(|| anyhow!("multibranch_control_runtime_not_configured"))?;
        let payload = EventPayload {
            protocol_version: PROTOCOL_VERSION,
            event_id: event.event_id,
            message_id: event.message_id,
            from_me: event.from_me,
            branch: Self::protocol_branch(branch),
            runtime_sha: runtime.runtime_sha.clone(),
            chat_jid: event.chat_jid,
            sender_jid: event.sender_jid,
            text: event.text,
            received_at_unix_ms: event.received_at_unix_ms,
        };
        let signed = SignedEvent::sign(payload, &runtime.key[..])?;
        deliver_runtime(
            runtime.address,
            &signed,
            &runtime.key[..],
            Self::protocol_branch(branch),
            &runtime.runtime_sha,
        )
        .await
    }

    /// Load the persistent default from Vault through the Alpha control plane.
    /// Alpha may be disabled as a command branch while its management listener
    /// remains configured and available.
    pub async fn sync_default_from_vault(&self, owner_jid: &str) -> Result<()> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis() as u64;
        let event = RuntimeEvent {
            event_id: format!("evt-branch-sync-{now}"),
            message_id: format!("matter-branch-sync-{now}"),
            chat_jid: owner_jid.to_owned(),
            sender_jid: owner_jid.to_owned(),
            text: "\u{001f}matter-branch-default:get".to_owned(),
            from_me: false,
            received_at_unix_ms: now,
        };
        let reply = self.dispatch_control(Branch::Alpha, event).await?;
        if reply.status != ReplyStatus::Success {
            bail!("Vault multibranch default sync denied");
        }
        let response = reply.response_text.ok_or_else(|| anyhow!("Missing Vault branch response"))?;
        let json: serde_json::Value = serde_json::from_str(&response)?;
        let message = json
            .get("message")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| anyhow!("Invalid Vault branch response"))?;
        let branch_name = message
            .strip_prefix("MATTER_BRANCH_DEFAULT_V1:")
            .ok_or_else(|| anyhow!("Invalid Vault branch token"))?;
        let branch = Branch::parse_name(branch_name)
            .ok_or_else(|| anyhow!("Invalid Vault default branch"))?;
        self.set_default_branch(branch)
    }

    pub fn default_branch(&self) -> Result<Branch> {
        Ok(self
            .policy
            .read()
            .map_err(|_| anyhow!("Multibranch policy lock poisoned"))?
            .default_branch())
    }

    /// The caller must complete the Vault global-owner check before invoking this.
    pub fn set_default_branch(&self, branch: Branch) -> Result<()> {
        self.policy
            .write()
            .map_err(|_| anyhow!("Multibranch policy lock poisoned"))?
            .set_default_branch(branch);
        Ok(())
    }

    pub fn enabled_branches(&self) -> Result<Vec<Branch>> {
        let policy = self
            .policy
            .read()
            .map_err(|_| anyhow!("Multibranch policy lock poisoned"))?;
        Ok(Branch::ALL
            .into_iter()
            .filter(|branch| policy.is_enabled(*branch))
            .collect())
    }

    /// Dispatch concurrently to every selected enabled runtime. Each runtime
    /// receives a separately signed envelope and returns an independently
    /// authenticated outcome. Controller replay storage is authoritative per branch.
    pub async fn dispatch(&self, target: Target, event: RuntimeEvent) -> Result<Vec<BranchResult>> {
        if target == Target::All && !crate::multibranch::fanout_safe(&event.text) {
            bail!("fanout_requires_read_only_command");
        }
        let branches = self
            .policy
            .read()
            .map_err(|_| anyhow!("Multibranch policy lock poisoned"))?
            .resolve(target);
        let mut tasks = JoinSet::new();
        let mut immediate = Vec::new();
        for branch in branches.iter().copied() {
            let Some(runtime) = self.targets[Self::index(branch)].clone() else {
                immediate.push(BranchResult {
                    branch,
                    outcome: RuntimeOutcome::Failure("runtime_not_configured".into()),
                });
                continue;
            };
            let payload = EventPayload {
                protocol_version: PROTOCOL_VERSION,
                event_id: event.event_id.clone(),
                message_id: event.message_id.clone(),
                from_me: event.from_me,
                branch: Self::protocol_branch(branch),
                runtime_sha: runtime.runtime_sha.clone(),
                chat_jid: event.chat_jid.clone(),
                sender_jid: event.sender_jid.clone(),
                text: event.text.clone(),
                received_at_unix_ms: event.received_at_unix_ms,
            };
            let signed = match SignedEvent::sign(payload, &runtime.key[..]) {
                Ok(signed) => signed,
                Err(_) => {
                    immediate.push(BranchResult {
                        branch,
                        outcome: RuntimeOutcome::Failure("event_signing_failed".into()),
                    });
                    continue;
                }
            };
            tasks.spawn(async move {
                let outcome = match deliver_runtime(
                    runtime.address,
                    &signed,
                    &runtime.key[..],
                    Self::protocol_branch(branch),
                    &runtime.runtime_sha,
                )
                .await
                {
                    Ok(reply) => match reply.status {
                        ReplyStatus::Success => RuntimeOutcome::Success(
                            reply.response_text.unwrap_or_default(),
                        ),
                        ReplyStatus::Ignored => RuntimeOutcome::Ignored,
                        ReplyStatus::Duplicate => RuntimeOutcome::Duplicate,
                        ReplyStatus::Failure => RuntimeOutcome::Failure(
                            reply.error_code.unwrap_or_else(|| "runtime_failed".into()),
                        ),
                    },
                    Err(_) => RuntimeOutcome::Failure("runtime_unavailable".into()),
                };
                BranchResult { branch, outcome }
            });
        }
        let mut results = immediate;
        while let Some(joined) = tasks.join_next().await {
            if let Ok(result) = joined {
                results.push(result);
            }
        }
        for branch in branches {
            if !results.iter().any(|result| result.branch == branch) {
                results.push(BranchResult {
                    branch,
                    outcome: RuntimeOutcome::Failure("runtime_task_failed".into()),
                });
            }
        }
        results.sort_by_key(|result| {
            Branch::ALL
                .iter()
                .position(|branch| *branch == result.branch)
                .unwrap_or(Branch::ALL.len())
        });
        Ok(results)
    }

    const fn index(branch: Branch) -> usize {
        match branch {
            Branch::Stable => 0,
            Branch::Beta => 1,
            Branch::Alpha => 2,
        }
    }

    const fn protocol_branch(branch: Branch) -> RuntimeBranch {
        match branch {
            Branch::Stable => RuntimeBranch::Stable,
            Branch::Beta => RuntimeBranch::Beta,
            Branch::Alpha => RuntimeBranch::Alpha,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multibranch_protocol::{ReplyPayload, SignedReply};
    use std::{collections::HashMap, net::SocketAddr};
    use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener};

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
    const SHA_STABLE: &str = "1111111111111111111111111111111111111111";
    const SHA_BETA: &str = "2222222222222222222222222222222222222222";
    const SHA_ALPHA: &str = "3333333333333333333333333333333333333333";

    #[test]
    fn runtime_registry_starts_disabled_with_stable_default() {
        let registry = RuntimeRegistry::from_reader(|_| None).unwrap();
        assert_eq!(registry.default_branch().unwrap(), Branch::Stable);
        assert!(registry.enabled_branches().unwrap().is_empty());
    }

    #[test]
    fn runtime_registry_rejects_non_loopback_and_invalid_identity() {
        let mut values = HashMap::new();
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_ENABLED".to_owned(), "1".to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_ADDR".to_owned(), "0.0.0.0:19003".to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_SHA".to_owned(), SHA.to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_KEY_HEX".to_owned(), hex::encode([3_u8; 32]));
        assert!(RuntimeRegistry::from_reader(|name| values.get(name).cloned()).is_err());
    }



    #[test]
    fn disabled_alpha_can_retain_a_control_plane_target() {
        let mut values = HashMap::new();
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_ENABLED".to_owned(), "0".to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_ADDR".to_owned(), "127.0.0.1:19003".to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_SHA".to_owned(), SHA.to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_KEY_HEX".to_owned(), hex::encode([3_u8; 32]));
        let registry = RuntimeRegistry::from_reader(|name| values.get(name).cloned()).unwrap();
        assert!(registry.has_control_target(Branch::Alpha));
        assert!(registry.enabled_branches().unwrap().is_empty());
    }


    #[test]
    fn enabled_runtimes_require_alpha_control_plane() {
        let mut values = HashMap::new();
        values.insert("MATTER_WA_MULTIBRANCH_STABLE_ENABLED".to_owned(), "1".to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_STABLE_ADDR".to_owned(), "127.0.0.1:19001".to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_STABLE_SHA".to_owned(), SHA_STABLE.to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_STABLE_KEY_HEX".to_owned(), hex::encode([1_u8; 32]));
        assert!(RuntimeRegistry::from_reader(|name| values.get(name).cloned()).is_err());
    }

    #[test]
    fn runtime_registry_rejects_duplicate_build_shas_across_branches() {
        let mut values = HashMap::new();
        for (suffix, port, key) in [("STABLE", 19001, [1_u8; 32]), ("BETA", 19002, [2_u8; 32])] {
            values.insert(format!("MATTER_WA_MULTIBRANCH_{suffix}_ENABLED"), "1".to_owned());
            values.insert(format!("MATTER_WA_MULTIBRANCH_{suffix}_ADDR"), format!("127.0.0.1:{port}"));
            values.insert(format!("MATTER_WA_MULTIBRANCH_{suffix}_SHA"), SHA.to_owned());
            values.insert(format!("MATTER_WA_MULTIBRANCH_{suffix}_KEY_HEX"), hex::encode(key));
        }
        assert!(RuntimeRegistry::from_reader(|name| values.get(name).cloned()).is_err());
    }

    #[test]
    fn default_branch_can_change_without_enabling_any_runtime() {
        let registry = RuntimeRegistry::from_reader(|_| None).unwrap();
        registry.set_default_branch(Branch::Beta).unwrap();
        assert_eq!(registry.default_branch().unwrap(), Branch::Beta);
        assert!(registry.enabled_branches().unwrap().is_empty());
    }



    #[tokio::test]
    async fn default_sync_uses_disabled_alpha_control_plane_and_loads_vault_value() {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let address = match listener.local_addr().unwrap() {
            SocketAddr::V4(value) => value,
            SocketAddr::V6(_) => unreachable!(),
        };
        let key = [9_u8; 32];
        let server_key = key.to_vec();
        let server_sha = SHA_ALPHA.to_owned();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut bytes = Vec::new();
            stream.read_to_end(&mut bytes).await.unwrap();
            let event: SignedEvent = serde_json::from_slice(&bytes).unwrap();
            event.verify(&server_key, RuntimeBranch::Alpha, &server_sha).unwrap();
            assert_eq!(event.payload.text, "\u{001f}matter-branch-default:get");
            let response = serde_json::json!({
                "message": "MATTER_BRANCH_DEFAULT_V1:beta"
            }).to_string();
            let reply = SignedReply::sign(ReplyPayload {
                protocol_version: PROTOCOL_VERSION,
                event_id: event.payload.event_id,
                branch: RuntimeBranch::Alpha,
                runtime_sha: server_sha,
                status: ReplyStatus::Success,
                response_text: Some(response),
                error_code: None,
            }, &server_key).unwrap();
            stream.write_all(&serde_json::to_vec(&reply).unwrap()).await.unwrap();
        });
        let mut values = HashMap::new();
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_ENABLED".to_owned(), "0".to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_ADDR".to_owned(), address.to_string());
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_SHA".to_owned(), SHA_ALPHA.to_owned());
        values.insert("MATTER_WA_MULTIBRANCH_ALPHA_KEY_HEX".to_owned(), hex::encode(key));
        let registry = RuntimeRegistry::from_reader(|name| values.get(name).cloned()).unwrap();
        assert!(registry.enabled_branches().unwrap().is_empty());
        registry.sync_default_from_vault("5215512345678@s.whatsapp.net").await.unwrap();
        assert_eq!(registry.default_branch().unwrap(), Branch::Beta);
        server.await.unwrap();
    }

    #[tokio::test]
    async fn all_selector_rejects_mutating_commands_even_without_configured_runtimes() {
        let registry = RuntimeRegistry::from_reader(|_| None).unwrap();
        let event = RuntimeEvent {
            event_id: "evt-fanout-denied".into(),
            message_id: "3EB0A1B2C3D4E5F6".into(),
            chat_jid: "5215555550000@s.whatsapp.net".into(),
            sender_jid: "5215555550000@s.whatsapp.net".into(),
            text: "=/>set branch alpha".into(),
            from_me: false,
            received_at_unix_ms: 1_798_430_400_000,
        };
        assert!(registry.dispatch(Target::All, event).await.is_err());
    }

    #[tokio::test]
    async fn all_selector_fans_out_concurrently_and_keeps_branch_results_separate() {
        let mut values = HashMap::new();
        let mut servers = Vec::new();
        for (branch, suffix, key, sha) in [
            (RuntimeBranch::Stable, "STABLE", [1_u8; 32], SHA_STABLE),
            (RuntimeBranch::Beta, "BETA", [2_u8; 32], SHA_BETA),
            (RuntimeBranch::Alpha, "ALPHA", [3_u8; 32], SHA_ALPHA),
        ] {
            let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).await.unwrap();
            let address = match listener.local_addr().unwrap() {
                SocketAddr::V4(value) => value,
                SocketAddr::V6(_) => unreachable!(),
            };
            let key_hex = hex::encode(key);
            values.insert(format!("MATTER_WA_MULTIBRANCH_{suffix}_ENABLED"), "1".to_owned());
            values.insert(format!("MATTER_WA_MULTIBRANCH_{suffix}_ADDR"), address.to_string());
            values.insert(format!("MATTER_WA_MULTIBRANCH_{suffix}_SHA"), sha.to_owned());
            values.insert(format!("MATTER_WA_MULTIBRANCH_{suffix}_KEY_HEX"), key_hex);
            let server_key = key.to_vec();
            let server_sha = sha.to_owned();
            servers.push(tokio::spawn(async move {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut bytes = Vec::new();
                stream.read_to_end(&mut bytes).await.unwrap();
                let event: SignedEvent = serde_json::from_slice(&bytes).unwrap();
                event.verify(&server_key, branch, &server_sha).unwrap();
                let reply = SignedReply::sign(ReplyPayload {
                    protocol_version: PROTOCOL_VERSION,
                    event_id: event.payload.event_id,
                    branch,
                    runtime_sha: server_sha,
                    status: ReplyStatus::Success,
                    response_text: Some(format!("{} response", branch.as_str())),
                    error_code: None,
                }, &server_key).unwrap();
                stream.write_all(&serde_json::to_vec(&reply).unwrap()).await.unwrap();
            }));
        }
        let registry = RuntimeRegistry::from_reader(|name| values.get(name).cloned()).unwrap();
        let event = RuntimeEvent {
            event_id: "evt-fanout-1".into(),
            message_id: "3EB0A1B2C3D4E5F6".into(),
            chat_jid: "5215555550000@s.whatsapp.net".into(),
            sender_jid: "5215555550000@s.whatsapp.net".into(),
            text: "=/>status".into(),
            from_me: false,
            received_at_unix_ms: 1_798_430_400_000,
        };
        let results = registry.dispatch(Target::All, event).await.unwrap();
        assert_eq!(results.iter().map(|result| result.branch).collect::<Vec<_>>(), Branch::ALL);
        assert!(results.iter().all(|result| matches!(result.outcome, RuntimeOutcome::Success(_))));
        for server in servers {
            server.await.unwrap();
        }
    }
}
