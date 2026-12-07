// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::menu::CommandSpec;

pub const COMMAND: CommandSpec = CommandSpec {
    name: "link",
    es: "Consultar enlaces del chat y del directorio oficial",
    en: "Inspect the current chat link and official directory",
    usages: &["link", "link oficial", "link oficial NOMBRE"],
    implemented: true,
};
