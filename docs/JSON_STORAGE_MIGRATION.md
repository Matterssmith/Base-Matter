# Persistencia híbrida Matter: SQLite + JSON

Decisión del propietario 2026-11-29: sustituye la migración indiscriminada a JSON. SQLite continúa como fuente de verdad para dominios transaccionales; JSON para configuración, formatos y contratos de almacenamiento nativos. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

| Dominio | Fuente de verdad |
| --- | --- |
| WhatsApp | auth multifile JSON nativo de Baileys-Rust; no copiar SQLite de otro SDK |
| Vault | JSON cifrado existente; conservar servicio y garantías |
| Replay, activación, permisos | SQLite; alternativas JSON experimentales inactivas |
| Usuarios, bots, sesiones internas, economía, legal | SQLite |
| Anti, auditoría, contadores durables | SQLite |
| Menús, i18n, plantillas, configuración estática | JSON |
| Preferencias visuales | JSON; mantener Vault como autoridad cuando ya administra la preferencia |
| Caché | RAM, nunca autoridad de datos durables |

Una sola fuente de verdad por dominio. Revisar transacciones, índices, concurrencia, busy timeout, integridad, WAL donde sea apropiado (filesystem local) y synchronous FULL para datos críticos; medir antes de ajustar. SQLite sigue serializando escritores. JSON mutable requiere bloqueo de todo el ciclo read-modify-write, archivo temporal privado, sync, reemplazo atómico y sync del directorio, backups e integridad. Conservar cifrado y controles de acceso; no guardar secretos en JSON público.

No activar los backends JSON de replay ni ejecutar importadores existentes para el despliegue normal. Conservarlos como candidatos offline hasta decisión específica. No eliminar rusqlite, bases reales ni historial. Migración de transporte y persistencia son independientes. No abrir dos sesiones de WhatsApp. Conservar respaldos verificables; ninguna conversión de credenciales entre SDK está demostrada.

## Historial (decisión anterior, sustituida)
# Migración de persistencia Matter a JSON

Decisión 2026-11-29: JSON es el destino preferido, manteniendo garantías transaccionales, cifrado y límites. JSON es un formato, no un motor de base de datos. No publicar datos personales o de sesión. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

| Dominio | Origen | Destino / requisito |
| --- | --- | --- |
| WhatsApp | SQLite de whatsapp-rust | auth_info JSON de Baileys-Rust, sesión nueva si no hay conversión validada |
| Vault | envoltorios JSON cifrados | conservar cifrado y servicio |
| Replay de afirmaciones | SQLite | backend JSON candidato con importación offline |
| Activación y permisos | SQLite | transacciones y auditoría equivalentes |
| Replay de mensajes | SQLite | backend JSON integrado en InboundReplayStore, importación offline, aún no activo |
| Usuarios/bots/sesiones | SQLite | relaciones e invariantes equivalentes |
| Legal | SQLite | historial y consentimiento verificables, sin datos en claro |
| Anti y auditoría | SQLite | estado consistente y auditoría durable |

Secuencia: inventario de escritores y esquemas, backup verificable, parada de escritores, importación a destino nuevo, validación de conteo y contenido, pruebas de reinicio/corrupción/concurrencia, benchmark, activación supervisada sin doble escritura, conservación temporal de respaldo. Nunca abrir sesiones en ambos SDK ni regenerar llaves por archivo corrupto. No se retira rusqlite mientras haya backends activos o importadores necesarios. No borrar SQLite real sin verificación y decisión de retención. La primera implementación JSON es opt-in, no activa. Si el benchmark de reescritura completa o garantías de recuperación no cumplen, evaluar almacenamiento transaccional embebido como alternativa por dominio.

## Replay inbound: migración offline

Con el controlador y todos los escritores detenidos, respaldo verificado y entorno privado habitual cargado, ejecutar el binario del controlador con `--import-replay-json`. Usa MATTER_WA_REPLAY_DB y MATTER_WA_REPLAY_KEY_HEX existentes, toma el lease del controlador y crea el archivo hermano con extensión .json (no se activa ni se sobreescribe). Conserva la clave histórica: SQLite no contiene un verificador de esa clave. El resultado IMPORTED_VERIFIED_NOT_ACTIVE significa que se releyeron y compararon las huellas y fechas, no que el servicio use JSON. No usar `initialize_json` para sustituir un dominio ya existente. Antes del cutover se requiere benchmark representativo, impedir arranque con el SQLite obsoleto después de la primera escritura JSON y verificar recuperación. No publicar ni borrar los archivos reales.

 
## 2026-11-30 — Identidad de persona, código y preparación de mantenimiento Baileys

El propietario exige identidad permanente por persona, múltiples sesiones independientes, vinculación exclusiva por código de ocho caracteres y compatibilidad de =/>update y =/>restart con Baileys. Se reutilizan UserRegistry (usr_ID) y SessionRegistry (SQLite): el alta confiable genera ses_ID aleatorio y registra auditoría transaccional; el namespace relativo persons/usr_ID/sessions/ses_ID/baileys-auth exige propiedad, plataforma WhatsApp e IDs opacos, sin usar PN/LID. Añade regresiones de aislamiento, persistencia y rutas inválidas; el host aún debe autenticar al usuario real y aplicar permisos/leases. El contrato PairingCodeService ahora acepta exactamente ocho caracteres; no añade conexión ni QR. El guard del supervisor detecta también el proceso Baileys antes de reanudar el legado. Update/restart de Baileys aún requieren integración de mantenimiento, supervisor y recuperación propios; no se habilitan de forma insegura. El SDK fijado expone request_pairing_code, pero genera QR internamente y falta verificar el handshake exclusivo por código; no se habilita el enrolamiento hasta resolverlo. No se cambian sesiones reales ni Vault. El propietario verificó compilación local de 846b616; CI de este incremento pendiente.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
