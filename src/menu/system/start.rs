// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "start",
    es: "Reactivar los comandos del socket (Owner global)",
    en: "Resume socket commands (global owner)",
    usages: &["start"],
    implemented: true,
};
