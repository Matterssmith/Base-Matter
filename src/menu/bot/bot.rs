// Independent reusable command description: bot.
// Créditos:
// Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "bot",
    es: "Consultar o configurar el bot según su ámbito; en grupos, cita un mensaje del socket para on/off/inherit",
    en: "Inspect or configure bot state per scope; in groups, reply to a socket message for on/off/inherit",
    usages: &[
        "bot",
        "bot --mod",
        "bot --global",
        "bot on|off|inherit",
        "bot --mod on|off|inherit",
        "bot group|private|channel|community on|off|inherit",
    ],
    implemented: true,
};
