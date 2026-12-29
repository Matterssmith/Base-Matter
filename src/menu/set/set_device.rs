// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "set device",
    es: "Consultar o restablecer excepciones de menú por dispositivo (Owner global)",
    en: "Inspect or reset menu overrides by device (global owner)",
    usages: &[
        "set device",
        "set device list",
        "set device android",
        "set device reset",
        "set device all menu inherit",
        "set device android menu classic",
        "set device ios menu buttons",
        "set device android menu inherit",
    ],
    implemented: true,
};
