// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "exec",
    es: "Diagnóstico Cargo aislado; exclusivamente Owner principal de Vault",
    en: "Isolated Cargo diagnostics; Vault primary owner only",
    usages: &[
        "exec cargo fetch",
        "exec cargo test",
        "exec cargo check",
        "exec cargo build",
        "exec cargo clippy",
        "exec cargo tree",
        "exec cargo fmt --check",
    ],
    implemented: true,
};
