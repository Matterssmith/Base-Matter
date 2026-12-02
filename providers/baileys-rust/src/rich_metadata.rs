//! Central presentation schema, not Meta credentials or authorization.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
//! Referencia técnica: IdkDev, colaborador de Matterssmith.
use baileys_rs::utils::AiRichBuilder;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Profile {
    schema_version: u32,
    types: Types,
    limits: Limits,
    native_flow: NativeFlow,
}

#[derive(Deserialize)]
struct Types {
    response: String,
    section: String,
    layout: String,
    inline_html: String,
    native_html: String,
}

#[derive(Deserialize)]
struct Limits {
    eval_html_bytes: usize,
    menu_html_bytes: usize,
    serialized_json_bytes: usize,
}

#[derive(Deserialize)]
struct NativeFlow {
    wrap_single_select: bool,
}

fn profile() -> &'static Profile {
    static PROFILE: OnceLock<Profile> = OnceLock::new();
    PROFILE.get_or_init(|| {
        let profile: Profile =
            serde_json::from_str(include_str!("../rich/metadata.json"))
                .expect("Bundled Rich presentation schema");
        assert_eq!(profile.schema_version, 1);
        profile
    })
}

pub fn eval_html_limit() -> usize {
    profile().limits.eval_html_bytes
}

pub fn menu_html_limit() -> usize {
    profile().limits.menu_html_bytes
}

pub fn wrap_single_select() -> bool {
    profile().native_flow.wrap_single_select
}

fn html_section(html: &str, url: Option<&str>) -> Value {
    let types = &profile().types;
    let mut primitive = json!({
        "__typename": if url.is_some() { &types.native_html } else { &types.inline_html },
        "trusted_sources": [],
        "payload": html
    });
    if let Some(url) = url {
        primitive["url"] = json!(url);
    }
    json!({
        "__typename": &types.section,
        "view_model": {
            "__typename": &types.layout,
            "primitive": primitive
        }
    })
}

/// Only presentation is configurable; identity stays outside this file.
/// Never inherit the SDK's default external bot identity.
pub fn html_builder(title: &str, footer: &str, html: &str, url: Option<&str>) -> AiRichBuilder {
    AiRichBuilder::new()
        .bot_jid("")
        .title(title)
        .footer(footer)
        .add_raw_section(html_section(html, url))
}

/// Accept the original local JS adapter shape and the complete SDK shape.
/// Rebuild from the extracted HTML; never forward the caller's raw section.
pub fn airich_html(section: &Value) -> Option<&str> {
    let html = section.pointer("/view_model/primitive/payload")?.as_str()?;
    if html.is_empty() || html.len() > eval_html_limit()
        || html.chars().any(|c| c.is_control() && c != '\n') {
        return None;
    }
    let canonical = html_section(html, None);
    if section == &canonical {
        return Some(html);
    }
    let mut legacy = canonical;
    legacy.as_object_mut()?.remove("__typename");
    (section == &legacy).then_some(html)
}

/// Budget the serialized presentation JSON, not the final encrypted frame.
/// The 700 KB research budget is not a proven WhatsApp server limit.
pub fn within_budget(builder: &AiRichBuilder) -> bool {
    let payload = builder.build_payload_value();
    payload["__typename"].as_str() == Some(profile().types.response.as_str())
        && serde_json::to_vec(&payload)
            .is_ok_and(|bytes| bytes.len() <= profile().limits.serialized_json_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_sheet_control_is_offline_and_bounded() {
        let config: Value =
            serde_json::from_str(include_str!("../rich/metadata.json")).unwrap();
        let revision = config["sdk_revision"].as_str().unwrap();
        assert!(include_str!("../Cargo.toml").contains(revision));
        assert_eq!(config["research"]["sheet"], "offline_only");
        let html = include_str!("../rich/assets/demo.html");
        assert!(html.len() <= eval_html_limit());
        let builder = AiRichBuilder::new()
            .bot_jid("")
            .add_markdown_section("Matter: control offline")
            .add_embedded_screen_html("Demo", "Control", html, "", Vec::new());
        let payload = builder.build_payload_value();
        assert_eq!(
            payload["sections"][0]["view_model"]["primitive"]["__typename"],
            config["types"]["markdown"]
        );
        assert_eq!(
            payload["embedded_screens"][0]["content"][0]["__typename"],
            config["types"]["sheet"]
        );
        assert_eq!(
            payload["embedded_screens"][0]["content"][0]["tabs"][0]["sections"][0]
                ["view_model"]["primitive"]["payload"],
            html
        );
        assert!(within_budget(&builder));
    }

    #[test]
    fn sections_match_pinned_sdk_and_legacy_adapter_normalizes() {
        let html = "<p>Control</p>";
        for url in [None, Some("")] {
            let ours = html_builder("Test", "Matter", html, url).build_payload_value();
            let sdk = match url {
                None => AiRichBuilder::new().add_html_section(html, Vec::new()),
                Some(url) => AiRichBuilder::new().add_native_html_section(html, url, Vec::new()),
            }.build_payload_value();
            assert_eq!(ours["sections"], sdk["sections"]);
        }
        let canonical = html_section(html, None);
        assert_eq!(airich_html(&canonical), Some(html));
        let mut legacy = canonical.clone();
        legacy.as_object_mut().unwrap().remove("__typename");
        assert_eq!(airich_html(&legacy), Some(html));
        let mut invalid = canonical;
        invalid["view_model"]["primitive"]["trusted_sources"] = json!(["external"]);
        assert!(airich_html(&invalid).is_none());
        assert!(within_budget(&html_builder("Test", "Matter", html, None)));
        assert!(!within_budget(&html_builder("Test", "Matter", &"x".repeat(700001), None)));
    }
}
