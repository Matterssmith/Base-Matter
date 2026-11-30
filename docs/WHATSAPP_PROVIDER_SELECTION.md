## 2026-11-29 — Lanzador explícito para prueba Baileys

CI 46340574157 de 3a8bee4 aprobado. Se añaden --pilot-build, --pilot-check y --pilot-resume-only exclusivamente al selector Baileys. Build local prueba ambas crates, compila controlador y proveedor, registra SHA y sumas de binarios; arranque requiere alpha limpia, mismo SHA, binarios intactos, Vault alpha existente y opt-in explícito. Reutiliza preflight, snapshot SQLite y controlador de alpha; usa sólo auth Baileys registrada separada en ~/.local/share/base-matter/branches/alpha/whatsapp-test/baileys-auth. Si falta creds.json se rechaza antes de conexión, sin creación ni pairing. HTML y botones experimentales activos en piloto; grupo explícito opcional. El supervisor anterior debe estar detenido; el lease compartido se verifica y adquiere en el proveedor. No se cambia el arranque normal ni se presenta como migración completa; falta respaldar auth Baileys bajo lease y verificar en servidor, paridad de administración/antis y JSON activo. CI pendiente. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Piloto de lectura en grupo explícito

CI de dca1195 aprobado: 46338369695 y 46338369704. Se amplía el piloto Baileys-Rust sin cambiar el proveedor activo: MATTER_WA_BAILEYS_TEST_GROUP permite exclusivamente un JID de grupo de prueba validado, además del self-chat original; no se habilitan otros chats. Admite lectura de status, menús, ayuda y créditos con lista estricta y firma del remitente autenticado; el controlador conserva toda autorización. HTML queda limitado al self-chat, respuestas de grupo en texto. No se habilitan mutaciones, administración, ping, botones ni mantenimiento todavía; sin emparejamiento ni fallback. Se añaden pruebas offline de destinos y filtrado; falta CI y prueba real de grupo. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Selector de compilación Baileys-Rust

Se corrige la diferencia exacta de rustfmt del replay inbound en CI 46337956737, job 141582571403. El selector `--provider baileys --check-only` ahora verifica y prueba la crate LuferOS Baileys-Rust, y `--build-only` compila su piloto sin conexión. Node.js deja de ser requisito de estas rutas; se conserva su prueba histórica aislada en CI hasta retirar el adaptador antiguo. El arranque operativo sigue bloqueado para Baileys mientras falte paridad, sesión y recuperación verificadas. No se toca ninguna sesión ni se cambia el backend activo. README revisados: 2/2. Nuevo CI pendiente.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Sustitución definitiva por Baileys-Rust

Por decisión del propietario, el destino único de WhatsApp es LuferOS/Baileys-Rust (crate baileys-rs 0.1.0), revisión d8e1d41d1b2bb2301385aaa28e196c0fb6855367, Apache-2.0. El adaptador Node.js offline anterior no es el proveedor elegido. Se inicia una crate independiente sin conexión con pruebas del constructor AiRichBuilder, HTML nativo, serialización y nodo experimental. No se declara migración operativa ni render confirmado. Conservar temporalmente el último runtime funcional y respaldo privado; no abrir dos sesiones ni copiar SQLite a auth_info. Portar IPC firmado, identidad PN/LID, roles, Vault, comandos, grupos, botones, mantenimiento, métricas, supervisión y recuperación antes de cambiar el selector y retirar whatsapp-rust y buffa del código activo, CI y dependencias. Validar compilación, paridad, autenticación y render Android real. No suplantar origen Meta AI. Se requerirá vinculación explícita si no existe migración de sesión segura y verificada. No tocar Vault ni las sesiones existentes en esta etapa. README raíz y proveedor revisados. CI de la nueva crate pendiente.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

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
