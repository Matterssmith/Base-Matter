// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "stop",
    es: "Suspender los comandos del socket (Owner global; conserva conexión)",
    en: "Suspend socket commands (global owner; stays connected)",
    usages: &["stop"],
    implemented: true,
};
