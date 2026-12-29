// Independent reusable command description: roles.
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "roles",
    es: "Consultar rangos globales de miembros del grupo mediante Vault",
    en: "Inspect global ranks of group members through Vault",
    usages: &["roles", "roles <pagina>", "role"],
    implemented: true,
};
