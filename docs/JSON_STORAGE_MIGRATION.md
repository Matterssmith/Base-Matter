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
