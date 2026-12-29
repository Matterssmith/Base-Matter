// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "eval",
    es: "Eval Rust/JavaScript aislado y pruebas SDK; solo owners y co-owners globales verificados",
    en: "Isolated Rust/JavaScript eval and SDK probes; verified global owners and co-owners only",
    usages: &[
        "eval <codigo>",
        "eval api::help()",
        "eval rust <codigo>",
        "eval js <codigo>",
        "eval engines",
        "eval (reply)",
        "eval rust (reply)",
        "eval js (reply)",
    ],
    implemented: true,
};
