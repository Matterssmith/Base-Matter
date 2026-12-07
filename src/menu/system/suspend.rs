// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "suspend",
    es: "Suspender comandos; start reactiva",
    en: "Suspend commands; start resumes",
    usages: &["suspend"],
    implemented: true,
};
