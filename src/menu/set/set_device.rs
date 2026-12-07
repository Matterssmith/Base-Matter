// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "set device",
    es: "Elegir el menú predeterminado por dispositivo estimado (Owner global)",
    en: "Set default menu by estimated device (global owner)",
    usages: &[
        "set device",
        "set device android menu classic",
        "set device ios menu buttons",
        "set device android menu inherit",
    ],
    implemented: true,
};
