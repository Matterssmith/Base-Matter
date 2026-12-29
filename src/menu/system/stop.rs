// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "stop",
    es: "Apagar completamente Matter sin desvincular (Owner principal)",
    en: "Stop Matter completely without logout (primary owner)",
    usages: &["stop", "stop full"],
    implemented: true,
};
