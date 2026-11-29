# Selección de proveedores WhatsApp — fases 1 y 2

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

El núcleo y el controlador de Base-Matter permanecen en Rust. El selector local admite dos identificadores fijos, rust y baileys. Rust utiliza los lanzadores supervisado y verificado existentes. Baileys-next de LuferOS tiene un adaptador IPC offline; la dependencia no está instalada ni habilitada para conexión real.

## Uso local

- `cargo run`: conserva el comportamiento anterior (Rust).
- `cargo run -- --provider-status`: muestra selección y disponibilidad, no estado de conexión.
- `cargo run -- --provider rust`: inicia el supervisor Rust.
- `cargo run -- --provider rust --check-only`: preflight sin conexión.
- `bash scripts/matter-provider.sh --provider-status`: consulta sin compilar ni conectar.
- `bash scripts/test-matter-provider.sh`: prueba offline con lanzadores simulados.
- `MATTER_WA_PROVIDER=rust cargo run`: elección local por proceso; la opción explícita tiene precedencia.
- `cargo run -- --provider baileys --check-only`: pruebas offline del adaptador con Node.js; no es preflight de sesión.
- `cargo run -- --provider baileys`: rechazo explícito con estado LIVE_DISABLED, sin modificar sesión.

El selector no arranca dos procesos proveedores, no acepta rutas o comandos arbitrarios y no cambia credenciales. Los mecanismos actuales de exclusión y recuperación de Rust siguen siendo responsabilidad del supervisor. No se modifica el proveedor Rust ni se garantiza que su HTML se renderice.

## Contrato exigido para fase 2

Crear providers/whatsapp-baileys/ y fijar una revisión auditable de LuferOS/Baileys-next. Implementar un adaptador al contrato IPC existente, con identidad real del evento, autenticación HMAC, antirreplay y autorización del controlador. No copiar credenciales de Rust ni reutilizar su base de sesión. La sesión Baileys, sus datos privados y sus copias verificadas deben tener rutas propias. Mantener un único proveedor activo por socket mediante bloqueo compartido de lanzamiento; no hacer fallback entre proveedores con credenciales incompatibles. Antes de habilitarlo, verificar paridad de comandos, estado, botones, grupos, permisos, recuperación y render HTML real, con un socket de prueba separado. El cambio remoto por =/>provider exigirá autorización fresca del owner global y supervisión; no se implementa todavía.

Referencia inmutable para la investigación HTML: https://github.com/Matterssmith/Base-Matter/tree/4398949d4a131a9fe44492c0e76893adcfc4a41f

Volver a la terminal: `tmux new-session -A -s matter`.
