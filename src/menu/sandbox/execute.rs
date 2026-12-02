// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "execute",
    es: "Repetir el comando citado con los permisos del remitente actual",
    en: "Repeat the quoted command with the current sender's permissions",
    usages: &["execute (responde al mensaje original del comando)"],
    implemented: true,
};
