// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "eval",
    es: "Eval JavaScript aislado y pruebas SDK; solo owners y co-owners globales verificados",
    en: "Isolated JavaScript eval and SDK probes; verified global owners and co-owners only",
    usages: &["eval <codigo>", "eval api.help()"],
    implemented: true,
};
