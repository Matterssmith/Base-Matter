// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "set update",
    es: "Política de activación tras actualizar: restart por defecto, manual o reload (owner global)",
    en: "Activation policy: restart by default, manual or reload (global owner)",
    usages: &["set update", "set update manual|restart|reload"],
    implemented: true,
};
