// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "hibernate",
    es: "Suspender y liberar caches; start reactiva",
    en: "Suspend and release caches; start resumes",
    usages: &["hibernate"],
    implemented: true,
};
