// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "set eval",
    es: "Motor predeterminado de Eval por socket; solo owners globales verificados",
    en: "Default Eval engine per socket; verified global owners only",
    usages: &["set eval", "set eval rust", "set eval js"],
    implemented: true,
};
