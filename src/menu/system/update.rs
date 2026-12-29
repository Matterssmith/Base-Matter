use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "update",
    es: "Verificar y actualizar alpha según política de reinicio (Owner global)",
    en: "Verify and update alpha according to restart policy (global owner)",
    usages: &["update"],
    implemented: true,
};
