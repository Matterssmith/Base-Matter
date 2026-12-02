// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "exec",
    es: "Terminal de diagnóstico Cargo; solo owners y co-owners globales verificados",
    en: "Cargo diagnostic terminal; verified global owners and co-owners only",
    usages: &["exec cargo test"],
    implemented: true,
};
