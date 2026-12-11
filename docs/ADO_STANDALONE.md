# ADO standalone — instabox-se

Solo rama `ado-standalone`, sin merge a alpha. El perfil reutiliza el estado privado de ADO ya provisionado en ~/.local/share/base-matter/branches/alpha/whatsapp-test. No copiar estados, credenciales ni sesiones de idkbot. El propietario/phone existentes determinan qué cuenta se puede vincular. No se sobrescribe una credencial existente.

```bash
cargo run --locked -- --standalone --build-only
cargo run --locked -- --standalone --pair-code
cargo run --locked -- --standalone --check-only
cargo run --locked -- --standalone
```

Ejecutar en TTY local y sin otro runtime. La primera operación recompila/prueba el SHA exacto, no conecta. Si pairing falla por credenciales existentes, detenerse y revisar la recuperación; no borrar auth. Comandos de consulta admitidos por piloto, sujetos a política de chat. No hay roles globales, Eval, Exec ni mantenimiento remoto; actualizar por Git manualmente solo esta rama y repetir build. No se requiere Vault. HTML, autosend, botones y menu lab están habilitados. Por defecto solo chat propio; para un grupo de pruebas explícito, iniciar con MATTER_WA_BAILEYS_TEST_GROUP=JID_DEL_GRUPO cargo run --locked -- --standalone (usar JID real terminado en @g.us). Las pruebas =/>test html, =/>test html native y =/>menu web siguen sujetas a admisión y política de chat. El envío SDK no confirma render. No se garantiza conexión real hasta probar ADO. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

Para descubrir el JID: iniciar con `MATTER_ADO_DISCOVER_GROUP=1 cargo run --locked -- --standalone`, enviar `=/>status` desde la cuenta vinculada o tu segunda cuenta en el grupo y leer `MATTER_ADO_TEST_GROUP_JID` en consola. Detener y reiniciar con el JID explícito; no se concede acceso automáticamente.

En arranque de descubrimiento debe verse `MATTER_ADO_DISCOVERY=ENABLED`; si el destino rechazado no es un grupo, `MATTER_ADO_DISCOVERY=NOT_A_GROUP` (sin revelar JID privado). Desactivar el descubrimiento al seleccionar el grupo.
