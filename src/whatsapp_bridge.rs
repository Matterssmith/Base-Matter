/*
 * Base-Matter — authenticated WhatsApp owner and public read-only bridge (v1).
 *
 * Créditos:
 * Hecho por Lournyx Matterssmith [Lou-Nyx].
 */

use crate::anti_guard::EditState;
use crate::control::{ControlDispatcher, DispatchResult};
use crate::ingress::InboundReplayStore;
use crate::vault_ipc::VaultClient;
use anyhow::{anyhow, bail, Result};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;
use zeroize::Zeroizing;

const VERSION: u8 = 1;
const PING_LEVEL_RECORD: &str = "ping-level-v1";
const EVAL_ENGINE_RECORD: &str = "eval-engine-v1";
const OFFICIAL_LINKS_RECORD: &str = "official-links-v1";
const DEVICE_MENU_RECORD: &str = "device-menu-v1";

// Display-only hierarchy. Vault remains the sole authority for actual capabilities.
const ROLE_LEVELS: &[(&str, &str, &str)] = &[
    ("owner-global", "SSS+", "Máxima autoridad global protegida; asigna rangos y autoriza controles de propietario, incluido exec."),
    ("co-owner", "SS+", "Colaborador técnico de confianza; eval autorizado, sin exec ni asignación de rangos."),
    ("admin", "S+", "Administración y organización del ecosistema; sin eval ni exec."),
    ("moderator", "S", "Moderación de usuarios, convivencia y sanciones; sin ejecución de código."),
    ("operator", "A", "Operación, supervisión y mantenimiento ordinario; sin ejecución de código."),
    ("trusted", "B", "Usuario de confianza para funciones delegadas de bajo riesgo."),
    ("member", "C", "Miembro reconocido para participación y funciones de comunidad."),
    ("user", "D", "Usuario predeterminado; funciones públicas según la política del chat."),
    ("restricted", "E", "Acceso previsto limitado por restricciones o sanciones."),
    ("banned", "F", "Bloqueo previsto del acceso al ecosistema."),
];

fn role_details(rank: &str) -> (&'static str, &'static str) {
    ROLE_LEVELS
        .iter()
        .find(|(name, _, _)| *name == rank || (rank == "Owner global" && *name == "owner-global"))
        .map_or(
            ("No verificado", "Función no reconocida."),
            |(_, level, description)| (*level, *description),
        )
}

// Special ranks are independent of administrative authority. This catalog
// never grants entitlements or claims that a payment or mission was verified.
const SPECIAL_RANK_CATALOG: &str = concat!(
    "\n\n*Membresías comerciales (P)* — mayor a menor\n",
    "P5 · VIP Supreme: máxima categoría.\n",
    "P4 · VIP Elite: funciones avanzadas.\n",
    "P3 · VIP Premium: beneficios ampliados.\n",
    "P2 · VIP+: capacidad y personalización.\n",
    "P1 · VIP: membresía básica.\n",
    "P0 · Free: acceso gratuito.\n",
    "_P1–P5 requieren compra verificada; precios y beneficios pendientes._\n\n",
    "*Progresión por misiones (M)* — mayor a menor\n",
    "M7 · Mythic: objetivos extraordinarios.\n",
    "M6 · Legendary: logros de máxima dificultad.\n",
    "M5 · Master: dominio de varias áreas.\n",
    "M4 · Expert: misiones avanzadas.\n",
    "M3 · Adventurer: desafíos intermedios.\n",
    "M2 · Explorer: exploración y objetivos.\n",
    "M1 · Rookie: misiones iniciales.\n",
    "M0 · Novice: inicio.\n\n",
    "*Distinciones acumulables*\n",
    "tester: pruebas generales; founder: fundador honorífico verificado; pioneer: pionero; ",
    "alpha-tester: pruebas Alpha; beta-tester: pruebas Beta; pueden coexistir. ",
    "contributor: aportes; developer: aportes técnicos; guardian: seguridad; ",
    "ambassador: comunidad; event-exclusive: eventos; veteran: trayectoria.\n",
    "_Piloto: misiones y distinciones mediante validación de Owner global; compras desactivadas. ",
    "Ningún rango especial concede autoridad, eval, exec ni acceso a Vault._\n",
    "Owner: responde con =/>set role badge:tester o mission:welcome. ",
    "Alpha/Beta: badge:alpha-tester o badge:beta-tester, tras revisión. Founder: badge:founder, con evidencia de fundación; revoca con unbadge:ID.\n",
    "Revoca misiones con unmission:ID.\n",
    "Misiones piloto: welcome, feedback, bug-report, documentation, test-case, community, contribution, milestone."
);

pub(crate) fn role_catalog_text() -> String {
    let assignable = ROLE_LEVELS
        .iter()
        .skip(1)
        .map(|(name, _, _)| *name)
        .collect::<Vec<_>>()
        .join(", ");
    let details = ROLE_LEVELS
        .iter()
        .map(|(name, level, description)| format!("*{level}* · `{name}` — {description}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut catalog = format!("*Rangos asignables (mayor a menor)*\n{assignable}\n\n*Niveles de autoridad y funciones*\n{details}\n\n_owner-global es protegido y no se asigna con set role. Los niveles son informativos; las funciones delegadas requieren permisos efectivos implementados y verificados por Vault._");
    catalog.push_str(SPECIAL_RANK_CATALOG);
    catalog
}

fn role_row_with_level(line: &str) -> String {
    if let Some((_, rank)) = line.rsplit_once(": ") {
        let (level, _) = role_details(rank);
        format!("{line} · {level}")
    } else {
        line.to_owned()
    }
}

fn device_from_message_id(id: &str) -> &'static str {
    if id.starts_with("3A") && id.len() == 20 {
        "ios"
    } else if id.starts_with("3E") && id.len() == 22 {
        "web"
    } else if matches!(id.len(), 21 | 32) {
        "android"
    } else if id.starts_with("3F") || id.len() == 18 {
        "desktop"
    } else {
        "unknown"
    }
}

const DEVICE_RULE_KEYS: [&str; 5] = ["android", "ios", "web", "desktop", "unknown"];

fn valid_device_rule(device: &str) -> bool {
    DEVICE_RULE_KEYS.contains(&device)
}

fn device_rule_summary(
    rules: &std::collections::BTreeMap<String, String>,
    device: Option<&str>,
) -> String {
    let lines = DEVICE_RULE_KEYS
        .iter()
        .filter(|key| device.is_none_or(|selected| selected == **key))
        .map(|key| {
            let value = rules.get(*key).map_or("inherit", String::as_str);
            format!("{key}: {value}")
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("{lines}\ninherit: usa el menú predeterminado de =/>set menu")
}

fn reset_device_rules(rules: &mut std::collections::BTreeMap<String, String>) -> usize {
    let removed = rules.len();
    rules.clear();
    removed
}

fn device_menu_rules(vault: &VaultClient) -> Result<std::collections::BTreeMap<String, String>> {
    let mut rules: std::collections::BTreeMap<String, String> =
        match vault.config_get(DEVICE_MENU_RECORD)? {
            Some(value) => serde_json::from_str(&value)?,
            None => Default::default(),
        };
    // Legacy default overrides must not supersede the ordinary set menu preference.
    // Drop on read; the next authorized rule write persists the cleaned map.
    rules.remove("default");
    if rules.iter().any(|(device, mode)| {
        !valid_device_rule(device) || !matches!(mode.as_str(), "classic" | "web" | "buttons")
    }) {
        bail!("Invalid device menu rules");
    }
    Ok(rules)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct OfficialLink {
    url: String,
    chat: Option<String>,
}

fn official_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 40
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
}

fn official_url(url: &str) -> bool {
    [
        "https://chat.whatsapp.com/",
        "https://whatsapp.com/channel/",
        "https://www.whatsapp.com/channel/",
        "https://wa.me/message/",
    ]
    .iter()
    .any(|prefix| {
        url.strip_prefix(*prefix).is_some_and(|token| {
            (6..=100).contains(&token.len())
                && token
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
        })
    })
}

fn official_links(vault: &VaultClient) -> Result<std::collections::BTreeMap<String, OfficialLink>> {
    let records: std::collections::BTreeMap<String, OfficialLink> =
        match vault.config_get(OFFICIAL_LINKS_RECORD)? {
            Some(value) => serde_json::from_str(&value)?,
            None => Default::default(),
        };
    if records.len() > 12
        || records.iter().any(|(name, item)| {
            !official_name(name)
                || !official_url(&item.url)
                || item
                    .chat
                    .as_ref()
                    .is_some_and(|chat| !valid_group_jid(chat) && !valid_user_jid(chat))
        })
    {
        bail!("Invalid official links record");
    }
    Ok(records)
}

const DEFAULT_PING_LEVEL: u8 = 2;

fn runtime_profile_command(
    branch: crate::multibranch_protocol::RuntimeBranch,
    text: &str,
) -> Option<String> {
    use crate::multibranch_protocol::RuntimeBranch;
    let text = text.trim();
    if branch == RuntimeBranch::Alpha {
        return Some(text.to_owned());
    }
    let words: Vec<_> = text.split_whitespace().collect();
    let common_read_only = matches!(
        words.as_slice(),
        ["=/>status" | "=/>estado", ..]
            | ["=/>menu" | "=/>menú", ..]
            | ["=/>help" | "=/>ayuda" | "=/>h", ..]
            | ["=/>ping"]
    );
    if common_read_only {
        return Some(text.to_owned());
    }
    match branch {
        RuntimeBranch::Stable => match words.as_slice() {
            ["=/>on"] => Some("=/>bot on".to_owned()),
            ["=/>off"] => Some("=/>bot off".to_owned()),
            _ => None,
        },
        RuntimeBranch::Beta => {
            let supported = matches!(
                words.as_slice(),
                ["=/>bot", "on" | "off"]
                    | ["=/>set", "role", ..]
                    | ["=/>unset", "role", ..]
                    | ["=/>roles", ..]
                    | ["=/>extensions", ..]
                    | ["=/>extension", ..]
                    | ["=/>set", "style", ..]
                    | ["=/>set", "menu", ..]
                    | ["=/>set", "ping", ..]
                    | ["=/>set", "alerts", ..]
                    | ["=/>set", "lang", ..]
                    | ["=/>set", "device", ..]
            );
            supported.then(|| text.to_owned())
        }
        RuntimeBranch::Alpha => Some(text.to_owned()),
    }
}

const MAX_FRAME_BYTES: usize = 16 * 1024;
const MULTIBRANCH_DEFAULT_RECORD: &str = "whatsapp-multibranch-default-v1";
const MAX_TEXT_BYTES: usize = 4096;
const MAX_ID_BYTES: usize = 256;
const MAX_SKEW_SECONDS: u64 = 120;
const DOMAIN: &[u8] = b"Base-Matter:WhatsApp-Control:v1\0";

/// Untrusted bytes received from a provider process. The signature covers
/// every field except signature. The authenticated provider must obtain all
/// routing identifiers from its established WhatsApp connection, not from text.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WhatsAppControlFrame {
    pub version: u8,
    pub socket_id: String,
    pub actor_id: String,
    pub owner_jid: String,
    pub chat_jid: String,
    pub message_id: String,
    pub text: String,
    pub from_me: bool,
    pub timestamp: i64,
    pub signature: String,
}

#[derive(Clone, Debug)]
pub struct WhatsAppBridgeConfig {
    pub socket_id: String,
    pub owner_actor_id: String,
    pub owner_jid: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WhatsAppBridgeOutcome {
    AntiObserved,
    Ignored,
    Duplicate,
    Dispatched(DispatchResult),
}

/// Distinguishes trusted owner-origin administrative controls from signed,
/// read-only incoming status/menu/bot requests in verified groups or external
/// private chats. Never routes public messages to Bot-Matter or role mutation.
pub struct WhatsAppControlBridge {
    config: WhatsAppBridgeConfig,
    key: Zeroizing<[u8; 32]>,
    replay: Arc<InboundReplayStore>,
    control: Arc<ControlDispatcher>,
    global_vault: Option<VaultClient>,
    ping_level: Mutex<Option<u8>>,
}

fn sign_control_frame(frame: &WhatsAppControlFrame, key: &[u8]) -> Result<String> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key)
        .map_err(|_| anyhow!("WhatsApp control signer unavailable"))?;
    mac.update(DOMAIN);
    let version = VERSION.to_string();
    let fields = [
        version.as_str(),
        frame.socket_id.as_str(),
        frame.actor_id.as_str(),
        frame.owner_jid.as_str(),
        frame.chat_jid.as_str(),
        frame.message_id.as_str(),
        frame.text.as_str(),
    ];
    for field in fields {
        let bytes = field.as_bytes();
        mac.update(&(u32::try_from(bytes.len())?).to_be_bytes());
        mac.update(bytes);
    }
    mac.update(&[u8::from(frame.from_me)]);
    mac.update(&frame.timestamp.to_be_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

impl WhatsAppControlBridge {
    pub fn new(
        config: WhatsAppBridgeConfig,
        key: [u8; 32],
        replay: Arc<InboundReplayStore>,
        control: Arc<ControlDispatcher>,
    ) -> Result<Self> {
        validate_identifier(&config.socket_id)?;
        validate_identifier(&config.owner_actor_id)?;
        validate_owner_jid(&config.owner_jid)?;
        if key.iter().all(|byte| *byte == 0) {
            bail!("Invalid WhatsApp bridge binding key");
        }
        Ok(Self {
            config,
            key: Zeroizing::new(key),
            replay,
            control,
            global_vault: None,
            ping_level: Mutex::new(None),
        })
    }

    /// Verify a provider-authenticated multibranch envelope and adapt it to the
    /// existing WhatsApp bridge frame. All existing replay, policy and Vault
    /// authorization remains in `ingest`; this method grants no authority.
    pub(crate) fn translate_multibranch_event(
        &self,
        event: &crate::multibranch_protocol::SignedEvent,
        expected_branch: crate::multibranch_protocol::RuntimeBranch,
        expected_runtime_sha: &str,
    ) -> Result<WhatsAppControlFrame> {
        event.verify(&self.key[..], expected_branch, expected_runtime_sha)?;
        let payload = &event.payload;
        let translated_text = runtime_profile_command(expected_branch, &payload.text)
            .ok_or_else(|| anyhow!("branch_command_not_supported"))?;
        if payload.from_me {
            bail!("Bot-originated WhatsApp messages cannot authorize controller commands");
        }
        let timestamp = i64::try_from(payload.received_at_unix_ms / 1000)?;
        let actor_id = payload.sender_jid.clone();
        let mut frame = WhatsAppControlFrame {
            version: VERSION,
            socket_id: self.config.socket_id.clone(),
            actor_id,
            owner_jid: self.config.owner_jid.clone(),
            chat_jid: payload.chat_jid.clone(),
            message_id: payload.message_id.clone(),
            text: translated_text,
            from_me: payload.from_me,
            timestamp,
            signature: String::new(),
        };
        frame.signature = sign_control_frame(&frame, &self.key[..])?;
        Ok(frame)
    }

    pub(crate) fn sign_multibranch_reply(
        &self,
        payload: crate::multibranch_protocol::ReplyPayload,
    ) -> Result<crate::multibranch_protocol::SignedReply> {
        Ok(crate::multibranch_protocol::SignedReply::sign(
            payload,
            &self.key[..],
        )?)
    }

    /// Only the trusted controller may install a per-socket authenticated
    /// Vault client. No sender may select an IPC key, tenant or socket.
    pub fn with_global_vault(mut self, client: Option<VaultClient>) -> Result<Self> {
        if client
            .as_ref()
            .is_some_and(|c| c.socket != self.config.socket_id)
        {
            bail!("Vault credential does not belong to current socket");
        }
        self.global_vault = client;
        Ok(self)
    }

    fn read_eval_engine(vault: &VaultClient) -> Result<&'static str> {
        match vault.config_get(EVAL_ENGINE_RECORD)?.as_deref() {
            None | Some("rust") => Ok("rust"),
            Some("js") => Ok("js"),
            _ => bail!("Motor Eval inválido en Vault-Matter"),
        }
    }

    fn read_ping_level(vault: &VaultClient) -> Result<u8> {
        match vault.config_get(PING_LEVEL_RECORD)?.as_deref() {
            None => Ok(DEFAULT_PING_LEVEL),
            Some(value @ ("1" | "2" | "3" | "4")) => Ok(value.parse()?),
            _ => bail!("Nivel de Ping inválido en Vault-Matter"),
        }
    }

    /// Presentation only. Cache a successful authenticated read for this
    /// controller lifetime; writes through set ping refresh the same cache.
    pub(crate) fn default_ping_level(&self) -> u8 {
        let Ok(mut cached) = self.ping_level.lock() else {
            return DEFAULT_PING_LEVEL;
        };
        if let Some(level) = *cached {
            return level;
        }
        if let Some(level) = self
            .global_vault
            .as_ref()
            .and_then(|vault| Self::read_ping_level(vault).ok())
        {
            *cached = Some(level);
            return level;
        }
        DEFAULT_PING_LEVEL
    }

    pub(crate) fn device_menu_mode(
        &self,
        frame: &WhatsAppControlFrame,
    ) -> Option<crate::menu::MenuMode> {
        let rules = device_menu_rules(self.global_vault.as_ref()?).ok()?;
        let device = device_from_message_id(&frame.message_id);
        let mode = rules.get(device)?;
        crate::menu::MenuMode::parse(mode).ok()
    }

    pub fn ingest_json(&self, incoming: &str) -> Result<WhatsAppBridgeOutcome> {
        if incoming.len() > MAX_FRAME_BYTES {
            bail!("WhatsApp control frame exceeds limit");
        }
        let frame: WhatsAppControlFrame = serde_json::from_str(incoming)
            .map_err(|_| anyhow!("Invalid WhatsApp control frame"))?;
        self.ingest(&frame)
    }

    fn verify_frame(&self, frame: &WhatsAppControlFrame) -> Result<(bool, bool)> {
        // Two disjoint identities, both backed by the provider's HMAC:
        // (1) verified socket-owner controls; (2) incoming read-only
        // requests bound to a real WhatsApp group or sender's private chat.
        let is_owner = frame.from_me
            && frame.actor_id == self.config.owner_actor_id
            && (frame.chat_jid == self.config.owner_jid || valid_group_jid(&frame.chat_jid));
        let is_public_reader = !frame.from_me
            && valid_user_jid(&frame.actor_id)
            && (valid_group_jid(&frame.chat_jid) || frame.chat_jid == frame.actor_id);
        if frame.version != VERSION
            || frame.socket_id != self.config.socket_id
            || frame.owner_jid != self.config.owner_jid
            || !(is_owner || is_public_reader)
        {
            bail!("WhatsApp control identity denied");
        }
        if frame.message_id.is_empty()
            || frame.message_id.len() > MAX_ID_BYTES
            || frame.message_id.chars().any(char::is_control)
            || frame.text.is_empty()
            || frame.text.len() > MAX_TEXT_BYTES
        {
            bail!("Invalid WhatsApp control payload");
        }
        let now = OffsetDateTime::now_utc().unix_timestamp();
        if now.abs_diff(frame.timestamp) > MAX_SKEW_SECONDS {
            bail!("Expired WhatsApp control frame");
        }
        let mut supplied = [0_u8; 32];
        hex::decode_to_slice(&frame.signature, &mut supplied)
            .map_err(|_| anyhow!("Invalid WhatsApp control proof"))?;
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.key[..])
            .map_err(|_| anyhow!("WhatsApp control verifier unavailable"))?;
        mac.update(DOMAIN);
        let version = VERSION.to_string();
        let fields = [
            version.as_str(),
            frame.socket_id.as_str(),
            frame.actor_id.as_str(),
            frame.owner_jid.as_str(),
            frame.chat_jid.as_str(),
            frame.message_id.as_str(),
            frame.text.as_str(),
        ];
        for field in fields {
            let bytes = field.as_bytes();
            mac.update(&(u32::try_from(bytes.len())?).to_be_bytes());
            mac.update(bytes);
        }
        mac.update(&[u8::from(frame.from_me)]);
        mac.update(&frame.timestamp.to_be_bytes());
        mac.verify_slice(&supplied)
            .map_err(|_| anyhow!("Invalid WhatsApp control proof"))?;
        Ok((is_owner, is_public_reader))
    }

    /// A separate, authenticated, read-only rank probe for completed Ping.
    /// It is not an executable command or a permission grant.
    pub(crate) fn is_ping_rank_probe(&self, frame: &WhatsAppControlFrame) -> bool {
        frame.text == "\u{001f}matter-ping-rank" && self.verify_frame(frame).is_ok()
    }

    /// Diagnostic only: verify the actual signed sender before requesting a
    /// fresh, bounded Vault decision. Never grant access from this result.
    pub(crate) fn console_global_owner(&self, frame: &WhatsAppControlFrame) -> bool {
        if !(frame.text.starts_with("=/>")
            || frame.text.starts_with("\u{001f}matter-group-style:=/>")
            || frame.text.starts_with("\u{001f}matter-presentation:")
            || frame.text.starts_with("\u{001f}matter-group-bot:")
            || frame.text == "\u{001f}matter-ping-rank")
        {
            return false;
        }
        let Ok((is_owner, _)) = self.verify_frame(frame) else {
            return false;
        };
        let principal = if is_owner {
            self.config.owner_jid.as_str()
        } else {
            frame.actor_id.as_str()
        };
        self.global_vault
            .as_ref()
            .is_some_and(|vault| vault.console_global_owner(principal))
    }

    /// Read-only details for an already admitted status request.
    /// The signed caller authorizes the lookup, not the quoted participant.
    pub(crate) fn status_details(&self, frame: &WhatsAppControlFrame) -> String {
        let Ok((is_owner, _)) = self.verify_frame(frame) else {
            return "Vault-Matter: no verificado\nRango: no verificado".into();
        };
        let principal = if is_owner {
            self.config.owner_jid.as_str()
        } else {
            frame.actor_id.as_str()
        };
        let quoted = frame.text.strip_prefix("\u{001f}matter-status-reply:");
        let target = match quoted {
            None => Some(principal),
            Some(id) if valid_user_jid(id) => Some(id),
            _ => None,
        };
        let group = valid_group_jid(&frame.chat_jid).then_some(frame.chat_jid.as_str());
        let kind = if group.is_some() {
            "group"
        } else if is_owner {
            "self"
        } else {
            "private"
        };
        let settings = self
            .control
            .chat_settings_overview(&self.config.socket_id, &frame.chat_jid, group, kind)
            .map(|body| body.lines().skip(3).collect::<Vec<_>>().join("\n"))
            .unwrap_or_else(|_| "Antis: no disponibles".into());
        let (health, rank) = match self.global_vault.as_ref() {
            None => ("No configurado", None),
            Some(vault) if vault.invoke("ping", "health", None, None).is_err() => {
                ("No disponible o autorización denegada", None)
            }
            Some(vault) => {
                let rank = target.and_then(|subject| {
                    if subject == principal && vault.require_global_owner(principal).is_ok() {
                        Some("owner-global".to_owned())
                    } else {
                        vault
                            .role_config(&frame.chat_jid, principal, subject, None)
                            .ok()
                    }
                });
                ("Activo · autenticado", rank)
            }
        };
        let rank = match rank.as_deref() {
            Some("owner-global") => "Owner global",
            Some("user") => "user",
            Some("co-owner") => "co-owner",
            Some("admin") => "admin",
            Some("moderator") => "moderator",
            Some("operator") => "operator",
            Some("trusted") => "trusted",
            Some("member") => "member",
            Some("restricted") => "restricted",
            Some("banned") => "banned",
            _ if quoted.is_some() => "No verificado",
            _ => "user (efectivo; asignación no verificada)",
        };
        let socket_role = if is_owner && quoted.is_none() {
            "\nOwner del socket: sí"
        } else {
            ""
        };
        let global_default = self.control.global_default_status();
        format!("{settings}\n{global_default}\nVault-Matter: {health}\nRango: {rank}{socket_role}")
    }

    pub fn ingest(&self, frame: &WhatsAppControlFrame) -> Result<WhatsAppBridgeOutcome> {
        let (is_owner, is_public_reader) = self.verify_frame(frame)?;
        let principal = if is_owner {
            self.config.owner_jid.as_str()
        } else {
            frame.actor_id.as_str()
        };
        if frame.text == "\u{001f}matter-branch-default:get" {
            let vault = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault global authority unavailable"))?;
            vault.require_global_owner(principal)?;
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let branch = vault
                .config_get(MULTIBRANCH_DEFAULT_RECORD)?
                .unwrap_or_else(|| "stable".to_owned());
            if !matches!(branch.as_str(), "stable" | "beta" | "alpha") {
                bail!("Invalid multibranch default stored in Vault");
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "get-branch".to_owned(),
                    output: format!("MATTER_BRANCH_DEFAULT_V1:{branch}"),
                },
            ));
        }
        if frame
            .text
            .split_whitespace()
            .take(2)
            .eq(["=/>set", "branch"])
        {
            let words: Vec<_> = frame.text.split_whitespace().collect();
            let branch_name = match words.as_slice() {
                ["=/>set", "branch", value] if matches!(*value, "stable" | "beta" | "alpha") => {
                    *value
                }
                _ => bail!("Uso: =/>set branch stable|beta|alpha"),
            };
            let vault = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault global authority unavailable"))?;
            vault.require_global_owner(principal)?;
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            if vault.config_get(MULTIBRANCH_DEFAULT_RECORD)?.as_deref() != Some(branch_name) {
                vault.config_set(MULTIBRANCH_DEFAULT_RECORD, branch_name)?;
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "set-branch".to_owned(),
                    output: format!("MATTER_BRANCH_DEFAULT_SET_V1:{branch_name}"),
                },
            ));
        }

        // Provider-resolved links are separately signed after initial admission.
        // A user-supplied command cannot select this internal namespace.
        if let Some(body) = frame.text.strip_prefix("\u{001f}matter-official:") {
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let vault = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault-Matter unavailable"))?;
            vault.require_global_owner(principal)?;
            if !valid_group_jid(&frame.chat_jid) {
                bail!("Official group link requires a group");
            }
            let (name, url) = body
                .split_once(':')
                .ok_or_else(|| anyhow!("Invalid official group link"))?;
            if !official_url(url) || !url.starts_with("https://chat.whatsapp.com/") {
                bail!("Invalid group invitation");
            }
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            if !self.control.chat_command_allowed(
                &self.config.socket_id,
                Some(&frame.chat_jid),
                "group",
                "=/>link",
            )? {
                return Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Inactive));
            }
            let mut records = official_links(vault)?;
            if name == "-" {
                for item in records.values_mut() {
                    if item.chat.as_deref() == Some(frame.chat_jid.as_str()) {
                        item.url = url.to_owned();
                    }
                }
            } else if official_name(name) {
                records.insert(
                    name.to_ascii_lowercase(),
                    OfficialLink {
                        url: url.into(),
                        chat: Some(frame.chat_jid.clone()),
                    },
                );
            } else {
                bail!("Invalid official name");
            }
            let value = serde_json::to_string(&records)?;
            if records.len() > 12 || value.len() > 2048 {
                bail!("Official directory capacity reached");
            }
            vault.config_set(OFFICIAL_LINKS_RECORD, &value)?;
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "link".into(),
                    output: "MATTER_OFFICIAL_SAVED_V1".into(),
                },
            ));
        }

        // Internal runtime power requests originate only from the Baileys
        // adapter's exact direct commands, with fresh sender identity and HMAC.
        // This deliberately precedes chat power rules so a global owner can resume.
        if let Some(action) = frame.text.strip_prefix("\u{001f}matter-runtime-power:") {
            let token = match action {
                "stop" => "MATTER_RUNTIME_STOP_AUTHORIZED_V2",
                "suspend" => "MATTER_RUNTIME_SUSPEND_AUTHORIZED_V1",
                "hibernate" => "MATTER_RUNTIME_HIBERNATE_AUTHORIZED_V1",
                "tasks-bot" => "MATTER_RUNTIME_TASKS_BOT_AUTHORIZED_V1",
                "tasks-server" => "MATTER_RUNTIME_TASKS_SERVER_AUTHORIZED_V1",
                "start" => "MATTER_RUNTIME_START_AUTHORIZED_V1",
                "status" => "MATTER_RUNTIME_STATUS_AUTHORIZED_V1",
                _ => bail!("Invalid runtime power request"),
            };
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            // Read-only suspended status is available to the verified socket
            // owner as well as every Vault global owner. Stop/Start stay global-only.
            if action != "status" || !is_owner {
                let vault = self
                    .global_vault
                    .as_ref()
                    .ok_or_else(|| anyhow!("Vault global authority unavailable"))?;
                if matches!(action, "stop" | "tasks-server") {
                    vault.require_primary_owner(principal)?;
                } else {
                    vault.require_global_owner(principal)?;
                }
            }
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: action.to_owned(),
                    output: token.into(),
                },
            ));
        }

        // Internal status reply requests are signed after provider quote validation.
        // Keep the original caller for read-only admission and all Vault checks.
        if let Some(target) = frame.text.strip_prefix("\u{001f}matter-status-reply:") {
            let group = valid_group_jid(&frame.chat_jid).then_some(frame.chat_jid.as_str());
            if target != "unverified"
                && (!valid_user_jid(target)
                    || (group.is_none()
                        && target != frame.chat_jid
                        && target != self.config.owner_jid))
            {
                bail!("Invalid status reply subject");
            }
            let kind = if group.is_some() {
                "group"
            } else if is_owner {
                "self"
            } else {
                "private"
            };
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            if !self.control.chat_command_allowed(
                &self.config.socket_id,
                group,
                kind,
                "=/>status",
            )? {
                return Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Inactive));
            }
            let outcome = if is_public_reader {
                self.control.dispatch_public_readonly(
                    &self.config.socket_id,
                    &frame.actor_id,
                    &frame.chat_jid,
                    group,
                    "=/>status",
                )?
            } else {
                self.control.dispatch(
                    &self.config.socket_id,
                    &self.config.owner_actor_id,
                    &frame.chat_jid,
                    group,
                    "=/>status",
                )?
            };
            return Ok(WhatsAppBridgeOutcome::Dispatched(outcome));
        }

        // Anti observations have a separate signed, read-only path.
        // Do NOT call dispatch() here: an incoming group member cannot
        // become the socket owner through text, mentions or Unicode.
        if let Some(body) = frame.text.strip_prefix("\u{001f}matter-anti:") {
            let Some((state, text)) = body.split_once(':') else {
                bail!("Invalid anti observation state");
            };
            let edit = match state {
                "original" => EditState::Original,
                "edited" => EditState::EditedReadable,
                "opaque" if text.is_empty() => EditState::EditedEncryptedUnavailable,
                _ => bail!("Invalid anti edit state"),
            };
            if !valid_group_jid(&frame.chat_jid)
                || frame.message_id.len() > 180
                || (!is_owner && !valid_user_jid(&frame.actor_id))
            {
                bail!("Anti observation identity denied");
            }
            let replay_id = format!("{state}:{}", frame.message_id);
            if !self
                .replay
                .claim("whatsapp-anti", &self.config.socket_id, &replay_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            self.control.inspect_anti_observation(
                &self.config.socket_id,
                &frame.chat_jid,
                text,
                edit,
            )?;
            return Ok(WhatsAppBridgeOutcome::AntiObserved);
        }
        // Exact group activation is the sole mutating exception to a disabled
        // chat. The provider can attest admin status only from group metadata.
        let mut status_control = None;
        let (group_bot_text, target, admin_attested) =
            if let Some(body) = frame.text.strip_prefix("\u{001f}matter-group-bot:") {
                let (kind, text) = body
                    .split_once(':')
                    .ok_or_else(|| anyhow!("Invalid group bot target"))?;
                match kind {
                    "admin-reply" => (text, true, true),
                    "admin-help" => (text, false, true),
                    "reply" => (text, true, false),
                    "status-invalid" | "status-owner" | "status-admin" | "status-member"
                    | "status-unverified" => {
                        status_control = Some(kind);
                        (text, kind != "status-invalid", kind == "status-admin")
                    }
                    _ => bail!("Invalid group bot target"),
                }
            } else {
                (frame.text.as_str(), false, false)
            };
        let group_bot = match group_bot_text
            .split_whitespace()
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["=/>bot", "on" | "encender"] => Some(Some(true)),
            ["=/>bot", "off" | "apagar"] => Some(Some(false)),
            ["=/>bot", "inherit" | "heredar"] => Some(None),
            _ => None,
        };
        if (target || admin_attested || status_control.is_some())
            && (!valid_group_jid(&frame.chat_jid) || group_bot.is_none())
        {
            bail!("Invalid group bot attestation");
        }
        if let Some(policy) = group_bot.filter(|_| valid_group_jid(&frame.chat_jid)) {
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            if let Some(kind) = status_control {
                let warning = || {
                    WhatsAppBridgeOutcome::Dispatched(DispatchResult::Extension {
                        command: "bot".into(),
                        output: "MATTER_GROUP_BOT_WARNING_V1".into(),
                    })
                };
                if kind == "status-invalid" {
                    return if self.control.chat_command_allowed(
                        &self.config.socket_id,
                        Some(&frame.chat_jid),
                        "group",
                        group_bot_text,
                    )? {
                        Ok(warning())
                    } else {
                        Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Inactive))
                    };
                }
                if kind == "status-unverified" {
                    return Ok(warning());
                }
                if !(kind == "status-owner" && is_owner || kind == "status-admin" && !is_owner) {
                    return Ok(WhatsAppBridgeOutcome::Dispatched(
                        DispatchResult::Extension {
                            command: "bot".into(),
                            output: "MATTER_GROUP_BOT_DENIED_V1".into(),
                        },
                    ));
                }
            }
            if !(is_owner
                || admin_attested
                || self
                    .global_vault
                    .as_ref()
                    .is_some_and(|vault| vault.require_global_owner(principal).is_ok()))
            {
                bail!("Group bot control requires a verified administrator or owner");
            }
            // The socket owner has direct local authority. External owners
            // and group admins must select this socket by replying to its bot.
            if !is_owner && !target {
                return Ok(WhatsAppBridgeOutcome::Dispatched(
                    DispatchResult::Extension {
                        command: "bot".into(),
                        output: "Responde a un mensaje del bot que deseas controlar y escribe =/>bot on o =/>bot off. No se modificó ningún socket.".into(),
                    },
                ));
            }
            let outcome = self.control.change_attested_group_policy(
                &self.config.socket_id,
                principal,
                &frame.chat_jid,
                policy,
            )?;
            return Ok(WhatsAppBridgeOutcome::Dispatched(outcome));
        }
        // Only the authenticated adapter can attach fresh group/target metadata.
        let (style_text, admin_attested, attested_target) =
            if let Some(body) = frame.text.strip_prefix("\u{001f}matter-presentation:") {
                let (admin, rest) = body
                    .split_once(':')
                    .ok_or_else(|| anyhow!("Invalid presentation proof"))?;
                let (target, command) = rest
                    .split_once(':')
                    .ok_or_else(|| anyhow!("Invalid presentation target"))?;
                if !matches!(admin, "0" | "1")
                    || (admin == "1" && !valid_group_jid(&frame.chat_jid))
                    || !command.starts_with("=/>set ")
                {
                    bail!("Invalid presentation attestation");
                }
                (command, admin == "1", Some(target))
            } else if let Some(command) = frame.text.strip_prefix("\u{001f}matter-group-style:") {
                if !is_public_reader
                    || !valid_group_jid(&frame.chat_jid)
                    || !matches!(
                        command.split_whitespace().collect::<Vec<_>>().as_slice(),
                        ["=/>set", "style", "matter" | "none" | "inherit"]
                    )
                {
                    bail!("Invalid group style attestation");
                }
                (command, true, None)
            } else {
                (frame.text.as_str(), false, None)
            };
        let style_parts: Vec<_> = style_text.split_whitespace().collect();
        let personal = style_parts.contains(&"--user");
        let presentation = style_parts.first() == Some(&"=/>set")
            && style_parts
                .iter()
                .skip(1)
                .any(|part| matches!(*part, "style" | "priority"));
        if presentation || personal || attested_target.is_some() {
            let group = valid_group_jid(&frame.chat_jid).then_some(frame.chat_jid.as_str());
            let kind = if group.is_some() {
                "group"
            } else if is_owner {
                "self"
            } else {
                "private"
            };
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            if !self.control.chat_command_allowed(
                &self.config.socket_id,
                group,
                kind,
                style_text,
            )? {
                return Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Inactive));
            }
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let reply = |output: String| -> Result<WhatsAppBridgeOutcome> {
                Ok(WhatsAppBridgeOutcome::Dispatched(
                    DispatchResult::Extension {
                        command: "set".into(),
                        output,
                    },
                ))
            };
            if !presentation {
                return reply("El ámbito --user aún no está disponible para este comando; no se realizó ningún cambio.".into());
            }
            use crate::control_scope::{parse_scope, CommandScope};
            let user_count = style_parts.iter().filter(|part| **part == "--user").count();
            let words: Vec<_> = style_parts[1..]
                .iter()
                .copied()
                .filter(|part| *part != "--user")
                .collect();
            if user_count > 1
                || (personal
                    && words
                        .iter()
                        .any(|word| matches!(*word, "--chat" | "--mod" | "--socket" | "--global")))
            {
                return reply("Solo se permite un ámbito por comando.".into());
            }
            let scoped = match parse_scope(&words) {
                Ok(scoped) => scoped,
                Err(_) => return reply("Ámbito inválido o repetido.".into()),
            };
            let [setting, tail @ ..] = scoped.arguments.as_slice() else {
                return reply("Uso: =/>set style [ámbito] [matter|none|inherit]".into());
            };
            if tail.len() > 1 || !matches!(*setting, "style" | "priority") {
                return reply("Argumentos inválidos. Selecciona un único usuario y valor.".into());
            }
            let value = tail.first().copied();
            if !personal && attested_target.is_some_and(|target| target != "-") {
                return reply("Objetivo de usuario inválido para este ámbito.".into());
            }
            if *setting == "style" && !personal && scoped.scope != CommandScope::Chat {
                let global = value.is_some()
                    && self
                        .global_vault
                        .as_ref()
                        .is_some_and(|vault| vault.require_global_owner(principal).is_ok());
                let can_change = match scoped.scope {
                    CommandScope::Socket => is_owner || global,
                    CommandScope::Global => global,
                    CommandScope::Chat => unreachable!(),
                };
                let outcome = self.control.scoped_style_reply(
                    scoped.scope,
                    &frame.chat_jid,
                    principal,
                    value,
                    can_change,
                )?;
                return Ok(WhatsAppBridgeOutcome::Dispatched(outcome));
            }
            if *setting == "priority"
                && (personal || scoped.scope != CommandScope::Chat || group.is_none())
            {
                return reply(
                    "La prioridad de ámbitos se configura en el grupo con =/>set priority --chat."
                        .into(),
                );
            }
            let target = if personal {
                match attested_target.unwrap_or("-") {
                    "-" => Some(principal),
                    target if valid_user_jid(target) => Some(target),
                    _ => return reply("Usuario no verificable. Usa una única mención o responde a un mensaje del chat.".into()),
                }
            } else {
                None
            };
            let record_kind = if *setting == "priority" {
                "policy"
            } else if personal {
                "user-style"
            } else {
                "chat-style"
            };
            let Some(vault) = self.global_vault.as_ref() else {
                return reply("Vault-Matter no disponible. No se confirmó ningún cambio.".into());
            };
            let request = crate::vault_ipc::PresentationRequest {
                chat: &frame.chat_jid,
                actor: principal,
                target,
                kind: record_kind,
                admin: admin_attested,
                value,
            };
            let label = match record_kind {
                "policy" => "Prioridad del grupo",
                "user-style" => "Estilo del usuario en este chat",
                _ => "Estilo del chat",
            };
            let result = match vault.presentation_config(&request) {
                Ok(value) => format!("{label}: {}. {}", value.as_deref().unwrap_or("inherit"),
                    if request.value.is_some() { "Guardado en Vault-Matter." } else { "Lectura autenticada de Vault-Matter." }),
                Err(_) => "Vault-Matter denegó la configuración o no está disponible. No se confirmó ningún cambio.".into(),
            };
            return reply(result);
        }
        // No bot commands, including historic #ping, are admitted here.
        if !frame.text.starts_with("=/>") {
            return Ok(WhatsAppBridgeOutcome::Ignored);
        }
        let group_id = if valid_group_jid(&frame.chat_jid) {
            Some(frame.chat_jid.as_str())
        } else {
            None
        };
        // Codex has a narrower authority than ordinary global maintenance.
        // Private chat only: no prompt or repository report is sent to a group.
        if frame.text.split_whitespace().next() == Some("=/>codex") {
            if group_id.is_some() || !valid_user_jid(&frame.chat_jid) {
                bail!("Codex is private-only");
            }
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            self.global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault primary authority unavailable"))?
                .require_primary_owner(principal)?;
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            // Slot 1 has a private management surface without opening
            // ordinary external private chats. Socket power still applies.
            if !self.control.chat_command_allowed(
                &self.config.socket_id,
                None,
                "self",
                &frame.text,
            )? {
                return Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Inactive));
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "codex".into(),
                    output: "Codex autorizado para el Owner principal.".into(),
                },
            ));
        }
        // Check the authenticated receiving surface before any command effect,
        // including independent global Vault routes. A denied request is consumed
        // so it cannot be replayed after the chat is enabled.
        let kind = if group_id.is_some() {
            "group"
        } else if is_owner {
            "self"
        } else {
            "private"
        };
        if !self.control.chat_command_allowed(
            &self.config.socket_id,
            group_id,
            kind,
            &frame.text,
        )? {
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(DispatchResult::Inactive));
        }
        let link_words: Vec<_> = frame.text.split_whitespace().collect();
        if matches!(link_words.first(), Some(&"=/>link"))
            || link_words.starts_with(&["=/>set", "oficial"])
        {
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let vault = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault-Matter unavailable"))?;
            let modifying = link_words.starts_with(&["=/>set", "oficial"]);
            if modifying || (group_id.is_some() && link_words.as_slice() == ["=/>link"]) {
                vault.require_global_owner(principal)?;
            }
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let mut records = official_links(vault)?;
            let mut command = "link";
            let output = match link_words.as_slice() {
                ["=/>link"] => {
                    if group_id.is_none() {
                        if let Some(item) = records.values().find(|item| {
                            item.chat.as_deref() == Some(frame.chat_jid.as_str())
                                && item.url.starts_with("https://wa.me/message/")
                        }) {
                            format!("Enlace Business registrado:\n{}", item.url)
                        } else {
                            "MATTER_LINK_CURRENT_V1".into()
                        }
                    } else {
                        "MATTER_LINK_CURRENT_V1".into()
                    }
                }
                ["=/>link", "oficial"] => {
                    if records.is_empty() {
                        "Directorio oficial vacío.".into()
                    } else {
                        records
                            .iter()
                            .map(|(name, item)| format!("{name}: {}", item.url))
                            .collect::<Vec<_>>()
                            .join("\n")
                    }
                }
                ["=/>link", "oficial", name] if official_name(name) => records
                    .get(&name.to_ascii_lowercase())
                    .map(|item| format!("{name}: {}", item.url))
                    .unwrap_or_else(|| "Espacio oficial no registrado.".into()),
                ["=/>set", "oficial"] => {
                    "Uso: =/>set oficial NOMBRE [URL]\nEliminar: =/>set oficial delete NOMBRE"
                        .into()
                }
                ["=/>set", "oficial", "delete", name] if official_name(name) => {
                    if records.remove(&name.to_ascii_lowercase()).is_some() {
                        vault
                            .config_set(OFFICIAL_LINKS_RECORD, &serde_json::to_string(&records)?)?;
                        "Espacio retirado del directorio oficial.".into()
                    } else {
                        "Espacio oficial no registrado.".into()
                    }
                }
                ["=/>set", "oficial", name] if official_name(name) && group_id.is_some() => {
                    command = "official-register";
                    "MATTER_LINK_REGISTER_V1".into()
                }
                ["=/>set", "oficial", name, url] if official_name(name) && official_url(url) => {
                    let binding = (group_id.is_none() && url.starts_with("https://wa.me/message/"))
                        .then(|| frame.chat_jid.clone());
                    records.insert(
                        name.to_ascii_lowercase(),
                        OfficialLink {
                            url: (*url).into(),
                            chat: binding,
                        },
                    );
                    let value = serde_json::to_string(&records)?;
                    if records.len() > 12 || value.len() > 2048 {
                        bail!("Official directory capacity reached");
                    }
                    vault.config_set(OFFICIAL_LINKS_RECORD, &value)?;
                    format!("Espacio oficial guardado: {name}\n{url}")
                }
                _ => "Uso: =/>link [oficial [NOMBRE]]; =/>set oficial NOMBRE [URL]".into(),
            };
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: command.into(),
                    output,
                },
            ));
        }
        if frame
            .text
            .split_whitespace()
            .take(2)
            .eq(["=/>set", "device"])
        {
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let vault = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault-Matter unavailable"))?;
            vault.require_global_owner(principal)?;
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let mut rules = device_menu_rules(vault)?;
            let words: Vec<_> = frame.text.split_whitespace().collect();
            let output = match words.as_slice() {
                ["=/>set", "device"] | ["=/>set", "device", "list"] => {
                    device_rule_summary(&rules, None)
                }
                ["=/>set", "device", device] | ["=/>set", "device", device, "menu"]
                    if valid_device_rule(device) =>
                {
                    device_rule_summary(&rules, Some(device))
                }
                ["=/>set", "device", "reset"]
                | ["=/>set", "device", "all", "menu", "inherit"] => {
                    let removed = reset_device_rules(&mut rules);
                    vault.config_set(DEVICE_MENU_RECORD, &serde_json::to_string(&rules)?)?;
                    format!("Excepciones eliminadas: {removed}.\nTodos los dispositivos heredan el menú de =/>set menu.\nMenú predeterminado: sin cambios.")
                }
                ["=/>set", "device", device, "menu", mode]
                    if valid_device_rule(device)
                        && matches!(*mode, "classic" | "web" | "buttons" | "inherit") =>
                {
                    if *mode == "inherit" {
                        rules.remove(*device);
                    } else {
                        rules.insert((*device).into(), (*mode).into());
                    }
                    vault.config_set(DEVICE_MENU_RECORD, &serde_json::to_string(&rules)?)?;
                    format!("Regla de menú: {device} → {mode}. Guardada en Vault-Matter (socket).")
                }
                ["=/>set", "device", "default", ..] => {
                    "Usa =/>set menu [classic|web|buttons] para el menú general.".into()
                }
                _ => "Uso: =/>set device [list|reset]\n=/>set device DISPOSITIVO [menu [classic|web|buttons|inherit]]\n=/>set device all menu inherit".into(),
            };
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "set device".into(),
                    output,
                },
            ));
        }
        if frame.text == "=/>device" {
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "device".into(),
                    output: "MATTER_DEVICE_AUTHORIZED_V1".into(),
                },
            ));
        }
        // Capture status uses the same read-only admission as other status routes.
        // Explicit status reports contain only bounded, normalized metadata.
        let capture_status = matches!(
            frame.text.split_whitespace().collect::<Vec<_>>().as_slice(),
            ["=/>status", "capture"]
        );
        if capture_status {
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let detailed = self
                .global_vault
                .as_ref()
                .is_some_and(|vault| vault.require_global_owner(principal).is_ok());
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "capture-status".into(),
                    output: if detailed {
                        "MATTER_CAPTURE_STATUS_GLOBAL_V1"
                    } else {
                        "MATTER_CAPTURE_STATUS_PUBLIC_V1"
                    }
                    .into(),
                },
            ));
        }
        // Research queries remain restricted to verified global owners.
        if frame.text.split_whitespace().next() == Some("=/>capture") {
            let words: Vec<_> = frame.text.split_whitespace().collect();
            let valid_id = |id: &str| {
                id.len() == 20
                    && id.starts_with("CAP-")
                    && id[4..].bytes().all(|b| b.is_ascii_hexdigit())
            };
            let allowed = match words.as_slice() {
                ["=/>capture"] | ["=/>capture", "code"] => true,
                ["=/>capture", "help" | "list" | "analyze" | "compare"] => true,
                ["=/>capture", "list", page] => {
                    page.parse::<usize>().is_ok_and(|n| (1..=128).contains(&n))
                }
                ["=/>capture", "info" | "test" | "analyze" | "delete" | "show" | "source", id] => {
                    valid_id(id)
                }
                ["=/>capture", "search", terms @ ..] => {
                    !terms.is_empty()
                        && terms.len() <= 5
                        && terms.iter().all(|term| {
                            term.len() <= 48
                                && term
                                    .chars()
                                    .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
                        })
                }
                ["=/>capture", "source", id, page] => {
                    valid_id(id) && page.parse::<usize>().is_ok_and(|n| (1..=128).contains(&n))
                }
                ["=/>capture", "compare", a, b] => valid_id(a) && valid_id(b),
                _ => false,
            };
            if !allowed {
                bail!("Invalid capture request");
            }
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let vault = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault capture authority unavailable"))?;
            if matches!(
                words.as_slice(),
                ["=/>capture", "help" | "list" | "analyze" | "compare"]
                    | ["=/>capture", "list", _]
                    | ["=/>capture", "info" | "test" | "analyze" | "show", _]
                    | ["=/>capture", "search", ..]
                    | ["=/>capture", "compare", _, _]
            ) {
                vault.require_global_owner(principal)?;
            } else {
                vault.require_primary_owner(principal)?;
            }
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "capture".into(),
                    output: "MATTER_CAPTURE_PRIMARY_AUTHORIZED_V1".into(),
                },
            ));
        }
        // Eval accepts a global owner or an authenticated co-owner in this
        // chat's role scope. Exec requires verified global ownership.
        // Chat admins and local socket ownership alone confer no authority.
        if matches!(
            frame.text.split_whitespace().next(),
            Some("=/>eval" | "=/>exec")
        ) {
            let terminal = frame.text.split_whitespace().next() != Some("=/>eval");
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let vault = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault developer authority unavailable"))?;
            if terminal {
                vault.require_global_owner(principal)?;
            } else {
                vault.require_eval_authority(&frame.chat_jid, principal)?;
            }
            let eval_token = if terminal {
                "MATTER_EXEC_GLOBAL_AUTHORIZED_V3"
            } else if Self::read_eval_engine(vault)? == "js" {
                "MATTER_EVAL_AUTHORIZED_V2_JS"
            } else {
                "MATTER_EVAL_AUTHORIZED_V2_RUST"
            };
            if frame.text.len() > 4096 {
                bail!("Eval request exceeds limit");
            }
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: if terminal { "exec" } else { "eval" }.into(),
                    output: eval_token.into(),
                },
            ));
        }
        // Personal views never enumerate other members or reveal audit actors.
        let special_words: Vec<_> = frame.text.split_whitespace().collect();
        if matches!(
            special_words.as_slice(),
            ["=/>profile"
                | "=/>missions"
                | "=/>achievements"
                | "=/>badges"
                | "=/>rewards"
                | "=/>vip"]
                | ["=/>missions", "claim", "welcome"]
                | [
                    "=/>missions",
                    "request",
                    "feedback"
                        | "bug-report"
                        | "documentation"
                        | "test-case"
                        | "community"
                        | "contribution"
                        | "milestone"
                ]
        ) {
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let command = special_words[0].trim_start_matches("=/>");
            let action = match special_words.as_slice() {
                ["=/>missions", "claim", "welcome"] => Some("claim:welcome".to_owned()),
                ["=/>missions", "request", id] => Some(format!("request:{id}")),
                _ => None,
            };
            let profile = self.global_vault.as_ref().and_then(|client| {
                client
                    .special_profile(&frame.chat_jid, principal, principal, action.as_deref())
                    .ok()
            });
            let detail = match command {
                "missions" => "\n\n*Misiones piloto*\nwelcome · 100 XP (reclama con =/>missions claim welcome)\nfeedback · 150 XP\nbug-report · 200 XP\ndocumentation · 250 XP\ntest-case · 300 XP\ncommunity · 350 XP\ncontribution · 500 XP\nmilestone · 650 XP\nLas demás requieren validación del Owner. Solicita revisión con =/>missions request <misión>.",
                "vip" => "\n\n*Catálogo VIP*\nP5 · VIP Supreme\nP4 · VIP Elite\nP3 · VIP Premium\nP2 · VIP+\nP1 · VIP\nP0 · Free\nCompras y beneficios comerciales desactivados. VIP promocional P1 por 7 días, sin cobro, autorizado por Owner.",
                "rewards" => "\n\nLas misiones acreditan XP y desbloquean logros: first-step, mission-trio, xp-1000 y all-pilot-missions. No hay recompensas monetarias.",
                _ => "",
            };
            let output = format!(
                "*Perfil especial*\n{}{detail}",
                profile.as_deref().unwrap_or(if action.is_some() {
                    "No se confirmó la reclamación o solicitud. Consulta el perfil antes de reintentar."
                } else {
                    "Perfil no verificado: Vault no disponible o consulta denegada."
                })
            );
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: command.into(),
                    output,
                },
            ));
        }
        // Only the authenticated provider supplies the current group roster.
        if special_words.first() == Some(&"=/>ranking") {
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let output = match special_words.as_slice() {
                ["=/>ranking", "on" | "off"] if group_id.is_some() => {
                    let action = format!("ranking:{}", special_words[1]);
                    self.global_vault.as_ref().and_then(|vault| {
                        vault.special_profile(&frame.chat_jid, principal, principal, Some(&action)).ok()
                    }).unwrap_or_else(|| "No se confirmó el cambio de participación.".into())
                }
                ["=/>ranking", "--members", page, pages, members @ ..]
                    if group_id.is_some()
                        && members.len() <= 20
                        && members.iter().all(|id| valid_user_jid(id))
                        && page.parse::<usize>().is_ok_and(|n| n > 0)
                        && pages.parse::<usize>().is_ok_and(|n| n > 0) =>
                {
                    match self.global_vault.as_ref().and_then(|vault| {
                        vault.special_ranking(&frame.chat_jid, principal, members).ok()
                    }) {
                        Some(rows) => {
                            let body = if rows.is_empty() { "Nadie ha aceptado participar en esta página." } else { &rows };
                            format!("*Ranking de XP del grupo* · página {page}/{pages}\n{body}\n_Orden por XP dentro de esta página, no posición global._\nParticipación voluntaria: =/>ranking on | off.")
                        }
                        None => "Ranking no verificado: Vault no disponible.".into(),
                    }
                }
                _ => "Usa =/>ranking [página], =/>ranking on o =/>ranking off en un grupo con lista de miembros verificada.".into(),
            };
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "ranking".into(),
                    output,
                },
            ));
        }
        // Roles are global; participant queries retain authenticated chat boundaries. Never substitute
        // a quoted participant for the actual caller; Vault checks every write.
        let role_words: Vec<_> = frame.text.split_whitespace().collect();
        let role_request = matches!(
            role_words.as_slice(),
            ["=/>roles", ..] | ["=/>role", ..] | ["=/>set", "role", ..]
        ) && !matches!(
            role_words.as_slice(),
            ["=/>set", "role", "owner", "--global", ..]
        );
        if role_request {
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let scope = "global";
            let catalog = role_catalog_text();
            let reply = |output: String| {
                Ok(WhatsAppBridgeOutcome::Dispatched(
                    DispatchResult::Extension {
                        command: "roles".into(),
                        output,
                    },
                ))
            };
            match role_words.as_slice() {
                ["=/>roles", "--members", page, pages, members @ ..]
                    if group_id.is_some()
                        && members.len() <= 20
                        && members.iter().all(|id| valid_user_jid(id))
                        && page.parse::<usize>().is_ok_and(|n| n > 0)
                        && pages.parse::<usize>().is_ok_and(|n| n > 0) =>
                {
                    let list = self.global_vault.as_ref().and_then(|vault| {
                        vault.role_list(&frame.chat_jid, principal, members).ok()
                    });
                    return reply(match list {
                        Some(rows) => {
                            let assigned = rows
                                .lines()
                                .filter(|line| {
                                    line.rsplit_once(": ")
                                        .is_some_and(|(_, rank)| rank != "user")
                                })
                                .map(role_row_with_level)
                                .collect::<Vec<_>>()
                                .join("\n");
                            let body = if assigned.is_empty() {
                                "No hay rangos distintos de user en esta página.".to_owned()
                            } else {
                                assigned
                            };
                            format!("Rangos globales de miembros del grupo · página {page}/{pages}\n{body}\nPredeterminado: user · D (sin asignación).\nConsulta: =/>roles <página>\n\n{catalog}")
                        }
                        None => {
                            let known = if members.contains(&principal)
                                && self.global_vault.as_ref().is_some_and(|vault| {
                                    vault.require_global_owner(principal).is_ok()
                                }) {
                                format!("{principal}: Owner global · SSS+\n")
                            } else {
                                String::new()
                            };
                            format!("Rangos globales de miembros del grupo · consulta parcial\n{known}Predeterminado operativo: user · D (no confirmado).\nNo se pudieron verificar las demás asignaciones de Vault-Matter; actualiza el servicio.\n\n{catalog}")
                        }
                    });
                }
                ["=/>roles", "--global"] => {
                    let privileged = self.global_vault.as_ref().is_some_and(|vault| {
                        vault.require_global_owner(principal).is_ok()
                            || vault
                                .role_config(&frame.chat_jid, principal, principal, None)
                                .is_ok_and(|rank| rank == "co-owner")
                    });
                    return reply(if privileged {
                        format!("Rangos globales de autoridad: Owner global principal y Owner global secundario.\nNo se divulgan identidades privadas de owners.\n\n{catalog}")
                    } else {
                        "Acceso restringido: Owner o co-owner verificado.".into()
                    });
                }
                ["=/>roles", "--unverified"]
                | ["=/>role", "--unverified"]
                | ["=/>role", "--invalid-quote"] => {
                    return reply("No se pudo verificar al participante o la lista actual del grupo. No se consultó ningún rango externo.".into());
                }
                ["=/>roles", "--invalid-page"] => {
                    return reply("Página inválida. Usa =/>roles o =/>roles <página>.".into());
                }
                ["=/>role", target]
                    if group_id.is_none() && *target != principal && *target != frame.chat_jid =>
                {
                    return reply(
                        "Solo se pueden consultar los participantes de esta conversación.".into(),
                    );
                }
                _ => {}
            }
            if matches!(role_words.as_slice(), ["=/>set", "role", _, _, ..]) {
                self.global_vault
                    .as_ref()
                    .ok_or_else(|| anyhow!("Vault role authority unavailable"))?
                    .require_global_owner(principal)?;
            }
            let (target, value) = match role_words.as_slice() {
                ["=/>roles"] => return reply(format!("Ámbito: {scope}.\nConsulta: responde con =/>role.\nAsignación: responde con =/>set role <rango>. Solo Owner global.\n\n{catalog}")),
                ["=/>role"] => (principal, None),
                ["=/>role", target] if valid_user_jid(target) => (*target, None),
                ["=/>set", "role", target, value] if valid_user_jid(target) => (*target, Some(*value)),
                _ => return reply(format!("Usa =/>roles o responde a un mensaje con =/>role.\nPara asignar: =/>set role <rango>.\nNo se realizó ningún cambio.\n\n{catalog}")),
            };
            let vault = self.global_vault.as_ref();
            if value.is_some_and(|rank| {
                matches!(
                    rank.split_once(':').map(|(action, _)| action),
                    Some(
                        "badge"
                            | "unbadge"
                            | "mission"
                            | "unmission"
                            | "reject"
                            | "trial"
                            | "untrial"
                    )
                )
            }) {
                let Some(client) = vault else {
                    return reply("Vault no disponible. No se confirmó ningún cambio.".into());
                };
                return reply(match client.special_profile(&frame.chat_jid, principal, target, value) {
                    Ok(profile) => format!("*Perfil especial*\n{profile}"),
                    Err(_) => "Perfil especial denegado o no disponible. Consulta el perfil antes de reintentar.".into(),
                });
            }
            let profile = || {
                if value.is_some()
                    || (target != principal
                        && !vault
                            .is_some_and(|client| client.require_global_owner(principal).is_ok()))
                {
                    return String::new();
                }
                match vault.and_then(|client| {
                    client
                        .special_profile(&frame.chat_jid, principal, target, None)
                        .ok()
                }) {
                    Some(profile) => format!("\n\n*Perfil especial*\n{profile}"),
                    None => "\n\nPerfil especial: no verificado.".into(),
                }
            };
            // Global owner checks already exist in older deployed Vault versions.
            // Use positive verification only, never infer user rank from an IPC error.
            if value.is_none()
                && target == principal
                && vault.is_some_and(|client| client.require_global_owner(principal).is_ok())
            {
                return reply(
                    format!("Rol: Owner global\nNivel: SSS+\nFunción: {}\nÁmbito: global\nOrigen: autoridad autenticada de Vault-Matter.{}", role_details("owner-global").1, profile()),
                );
            }
            let result = match vault.map(|client| {
                client.role_config(&frame.chat_jid, principal, target, value)
            }) {
                Some(Ok(role)) => {
                    let label = if role == "owner-global" { "Owner global" } else { role.as_str() };
                    let source = if value.is_some() {
                        "Guardado en Vault-Matter."
                    } else if role == "user" {
                        "Rango predeterminado: sin privilegios adicionales."
                    } else {
                        "Consulta autenticada de Vault-Matter."
                    };
                    let (level, description) = role_details(&role);
                    format!("Rol: {label}\nNivel: {level}\nFunción: {description}\nÁmbito: {scope}\n{source}\n_Funciones sujetas a permisos efectivos de Vault._")
                }
                _ if value.is_none() => "Rol efectivo: user (predeterminado)\nNivel operativo: D (asignación no confirmada)\nAsignación en Vault-Matter: No verificado.\nSin privilegios adicionales mientras la consulta no pueda confirmarse.".into(),
                Some(Err(error)) => return Err(error),
                None => bail!("Vault role authority unavailable"),
            };
            return reply(format!("{result}{}", profile()));
        }
        // Root settings in a group default to the authenticated chat.
        // The provider turns a verified quote of its own message into --mod.
        let settings_words: Vec<_> = frame.text.split_whitespace().collect();
        let chat_settings = settings_words.as_slice() == ["=/>set", "--chat"]
            || (group_id.is_some() && settings_words.as_slice() == ["=/>set"]);
        let socket_settings = matches!(
            settings_words.as_slice(),
            ["=/>set", "--mod"] | ["=/>set", "--socket"]
        ) || (group_id.is_none() && settings_words.as_slice() == ["=/>set"]);
        if chat_settings || socket_settings {
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            if socket_settings && !is_owner {
                self.global_vault
                    .as_ref()
                    .ok_or_else(|| anyhow!("Vault authority unavailable"))?
                    .require_global_owner(principal)?;
            }
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let output = if chat_settings {
                let mut output = self.control.chat_settings_overview(
                    &self.config.socket_id,
                    &frame.chat_jid,
                    group_id,
                    kind,
                )?;
                if let Some(vault) = self.global_vault.as_ref() {
                    for (record_kind, label) in
                        [("chat-style", "Estilo del chat"), ("policy", "Prioridad")]
                    {
                        if record_kind == "policy" && group_id.is_none() {
                            continue;
                        }
                        let request = crate::vault_ipc::PresentationRequest {
                            chat: &frame.chat_jid,
                            actor: principal,
                            target: None,
                            kind: record_kind,
                            admin: false,
                            value: None,
                        };
                        let value = match vault.presentation_config(&request) {
                            Ok(value) => value.unwrap_or_else(|| "inherit".into()),
                            Err(_) => "no disponible".into(),
                        };
                        output.push_str(&format!("\n{label}: {value}"));
                    }
                } else {
                    output.push_str("\nEstilo y prioridad: Vault no disponible");
                }
                output
            } else {
                let outcome = self.control.dispatch(
                    &self.config.socket_id,
                    &self.config.owner_actor_id,
                    &frame.chat_jid,
                    group_id,
                    "=/>set --mod",
                )?;
                let mut output = match outcome {
                    DispatchResult::Extension { output, .. } => output,
                    other => return Ok(WhatsAppBridgeOutcome::Dispatched(other)),
                };
                let ping = self
                    .global_vault
                    .as_ref()
                    .and_then(|vault| Self::read_ping_level(vault).ok())
                    .map(|level| level.to_string())
                    .unwrap_or_else(|| "no disponible".into());
                let global = !is_owner
                    || self
                        .global_vault
                        .as_ref()
                        .is_some_and(|vault| vault.require_global_owner(principal).is_ok());
                let role = match (is_owner, global) {
                    (true, true) => "Owner del socket + Owner global verificado",
                    (true, false) => "Owner del socket",
                    (false, _) => "Owner global verificado",
                };
                output.push_str(&format!("\nPing predeterminado: {ping}\nRol: {role}"));
                output
            };
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "set".into(),
                    output,
                },
            ));
        }
        // Exact Ping is read-only. The signed frame, chat policy and replay
        // protection still apply; no owner elevation or second dispatch is
        // needed. The IPC diagnostic rank is independently checked by Vault.
        if frame.text.split_whitespace().eq(["=/>ping"]) {
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "ping".to_owned(),
                    output: "Pong · Latencia IPC: pendiente".to_owned(),
                },
            ));
        }
        // Only a fresh global-owner decision permits reading or writing this
        // socket preference. It never grants Eval execution authority.
        if frame.text.split_whitespace().take(2).eq(["=/>set", "eval"]) {
            let words: Vec<_> = frame.text.split_whitespace().collect();
            let requested = match words.as_slice() {
                ["=/>set", "eval"] => None,
                ["=/>set", "eval", "rust"] => Some("rust"),
                ["=/>set", "eval", "js" | "javascript"] => Some("js"),
                _ => bail!("Uso: =/>set eval [rust|js]"),
            };
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let vault = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault-Matter no disponible"))?;
            vault.require_global_owner(principal)?;
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let engine = if let Some(value) = requested {
                vault.config_set(EVAL_ENGINE_RECORD, value)?;
                value
            } else {
                Self::read_eval_engine(vault)?
            };
            let label = if engine == "js" {
                "JavaScript (Node.js)"
            } else {
                "Rust nativo"
            };
            let output = if requested.is_some() {
                format!("Motor Eval predeterminado: {label}. Guardado en Vault-Matter para este socket.")
            } else {
                format!("Motor Eval predeterminado: {label}. Uso: =/>set eval [rust|js].")
            };
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "set eval".into(),
                    output,
                },
            ));
        }
        // The default Pong level is socket-local, not an authorization rule.
        if frame.text.split_whitespace().take(2).eq(["=/>set", "ping"]) {
            let words: Vec<_> = frame.text.split_whitespace().collect();
            if !matches!(
                words.as_slice(),
                ["=/>set", "ping"] | ["=/>set", "ping", "1" | "2" | "3" | "4"]
            ) {
                bail!("Uso: =/>set ping [1|2|3|4]");
            }
            let vault = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault-Matter no disponible"))?;
            if !is_owner {
                vault.require_global_owner(&frame.actor_id)?;
            }
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let mut cached = self
                .ping_level
                .lock()
                .map_err(|_| anyhow!("Configuración de Ping no disponible"))?;
            let level = if let Some(value) = words.get(2) {
                vault.config_set(PING_LEVEL_RECORD, value)?;
                value.parse::<u8>()?
            } else {
                Self::read_ping_level(vault)?
            };
            *cached = Some(level);
            let output = if words.len() == 3 {
                format!("Ping predeterminado: {level}. Guardado en Vault-Matter para este socket.")
            } else {
                format!("Ping predeterminado: {level}. Uso: =/>set ping [1|2|3|4].")
            };
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "set ping".into(),
                    output,
                },
            ));
        }
        // Socket-local alert settings never grant a role or alter admission.
        if frame
            .text
            .split_whitespace()
            .take(2)
            .eq(["=/>set", "alerts"])
        {
            let words: Vec<_> = frame.text.split_whitespace().collect();
            let reconnect = if words.get(2) == Some(&"reconnect") {
                let mut scope = None;
                let mut action = None;
                let mut tokens = words.iter().skip(3).copied().peekable();
                let reaction = tokens.peek() == Some(&"reaction");
                if reaction || tokens.peek() == Some(&"message") {
                    tokens.next();
                }
                for token in tokens {
                    match token {
                        "--chat" | "--socket" | "--mod" if scope.is_none() => scope = Some(token),
                        "--global" => bail!("Alertas globales de reconexión requieren integración Vault; no se modificó la configuración"),
                        "on" | "off" | "inherit" if action.is_none() => action = Some(token),
                        _ => bail!("Uso: =/>set alerts reconnect [on|off|inherit] [--chat|--socket]"),
                    }
                }
                if reaction && scope == Some("--chat") {
                    bail!("La reacción de reconexión es del socket");
                }
                if !reaction
                    && matches!(scope, Some("--mod" | "--socket"))
                    && action == Some("inherit")
                {
                    bail!("El socket solo admite on/off");
                }
                true
            } else {
                false
            };
            if !reconnect
                && !matches!(
                    words.as_slice(),
                    ["=/>set", "alerts"]
                        | ["=/>set", "alerts", "reaction" | "text" | "off"]
                        | [
                            "=/>set",
                            "alerts",
                            "processing" | "success" | "admission" | "denied" | "error",
                            "reaction" | "text" | "off"
                        ]
                )
            {
                bail!("Invalid alert configuration");
            }
            if !is_owner {
                self.global_vault
                    .as_ref()
                    .ok_or_else(|| anyhow!("Vault authority unavailable"))?
                    .require_global_owner(&frame.actor_id)?;
            }
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "set alerts".into(),
                    output: "Configuración de alertas autorizada.".into(),
                },
            ));
        }
        // Reload is restricted to this socket; it cannot activate compiled code.
        if frame.text.split_whitespace().eq(["=/>reload"]) {
            if !is_owner {
                self.global_vault
                    .as_ref()
                    .ok_or_else(|| anyhow!("Vault authority unavailable"))?
                    .require_global_owner(&frame.actor_id)?;
            }
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "reload".into(),
                    output: "Recarga de vistas del socket autorizada.".into(),
                },
            ));
        }
        // Maintenance affects the entire local bot runtime. Only a fresh
        // Vault global-owner decision grants it, even for the socket owner.
        let maintenance: Vec<_> = frame.text.split_whitespace().collect();
        if matches!(maintenance.first(), Some(&"=/>update" | &"=/>restart"))
            || maintenance.starts_with(&["=/>set", "update"])
        {
            if !matches!(
                maintenance.as_slice(),
                ["=/>update" | "=/>restart"]
                    | ["=/>set", "update"]
                    | ["=/>set", "update", "manual" | "restart" | "reload" | "none"]
            ) {
                bail!("Invalid maintenance command");
            }
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            self.global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault global authority unavailable"))?
                .require_global_owner(principal)?;
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let command = maintenance[0].trim_start_matches("=/>");
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: command.to_owned(),
                    output:
                        "Mantenimiento autorizado; el proveedor comprobará el supervisor local."
                            .to_owned(),
                },
            ));
        }
        // Exact global Vault health commands have their own HMAC-verified
        // path. Neither being the owner of this bot/socket nor typing an
        // owner claim in a message grants access: the private Vault authority
        // independently checks the actual WhatsApp principal every time.
        let mut tokens = frame.text.split_whitespace();
        if tokens.next() == Some("=/>vault") {
            if group_id.is_some() {
                bail!("Vault is private-only");
            }
            let client = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault global authority unavailable"))?;
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            let args = tokens.collect::<Vec<_>>();
            // Identity authorization must precede replay admission.
            // Replay admission must precede the synthetic write in "test".
            client.require_global_owner(principal)?;
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let answer = client.global_owner_vault_command(principal, &args)?;
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "vault".to_owned(),
                    output: answer,
                },
            ));
        }
        // Every enrolled global owner can assign/replace slot 2. This is
        // authorized in private encrypted Vault regardless of bot ownership;
        // neither role is subordinate. The HMAC-authenticated principal is
        // checked against the encrypted owner registry on every request.
        let parts = frame.text.split_whitespace().collect::<Vec<_>>();
        if matches!(parts.as_slice(), ["=/>set", "role", "owner", "--global"])
            || matches!(parts.as_slice(), ["=/>set", "role", "owner", "--global", _])
        {
            if group_id.is_some() {
                bail!("Los owners globales se asignan sólo en chat privado");
            }
            let client = self
                .global_vault
                .as_ref()
                .ok_or_else(|| anyhow!("Vault global no configurado"))?;
            let principal = if is_owner {
                self.config.owner_jid.as_str()
            } else {
                frame.actor_id.as_str()
            };
            client.require_global_owner(principal)?;
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            let output = if parts.len() == 4 {
                "Uso: =/>set role owner --global NUMERO. Ambos owners globales pueden asignarlo en privado."
                    .to_owned()
            } else {
                client.grant_secondary_global_owner(principal, parts[4])?;
                "Vault-Matter: owner global secundario actualizado. Registro cifrado; identidad reservada.".to_owned()
            };
            return Ok(WhatsAppBridgeOutcome::Dispatched(
                DispatchResult::Extension {
                    command: "set-role-global-owner".to_owned(),
                    output,
                },
            ));
        }
        if is_public_reader {
            // A signed, provider-verified incoming WhatsApp sender may be an
            // owner of the entire ecosystem even if they do NOT own this
            // particular bot/socket. Vault is the independent authority.
            // The privileged local actor is substituted only AFTER Vault
            // authorizes the actual platform sender. Ordinary users never
            // enter this branch and retain the read-only policy below.
            let globally_authorized = self
                .global_vault
                .as_ref()
                .is_some_and(|vault| vault.require_global_owner(&frame.actor_id).is_ok());
            if globally_authorized
                && !matches!(
                    frame.text.split_whitespace().next(),
                    Some("=/>status" | "=/>estado")
                )
            {
                if !self
                    .replay
                    .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
                {
                    return Ok(WhatsAppBridgeOutcome::Duplicate);
                }
                let outcome = self.control.dispatch(
                    &self.config.socket_id,
                    &self.config.owner_actor_id,
                    &frame.chat_jid,
                    group_id,
                    &frame.text,
                )?;
                return Ok(WhatsAppBridgeOutcome::Dispatched(outcome));
            }
            // Anonymous/public sender: read-only. No role, socket or Vault
            // mutation regardless of the command text, mention or username.
            let outcome = self.control.dispatch_public_readonly(
                &self.config.socket_id,
                &frame.actor_id,
                &frame.chat_jid,
                group_id,
                &frame.text,
            )?;
            if !self
                .replay
                .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
            {
                return Ok(WhatsAppBridgeOutcome::Duplicate);
            }
            return Ok(WhatsAppBridgeOutcome::Dispatched(outcome));
        }
        let verb = frame.text.split_whitespace().next().unwrap_or_default();
        if group_id.is_some() {
            if !matches!(
                verb,
                "=/>group"
                    | "=/>grupo"
                    | "=/>menu"
                    | "=/>menú"
                    | "=/>help"
                    | "=/>h"
                    | "=/>ayuda"
                    | "=/>status"
                    | "=/>ping"
                    | "=/>estado"
                    | "=/>bot"
                    | "=/>start"
                    | "=/>add"
                    | "=/>add++"
                    | "=/>anti"
                    | "=/>set"
                    | "=/>credits"
                    | "=/>creditos"
                    | "=/>créditos"
                    | "=/>test"
                    | "=/>register"
            ) {
                bail!("Only group-scoped controls are available in groups");
            }
        } else if !matches!(
            verb,
            "=/>status"
                | "=/>ping"
                | "=/>estado"
                | "=/>bot"
                | "=/>menu"
                | "=/>menú"
                | "=/>help"
                | "=/>h"
                | "=/>ayuda"
                | "=/>set"
                | "=/>unset"
                | "=/>role"
                | "=/>roles"
                | "=/>audit"
                | "=/>vault"
                | "=/>matter"
                | "=/>test"
                | "=/>register"
                | "=/>anti"
                | "=/>credits"
                | "=/>creditos"
                | "=/>créditos"
        ) {
            bail!("Private chat is reserved for socket configuration");
        }
        if !self
            .replay
            .claim("whatsapp", &self.config.socket_id, &frame.message_id)?
        {
            return Ok(WhatsAppBridgeOutcome::Duplicate);
        }
        let outcome = self.control.dispatch(
            &self.config.socket_id,
            &self.config.owner_actor_id,
            &frame.chat_jid,
            group_id,
            &frame.text,
        )?;
        Ok(WhatsAppBridgeOutcome::Dispatched(outcome))
    }
}

pub(crate) fn full_status_text(text: &str) -> bool {
    matches!(
        text.split_whitespace().collect::<Vec<_>>().as_slice(),
        ["=/>status" | "=/>estado"]
    ) || text
        .strip_prefix("\u{001f}matter-status-reply:")
        .is_some_and(|target| target == "unverified" || valid_user_jid(target))
}

fn valid_user_jid(value: &str) -> bool {
    let account = value
        .strip_suffix("@s.whatsapp.net")
        .or_else(|| value.strip_suffix("@lid"));
    account.is_some_and(|digits| {
        (8..=20).contains(&digits.len()) && digits.bytes().all(|byte| byte.is_ascii_digit())
    })
}

fn valid_group_jid(value: &str) -> bool {
    value.ends_with("@g.us")
        && !value.starts_with('@')
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"@._:-".contains(&byte))
}

fn validate_identifier(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
    {
        bail!("Invalid bridge identifier");
    }
    Ok(())
}

fn validate_owner_jid(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 128
        || !(value.ends_with("@s.whatsapp.net") || value.ends_with("@lid"))
        || !value
            .split('@')
            .next()
            .unwrap_or_default()
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
    {
        bail!("Invalid WhatsApp owner JID");
    }
    Ok(())
}

#[cfg(test)]
mod status_reply_grammar_tests {
    use super::full_status_text;

    #[test]
    fn status_reply_is_separate_from_public_arguments() {
        assert!(full_status_text("=/>status"));
        assert!(full_status_text("=/>estado"));
        assert!(full_status_text(
            "\u{001f}matter-status-reply:123456789012@lid"
        ));
        assert!(full_status_text("\u{001f}matter-status-reply:unverified"));
        assert!(!full_status_text("=/>status --reply 123456789012@lid"));
        assert!(!full_status_text("=/>status capture"));
        assert!(!full_status_text(
            "\u{001f}matter-status-reply:123456789012@g.us"
        ));
    }
}

#[cfg(test)]
mod official_link_tests {
    use super::{
        device_rule_summary, official_name, official_url, reset_device_rules, valid_device_rule,
    };

    #[test]
    fn device_rules_can_be_inspected_and_reset_without_another_default() {
        let mut rules = std::collections::BTreeMap::from([
            ("android".into(), "web".into()),
            ("ios".into(), "buttons".into()),
        ]);
        let summary = device_rule_summary(&rules, None);
        assert!(summary.contains("android: web"));
        assert!(summary.contains("ios: buttons"));
        assert!(summary.contains("desktop: inherit"));
        assert!(summary.contains("web: inherit"));
        assert!(summary.contains("unknown: inherit"));
        let single = device_rule_summary(&rules, Some("android"));
        assert!(single.contains("android: web"));
        assert!(!single.contains("ios:"));
        assert_eq!(reset_device_rules(&mut rules), 2);
        assert!(rules.is_empty());
        assert!(device_rule_summary(&rules, None).contains("android: inherit"));
        assert_eq!(reset_device_rules(&mut rules), 0);
        assert!(!valid_device_rule("all"));
    }

    #[test]
    fn device_rules_never_accept_a_second_global_default() {
        for device in ["android", "ios", "web", "desktop", "unknown"] {
            assert!(valid_device_rule(device));
        }
        assert!(!valid_device_rule("default"));
    }

    #[test]
    fn official_links_accept_only_whatsapp_invites_and_short_links() {
        assert!(official_name("canal-principal"));
        assert!(!official_name("nombre con espacio"));
        assert!(official_url("https://chat.whatsapp.com/ABCdef0123456789"));
        assert!(official_url("https://wa.me/message/ABCdef0123456789"));
        assert!(official_url(
            "https://whatsapp.com/channel/ABCdef0123456789"
        ));
        assert!(!official_url("https://wa.me/5215551234567"));
        assert!(!official_url("https://chat.whatsapp.com/ABCdef?x=1"));
        assert!(!official_url(
            "https://chat.whatsapp.com.evil.example/ABCdef"
        ));
    }
}

#[cfg(test)]
mod role_level_tests {
    use super::{role_catalog_text, role_details, role_row_with_level, ROLE_LEVELS};

    #[test]
    fn hierarchy_is_display_only_and_owner_is_not_assignable() {
        let catalog = role_catalog_text();
        let assignable = catalog.lines().nth(1).unwrap();
        assert_eq!(
            assignable,
            "co-owner, admin, moderator, operator, trusted, member, user, restricted, banned"
        );
        assert!(!assignable.contains("owner-global"));
        assert_eq!(ROLE_LEVELS.len(), 10);
        assert!(catalog.contains("P5 · VIP Supreme"));
        assert!(catalog.contains("M7 · Mythic"));
        assert!(catalog.contains("compras desactivadas"));
        assert!(catalog.contains("badge:alpha-tester"));
        assert!(catalog.contains("badge:beta-tester"));
        assert!(catalog.contains("badge:founder"));
        assert!(!assignable.contains("founder"));
        assert_eq!(role_details("founder").0, "No verificado");
        assert!(!assignable.contains("tester"));
        assert_eq!(role_details("alpha-tester").0, "No verificado");
        assert_eq!(role_details("beta-tester").0, "No verificado");
        assert!(catalog.len() < 3000);
        assert!(!assignable.contains("VIP"));
        assert!(!assignable.contains("Mythic"));
        assert_eq!(role_details("VIP").0, "No verificado");
        assert_eq!(role_details("owner-global").0, "SSS+");
        assert_eq!(role_details("co-owner").0, "SS+");
        assert_eq!(role_details("admin").0, "S+");
        assert!(role_details("admin").1.contains("sin eval ni exec"));
        assert_eq!(role_details("banned").0, "F");
        assert_eq!(role_details("unknown").0, "No verificado");
        assert_eq!(
            role_row_with_level("123@lid: co-owner"),
            "123@lid: co-owner · SS+"
        );
    }
}

#[cfg(test)]
mod multibranch_profile_tests {
    use super::*;
    use crate::multibranch_protocol::RuntimeBranch;

    #[test]
    fn stable_beta_alpha_profiles_are_distinct_and_stable_aliases_translate() {
        assert_eq!(
            runtime_profile_command(RuntimeBranch::Stable, "=/>on"),
            Some("=/>bot on".to_owned())
        );
        assert!(runtime_profile_command(RuntimeBranch::Stable, "=/>set role user vip").is_none());
        assert!(runtime_profile_command(RuntimeBranch::Beta, "=/>set role user vip").is_some());
        assert!(runtime_profile_command(RuntimeBranch::Beta, "=/>eval 1+1").is_none());
        assert!(runtime_profile_command(RuntimeBranch::Alpha, "=/>eval 1+1").is_some());
        assert!(
            runtime_profile_command(RuntimeBranch::Beta, "\u{001f}matter-branch-default:get")
                .is_none()
        );
        assert!(
            runtime_profile_command(RuntimeBranch::Alpha, "\u{001f}matter-branch-default:get")
                .is_some()
        );
    }
}
