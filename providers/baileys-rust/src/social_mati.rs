//! Social Mati presentation port of the owner-approved Aura Reed fixture.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use base64::{engine::general_purpose::STANDARD, Engine as _};

const CSS: &str = include_str!("../rich/assets/social-mati/style.html");
const FIRST: &str = include_str!("../rich/assets/social-mati/access.html");
const SECOND: &str = include_str!("../rich/assets/social-mati/actions.html");
const BANNER: &[u8] = include_bytes!("../rich/assets/social-mati/banner.jpg");
const AVATAR: &[u8] = include_bytes!("../rich/assets/social-mati/avatar.jpg");

// Scope this bound to the fixed assets and the already bounded menu body.
// Do not expand arbitrary Eval HTML or the general Rich JSON limit.
pub const HTML_LIMIT: usize = 48_000;
pub const WELCOME: &str = "*¡Hola!* 👋 Soy *Social Mati* 🌟\nTu bot de comunidad, aprendizaje y accesibilidad para *Matterssmith*.\n¿En qué puedo ayudarte hoy?";

fn image(bytes: &[u8]) -> String {
    format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes))
}

fn escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// None is the approved demonstration; Some is the authorized controller
/// catalog. Never interpret catalog data as markup or executable commands.
pub fn cards(menu: Option<&str>) -> Option<(String, String)> {
    let mut first = FIRST.replace("{{BANNER}}", &image(BANNER));
    let catalog = if let Some(menu) = menu {
        if menu.is_empty() || menu.len() > 3800
            || menu.chars().any(|c| c.is_control() && c != '\n')
        {
            return None;
        }
        first = first.replace(
            "Progreso de ejemplo: 3 de 5 actividades",
            "Progreso no disponible en esta vista",
        );
        format!(
            r#"<div style="padding:6px"><h2>Menú de comandos</h2><p>Consulta · Solo lectura</p><pre style="white-space:pre-wrap;overflow-wrap:anywhere;font:inherit">{}</pre></div>"#,
            escape(menu)
        )
    } else {
        String::new()
    };
    first = format!("{CSS}{}", first.replace("{{CATALOG}}", &catalog));
    let second = format!("{CSS}{}", SECOND.replace("{{AVATAR}}", &image(AVATAR)));
    (first.len() + second.len() <= HTML_LIMIT).then_some((first, second))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approved_assets_and_layout_are_offline() {
        assert_eq!(BANNER.len(), 8539);
        assert_eq!(AVATAR.len(), 1786);
        for jpeg in [BANNER, AVATAR] {
            assert!(jpeg.starts_with(&[0xff, 0xd8]));
        }
        let (first, second) = cards(None).unwrap();
        assert_eq!(first.matches("<button ").count(), 4);
        assert_eq!(second.matches("<button ").count(), 3);
        assert!(first.contains(&image(BANNER)));
        assert!(second.contains(&image(AVATAR)));
        assert!(first.contains("Progreso de ejemplo: 3 de 5 actividades"));
        assert!(first.contains("prefers-reduced-motion"));
        assert!(second.contains("button:focus-visible"));
        assert!(WELCOME.contains("*Social Mati*"));
        assert!(!first.contains("{{BANNER}}"));
        assert!(!second.contains("{{AVATAR}}"));
    }

    #[test]
    fn menu_is_bounded_and_escaped() {
        let (first, _) = cards(Some("<img src=x onerror=alert(1)>")).unwrap();
        assert!(first.contains("&lt;img src=x onerror=alert(1)&gt;"));
        assert!(!first.contains("<img src=x"));
        assert!(!first.contains("Progreso de ejemplo:"));
        assert!(cards(Some(&"\"".repeat(3800))).is_some());
        assert!(cards(Some(&"a".repeat(3801))).is_none());
        assert!(cards(Some("bad\0input")).is_none());
        assert!(cards(Some("")).is_none());
    }
}
