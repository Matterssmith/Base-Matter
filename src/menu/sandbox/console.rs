// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "console",
    es: "Terminal de diagnóstico Cargo; solo owners y co-owners globales verificados",
    en: "Cargo diagnostic terminal; verified global owners and co-owners only",
    usages: &[
        "console cargo test",
        "r cargo test",
        "exec cargo test",
        "terminal cargo test",
    ],
    implemented: true,
};
