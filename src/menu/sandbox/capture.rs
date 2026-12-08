// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "capture",
    es: "Consultar registros Capture; requiere autoridad de Vault según la operación",
    en: "Inspect Capture records; Vault authority required by operation",
    usages: &[
        "capture",
        "capture help",
        "capture list",
        "capture list <pagina>",
        "capture search PALABRAS",
        "capture analyze",
        "capture analyze CAP-ID",
        "capture compare",
        "capture compare CAP-ID CAP-ID",
        "capture info CAP-ID",
        "capture test CAP-ID",
        "capture show CAP-ID",
        "capture code",
        "capture source CAP-ID",
        "capture source CAP-ID <pagina>",
        "capture delete CAP-ID",
    ],
    implemented: true,
};
