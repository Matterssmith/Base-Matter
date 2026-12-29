/*
 * WhatsApp-Matter — standalone Rust provider, bridge signing and session lease.
 *
 * Créditos:
 * Hecho por Lournyx Matterssmith [Lou-Nyx].
 */
#[path = "../../../src/classic_template.rs"]
pub mod classic_template;
pub mod help_reply;
pub mod menu_sound;
pub mod recovery;
pub mod rich_preview;
pub mod rich_transport;
pub mod sticker_badge;
pub mod ui;

// Provider-only fallback frame. The command registry lives in the
// independent Base-Matter core; no core modules are imported here.
mod provider_control_style;

pub fn render_provider_control(body: &str) -> Result<String> {
    provider_control_style::decorate(body)
}

use anyhow::Result;

#[path = "../../common/control.rs"]
mod control;
pub use control::*;
