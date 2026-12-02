// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "eval",
    es: "Eval Rust aislado y pruebas SDK; solo owners y co-owners globales verificados",
    en: "Isolated Rust eval and SDK probes; verified global owners and co-owners only",
    usages: &["eval <codigo>", "eval api::help()"],
    implemented: true,
};
