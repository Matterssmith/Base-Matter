// Command description: safe WhatsApp UI tests; code execution is NOT available.
// Créditos:
// Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "test",
    es: "Pruebas visuales NativeFlow, ButtonsRow y HTML (sin ejecutar código)",
    en: "NativeFlow, ButtonsRow and HTML tests (no code execution)",
    usages: &[
        "test", "test ui", "test row", "test row legacy",
        "test html", "test html nativo", "test html native",
        "test ack a", "test ack b", "test ack one", "test ack two",
        "test ack audio", "test ack mp4", "test ack link",
    ],
    implemented: true,
};
