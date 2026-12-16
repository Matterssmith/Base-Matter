// Independent reusable command description: status.
// Créditos:
// Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "status",
    es: "Estado completo: chat, runtime, Vault, rango, Capture y dispositivo estimado",
    en: "Full status: chat, runtime, Vault, rank, Capture and estimated device",
    usages: &[
        "status",
        "status chat",
        "status socket",
        "status global",
        "status capture",
        "status bot",
        "status server",
        "status vault",
        "status device",
        "status full",
        "status --mod",
        "status --global",
    ],
    implemented: true,
};
