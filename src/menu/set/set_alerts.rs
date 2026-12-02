// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "set alerts",
    es: "Configurar alertas de comandos por reacción, texto o silencio",
    en: "Configure command alerts: reaction, text or silence",
    usages: &[
        "set alerts",
        "set alerts reaction|text|off",
        "set alerts processing|success|admission|denied|error reaction|text|off",
        "set alerts reconnect [on|off|inherit] [--chat]",
        "set alerts reconnect message [on|off|inherit] [--chat]",
        "set alerts reconnect reaction [on|off|inherit] [--socket]",
        "set alerts reconnect [on|off] --socket",
    ],
    implemented: true,
};
