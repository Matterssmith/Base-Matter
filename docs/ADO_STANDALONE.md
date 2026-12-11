# ADO standalone — instabox-se

Solo rama `ado-standalone`, sin merge a alpha. El perfil reutiliza el estado privado de ADO ya provisionado en ~/.local/share/base-matter/branches/alpha/whatsapp-test. No copiar estados, credenciales ni sesiones de idkbot. El propietario/phone existentes determinan qué cuenta se puede vincular. No se sobrescribe una credencial existente.

```bash
cargo run --locked -- --standalone --build-only
cargo run --locked -- --standalone --pair-code
cargo run --locked -- --standalone --check-only
cargo run --locked -- --standalone
```

Ejecutar en TTY local y sin otro runtime. La primera operación recompila/prueba el SHA exacto, no conecta. Si pairing falla por credenciales existentes, detenerse y revisar la recuperación; no borrar auth. Comandos de consulta admitidos por piloto, sujetos a política de chat. No hay roles globales, Eval, Exec ni mantenimiento remoto; actualizar por Git manualmente solo esta rama y repetir build. No se requiere Vault. No se garantiza conexión real hasta probar ADO. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
