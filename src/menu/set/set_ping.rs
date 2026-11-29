// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "set ping",
    es: "Consultar o elegir el nivel predeterminado de Ping (dueño del socket u owner global)",
    en: "Inspect or choose the default Ping level (socket owner or global owner)",
    usages: &["set ping", "set ping 1|2|3|4"],
    implemented: true,
};
