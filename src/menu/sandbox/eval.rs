// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "eval",
    es: "Eval JavaScript aislado y pruebas SDK; requiere autorización explícita",
    en: "Isolated JavaScript eval and SDK probes; explicit authorization required",
    usages: &["eval <codigo>", "eval api.help()"],
    implemented: true,
};
