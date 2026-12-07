# Matter Capture Engine (MCE)

Referencia: capture base.zip, extracto IDKBOT .ext Go (6 diciembre 2026), aportado por el propietario. Se adapta su diseño de comparación y límites, no se copia el código Go ni se ejecuta contenido capturado.

- =/>capture está habilitado por defecto: respuesta explícita del propietario a mensaje Rich autorizado o código textual autorizado, incluso si el texto no usa bloques Markdown. Para Rich conserva únicamente estructura conocida de original reciente y/o cita. No guarda HTML ajeno de la carga Rich, credenciales, JID, URLs privadas, protobuf bruto ni valores privados.
- =/>capture code como respuesta a código textual propio o autorizado por su autor: guarda localmente el fragmento explícito (8 KiB máximo) y rasgos estáticos. Filtro conservador de posibles secretos, no garantía de detección exhaustiva. No usar con datos sensibles. No recupera historial, no descarga medios, no inspecciona mensajes de vista única, efímeros o editados.
- =/>capture status, list, analyze, compare, info CAP-ID, test CAP-ID, delete CAP-ID: solo privado. test significa análisis estático, nunca ejecución. Similitud Jaccard 60% sobre rasgos permitidos; combina inventario de rasgos, no mezcla código de forma automática.
- Autoridad: Vault primary owner verificado por controlador, HMAC del proveedor y replay claim; chat activo, no pilot, no STOP, no execute.
- Persistencia local por socket en el directorio privado de sesión, subdirectorio capture-<hash del socket>, permisos 0700 y archivos 0600, máximo 128. No cifrado adicional de los registros, no sincronización a GitHub ni Vault. Vault se utiliza únicamente para autorización. No almacenar secretos.
- RAM: 120 perfiles Rich estructurales, TTL 15 min, por chat e ID; el SDK entrega el mensaje ya procesado, no se afirma equivalencia a protobuf bruto del servidor. No conserva contenidos del mensaje original.
- Sin reenviar los códigos al grupo, sin publicación automática ni ejecución. La revisión manual y autorización del autor preceden cualquier incorporación al proyecto.
- CI y activación en idkbot pendientes. Mantener rama alpha; no cambiar sesión ni Vault.

Hecho por Lournyx Matterssmith [Lou-Nyx]. Referencia de diseño: IDKBOT, autoría del material original no atribuida a Matterssmith.

## 2026-12-07 — Activación predeterminada y prioridad de ecosistema

El propietario solicita reconocimiento de código sin importar formato en grupos y privados. Capture queda habilitado por defecto para respuesta explícita autorizada en cualquier chat activo admitido por Matter. Los perfiles estructurales Rich recientes se mantienen en RAM; no se archiva automáticamente texto ajeno ni se recuperan chats históricos. El reconocimiento de código es heurístico, no garantía para todos los lenguajes. El inventario combinado muestra nombres fijos de características en privado, no código ni identidades. Prioridad del propietario: preparar la primera versión funcional del ecosistema en Rust; mantener MSEL como sustituto del lenguaje principal solo cuando su estabilidad esté demostrada. No iniciar una migración prematura ni bloquear preparación Rust por el HTML experimental.

## 2026-12-07 — Protocolo silencioso de Capture

Las capturas explícitas autorizadas solo reaccionan al mensaje del comando, independientemente de las alertas generales: 🔵 detección validada, 🟢 registro y perfil estático guardados, 🟡 cita no válida/no reconocida, capacidad agotada o perfil Rich parcial (puede estar guardado), 🔴 fallo de almacenamiento/procesamiento, 🟣 duplicado ya archivado u otra notificación. WhatsApp reemplaza la reacción anterior del bot. No se publica texto de captura ni fallback si falla la reacción. Solicitudes no autorizadas permanecen silenciosas. Consultas deliberadas status/list/analyze/compare/info/test/delete en privado conservan sus informes acotados sin fuente, con reacción de notificación; no se emiten informes automáticos. Verde no certifica ejecución, integración de código o render HTML. La adaptación automática se limita al perfil normalizado de investigación.

## 2026-12-07 — Detección automática de catálogos

Antes del filtro de comandos Matter, el proveedor normal observa mensajes entrantes en vivo de destinos admitidos, salvo STOP o activación pendiente. Detecta listados de comandos de varios formatos, catálogos externos o interactivos, estructuras Rich y rasgos estáticos de código; no necesita una respuesta =/>capture. Reacciona al mensaje original 🔵 y después 🟢, 🟡, 🔴 o 🟣 según el resultado. Conserva solo metadatos normalizados, comandos de un vocabulario permitido y rasgos estáticos, sin almacenar texto completo, enlaces, identidades ni código de terceros automáticamente. No abre enlaces ni ejecuta comandos de otros bots. La captura explícita de fuente autorizada se mantiene. No implica reconstrucción de implementaciones, incorporación automática ni verificación en cliente. CI y activación pendientes.

## 2026-12-07 — Respuestas de bots más allá de catálogos

Se reconocen señales explícitas de bot del protocolo y emisores de catálogos recientes como candidatos a bot, por chat y con TTL de 15 minutos (120 candidatos en RAM). La inferencia no demuestra que un contacto sea un bot ni identifica su dispositivo. Los mensajes posteriores de estos candidatos se perfilan automáticamente por tipo fijo (texto, botones, listas, interactivo, imagen, vídeo, audio, documento, sticker), sin descargar medios, guardar contenido, identificar dispositivos de personas ni reaccionar a recibos o reacciones. Los duplicados conservan el protocolo silencioso. El perfil de plataforma web/dispositivo sigue pendiente de una referencia verificable; no inferirlo de un nombre o identificador. CI y validación en WhatsApp pendientes.
