# Migración de persistencia Matter a JSON

Decisión 2026-11-29: JSON es el destino preferido, manteniendo garantías transaccionales, cifrado y límites. JSON es un formato, no un motor de base de datos. No publicar datos personales o de sesión. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

| Dominio | Origen | Destino / requisito |
| --- | --- | --- |
| WhatsApp | SQLite de whatsapp-rust | auth_info JSON de Baileys-Rust, sesión nueva si no hay conversión validada |
| Vault | envoltorios JSON cifrados | conservar cifrado y servicio |
| Replay de afirmaciones | SQLite | backend JSON candidato con importación offline |
| Activación y permisos | SQLite | transacciones y auditoría equivalentes |
| Replay de mensajes | SQLite | unicidad duradera, expiración, HMAC |
| Usuarios/bots/sesiones | SQLite | relaciones e invariantes equivalentes |
| Legal | SQLite | historial y consentimiento verificables, sin datos en claro |
| Anti y auditoría | SQLite | estado consistente y auditoría durable |

Secuencia: inventario de escritores y esquemas, backup verificable, parada de escritores, importación a destino nuevo, validación de conteo y contenido, pruebas de reinicio/corrupción/concurrencia, benchmark, activación supervisada sin doble escritura, conservación temporal de respaldo. Nunca abrir sesiones en ambos SDK ni regenerar llaves por archivo corrupto. No se retira rusqlite mientras haya backends activos o importadores necesarios. No borrar SQLite real sin verificación y decisión de retención. La primera implementación JSON es opt-in, no activa. Si el benchmark de reescritura completa o garantías de recuperación no cumplen, evaluar almacenamiento transaccional embebido como alternativa por dominio.
