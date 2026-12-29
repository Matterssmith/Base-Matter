// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "set oficial",
    es: "Registrar o retirar espacios oficiales (Owner global)",
    en: "Register or remove official spaces (global owner)",
    usages: &[
        "set oficial NOMBRE",
        "set oficial NOMBRE URL",
        "set oficial delete NOMBRE",
    ],
    implemented: true,
};
