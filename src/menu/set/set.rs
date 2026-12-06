// Independent reusable command description: set.
// Créditos:
// Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "set",
    es: "Consultar la configuración actual del socket y del chat privado sin modificarla",
    en: "Inspect current socket and private-chat settings without changing them",
    usages: &[
        "set",
        "set --chat",
        "set --mod",
        "set --socket",
        "set --global",
        "set style classic|none",
        "set lang es|en",
        "set menu web|classic|buttons",
        "set ping [1|2|3|4]",
        "set eval [rust|js]",
        "set update manual|restart|reload",
        "set alerts reaction|text|off",
        "set alerts processing|success|admission|denied|error reaction|text|off",
    ],
    implemented: true,
};
