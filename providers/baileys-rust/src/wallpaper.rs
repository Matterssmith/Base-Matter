//! Experimental offline group theme protocol adapter. No live send or permission grant.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use crate::admission::canonical_user;
use baileys_rs::types::{GroupMetadata, GroupParticipant};
use prost::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wallpaper {
    Help,
    Reset,
    Color { rgb: u32, scheme: Option<&'static str> },
}

pub fn parse(text: &str) -> Option<Wallpaper> {
    let mut words = text.split_whitespace();
    if words.next()? != "=/>set" {
        return None;
    }
    if !matches!(words.next()?, "wallpaper" | "fondo") {
        return None;
    }
    let Some(value) = words.next() else {
        return Some(Wallpaper::Help);
    };
    if words.next().is_some() {
        return None;
    }
    let value = value.to_ascii_lowercase();
    let preset = match value.as_str() {
        "reset" | "restablecer" | "default" => return Some(Wallpaper::Reset),
        "pink" | "rosa" => Some((0xff69b4, "Pink@Tonal")),
        "blue" | "azul" => Some((0x1e90ff, "Royal-Blue@Tonal")),
        "purple" | "morado" => Some((0x9b59b6, "Amethyst@Tonal")),
        "black" | "negro" => Some((0x121212, "Dark@Tonal")),
        "green" | "verde" => Some((0x2ecc71, "Emerald@Tonal")),
        "red" | "rojo" => Some((0xe74c3c, "Crimson@Tonal")),
        "yellow" | "amarillo" => Some((0xf1c40f, "Amber@Tonal")),
        "orange" | "naranja" => Some((0xe67e22, "Amber@Tonal")),
        "white" | "blanco" => Some((0xf5f6fa, "Light@Tonal")),
        _ => None,
    };
    if let Some((rgb, scheme)) = preset {
        return Some(Wallpaper::Color { rgb, scheme: Some(scheme) });
    }
    let hex = value.strip_prefix('#').unwrap_or(&value);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(Wallpaper::Color { rgb: u32::from_str_radix(hex, 16).ok()?, scheme: None })
}

fn admin_in(participants: &[GroupParticipant], actor: &str) -> bool {
    let Some(actor) = canonical_user(actor) else {
        return false;
    };
    let mut matches = participants.iter().filter(|participant| {
        [Some(participant.id.as_str()), participant.phone_number.as_deref(), participant.lid.as_deref()]
            .into_iter()
            .flatten()
            .any(|jid| canonical_user(jid).as_deref() == Some(actor.as_str()))
    });
    let Some(participant) = matches.next() else {
        return false;
    };
    matches.next().is_none() && matches!(participant.admin.as_deref(), Some("admin" | "superadmin"))
}

/// Only call with fresh authenticated group metadata and decrypted event identity.
/// No global owner or socket-owner override. Ambiguous matches fail closed.
pub fn group_admin(group: &str, metadata: &GroupMetadata, actor: &str) -> bool {
    group.ends_with("@g.us") && metadata.id == group && admin_in(&metadata.participants, actor)
}

// Wire numbers from the owner-supplied JavaScript reference. The pinned SDK
// has no ChatThemeSetting or enum value 34. Never decode/re-encode these bytes
// through its older Message type: unknown fields would be discarded.
#[derive(Clone, PartialEq, Message)]
struct SolidColor {
    #[prost(fixed32, optional, tag = "1")]
    light: Option<u32>,
    #[prost(fixed32, optional, tag = "2")]
    dark: Option<u32>,
    #[prost(bool, optional, tag = "3")]
    doodle: Option<bool>,
}

#[derive(Clone, PartialEq, Message)]
struct Theme {
    #[prost(int64, optional, tag = "1")]
    timestamp_ms: Option<i64>,
    #[prost(bool, optional, tag = "2")]
    clear: Option<bool>,
    #[prost(string, optional, tag = "3")]
    scheme: Option<String>,
    #[prost(message, optional, tag = "11")]
    solid: Option<SolidColor>,
}

#[derive(Clone, PartialEq, Message)]
struct Protocol {
    #[prost(int32, optional, tag = "2")]
    kind: Option<i32>,
    #[prost(bytes = "vec", optional, tag = "30")]
    theme: Option<Vec<u8>>,
}

#[derive(Clone, PartialEq, Message)]
struct Envelope {
    #[prost(message, optional, tag = "12")]
    protocol: Option<Protocol>,
}

/// Offline candidate only. These bytes do not prove WhatsApp acceptance.
pub fn encode(theme: Wallpaper, timestamp_ms: i64) -> Option<Vec<u8>> {
    if timestamp_ms <= 0 {
        return None;
    }
    let mut setting = Theme {
        timestamp_ms: Some(timestamp_ms),
        clear: None,
        scheme: None,
        solid: None,
    };
    match theme {
        Wallpaper::Help => return None,
        Wallpaper::Reset => setting.clear = Some(true),
        Wallpaper::Color { rgb, scheme } if rgb <= 0xffffff => {
            let argb = 0xff000000 | rgb;
            setting.scheme = scheme.map(str::to_owned);
            setting.solid = Some(SolidColor { light: Some(argb), dark: Some(argb), doodle: Some(true) });
        }
        _ => return None,
    }
    Some(Envelope {
        protocol: Some(Protocol { kind: Some(34), theme: Some(setting.encode_to_vec()) }),
    }.encode_to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_wire_fixture() {
        assert_eq!(encode(Wallpaper::Reset, 1).unwrap(), [0x62, 9, 0x10, 34, 0xf2, 1, 4, 8, 1, 16, 1]);
        assert!(encode(Wallpaper::Reset, 0).is_none());
    }

    #[test]
    fn color_and_aliases() {
        let value = parse("=/>set fondo #ff69b4").unwrap();
        let protocol = Envelope::decode(encode(value, 1).unwrap().as_slice()).unwrap().protocol.unwrap();
        assert_eq!(protocol.kind, Some(34));
        let setting = Theme::decode(protocol.theme.unwrap().as_slice()).unwrap();
        let solid = setting.solid.unwrap();
        assert_eq!(solid.light, Some(0xffff69b4));
        assert_eq!(solid.dark, solid.light);
        assert_eq!(solid.doodle, Some(true));
        assert!(matches!(parse("=/>set wallpaper rosa"), Some(Wallpaper::Color { scheme: Some("Pink@Tonal"), .. })));
        assert!(parse("=/>set theme reset").is_none());
        assert!(parse("=/>set tema rosa").is_none());
        assert!(parse("=/>set wallpaper #123").is_none());
        assert!(parse("=/>set wallpaper reset extra").is_none());
        assert!(parse("=/>set wallpaper https://example.org/image").is_none());
    }

    #[test]
    fn exact_admin_identity_no_numeric_domain_bypass() {
        let admin = GroupParticipant {
            id: "123456789@lid".into(),
            phone_number: Some("987654321@s.whatsapp.net".into()),
            lid: None,
            username: None,
            admin: Some("admin".into()),
        };
        assert!(admin_in(std::slice::from_ref(&admin), "123456789:2@lid"));
        assert!(admin_in(std::slice::from_ref(&admin), "987654321@s.whatsapp.net"));
        assert!(!admin_in(std::slice::from_ref(&admin), "123456789@s.whatsapp.net"));
        let mut member = admin.clone();
        member.admin = None;
        assert!(!admin_in(std::slice::from_ref(&member), "123456789@lid"));
        assert!(!admin_in(&[admin, member], "123456789@lid"));
    }
}
