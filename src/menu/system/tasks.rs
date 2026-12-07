// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "tasks",
    es: "Consultar tareas del bot o procesos del servidor",
    en: "Inspect bot jobs or server processes",
    usages: &["tasks bot", "tasks server"],
    implemented: true,
};
