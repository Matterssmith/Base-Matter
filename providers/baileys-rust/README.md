## 2026-12-27 — Signal retry y memoria de distribución Sender Key

La revisión del test `signal_retry.rs` encontró imports de tres funciones inexistentes en la revisión fijada de Baileys-Rust. Se reemplazaron por helpers Matter tipados y se amplió el overlay verificable del SDK (sin cambiar el pin upstream): la memoria de entrega usa un registro separado `sender-key-memory-v2` con generación y conjunto de destinatarios; solo se marca un dispositivo cuando aparece en `result.nodes` de cifrado exitoso; la generación se identifica con sender + ID + signing key del SKDM, no con iteration; la persistencia se difiere hasta que `send_node` retorna correctamente. Los reintentos conservan el atributo edit únicamente para ProtocolMessage::MessageEdit con payload visible/no vacío.

Se añadieron regresiones en el overlay del SDK y en el proveedor Matter para rotación de clave, iteración variable, distribución parcial, destinatarios fallidos y ediciones vacías/invisibles. La memoria legacy `sender-key-memory` no se elimina ni se sobrescribe; la ruta corregida usa una clave versionada nueva. El overlay todavía requiere validación de aplicación, compilación, tests completos y CI en esta rama. No iniciar WhatsApp, no desplegar ni promover. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]; SDK upstream LuferOS/Baileys-Rust permanece fijado en b536b0a64073018a2c0c633f5ddb7c585157ee4b.

## 2026-12-17 — LinkPreview activo por defecto en respuestas seguras

La configuración ahora está habilitada cuando MATTER_WA_LINK_PREVIEW no está definida; el valor explícito 0/off/false/disabled conserva un interruptor de desactivación. Se aplica a respuestas textuales de menú clásico y resumen de menús, ayuda contextual, ruta normal de comandos y reportes de mantenimiento; las familias públicas desconocidas reciben título genérico sólo si su identificador cumple el formato acotado. Se excluyen explícitamente Eval, Exec, Vault, Capture, Codex, pruebas, Ping, difusión, configuración, moderación, enlaces y descargas. Se mantienen sólo grupos, longitud acotada, texto sin enlaces previos y opciones compatibles; chats privados y contenido sensible continúan en texto normal. La tarjeta sigue usando un enlace público de App-Matter y JPEG local. Update conserva el envío/edición existente y su ACK, sin nuevos mensajes de progreso ni reintentos. Se agregan pruebas de configuración por defecto, interruptor, familias seguras y exclusiones. El commit de esta revisión dispara CI; no activar Release ni desplegar hasta CI aprobado y prueba real de visualización en WhatsApp. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Variantes compactas de Matterbot

El catálogo público de 32 miniaturas está en App-Matter alpha 6b45b23a. Diez variantes Global de 48 × 32 se asignan por familia y estado explícito de mantenimiento. El menú conserva 96 × 48. MATTER_WA_LINK_PREVIEW=1 activa las previsualizaciones experimentales en grupos, incluidas las ediciones existentes de Update; no cambia su política de ACK. Sin HTML, adjuntos ni descargas remotas. Por defecto desactivado hasta validación real. Pruebas de selección y tamaño añadidas; CI nuevo y WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Matterbot Global: LinkPreview experimental

Con MATTER_WA_LINK_PREVIEW=1 se añade una previsualización nativa compacta (JPEG local 96 × 48) del enlace público de App-Matter a respuestas textuales autorizadas de menú, ayuda, status y reportes de mantenimiento Update/Restart/Reload en grupos. Por defecto desactivado; sin HTML, descarga remota, adjuntos, cambio de sesión ni modificación del progreso/ACK de Update. Texto alternativo intacto cuando no procede. Pruebas unitarias añadidas; CI y render real pendientes. No desplegar hasta validar. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Separar ACK real, tarjeta Rich y render HTML

El propietario informa que HTML sigue invisible después de 6204d9a; CI Rust 49326651782 aprobado, Release no disparó por filtro de rutas. SDK upstream main sigue b536b0a, 0.2.0. Se mantiene el formato original del SDK, la identidad autenticada y la sesión recuperada. Se añade control explícito =/>test html rich sin HTML (Markdown y texto de respaldo internos) con la misma envoltura y autorización de las pruebas HTML existentes. Los tres controles notifican una sola vez el MessageAck correlacionado por chat, ID y from_me, sin afirmar render; BadAck conserva código acotado; no se envía éxito a menús normales. El aviso usa send_text (vacío y edición). No se altera cifrado, permisos, roles, credenciales ni se añade identidad externa. Regresiones de control y ACK; ampliar trigger Release a código del proveedor/controlador y overlay de entrega. CI pendiente. No desplegar hasta verificaciones; distinguir recepción del aviso, ACK, respaldo textual dentro de la tarjeta y HTML realmente renderizado. Si Rich tampoco se ve con ACK, investigar compatibilidad del cliente/envoltura; no cambiar Signal ni afirmar solución. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Verificación real de texto y controles HTML según SDK 0.2.0

El propietario confirma que los mensajes antes afectados por «Esperando mensaje» ya son visibles después de las correcciones de alpha 5d032c51; CI Rust 49312605018 y Release 49312605024 aprobados. HTML sigue sin renderizar. GitHub upstream main de LuferOS/Baileys-Rust confirma HEAD b536b0a64073018a2c0c633f5ddb7c585157ee4b, 2026-12-08, versión 0.2.0; coincide con el pin de Matter. Revisadas README §10.6/§12.1–12.6 y examples/bot.rs (.aihtml, .ainative), ai_rich.rs y generación/envío. Las pruebas Matter anteriores usaban CSS MSEL y los menús/Eval alteraban unified_response al perfil Rich compatible; se aíslan controles mínimos =/>test html y =/>test html native basados en ejemplo upstream, sin CSS propio salvo padding nativo, conservando JID autenticado (no identidad AI externa), cita y fallback automático. Menú web conserva diseño MSEL y usa HTML inline sin URL vacía ni reescritura; Eval HTML, nativo, AIRich y hoja embebida usan salida SDK completa con wrapper, tipo, respuesta, secretos frescos y submensajes de respaldo. Se conserva perfil Rich compatible como fixture de investigación, no ruta por defecto. Sin stanza bot ni atribución externa; sin cambios en cifrado, sesiones, reglas, roles, permisos ni live_progress. Tarjetas Rich continúan como payload nativo experimental del SDK, no se convierte la ruta textual vacío→edición a envío directo ni se afirma que un cliente admita edición de Rich. Prueba offline de generación completa y metadata, CI nuevo pendiente. Prueba real: primero controles mínimos, luego =/>menu web; distinguir texto fallback, tarjeta y render HTML; ACK no prueba render. No desplegar antes de CI ni abrir socket adicional. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]; SDK original LuferOS, Apache-2.0.

## 2026-12-12 — Unificar pruebas SDK y Release

CI d28d8262: Release y snapshot 49040785397 aprobados; 3/4 jobs principales aprobados, proveedor 150846422181 falló en rotating_peer_identity_keeps_new_session_open porque --check-only compilaba upstream sin overlay. Se corrige selector para construir y probar exactamente el SDK parcheado con --features code-enrollment, también help del CI; mock exige configuración del overlay y se amplían triggers Release. No se elimina ni suaviza la regresión. No se despliega. Nuevo CI pendiente. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-12 — Recuperación Signal en retry del SDK 0.2.0

En equipo de pruebas el propietario observa repetidos `[retry] resend failed: signal error: protocol error: no open session`. Auditoría del SDK b536b0a: inject_e2e_session_locked guardaba la sesión nueva antes de save_identity, que elimina la sesión al rotar la identidad; handle_retry_job ignoraba errores de inyección y no comprobaba la sesión después de obtener prekeys. Se añade overlay Matter verificable y atribuido sobre los blobs upstream de libsignal.rs y messages_recv.rs: validar estado nuevo, guardar identidad y descartar sesión anterior si cambió, persistir sesión nueva; reintento obtiene prekeys del servidor para el mismo dispositivo si la inyección falla, cambia registro o falta sesión, y comprueba disponibilidad antes de cifrar. No se modifica la selección autorizada de destinatarios ni el límite de reintentos del SDK, no se borran credenciales ni se fuerza pairing. Upgrade de checkout SDK previo acepta exclusivamente el overlay de socket ya verificado y los nuevos archivos originales o parchados exactos. Regresión offline con identidades distintas, cifrado y descifrado tras rotación. CI y Release pendientes, no desplegar hasta pasar. No garantiza recuperar mensajes anteriores fuera de la caché ni render HTML. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]; código SDK original LuferOS, Apache-2.0.

## 2026-12-12 — Migración SDK Baileys-Rust 0.2.0

Se fija upstream b536b0a64073018a2c0c633f5ddb7c585157ee4b (snapshot 2026-12-08), en dependencia, bootstrap, hash del socket y metadata Rich. Las 12 sustituciones exactas del overlay code-only coinciden en el nuevo socket; sin QR ni nueva vinculación. El SDK incorpora respuesta a recibos retry, cifrado por dispositivo, cache de grupos, correcciones PN/LID/Signal y mejoras Rich. Se conserva el procesador Matter acotado y el manejo de ACK firmado; process_node del SDK recibe también los receipts. Por seguridad ante señales del supervisor se conserva persistencia síncrona de claves (write-behind pendiente de validar cierre controlado); flush explícito en cierre normal. HTML inline/native usan builders oficiales con submensajes de respaldo y las dos pruebas directas usan send_ai_rich; menús mantienen el perfil de presentación Matter con fallback interno. No se activa identidad reenviada externa. Prueba offline de fallback Rich añadida. CI, build release y prueba real de descifrado/render Android/Business pendientes; no afirmar que el cliente ejecuta HTML ni que se recuperarán mensajes antiguos. README revisados: 2/2. No desplegar automáticamente. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-12 — Revocar rangos globales de participantes expulsados

El propietario informa que `=/>set role user` al citar a un usuario expulsado falla por exigir presencia en la lista actual. Se admite exclusivamente la revocación a `user` mediante cita válida del mismo grupo y JID canónico exacto, sin replay, cuando no aparece en el roster o la consulta no está disponible; se rechaza metadata de otro grupo y coincidencia ambigua. Si el miembro sigue presente, se conserva la normalización por roster. Consultas y elevaciones mantienen sus restricciones. HMAC, anti-replay, autorización de Owner global y protección de owners en Vault permanecen intactos; no se infiere asociación PN/LID cuando falta evidencia. Vault alpha 0f5e6d6 ya permite esta escritura global autorizada sin presencia en grupo, no requiere cambios. Regresión de cita, identidad, grupo, rango y ausencia de cita añadida. CI y prueba real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-12 — Capture: código, Rich y menús útiles sin techo de registros

Por instrucción del propietario se archiva código reconocido (automático y manual), estructura técnica Rich y menús con señales de funciones útiles para Matter; conversaciones, medios comunes y perfiles genéricos no califican. La selección inicial de menús es una lista fija de capacidades no triviales; no descarga catálogos, ejecuta código ni almacena valores arbitrarios Rich. Las fuentes conservan filtro de credenciales, tamaño seguro por archivo y ámbito de chat; consultas de fuente mantienen autorización existente. Se elimina el techo de 128 registros y páginas, se deduplica por código y ámbito o evidencia técnica, y se depuran únicamente registros CAP válidos obsoletos al iniciar en modo normal y al consultar/guardar; se preserva código, Rich y menús útiles. Se añaden regresiones de 140 fuentes, depuración selectiva, deduplicación y menús básicos. La capacidad física de disco y el coste de lectura siguen siendo límites operativos. CI y prueba real pendientes; no desplegar. Status durante apagado físico requiere un host de control independiente y autorización/configuración de alta disponibilidad aún no disponibles. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-12 — Capture: capacidad completa sin spam

Se elimina la reacción automática repetitiva al alcanzar 128 registros: duplicados y capacidad agotada son no-op silenciosos; Status Capture muestra explícitamente el límite y la captura automática pausada hasta liberar espacio. Captura manual conserva su aviso de capacidad; no se elimina ni sobrescribe ningún registro. Prueba unitaria de capacidad, duplicado y reacción añadida. README revisados: 2/2. CI y prueba real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-12 — Capture automático: eliminar reacciones a conversación y duplicados

El propietario reporta círculo rosa en cualquier mensaje. Causa en código: la memoria de 15 minutos del remitente que publica un menú admitía posteriormente cualquier texto o medio; los perfiles duplicados devolvían Notice morado tras una reacción azul. La memoria solo atribuye perfiles técnicos que ya califican de forma independiente; el fallback exige evidencia bot en el evento actual y payload interactivo estructurado. Texto/medios normales no califican por remitente conocido. Se guarda/deduplica antes de reaccionar; Notice automático es silencioso incluso para menús repetidos. Se conservan captura manual, reacciones de consultas explícitas, registros previos, seguridad y permisos. Regresiones de conversación, medios y silencio de duplicados añadidas. README revisados: 2/2. CI y comprobación real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-12 — Status permanente durante STOP

Por instrucción expresa del propietario, STOP y STOP FULL detienen los comandos normales, conservan una sola conexión Baileys de diagnóstico y mantienen la autorización de Owner principal. START limpia el marcador privado persistente de STOP; SUSPEND/HIBERNATE conservan sus modos. Solo Status/Estado originales sin argumentos de hasta 120 segundos pueden entrar desde la recepción offline normal, con timestamp original, HMAC, autorización y replay del controlador; no se admite ningún otro comando histórico ni Capture automático en esa ruta. Si falla IPC, un Status vivo firmado devuelve únicamente el estado local y señala los datos no verificados; no hay fallback histórico sin replay. Prueba del marcador añadida. No se garantiza respuesta si el proceso, WhatsApp o el servidor físico están apagados; un control externo y recuperación de alta disponibilidad siguen pendientes. CI y prueba real en equipo de pruebas pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-10 — Verificación Release de Update sin servidor

CI principal 48671450064 de 5c39699: cuatro trabajos aprobados, incluido SDK fijado y pruebas de mantenimiento; interoperabilidad Base–Vault con claves efímeras y systemd también aprobada. Se añade CI público puntual para ejecutar la ruta real --build-only de Baileys sobre el SHA exacto de alpha y comprobar snapshot, hashes, bibliotecas Eval, protocolo de salida y rechazo de alteración de la revisión, sin arrancar WhatsApp ni utilizar Vault o sesiones reales. Se activa sólo al modificar el workflow de diagnóstico; no sustituye los CI existentes ni modifica runtime o despliegue. Resultado Release pendiente; el servidor no está disponible. No autorizar Update hasta comprobar la revisión, preflight y activación real. README revisados: 2/2 (secciones pertinentes). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Diagnóstico separado Embedded Screen

El propietario aporta registro equipo de pruebas con SHA activo b346aa717f16f2d2139ba2899039044eed64bfbc y múltiples PARTICIPANT_RECEIPT bajo HTML_NATIVE. No prueba render ni distingue hoja de HTML nativo porque ambas acciones comparten etiqueta. Se separa HTML_SHEET para Eval Rust y JS, se informa formato en respuesta y SDK_RETURNED en consola al correlacionar envío propio. Se añade regresión de rechazo correlacionado; sin cambiar payload, identidad, permisos, sandbox, sesiones ni transporte. La causa visual permanece sin confirmar; CI y prueba real de esta revisión pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-06 — Exec: suites y nombres de pruebas, entrega de progreso

El propietario confirmó que cargo test completó en 168.46 s pero se mostraron solo pruebas numeradas y se descartaron centenares de eventos. Se reconocen títulos Cargo de suites unitarias, integración y doc-tests, nombres Rust y de doctests, estados ok/FAILED/ignored y recuentos de cada suite (aprobadas, fallidas, ignoradas, medidas, filtradas). Solo se envían metadatos de formato acotado, sin rutas absolutas, motivos privados ni salida arbitraria; nombres excepcionalmente largos se acortan. Se acumulan recuentos de suites finalizadas independientemente del canal de progreso. Cargo test usa --no-fail-fast sin permitir argumentos externos. El canal Exec admite hasta 4096 eventos, páginas de 16 líneas hasta 256, y se vacía gradualmente a un tick propio de un segundo antes de publicar el resumen final en otra página; los errores de entrega y el exceso se contabilizan, sin bloquear la recepción durante un vaciado completo. Se conserva la duración del trabajo y el registro privado acotado. El planificador de progreso compartido mantiene el límite de Eval de 20 páginas y 10 líneas; no modifica autorización, sandbox, límites del proceso Cargo ni sesiones. Regresiones del parser añadidas; compilación, CI y prueba real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-06 — Exec: separar compilador C de Claude Code

El propietario aclara que usa cc para Claude Code en equipo de pruebas. Exec no consulta cc ni aliases, ni modifica el comando del usuario: selecciona /usr/bin/gcc y, si no está disponible o verificado, /usr/bin/clang; acepta únicamente destinos canónicos de GCC/Clang del sistema (incluido LLVM bajo /usr/lib ya montado en solo lectura), archivos regulares ejecutables root-owned sin escritura de grupo/otros. Se mantiene ar validado, la prueba de enlace dentro del sandbox, autorización Vault, cache y límites. No instala software ni altera Eval, PATH del host, Claude Code u otros procesos. Regresiones de nombres y fallback añadidas; compilación y ejecución en equipo de pruebas pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-06 — Exec: enlazador Debian y diagnóstico tipado

El propietario confirmó autorización, cache vendor y fetch en equipo de pruebas, pero cargo test falla con linker cc not found. Se resuelve cc y ar a ejecutables reales bajo /usr/bin, sin montar /etc/alternatives ni heredar PATH; se añaden CC, AR y RUSTFLAGS con enlazador explícito y /usr/libexec de solo lectura. Se prueba un enlace C fijo dentro del sandbox antes de las operaciones de compilación. Se distinguen etapas snapshot, toolchain, permisos/cache, lock, archivo Git y enlazador; se clasifican errores Cargo mediante categorías acotadas, incluido código Rust y salida numérica, sin emitir logs brutos, rutas ni secretos. Se conserva el registro privado, el cache por Cargo.lock, los límites, la red exclusiva de fetch, la lista de operaciones y la autorización Vault. No se cambian permisos del host, otros procesos, sesiones ni sandbox de Eval. Regresiones Python añadidas; CI, compilación y prueba en equipo de pruebas pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-06 — Motor Eval configurable

`=/>set eval [rust|js]` (alias `javascript`) consulta o persiste `eval-engine-v1` por socket en Vault-Matter; Rust es el valor de fábrica. Requiere Owner global autenticado incluso en el socket propio y protege contra replay. Eval mantiene la autoridad previa de owners globales y co-owners del ámbito, y el controlador entrega el motor predeterminado mediante un token V2 exacto que no pasa por el renderer. La selección explícita prevalece, también en citas; no se altera el sandbox, Exec ni las sesiones. Pruebas unitarias y regresión sin Vault añadidas; compilación, CI y prueba real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Motor de Eval visible en cada informe

El propietario informa error de Node.js ausente en /usr/bin/node. La selección confiable Rust o JavaScript se conserva desde el comando autenticado (incluidas citas resueltas) hasta el aviso inicial, progreso, resultado, error, denegación y bloqueo por otra operación. Se elimina duplicación de la ayuda y se mantiene Exec sin etiqueta de motor. El informe de engines enumera motores en lugar de afirmar ejecución. Se añade regresión de etiquetas. Node.js debe ser instalado explícitamente por el administrador del host; no se instala ni se amplía el sandbox automáticamente. CI y activación en equipo de pruebas pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Eval por respuesta a código

Los comandos exactos =/>eval (Rust predeterminado), =/>eval rust y =/>eval js (alias javascript) aceptan texto original citado en el mismo chat; el código inline tiene prioridad y sin cita muestran ayuda. La cita exige ID de mensaje, rechaza edición, selecciones, comandos citados, NUL, texto vacío o más de 4000 bytes. Se admite envoltura de triple acento grave, sin inferir motor. El código resuelto se firma con la identidad del remitente del comando antes de IPC y solo se ejecuta tras autorización Vault y anti-replay; el autor de la cita no concede permisos. Se conserva aislamiento y sesión. Regresiones añadidas para los tres motores/alias, citas ajenas, límites y prioridad inline. CI de 6037e7a: pruebas y formato del núcleo y proveedor offline aprobados; gate documental falló por DEVELOPMENT_STATUS.md, incluido en esta revisión. CI y prueba real de la nueva revisión pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Formato de autorización IPC

CI job 143636798568 detectó únicamente el salto de línea del guard owner_check en src/vault_ipc.rs. Se aplica el diff exacto de rustfmt; no se cambia la lógica de autorización, Eval ni Exec. El adaptador local JavaScript fue probado con Node 22 para aritmética, await, el fragmento AIRich y rechazo de otro destino, sin afirmar aislamiento o entrega reales. CI y prueba en equipo de pruebas pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Eval JavaScript secundario y compatibilidad AIRich

Rust permanece predeterminado; `=/>eval rust`, `=/>eval js` / `javascript` y `=/>eval engines` seleccionan motor o ayuda. Node.js del sistema (/usr/bin/node) se ejecuta en Bubblewrap obligatorio, sin red, HOME real, Vault, auth ni checkout; límites de CPU, memoria por proceso, tiempo y salida. Se incluye un adaptador local para el import exacto `baileys/lib/Builders/ai-rich.js`: solo título, pie, una sección HTML FOA con trusted_sources vacío y envío al chat actual citado mediante referencias opacas. No instala Baileys JS, no entrega el socket real ni abre otra sesión. El worker prepara una acción; Rust valida estructura exacta y usa add_raw_section del SDK fijado, con ACK/render sin verificar. No es una reproducción del transporte JS upstream. Pruebas de selector y frontera añadidas; CI y host pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Reparar autorización IPC del Owner principal

Eval confirmado en equipo de pruebas; Exec denegado antes de Cargo incluso tras actualizar Vault a 78502a0 (15 pruebas locales aprobadas). Se admite únicamente el registro exacto primary-owner-check-v1 en el cliente IPC, que antes lo rechazaba localmente. Se conserva la comprobación autenticada de slot 1, sin cache, sin permisos nuevos ni cambios de roles, sesión o aislamiento. Regresión verifica llegada a transporte ausente y rechazo de registros desconocidos. CI y activación real pendientes. README revisados. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Reparar sintaxis de Update (salida 2)

El propietario informa fallo preflight en 0.46 s, activo 022848f, sin diagnóstico estructurado. El helper de esa revisión y bf044d5 contiene una expresión regular truncada y una duplicación completa de stage/supervisor dentro de la comilla de grep. Se reconstruye el bloque único, se usa grep -Ex para validar líneas completas de diagnóstico y se conserva stage_failure con detalle tipado, sin divulgar logs privados. Se añade bash -n explícito al inicio de la prueba y regresión del protocolo con código 101, SHA y error Rust, rechazando sufijos privados. El helper local roto impide descargar su propia reparación por WhatsApp: se requiere una sola descarga Git fast-forward manual sin detener el bot, luego =/>update. Se conservan Tokio automático, sesión, Vault, pruebas, ACK y rollback. CI y host pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Tokio automático sin límite fijo de workers

Por solicitud del propietario, el proveedor Baileys selecciona en cada arranque todas las CPU lógicas disponibles para el proceso según `std::thread::available_parallelism()`, sin techo fijo de cuatro ni ajuste por advertencias de rendimiento. Si el sistema no permite determinar la capacidad, usa un worker y lo informa; una variable antigua `MATTER_BAILEYS_TOKIO_WORKERS` ya no impone un valor fijo y su presencia se informa sin mostrar su contenido. La consola distingue modo AUTO y conserva el diagnóstico del número efectivo. Se añaden pruebas de selección hasta 256 CPU simuladas y construcción real de runtimes de 1, 2, 4 y 8 workers. No se cambia el pool bloqueante, prioridades, afinidad, Tokio de otros procesos, sesiones, Vault ni barreras de actualización. Más workers no garantizan menor latencia; medir p50/p95 con la misma carga, especialmente en el host compartido. CI y activación real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Reparar snapshot Eval incompleto

El propietario confirma que el nuevo diagnóstico aparece pero el bundle de la versión activa no existe. Un supervisor anterior puede haber creado un snapshot sin Eval; la validación legacy no debe impedir repararlo al preparar el SHA actual. Se reconstruye solo el bundle ausente desde el target verificado del mismo SHA, con comparación de ambos ejecutables, publicación sin sobreescritura y verificación de sumas. Se conservan binarios anteriores, sesión, permisos y aislamiento. Si no coinciden los binarios se rechaza la reparación. Añade prueba de snapshot legacy y actualización de continuidad. CI y host pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Eval: bibliotecas por revisión activa

El reporte real muestra autorización IPC correcta y biblioteca Eval ausente. Se separan los artefactos Rust del target mutable de Cargo mediante un bundle privado por snapshot, con manifiestos, dependencias de enlace y SHA256; el proveedor resuelve el bundle junto a su ejecutable recuperado. Se conserva el formato de sumas del snapshot anterior y rollback legacy. El build falla cerrado si faltan artefactos. Se añade regresión de independencia y corrupción de bibliotecas. No se cambia Vault, permisos, aislamiento ni pairing. La copia puede consumir espacio adicional si el sistema de archivos no permite reflink; CI, capacidad de disco y ejecución real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Corrección de compilación Eval Rust

La actualización del propietario rechazó 6bcef5b con código 101 y conservó 93eff1f. La revisión detecta que el selector NativeFlow aún usa json! en el módulo Eval, pero la importación quedó limitada a tests al retirar JavaScript. Se restaura serde_json::json en el módulo y se elimina la importación redundante de tests. No se cambia autorización, aislamiento, sesión ni recuperación. El registro privado del host no está disponible aquí; CI y reintento real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Eval Rust nativo

Por instrucción del propietario se sustituye Node.js/JavaScript por Rust. Eval compila expresiones y bloques Rust, admite await y enlaza las bibliotecas de Base, proveedor, SDK, prost, tokio y serde_json producidas por Cargo en la misma revisión (Base se construye también como lib sin LTO para enlace independiente). Los manifiestos se generan en el build verificado; se rechaza un SHA activo distinto y una actualización pendiente. Compilación y ejecución con bubblewrap, namespaces y límites, sin red ni acceso a Vault/auth/checkout; no hay fallback sin aislamiento. Las acciones api::html/native/selector invocan el SDK real en el chat autenticado, sin exponer el socket. Errores de compilación y ejecución acotados. Requiere rustc, linker C, bubblewrap, util-linux y coreutils en el host. No implica confirmación de render. CI y prueba real pendientes; rollback a otra revisión puede requerir recompilar sus bibliotecas. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Eval: ACK interno sin decoración

La autorización específica de Eval emitida por el bridge tras verificar Vault y reclamar el replay se preserva byte por byte en IPC, antes del renderer. El proveedor exige el marcador exacto; la decoración Matter lo convertía en texto y bloqueaba la ejecución. No se modifica la autoridad global, el aislamiento, la sesión ni la política de chat. Se añade regresión IPC de denegación sin Vault. CI y ejecución en WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — LuferOS Rich HTML b91d902

Se fija el SDK b91d902fddd1eb8856dadc2d64911d700bab4dab, con send_ai_rich y el encapsulado bot_forwarded_message; las tres rutas HTML usan el sender upstream con identidad propia autenticada, opciones de cita y metadatos generados por el SDK, sin nodo bot que causa 479. Se adapta el overlay code-only al nuevo socket (12 sustituciones comprobadas por coincidencia exacta y ausencia de ruta QR). Se preserva el handshake Matter y se deshabilita el companion-finish automático duplicado del SDK; el overlay anterior queda en caché separado. No se cambia sesión, no se solicita vinculación, ni se afirma visualización. Se ajustan pruebas Protobuf. Compilación, regresión de autenticación y render real en privado/grupo pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Update completo desde el primer mensaje

El propietario rechaza el aviso abreviado. Se envía la plantilla original completa (incluye cambios, verificación, duración y bloque de activación según política) con valores pendientes, antes de Git o compilación. Se edita el mismo mensaje con el diagnóstico completo, y sólo un ACK del envío de edición correlacionado permite activar el candidato; tras reconectar se mantiene el acuse corto. No se afirma que se esté reiniciando ni que una prueba pasó antes de verificarlo. Si falla la edición, no se activa. Pruebas de plantilla añadidas; compilación y ACK real de edición pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — UI: recepción de opciones como texto durante la prueba

La prueba real vuelve a mostrar Opción 1/2 sin ACK. Si el SDK entrega exclusivamente el rótulo como texto, se admite sólo una coincidencia exacta de las cuatro etiquetas de test UI, durante 180 s tras enviar la tarjeta al mismo chat y remitente autenticado. Se firma únicamente el ACK de lectura permitido; se distingue explícitamente texto recibido de pulsación nativa confirmada. Fuera de ese contexto no se interpreta texto como comando. Los callbacks de protocolo mantienen prioridad; sin cambios de diseño, menú, permisos, sesión ni Update. Añade regresiones de aislamiento y caducidad. No se ha observado el protobuf real del teléfono, ni ejecutado CI o prueba en vivo. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Aviso Update inmediato restaurado

El propietario confirma que sólo aparece el informe al terminar la compilación. La rama activa omitía el aviso inicial: se restaura el marco Update con Estado: Actualizando y versión activa, tras autorización y preflight local, antes de reacción de procesamiento y spawn_blocking de Git/pruebas/compilación. Si el SDK no acepta el aviso no se inicia el trabajo. Se conserva el informe unido Update + Restart/Reload antes de activar, su ACK servidor correlacionado y el acuse corto tras reconexión. No se afirma entrega al teléfono desde el retorno SDK; pruebas de formato añadidas, compilación CI y prueba real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Recepción de selectores NativeFlow

La prueba real confirmó A/B y falló en Opción 1/2; los ACK manuales no prueban selección. El selector de formatos usa el mismo single_select. Se admiten variantes de claves de ID y envolturas originales ephemeral/view-once acotadas, sin aceptar comandos libres, ediciones, IDs ambiguos ni ampliar permisos. Diagnóstico de rechazo por categoría sin JSON, JID ni secretos. Regresiones para ACK UI y navegación web/buttons; causa exacta del evento real, compilación CI y nueva prueba en grupo/privado pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Pruebas visuales sin instrucciones manuales automáticas

`=/>test ui`, `=/>test row` y `=/>test row legacy` envían la tarjeta y únicamente el estado de transporte, sin enumerar ACK manuales. Los comandos de cada familia siguen disponibles si se consultan expresamente (`=/>test ack ui`, `row`, `legacy`) o por ayuda contextual solicitada. Se mantiene el diagnóstico real, la admisión y el callback interactivo; Legacy sigue oculto fuera de la consulta explícita. Prueba de regresión añadida; CI y prueba de WhatsApp pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Diagnóstico privado de mantenimiento para Vault-Matter

El staging de Baileys genera `diagnostic-status.json` privado con fase, retorno, SHA y metadatos acotados de errores Rust/tests; nunca exporta el registro bruto, contenido de mensajes ni credenciales. Si se instala el spool privado de Vault (`/var/spool/matter-vault-diagnostics`, 2750, propietario del runtime y grupo matter-vault-backup), publica el resumen 0640 de forma atómica para el servicio aislado de Vault-Matter. Sin spool, mantiene diagnóstico local. El resultado de actualización y rollback no dependen de la subida. Las credenciales y los logs completos requieren archivo cifrado independiente; no se mueve la sesión activa ni se publica material en claro. Instalación del servicio y CI pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Update antes del reinicio: ACK real del servidor

La aceptación de send_message del SDK fijado sólo confirma el relay local; el proveedor espera ahora el nodo ACK de mensaje del socket autenticado, correlacionado por chat e ID saliente, antes de crear la petición de activación y el sidecar anunciado. El loop sigue procesando eventos. Rechazo, timeout de 20 s o desconexión antes del ACK no reinician; el candidato queda preparado y puede reintentarse. El informe mantiene el diseño unido, y el acuse corto tras reconexión se conserva. ACK servidor no prueba render o lectura. El rango de cambios parte del SHA activo cuando está disponible, incluyendo correcciones tras una actualización rechazada. Tests de correlación añadidos; CI y prueba real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — ACK por familia y Legacy explícito

Baileys separa `=/>test ack row audio|mp4|link`, `=/>test ack ui a|b|one|two` y `=/>test ack legacy audio|mp4|link`. Las consultas `=/>test ack row|ui|legacy` muestran sólo su familia. `=/>test legacy` y `=/>test row legacy` son explícitos; no aparecen en la ayuda general. IDs modernos y clásicos separados: las tarjetas row anteriores con IDs ambiguos deben regenerarse. `=/>test html native` es el único nombre de la variante nativa; `=/>test html` conserva el experimental. El proveedor anterior mantiene internamente sus ACK históricos. Sin cambios de autorización, IPC o sesiones. Compilación y prueba real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Acuse breve con plantilla clásica

El segundo aviso de Update tras reconectar usa el marco oficial Restart (o Reload) con sólo estado y resultado de la activación. También se enmarca el fallo previo a activar. Se conserva el primer informe unido antes de reiniciar, la verificación SHA y las reacciones; no se repite el detalle completo. Prueba de formato añadida; compilación y WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Secuencia definitiva de Update: informe antes de reiniciar, acuse breve después

Durante Git/pruebas/compilación se conserva la reacción de procesamiento. Si hay candidato verificado pendiente y restart automático, antes de salir al supervisor se envía el marco original unido Update + Restart con Estado: Reiniciando, cambios, verificación y revisión preparada (no activa todavía). Reload usa su bloque correspondiente. Si el SDK no acepta el informe o falla su persistencia, no se activa. Tras reconexión autenticada se envía sólo una frase corta de éxito, fallo o incertidumbre y la reacción final; éxito de restart exige coincidencia del SHA completo del candidato y que difiera de la versión previa. Se elimina el aviso textual separado de procesamiento y no se repite el informe grande. Manual, sin cambios y errores mantienen su informe único. Compatibilidad: el sidecar nuevo lleva indicador announced_before_restart; el lector nuevo acepta sidecars antiguos; rollback a binario anterior puede emitir el informe antiguo de Restart. Sin cambios de permisos, política o sesión. Pruebas unitarias de formato y acuse añadidas; compilación/WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Aviso inicial Update y resultado de activación comprobado

`=/>update` envía el marco clásico de inicio tras autorización y antes de iniciar Git/pruebas/compilación, además de la reacción de procesamiento. Informa revisión activa y política prevista, sin afirmar que ya reinició. Si el SDK rechaza ese aviso, no inicia el trabajo. Se conserva el informe final Update + Restart/Reload unido tras reconexión autenticada. El sidecar privado incorpora el SHA completo del candidato; el reporte sólo afirma cambios aplicados cuando la revisión activa coincide exactamente. Recarga no activa código nuevo; manual deja cambios preparados; versión ya activa evita reinicio; fallo conserva la versión anterior. Sidecars antiguos se leen sin candidato y no se afirma activación exacta. No modifica permisos ni sesión. Pruebas de aviso y resultado añadidas; compilación y verificación WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Ayuda general y ayuda específica por respuesta
### Precisión de la correlación

La respuesta de set update conserva el modo explícito; el registro de ayuda de Pong queda fuera de la medición Send.

En Baileys, help/h/ayuda sobre el mensaje que contiene el comando conserva la ficha general. Sobre una respuesta emitida por el bot, se correlaciona el ID saliente verificado y el chat con una caché privada en memoria (512 entradas, hasta 24h o reinicio). Se firma sólo una consulta help --quoted al catálogo; tras autorización se muestra el comando y la explicación concreta de variantes documentadas (test, ping, menú, set ping/menu/update, mantenimiento, status, bot, anti, style/lang). Se omiten argumentos libres o sensibles; para otras variantes registradas se devuelve la ficha general y se avisa de que no hay detalle específico. Se rastrean respuestas de texto, botones, HTML, diagnósticos y Pong (nivel efectivo). Mantenimiento final también se correlaciona después de reconectar. No se conservan mensajes completos, secretos, destinos privados ni datos de Codex en disco. Citas antiguas sin correlación mantienen la ruta anterior. Pruebas de alcance, expiración y redacción añadidas; compilación y ejecución real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Ayuda de pruebas completa y ACK manual/interactivo

Se publica la guía completa de test en el catálogo y en la consulta raíz, con variantes HTML, fila legacy Baileys y siete comandos manuales concretos. Help por cita reutiliza la ficha. Las tarjetas de prueba Baileys incluyen instrucciones manuales en el diagnóstico. Los ACK autorizados distinguen respuesta de protocolo reconocida y comando escrito; los textos sueltos Audio/MP4/Enlace no se convierten en comandos. Se admiten alias cerrados de IDs de NativeFlow, nombre ausente y template reply, sin permitir IDs arbitrarios ni campos duplicados. Pruebas de catálogo/cita y callback añadidas; compilación y callbacks reales pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Help por respuesta y compatibilidad de fila de botones

Se recupera el protocolo de whatsapp-rust para help sobre mensaje citado: `=/>help`, `=/>h` y `=/>ayuda` sin argumentos extraen texto de la cita del mismo chat (máx. 1000 bytes), lo codifican en URL-safe base64 y lo firman como consulta `=/>help --quoted`, nunca como ejecución del comando citado. No imprime la cita. `=/>test row` usa tres quick_reply NativeFlow con los mismos IDs y acuses Audio/MP4/Enlace; la variante clásica no mostrada por el usuario se conserva explícitamente como `=/>test row legacy`, normalizada a la autorización existente. Se añade aviso de envío/rechazo/timeout, sin afirmar render ni reenviar automáticamente. Pruebas de protobuf y citas añadidas. Compilación y visualización real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Update y Restart unidos con el marco original Matter

El comando Update conserva la reacción de procesamiento sin mensaje textual intermedio. Con activación automática aplicable, guarda un informe privado correlacionado en update-report.json antes de entregar el código de reinicio al supervisor. Tras reconexión autenticada, usa el render compartido de whatsapp-rust (ReportBlock y conector clásico) para un único mensaje Update + Restart o Reload, con resultado real, cambios/verificación y reacción final. Sin cambios activos, manual o fallo de compilación: sólo Update. Restart directo: sólo Restart. No anuncia éxito antes de reconexión. El sidecar evita alterar el esquema pending.json de versiones anteriores; si hay rollback a un binario anterior a esta revisión, éste puede emitir sólo Restart, conservando compatibilidad. Si no se puede persistir el informe, no reinicia automáticamente. Pruebas de formato añadidas; compilación, CI y servidor pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Migración de ButtonsRow a Baileys

`=/>test row` ya tiene ruta propia después de IPC autorizado: envía ButtonsMessage clásico del WAProto fijado, con Audio, MP4 y Enlace y sus IDs históricos de sólo lectura. Los callbacks se traducen a `=/>test ack audio|mp4|link` y mantienen los controles de identidad, permisos y replay. Grupos y privados admitidos; respeta desactivación explícita de botones, habilitados por defecto. TX ROW y ROW_TEST permiten diagnosticar envío y rechazo correlacionado sin afirmar render. No descarga ni abre enlaces; no sustituye el test clásico por NativeFlow o instrucciones de texto. Prueba protobuf/callback añadida; compilación y render WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Update Matter clásico y restart por defecto (Baileys)

Se restaura el marco oficial Update/Restart/Reload incluso si el estilo del menú es simple, con filas, cambios, verificación, estado y reacciones existentes. Sin política guardada, =/>update usa restart: descarga fast-forward, pruebas/compilación y snapshot verificado, aviso antes de activar y reconexión autenticada con informe final. Si ya está ejecutando la revisión verificada no reinicia innecesariamente. Se conservan políticas explícitas manual/reload; para cambiar una ya guardada usar =/>set update restart. Fallos muestran etapa y código de salida acotados, candidato válido si disponible, versión activa, sesión conservada, duración, verificación fallida y referencia al registro privado update.log; nunca activa un candidato fallido ni transmite el registro bruto. Se conserva el protocolo de éxito --stage-report y --stage de proveedores anteriores. Pruebas de formato, política y protocolo añadidas; compilación/CI/servidor pendientes. No se modifican permisos ni sesiones. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — UI nativa de Baileys habilitada y prueba funcional de transporte

Los flags HTML, autosend, botones, diagnóstico y laboratorio visual quedan habilitados por defecto en el lanzador Baileys, respetando desactivación explícita local. Los flags específicos reflejan HTML/botones canónicos. `=/>test ui` tras IPC autorizado construye una tarjeta NativeFlow con dos quick_reply y un single_select; IDs cerrados se traducen a `=/>test ack a|b|one|two`, sujetos a autorización normal, en grupos y privados. No usa las instrucciones de texto del controlador como sustituto de la tarjeta. El SDK aceptado no prueba render; los BadAck correlacionados de UI y botones generan aviso. Se conserva pairing por código, sesiones, Vault y permisos. Pruebas protobuf añadidas; compilación y visualización real pendientes. `test row` no se convierte en NativeFlow ni se declara soportado en Baileys por este cambio. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Consola de compilación: sólo errores y advertencias

El capturador Cargo de Baileys ahora imprime únicamente warning/error/failure-note de rustc y líneas de diagnóstico de Cargo; en caso de fallo también el código y la ruta del registro. Compiling, Checking, Building, resultados de pruebas, eventos JSON y resumen quedan en el registro privado target/baileys-logs/baileys-build.log; no se descartan ni cambian los gates. El log exclusivo baileys-sdk.log conserva sólo diagnósticos atribuidos a baileys-rs. No afecta la consola del bot en vivo ni la salida del Cargo exterior; para silenciar el progreso exterior usar cargo run -q. Pruebas mock actualizadas; ejecución real pendiente. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Registro exclusivo del SDK para Lufer

Nuevo target/baileys-logs/baileys-sdk.log: sólo eventos compiler-message de Cargo atribuidos al paquete baileys-rs del overlay fijado o a la dependencia git LuferOS/Baileys-Rust; guarda warning/error/failure-note con notas y sugerencias, normaliza rutas locales. No incluye advertencias de matter-baileys-rust, Base-Matter, otras dependencias, salida de pruebas ni stderr sin atribución. El registro general baileys-build.log permanece privado e intacto; no reutilizarlo para compartir. Nuevo archivo append 0600; no recupera avisos históricos. Prueba simulada de separación y retorno de fallo añadida; CI/host pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Diagnósticos de compilación separados (Baileys)

El lanzador Baileys normal, pilot-build y check/build-only ejecutan Cargo con salida JSON mediante scripts/matter-cargo-log.py. Los warnings/errores detallados de rustc (SDK y adaptador), mensajes no rutinarios de Cargo y salida de pruebas se guardan en target/baileys-logs/baileys-build.log (append, directorio 0700, archivo 0600). Compiling/Checking/Building y progreso continúan en la terminal; se imprime resumen y ruta del log, con código de retorno real. No desactiva warnings ni cambia gates. Python3 ya era requisito del overlay. No captura el Cargo exterior que construye base-matter ni logs de WhatsApp en vivo. CI y ejecución real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-01 — Baileys-Rust predeterminado

`cargo run` y `bash scripts/matter-provider.sh` sin argumentos seleccionan Baileys-Rust en modo normal mediante el supervisor de mantenimiento existente: construcción/snapshot verificado, sesión existente, exclusión de instancias y recuperación de la última versión buena del mismo proveedor. No solicita vinculación ni hace fallback al proveedor anterior. `cargo run -- --check-only` y `cargo run -- --build-only` seleccionan Baileys sin conectar; `cargo run -- --provider rust` o `MATTER_WA_PROVIDER=rust` conservan la selección explícita legacy. La opción CLI prevalece sobre la variable. Pruebas offline del selector actualizadas; no se modifica Vault, auth ni lógica HTML. CI y ejecución real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-30 — Pruebas HTML SDK y menú web de Baileys

`=/>test html` usa `MessagesSocket::send_ai_rich_html` (FOAHtmlPrimitiveDemoDONOTUSE); `=/>test html nativo` y alias `native` usan `AiRichBuilder::add_native_html_section` con `send_ai_rich`. `=/>menu web` usa el constructor nativo con texto autorizado escapado y párrafos, incluso cuando el ACK público no trae `menu_mode`. Grupos y privados admitidos sin lista especial en modo normal; el controlador conserva activación y protección contra replay. Pruebas informan aceptación SDK, timeout o rechazo; menú web exitoso no duplica texto clásico. ACK tardíos siguen en consola; render cliente no confirmado. Ambas APIs ya existen en la revisión fijada d8e1d41, por lo que no se cambia aún a bbf0eab ni se altera la vinculación/overlay. Se añaden pruebas offline de distinción y escape; compilación y prueba visual pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-30 — Informes Matter de update, restart y reload en Baileys

Se restaura la plantilla compartida de mantenimiento, con mensaje inmediato y resultado detallado incluso en bloqueo/denegación de mantenimiento reconocido. Update informa SHA anterior/nuevo/activo, commits, archivos, hasta cinco cambios, integridad, compilación, duración y estado; errores indican etapa y registro privado. Restart y reload notifican antes de desconectar y tras Open autenticado, con revisión activa, sesión y resultado de recuperación; si falla el aviso inicial no activan. Se recupera `=/>set update` con manual/restart/reload, preservando política existente y usando reload si no existe; reload reconecta el socket alpha con la misma versión, no activa Rust nuevo. Los datos de Git se obtienen con argumentos fijos, fast-forward y salida acotada de cambios; no se envían secretos ni logs brutos. Se añade prueba de formato original. El supervisor y proveedor de esta revisión requieren verificación de compilación y prueba real; no se declara recepción al teléfono. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-30 — Consola Matter en Baileys-Rust

Se recupera la plantilla original versionada de consola (marco, colores, CMD, USR, ID, rangos WA/Matter, grupo/privado, reloj UTC y numeración de eventos). Traza IPC y TX de texto, edición, botones, HTML y reacciones con tiempos monotónicos; no equipara retorno SDK a renderizado. Metadatos del grupo consultados con plazo de 500 ms y caché acotada; rango global sólo desde respuesta autenticada del controlador. Nombres y argumentos se sanitizan; no se imprimen secretos ni texto arbitrario de comandos. La traza se imprime al finalizar el callback; consultas de metadatos no se incluyen en las mediciones de Ping. Resultados diferidos de mantenimiento y ACK tardíos mantienen sus diagnósticos separados. Se añade prueba offline de sanitización y vista de comando. Compilación y prueba real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-30 — Mantenimiento remoto Baileys con supervisor

`=/>update` autorizado por Vault prepara la rama alpha mediante fetch/merge fast-forward y pruebas/compilación del overlay fijado; no reinicia y conserva los binarios activos en snapshot privado con SHA256. `=/>restart` activa la versión preparada mediante supervisor, con recuperación de binarios anteriores ante fallo de arranque antes de Open; `=/>reload` reconecta el socket alpha con la misma revisión. Reacciones de procesamiento y resultado tras conexión autenticada, no afirmación de entrega al teléfono. No se ejecutan argumentos de chat como shell, no se pasan secretos al compilador ni se vuelven a vincular sesiones. El primer arranque del supervisor nuevo requiere actualización local única; pruebas de snapshot/selector añadidas, ejecución CI/host y compatibilidad de datos ante migraciones pendientes. `set update` avanzado todavía no está portado. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-30 — Reacciones de comandos en Baileys-Rust

Se porta la política de alertas del proveedor anterior y su archivo privado de socket `command-alerts.json`, con emojis del tema Matter y modos reaction/text/off. Reacciones nativas sobre la clave original del comando tras admisión IPC; procesamiento, éxito, advertencia de HTML no verificado o timeout, denegación y error. Ping emite el resultado de alerta después de medir/enviar para no alterar sus tiempos por las reacciones. Duplicados, ignorados, historial y comandos no admitidos por el firmante no generan reacciones. `=/>set alerts` y sus variantes reutilizan autorización del controlador y la preferencia existente; sin permisos adicionales. Las reacciones no confirman recepción en el teléfono ni cambian estado de comandos. Fallos asíncronos posteriores de ACK rich siguen en diagnóstico de consola. Se añaden pruebas offline de clave/participante, clasificación y persistencia. Sin modificación de sesiones, Vault o pairing; compilación y prueba real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-30 — Arranque normal explícito de Baileys-Rust

Por solicitud del propietario se elimina el filtro adicional del piloto en el arranque explícito `bash scripts/matter-provider.sh --provider baileys`. Se aceptan grupos válidos sin lista de prueba y chats privados entrantes; los mensajes del socket propietario conservan su alcance verificado. El adaptador reutiliza firmantes HMAC, anti-replay y autorización del controlador/Vault; no se inventan permisos de admin o identidad. HTML nativo se intenta en chats autorizados, sin afirmar render; `menu classic` entrega texto. El supervisor de mantenimiento remoto Baileys, metadatos admin/reply y acciones de moderación/antis todavía requieren integración, por lo que no se declara paridad total. El selector antiguo sigue disponible; no se cambia el proveedor por defecto ni se vuelve a vincular. Se exige build verificado de la misma revisión, sesión existente y lease único. Pruebas de rutas y selector añadidas; CI y prueba real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Separación de wallpaper, style y theme

Por instrucción del propietario, =/>set wallpaper (alias fondo) controla sólo el fondo de WhatsApp y exige admin de grupo sin bypass. =/>set style conserva el estilo de Matter. Se reservan =/>set theme y =/>set tema para la combinación futura de wallpaper y style; la imagen definitiva todavía no está disponible. Se eliminan ambos alias del parser offline de wallpaper y se añaden regresiones de rechazo. No se activa el comando combinado ni se inventa imagen provisional. No se retrasa la migración de Baileys por este pendiente. CI y envío real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Persistencia híbrida y adaptador de wallpaper

CI 46342230519 de 4981052 aprobado. Por decisión del propietario, SQLite continúa en dominios transaccionales y JSON en configuración, auth Baileys y Vault cifrado; los backends JSON alternativos de replay permanecen inactivos. Se añade un módulo Rust offline de =/>set wallpaper (alias theme, fondo, tema): HEX, presets, reset, wire fixture y comprobación estricta de admin/superadmin mediante metadata de grupo autenticada, sin bypass owner. El SDK fijado carece de ChatThemeSetting y enum 34; no se conecta el módulo al envío ni al dispatcher hasta adaptar el relay, distribuir sender keys, verificar antirreplay y autorización. Fotos/documentos y URLs pendientes con límites y protección SSRF; se excluye view-once. No se afirma entrega/render. No se cambia la sesión ni proveedor activo. CI nuevo pendiente. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Respaldo privado de auth Baileys

CI 46341163422 de a820710 aprobado. Antes de conectar, bajo ambos leases, se copia el almacén JSON existente a offline-backups privado, excluyendo el lock, con límites, permisos 0600/0700, verificación de contenido y manifiesto SHA-256. Si falla no conecta y sólo se retira el snapshot incompleto. Prueba offline de copia y rechazo sin tocar origen. El respaldo conserva la protección local del origen (no añade cifrado en reposo); no se publica ni restaura automáticamente. El piloto no cambia de proveedor activo, no vincula y no activa JSON de Base. Pendientes CI nuevo, paridad y prueba real. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Lanzador explícito para prueba Baileys

CI 46340574157 de 3a8bee4 aprobado. Se añaden --pilot-build, --pilot-check y --pilot-resume-only exclusivamente al selector Baileys. Build local prueba ambas crates, compila controlador y proveedor, registra SHA y sumas de binarios; arranque requiere alpha limpia, mismo SHA, binarios intactos, Vault alpha existente y opt-in explícito. Reutiliza preflight, snapshot SQLite y controlador de alpha; usa sólo auth Baileys registrada separada en ~/.local/share/base-matter/branches/alpha/whatsapp-test/baileys-auth. Si falta creds.json se rechaza antes de conexión, sin creación ni pairing. HTML y botones experimentales activos en piloto; grupo explícito opcional. El supervisor anterior debe estar detenido; el lease compartido se verifica y adquiere en el proveedor. No se cambia el arranque normal ni se presenta como migración completa; falta respaldar auth Baileys bajo lease y verificar en servidor, paridad de administración/antis y JSON activo. CI pendiente. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — NativeFlow Baileys-Rust

CI 46340118079 aprobado para 110edc5. Se incorpora NativeFlow con constructor SDK LuferOS, selector de formatos y hasta tres quick replies reales por tarjeta de menú, con máximo 21 elementos y catálogo de IDs de lectura permitido. Las respuestas NativeFlow, botones y listas se convierten exclusivamente a comandos permitidos y pasan por la admisión autenticada y el HMAC existente. Sin IDs arbitrarios, mutaciones, links o flows externos. Envío experimental bajo MATTER_WA_BAILEYS_BUTTONS_PILOT=1; el SDK no demuestra render ni entrega, no se reintenta envío incierto. Pruebas de Protobuf y respuestas inválidas. Falta CI nuevo y prueba real; no se modifica la sesión ni el selector operativo. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Ping Baileys-Rust, niveles 1–4

CI 46339631772 aprobado para 108d7cd. Se incorpora Ping en el piloto self-chat/grupo seleccionado, con normalización exacta del comando de lectura antes de firmar y niveles de presentación locales que respetan el default autenticado de Vault. Se conserva la plantilla Matter y la métrica monotónica del proveedor anterior; el SDK devuelve la clave propia del mensaje y permite editar el Pong original, sin afirmar ACK de WhatsApp. Anti no medido aparece N/A. No hay edición para ACK duplicado/ignorado/denegado, ni segundo envío si la edición falla. Pruebas offline de nivel y formato; CI nuevo y prueba real pendientes. No se habilita todavía el selector operativo ni se modifican sesiones. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Piloto de lectura en grupo explícito

CI de dca1195 aprobado: 46338369695 y 46338369704. Se amplía el piloto Baileys-Rust sin cambiar el proveedor activo: MATTER_WA_BAILEYS_TEST_GROUP permite exclusivamente un JID de grupo de prueba validado, además del self-chat original; no se habilitan otros chats. Admite lectura de status, menús, ayuda y créditos con lista estricta y firma del remitente autenticado; el controlador conserva toda autorización. HTML queda limitado al self-chat, respuestas de grupo en texto. No se habilitan mutaciones, administración, ping, botones ni mantenimiento todavía; sin emparejamiento ni fallback. Se añaden pruebas offline de destinos y filtrado; falta CI y prueba real de grupo. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Selector de compilación Baileys-Rust

Se corrige la diferencia exacta de rustfmt del replay inbound en CI 46337956737, job 141582571403. El selector `--provider baileys --check-only` ahora verifica y prueba la crate LuferOS Baileys-Rust, y `--build-only` compila su piloto sin conexión. Node.js deja de ser requisito de estas rutas; se conserva su prueba histórica aislada en CI hasta retirar el adaptador antiguo. El arranque operativo sigue bloqueado para Baileys mientras falte paridad, sesión y recuperación verificadas. No se toca ninguna sesión ni se cambia el backend activo. README revisados: 2/2. Nuevo CI pendiente.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Replay inbound JSON e importación local

Se añade backend JSON de replay inbound integrado en InboundReplayStore, con las mismas huellas HMAC, capacidad, poda, protección de concurrencia y rechazo de corrupción. La clave se vincula mediante una etiqueta HMAC separada; el origen SQLite no permite verificar que la clave histórica sea correcta, por lo que debe conservarse la misma clave configurada. La importación offline no sobrescribe destino y compara el contenido releído. El controlador ofrece --import-replay-json bajo su lease para crear replay.json sin activar el backend; el operador debe detener todos los escritores y respaldar el origen. No se reescribe el JSON al rechazar duplicados. Pruebas de reinicio, importación, clave errónea, corrupción y concurrencia. No se cambia el backend de producción hasta integrar el cutover y recuperación sin rollback a replay obsoleto; falta benchmark. CI previo 9b6d406 aprobado en ambos workflows. Nuevo CI pendiente. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Desbloqueo de migración JSON

Se aplican exactamente las diferencias de rustfmt de CI 46336823677, job 141578953211, sobre el backend JSON, su almacenamiento y sus pruebas. Baileys-Rust offline y Windows aprobaron en 123c798; el núcleo se detuvo en formato. No se desactivan gates, no se modifican sesiones ni datos reales, y no se declara completada la migración: proveedor piloto, backends restantes y cutover aún pendientes. README revisados: 2/2. Nuevo CI pendiente.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Persistencia JSON y migración de WhatsApp

Por instrucción del propietario, el destino de persistencia del ecosistema es JSON con separación por dominio y cifrado de datos sensibles, no JSON plano sin garantías. Vault-Matter stable ya usa envoltorios JSON cifrados. Baileys-Rust usa auth_info multifile JSON; no hay conversión segura de SQLite de whatsapp-rust demostrada. Se incorpora una base transaccional de archivos JSON privados y un backend JSON alternativo de replay de afirmaciones con importación explícita de SQLite en lectura solamente. No se cambia el backend activo ni se eliminan bases; no hay migración de datos reales ni paridad completa. Requiere parada de escritores, respaldo, validación de equivalencia, pruebas de concurrencia/reinicio/corrupción y cutover por dominio. Para activación, replay inbound, legal, usuarios, bots, sesiones, antis y auditoría se mantendrán invariantes y transacciones; medir rendimiento con carga representativa y evaluar un motor transaccional si JSON no cumple. No confundir exportación JSON con sustitución del backend. README revisados: 2/2. CI pendiente.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Baileys-Rust: ejecutable piloto de reanudación

Se incorpora un binario experimental --check/--resume-only con validación de un almacén Baileys ya registrado, identidad PN/LID, directorio privado, lease compartido con el proveedor anterior y lease propio, controlador loopback disponible antes de conexión, y envío mediante MessagesSocket. Sólo admite comandos explícitos de lectura de menú/status/help/credits del dueño en self-chat; HTML exige MATTER_WA_BAILEYS_HTML_PILOT=1, sin suplantación ni confirmación falsa de render. No solicita pairing ni crea credenciales. El piloto exige opt-in MATTER_WA_BAILEYS_PILOT=1, permanece fuera del selector operativo y termina ante cierre/error; no es sustitución de producción. Faltan el resto de comandos, botones, eventos de anti, grupos, mantenimiento, ping, seguridad/recuperación de almacén, paridad y prueba de dispositivo. Se mantiene runtime actual hasta verificar el reemplazo. README revisados: 2/2. CI pendiente.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Baileys-Rust: contrato IPC compartido y verificación

Se extrae el contrato Rust independiente del SDK a providers/common/control.rs sin alterar su implementación; ambos proveedores usan la misma firma HMAC, admisión, controles, antirreplay del receptor, metadatos de estilo/ping y contrato de lease. Se añade adaptación estricta de eventos WaMessage a tramas firmadas y transporte local acotado en la nueva crate. Se añade CI offline con protoc, check y test de Baileys-Rust. El código nuevo no inicia sesión ni se activa aún: faltan integración del socket, almacén de credenciales verificado, recepción de eventos, envío, paridad de operaciones y prueba real. El destino único sigue siendo LuferOS/Baileys-Rust; whatsapp-rust se conserva transitoriamente como runtime funcional, no como proveedor final. No se modifica Vault, sesión ni permisos. Se corrige además la falta de AGENTS y DEVELOPMENT_STATUS en el commit anterior. README revisados: 2/2. CI y prueba real pendientes.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

# Matter — proveedor Baileys-Rust

Etapa inicial offline: esta crate no conecta ni sustituye aún el ejecutable operativo. Dependencia LuferOS/Baileys-Rust fijada al commit d8e1d41d1b2bb2301385aaa28e196c0fb6855367 (Apache-2.0).

Prueba local: `cargo test --manifest-path providers/baileys-rust/Cargo.toml`. Requiere Rust, Git y protoc. Prueba el constructor nativo HTML con contenido estático escapado y la serialización Protobuf; no prueba envío ni renderizado. No usar credenciales reales.

El objetivo es retirar completamente whatsapp-rust después de paridad y activación segura. Ver docs/WHATSAPP_PROVIDER_SELECTION.md.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## Piloto aislado (no producción)

`cargo run --manifest-path providers/baileys-rust/Cargo.toml -- --help` no abre conexión. `--check` exige variables del contrato IPC y MATTER_WA_BAILEYS_AUTH_DIR, una carpeta privada con credenciales Baileys registradas y ya verificadas localmente. No convierte SQLite ni crea credenciales. `--resume-only` exige opt-in adicional MATTER_WA_BAILEYS_PILOT=1 y que el proveedor anterior esté detenido; se adquiere su mismo lease y otro propio. Debe ejecutarse con umask 077 y un controlador local activo. Sólo se aceptan lecturas del dueño en self-chat. No iniciar en producción ni usar como actualización automática. HTML exige opt-in adicional MATTER_WA_BAILEYS_HTML_PILOT=1 y la confirmación visual independiente del envío. No se habilita pairing. No se toca Vault.


## 2026-11-30 — Baileys pilot: consultas de estado

Se amplía la lista estricta del piloto con `=/>anti`, `=/>anti --chat`, `=/>bot` y `=/>vault status` / `=/>vault` (Vault únicamente en self-chat). La autorización y firma permanecen en el controlador compartido. No se habilitan mutaciones ni mantenimiento; CI y prueba real pendientes. README raíz y del proveedor anterior revisados; el proveedor activo no cambia.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

 
## 2026-11-30 — Identidad de persona, código y preparación de mantenimiento Baileys

El propietario exige identidad permanente por persona, múltiples sesiones independientes, vinculación exclusiva por código de ocho caracteres y compatibilidad de =/>update y =/>restart con Baileys. Se reutilizan UserRegistry (usr_ID) y SessionRegistry (SQLite): el alta confiable genera ses_ID aleatorio y registra auditoría transaccional; el namespace relativo persons/usr_ID/sessions/ses_ID/baileys-auth exige propiedad, plataforma WhatsApp e IDs opacos, sin usar PN/LID. Añade regresiones de aislamiento, persistencia y rutas inválidas; el host aún debe autenticar al usuario real y aplicar permisos/leases. El contrato PairingCodeService ahora acepta exactamente ocho caracteres; no añade conexión ni QR. El guard del supervisor detecta también el proceso Baileys antes de reanudar el legado. Update/restart de Baileys aún requieren integración de mantenimiento, supervisor y recuperación propios; no se habilitan de forma insegura. El SDK fijado expone request_pairing_code, pero genera QR internamente y falta verificar el handshake exclusivo por código; no se habilita el enrolamiento hasta resolverlo. No se cambian sesiones reales ni Vault. El propietario verificó compilación local de 846b616; CI de este incremento pendiente.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-11-30 — Barrera de enrolamiento por código Baileys

Se añade CodeEnrollment offline con opt-in local, código de ocho caracteres, transición única solicitud/registro/Open autenticado, caducidad de 120 s, rechazo irreversible ante QR/error/identidad discordante, sin conservar el código. Tres regresiones cubren orden, formato, expiración, rechazo y verificación. El SDK fijado implementa request_pairing_code pero handle_incoming_node no procesa directamente link_code_companion_reg notification y handle_pair_device genera QR internamente; la barrera no habilita el enlace real ni sustituye el handshake criptográfico. Se corrige además el piloto para admitir exclusivamente el Cargo.lock generado del proveedor Baileys, utilizar --locked tras resolverlo y verificar su SHA256 junto a los ejecutables; cualquier otro archivo no rastreado sigue bloqueando. La sesión anterior, Vault y el selector operativo no cambian. README revisados; CI y conexión real pendientes.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-11-30 — Intercambio criptográfico de vinculación por código

Se confirma que main de LuferOS/Baileys-Rust sigue en d8e1d41 y no implementa companion_finish. Se incorpora pairing_wire con primitivas del SDK: descifrado del desafío CTR/PBKDF2, X25519, HKDF, bundle GCM y derivación ADV, aleatoriedad del SO, validación de longitudes y rechazo de claves de bajo orden. Dos regresiones verifican descifrado y acuerdo de secreto desde el primario y rechazo de datos inválidos. Referencia Baileys-next fijada con licencia MIT conservada. No registra ni persiste sesión, no conecta ni expone QR: falta integrar el evento autenticado, suprimir QR en el SDK y verificar Open. CI del nuevo commit pendiente; este entorno carece de Cargo/protoc y DNS GitHub. No se modifica Vault ni sesión real. README revisados.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-11-30 — Overlay local del SDK sin QR

Se incorpora overlay determinista sobre el blob exacto de socket.rs de LuferOS d8e1d41: elimina generación y emisión QR, conserva ACK de pair-device, exige solicitud única de código y autorización de finish antes de pair-success, limpia el código al registro y entrega suscripción antes de frames iniciales. scripts/matter-baileys-sdk.sh prepara checkout separado y configuración Cargo patch; compara la revisión, blob, transformaciones exactas y diff. CI añade check del proveedor con overlay; el flujo de enrolamiento todavía no llama authorize_code_finish ni se activa para usuarios. Se corrige formato exacto src/sessions.rs de CI 46491992027 (Baileys offline y Windows aprobados, núcleo rechazado por rustfmt). No se cambia proveedor activo ni datos. README revisados. CI nuevo pendiente.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-11-30 — Proveedor: enrolamiento local mediante código

Se conecta pairing_wire y pairing_gate al socket con overlay, bajo feature code-enrollment: espera readiness, solicita código sólo en TTY con opt-in, verifica origen y unicidad del desafío, envía companion_finish, exige identidad firmada y Open autenticado (reconexión sólo 515), adquiere leases, persiste un nuevo directorio privado sin sobrescribir y relee credenciales. CI compila la feature contra overlay; prueba del nodo finish sin secreto local. El comando interno --pair-code aún requiere integración de launcher, namespace de persona autenticado y CI; no ejecutar directamente contra entorno arbitrario. No se inicia WhatsApp ni se cambia Vault o sesión anterior. README revisados.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-11-30 — Piloto local de vinculación por persona

Se habilita --pilot-pair-code exclusivamente con opt-in local, TTY, Vault alpha autenticado y build comprobado contra overlay sin QR. El controlador existente verifica el dueño provisionado y su lease; UserRegistry/SessionRegistry guardan identidad local estable y sesión opaca independientes de PN, y el launcher resuelve persons/usr_ID/sessions/ses_ID/baileys-auth con permisos privados y respaldo separado. Repetir bootstrap conserva IDs y rechaza otro dueño; no concede roles ni representa registro global de persona fuera del piloto. No se importa ni sobrescribe auth anterior. --pilot-resume-only usa el namespace verificado; la ruta legacy Baileys sólo conserva compatibilidad de lectura existente. Los comandos siguen siendo piloto read-only, no cutover completo. Se publican pruebas de namespace, código y socket; CI y WhatsApp real aún pendientes. README revisados.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-11-30 — Diagnóstico de rich messages y carencias upstream

El piloto correlaciona hasta 128 claves propias de mensajes HTML y NativeFlow con eventos existentes del SDK: rechazo, status y recibo de participante. Sólo coincidencia exacta de chat/ID/from_me; no registra identificadores, errores crudos ni contenido. No confunde retorno del SDK, ACK/recibo y render; no reintenta envíos inciertos. El SDK fijado d8e1d41 carece de evento directo de ACK exitoso en handle_bad_ack y de handshake companion_finish nativo sin QR (overlay local ya integrado), y su esquema carece de ChatThemeSetting/enum 34. Se solicita a upstream también distinguir errores de lectura de auth de ausencia, persistir antes de publicar caché y propagar fallos de borrado, más pruebas de rich messages reales. No se añade relay de wallpaper ni se activa producción; CI y prueba real pendientes. README revisados.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-11-30 — Desbloqueo de compilación del piloto por persona

CI 46495591640: Baileys-Rust offline y adaptador aprobaron; núcleo rechazado por tres diferencias de rustfmt en baileys_person.rs y Windows por import anyhow exclusivo de Unix. Se aplican las diferencias exactas y se mueve el import al módulo Unix sin deshabilitar Clippy ni modificar permisos, sesión o transporte. Nuevo CI y vinculación real pendientes. README revisados.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-01 — Eval restringido por Vault

Eval solo está autorizado para los owners globales activos de Vault (principal y secundario; este último es el co-owner actualmente representable por la autoridad global). Funciona en chats privados y grupos activos, sin MATTER_EVAL_ENABLED, MATTER_EVAL_DEVELOPER_JIDS ni MATTER_EVAL_GROUP_JID. Los administradores de WhatsApp, propietarios locales sin autoridad global y JID configurados no conceden acceso. La comprobación es fresca, con rechazo si Vault falta o deniega, y protección contra replay. No se ejecuta en piloto read-only. Se mantiene el aislamiento del proceso. La consola muestra el verbo =/>eval y oculta el código. CI y ejecución aislada real pendientes.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-02 — Workers Tokio de Baileys

Se fija el runtime multihilo del proveedor a cuatro workers por defecto, con ajuste local `MATTER_BAILEYS_TOKIO_WORKERS=2|3|4` y diagnóstico del número efectivo al arrancar. No se modifica Tokio del sistema, otros procesos, el pool de tareas bloqueantes ni la medición de ping. Los valores inválidos se rechazan. La selección explícita puede coincidir con el valor automático anterior; la mejora de latencia requiere medir p50/p95 con el mismo nivel y carga en equipo de pruebas. Prueba unitaria de límites y workers efectivos incorporada; CI y validación real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


### Alertas de reconexión (opt-in)

En un grupo o chat privado autorizado, `=/>set alerts reconnect on` inscribe solamente ese chat; `off` lo retira. `=/>set alerts reconnect` consulta el estado. El valor de socket (`=/>set alerts reconnect --socket on|off`) solo afecta destinos explícitamente inscritos mediante `=/>set alerts reconnect inherit`; no descubre ni notifica otros chats. El ámbito global de todo Matter no se admite sin integración Vault. No se altera el modo de las demás alertas.

Tras un Open autenticado del proveedor normal, se intenta una única notificación por destino inscrito (emoji de éxito configurado por la plantilla, mediante el transporte de texto existente). No se envía en pairing ni pilot readonly, ni por eventos Open repetidos de la misma ejecución. El retorno del SDK no confirma visualización. La configuración es local al socket y no se ha validado en WhatsApp real.

#### Reacción de reconexión

Por defecto, hereda el modo de éxito de las alertas: si es reaction, se intenta ☑️ sobre el último texto entrante original observado en cada chat reciente (hasta 32 chats, 24 horas), sin mensaje nuevo. Se conservan exclusivamente claves privadas, no contenido. `=/>set alerts reconnect reaction on|off|inherit` modifica el modo del socket. `=/>set alerts reconnect message on|off` es independiente y conserva los alias anteriores. El mensaje opcional usa el mismo emoji de reconexión. Un evento Open autenticado por ejecución activa los intentos; no se garantiza ACK/visualización. No se recorre el historial ni se notifica a chats sin clave válida. El primer inicio sin claves no genera reacciones.


## 2026-12-02 — Execute por cita con autoridad del remitente

Se añade =/>execute exclusivamente en Baileys normal. Cita texto original del mismo chat; conserva argumentos, vuelve a pasar por la admisión normal del comando efectivo y el controlador/Vault, con identidad, chat, timestamp e ID nuevos del remitente actual. Nunca toma rango del autor citado. Rechaza citas cruzadas, recursión, metadatos internos y comandos dependientes de otra cita/mención, incluido bot on/off/inherit. No vuelve a interpretar la cita de Execute como código de Eval ni como ayuda contextual. No cambia permisos de user, owner global o principal. Se añade ficha de ayuda y pruebas de parsing. No se afirma compilación ni prueba WhatsApp. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-02 — Cierre posterior a menú HTML

El registro del propietario muestra ACK servidor y recibos de participantes antes del cierre; no confirma causa HTML. Cola acotada de nodos 512 (antes 128), espera hasta 2 segundos antes de declarar saturación, diagnóstico tipado de cierre, worker, cola y pérdida de eventos. Sin descarte silencioso ni divulgación de datos privados. Logout, forbidden, mismatch, reemplazo, bad session y QR inesperado detienen recuperación automática. El supervisor renueva presupuesto de dos reintentos tras 300 segundos de ejecución autenticada y registra agotamiento. No se modifica sesión, Vault, menú ni pairing. Regresiones del presupuesto añadidas, compilación y causa real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-02 — Stop/Start: suspensión del runtime y recuperación

Por instrucción del propietario, =/>stop suspende todos los comandos del socket Baileys normal sin cerrar WhatsApp, salir del proceso ni desvincular; =/>start reanuda, respetando los permisos anteriores. Solo solicitudes directas exactas, firmadas con identidad actual y decisión Vault de Owner global; se rechaza Execute para estos dos controles. Marcador local privado persistente y silencio durante suspensión, excepto control de reactivación autorizado; no se inicia otra operación si hay Update/Eval/Exec en curso. Los envíos ya iniciados pueden completar; el protocolo de conexión sigue activo. Reconexiones y diagnósticos de envío se silencian mientras suspendido. No es un interruptor de todo el ecosistema ni afecta el bot de terceros. Fallos de cola, streams y cierres transitorios conocidos usan código 79 y el supervisor reintenta indefinidamente solo sobre snapshot previamente autenticado con espera acotada de 5–60 segundos. Errores de identidad, vinculación, preflight y cierre no clasificado conservan las barreras existentes. Pruebas de marcador y backoff añadidas; compilación/WhatsApp no verificados. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-02 — Status limitado durante Stop

Durante suspensión, =/>status y =/>estado exactos se autorizan únicamente para el owner autenticado del socket o cualquier owner global verificado por Vault, sin heredar identidad de citas. La respuesta muestra solo Estado: Suspendido (STOP) mediante marco Matter Status; no revela políticas, sesión ni rangos. Otros usuarios no reciben respuesta; los comandos de reactivación mantienen su autorización global original. Fuera de suspensión, Status sigue su ruta habitual para todos los usuarios. Se añade prueba de lista cerrada de comandos suspendidos; compilación y WhatsApp pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-02 — Esquema Rich centralizado y colaboración de colaborador técnico

Se conserva la guía de colaborador técnico (colaborador técnico de Matterssmith) en el repositorio privado Vault-Matter, sin redistribución pública del original. El esquema versionado `providers/baileys-rust/rich/metadata.json` y su módulo tipado gobiernan los constructores HTML de menú, tests y Eval Rust/JS y la envoltura normal de single-select. Se corrige la sección JS sin typename exterior mediante normalización y reconstrucción, sin aceptar campos arbitrarios. Se conserva identidad autenticada del propio bot, sandbox y límites previos; presupuesto JSON 700.000 bytes es experimental, no se amplía el límite de Eval. Pruebas offline comparan tipos con SDK fijado y construyen hoja local con Canvas sin envío. No se añaden firmas, credenciales ni identidad ajena. Hoja en vivo, autodescarga, render e interacción siguen sin verificar. Ver docs/RICH_PRESENTATION_METADATA.md. CI y prueba en equipo de pruebas pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]. Referencia técnica: colaborador técnico, colaborador de Matterssmith.

## 2026-12-07 — Eval Embedded Screen (experimental)
Se incorpora `api::sheet(title, tab, html)` y un adaptador local restringido de `sock.relayMessage(from, envelope, {})` para una única hoja con `embedded_screens → FOAIDNixelButtonSheets → GenAIaeacdsnwHtmlPrimitive`. Rust reconstruye el mensaje con el SDK fijado, identidad propia y respuesta correlacionada; sin firmas/certificados ajenos ni reenvío de metadatos arbitrarios. URL fija de prueba https://example.com, trusted_sources vacío, límite 2048 bytes de HTML, chat actual, mismos permisos y sandbox. El SDK devuelve mensaje, no prueba render. El ejemplo de hora recibido depende de html/hora.html no entregado; no se publica el código de terceros con pruebas de verificación en este repositorio público. Pruebas de esquema y frontera añadidas; compilación, CI y prueba WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-07 — Update: prueba MSEL local y continuidad Status Classic

El propietario informa rechazo de f07f4c3 en equipo de pruebas por subprocess_streams_normalized_event_without_any_credentials. CI job 146990502158 aprobó esa prueba (0,04 s para el conjunto), las pruebas del núcleo, rustfmt y Clippy; falló posteriormente la verificación documental de continuidad. El proveedor Baileys-Rust offline, Windows y adaptador aprobaron. Se preserva el Status integral/clásico, incluido agrupado de Antis. Se amplía exclusivamente el presupuesto de la prueba sintética MSEL de 3 a 15 s para tolerar carga de compilación, sin modificar el timeout de producción, permisos, validación de replies ni la prueba de timeout inválido. Se distinguen las fases de fallo del fixture. Es endurecimiento preventivo: la causa exacta del panic local exige el extracto privado de baileys-build.log, no se presume timeout confirmado. Se corrigen los cuatro registros de continuidad omitidos en commits previos. README revisados: 2/2 (secciones actuales). No se desactivan pruebas, no se cambia Vault, sesión ni versión activa; nuevo CI y ejecución local pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## LinkPreview

LinkPreview usa las cinco miniaturas oficiales compactas 144 × 32 de App-Matter alpha (changelog, status, update, restart y vault), embebidas localmente en el proveedor. Menú/ayuda usan changelog, estado usa status y mantenimiento usa update/restart; vault queda preparada sin exponer respuestas sensibles. Las pruebas comprueban dimensiones, JPEG, tamaño y unicidad. LinkPreview continúa activo por defecto con interruptor MATTER_WA_LINK_PREVIEW=0/off/false/disabled. Render en WhatsApp y despliegue no verificados; no ejecutar update hasta CI aprobado y verificación visual.


## 2026-12-27 — Diseño inicial de WhatsApp multirrama

Se crea la rama aislada `feature/multibranch-whatsapp` desde Alpha y se registra el contrato en `docs/MULTIBRANCH_WHATSAPP_DESIGN.md`. Selectores acordados: S=/>, B=/>, A=/>, C=/> y =/> con default inicial stable; =/>set branch stable|beta|alpha solo Owner global verificado por Vault. Un único proveedor Baileys, coordinador y tres runtimes aislados; todas las respuestas automáticas empiezan apagadas y status permanece disponible. El código Alpha actual entrega a un solo controlador IPC y su lanzador exige la rama alpha; falta implementar el fan-out autenticado, el estado independiente por rama, la deduplicación y la supervisión multirrama. Este commit documental no activa funciones ni permite arrancar el bot. No modificar stable, beta ni defaults; no desplegar ni abrir sesiones adicionales. README revisados en esta etapa; pruebas de aceptación e integración pendientes.


## 2026-12-27 — WhatsApp multibranch: política pura y pruebas offline

En `feature/multibranch-whatsapp` se amplía `multibranch.rs` con BranchPolicy: Stable es el default inicial, los tres runtimes comienzan deshabilitados, el default puede cambiar independientemente y los selectores resuelven únicamente ramas habilitadas en orden Stable/Beta/Alpha. Se definen los marcadores vacíos/〔B〕/〔A〕 y cuatro regresiones unitarias. El módulo queda bajo `cfg(test)`: todavía no participa del flujo de mensajes ni inicia procesos, evitando presentar la política como coordinador operativo. El workflow Rust añade esta rama a push; CI del SHA actual sigue pendiente. No existe todavía persistencia, activación/desactivación por chat, autorización Vault de set branch, fan-out, deduplicación ni aislamiento real de runtimes. Stable/Beta no son compatibles aún con el proveedor Alpha; no iniciar WhatsApp, no desplegar y no modificar ramas oficiales. Al cerrar el trabajo, regresar a alpha sin merge automático.


## 2026-12-27 — WhatsApp multibranch: resolución de ramas sin alias temporales

La política de selección devuelve ahora una lista propia de ramas habilitadas para evitar referencias temporales durante la resolución. Continúa siendo código puro de prueba, con todas las ramas deshabilitadas al iniciar y Stable como default inicial. No hay integración con el flujo de mensajes, persistencia ni activación por chat. El coordinador, la deduplicación, la autoridad Vault y el aislamiento real siguen pendientes. CI y prueba local de este SHA todavía pendientes; no iniciar WhatsApp ni desplegar. La rama de trabajo sigue aislada y al cerrar debe regresarse a alpha sin merge.

## 2026-12-27 — Multibranch IPC protocol v1 (offline only)

The library exports `multibranch_protocol.rs`, a versioned HMAC-SHA256 envelope contract for inbound events and runtime replies. It binds each message to an event ID, branch, expected runtime commit SHA and authenticated WhatsApp JIDs, with bounded payloads and mutually exclusive success/failure reply fields. Unit tests cover signature tampering, invalid keys, branch/SHA mismatches, malformed identifiers, JID validation, size limits and reply correlation.

This is not a live transport or coordinator. It does not change `ipc::deliver()`, open listeners, start branch runtimes, persist deduplication, call Vault or send WhatsApp messages. Keep all branches disabled until transport integration, isolation, persistence, Vault authorization and end-to-end tests are complete.

## 2026-12-29 — Exponer primitives de multirrama para integración

Se exporta `multibranch` desde la biblioteca del proveedor para que el parser, la política de ramas, el planificador determinista y el ledger de deduplicación por rama sean componentes compilables y reutilizables por la futura integración (ya no quedan limitados al módulo de pruebas del binario). Esto NO activa el enrutamiento live ni cambia `handle()`, `ipc::deliver()`, la sesión Baileys, Vault o el estado inicial: las tres ramas continúan deshabilitadas. La deduplicación sigue siendo solo en memoria y no protege reinicios; no hay procesos runtime Stable/Beta ni Beta, ni transporte/fan-out. Mantener Alpha como único proveedor operativo y no arrancar hasta completar y probar la integración de extremo a extremo.
## 2026-12-29 — Transporte IPC autenticado por runtime (componente aislado)

Se añade `ipc::deliver_runtime` para enviar un `SignedEvent` v1 a una única dirección de runtime y validar la `SignedReply` correlacionada con event ID, rama y runtime SHA usando la clave HMAC de ese runtime. El transporte limita el sobre recibido y aplica deadline; no reutiliza la clave del bridge legacy. Incluye pruebas locales con listener TCP simulado para respuesta válida y rechazo de respuesta manipulada. Este componente no inicia procesos ni crea listeners de runtimes, no implementa fan-out ni deduplicación persistente y no modifica el `deliver()` legacy. Aún no se conecta al callback de WhatsApp ni a Vault. Alpha sigue siendo el único proveedor operativo; Stable/Beta requieren runtimes nuevos. Mantener ramas apagadas y no arrancar hasta completar la integración y pruebas end-to-end.
## 2026-12-29 — Adaptador del controlador para eventos multirrama

El contrato IPC v1 conserva ahora explícitamente `message_id` y `from_me`, además del `event_id` de correlación. Esta distinción es obligatoria: el controlador necesita el ID original para anti-replay y la dirección autenticada para separar controles del socket y mensajes entrantes. Se amplían los estados de respuesta para representar `ignored` y `duplicate` sin convertirlos en éxitos con texto ficticio.

Base-Matter exporta el mismo módulo de protocolo y añade un adaptador que verifica el HMAC del runtime, valida rama/SHA, traduce el evento al frame legacy firmado y lo entrega al `WhatsAppControlBridge` existente. Por tanto, replay, política de chat, roles y Vault siguen ejecutándose en el puente actual. `WhatsAppControlIpc::dispatch_runtime_event` devuelve una respuesta firmada y correlacionada. Aún falta exponer listener por runtime en el binario, configurar procesos/puertos/estado aislados, conectar el proveedor al fan-out y preparar los runtimes Stable/Beta; no hay enrutamiento live. No activar ni arrancar.

## 2026-12-29 — Listener de runtime aislado y adaptación del controlador

El controlador incorpora `accept_runtime` y `serve_runtime`: un listener por proceso, exclusivamente loopback, con rama y SHA fijados por configuración del proceso. El evento se verifica con HMAC y se traduce al frame legacy firmado antes de pasar por el `WhatsAppControlBridge` y su política/Vault/replay; la respuesta se firma y se correlaciona. El binario `whatsapp-matter-control --serve-runtime` exige `MATTER_WA_RUNTIME_BRANCH` y `MATTER_WA_RUNTIME_SHA` que coincidan con `MATTER_WA_BUILD_BRANCH` y `MATTER_WA_BUILD_SHA` inyectados al compilar, para impedir que el proceso declare una identidad distinta de su build. Se añaden pruebas de correlación, deduplicación por message_id y rechazo de rama/SHA/HMAC alterados.

Esto habilita el receptor para un runtime, no la multirama completa: aún falta configurar tres procesos con stores/keys/puertos independientes, crear los builds/adaptadores de Stable y Beta (sus ramas actuales no comparten la infraestructura de Alpha), integrar el proveedor al fan-out y resolver las operaciones globales para evitar efectos repetidos. No iniciar ni desplegar.

## 2026-12-29 — Corrección de formato y habilitación explícita del modo runtime

Se ajusta el orden de exportación del módulo compartido y el formato Rust exigido por CI. Se añade `--serve-runtime` a la allowlist CLI; sin esa entrada, aunque el listener y la identidad de build estuvieran implementados, la operación habría sido rechazada antes de llegar al servicio. El modo exige que `MATTER_WA_RUNTIME_BRANCH` y `MATTER_WA_RUNTIME_SHA` coincidan con `MATTER_WA_BUILD_BRANCH` y `MATTER_WA_BUILD_SHA` incrustados al compilar. No iniciar ni desplegar: la revisión completa del SHA actual sigue pendiente y todavía no hay tres builds/runtimes listos.

## 2026-12-29 — Formato CI del adaptador de runtime

Se aplican las normalizaciones exactas solicitadas por rustfmt en el protocolo compartido, imports del listener y regresiones del adaptador. No cambia semántica ni permisos. La revisión CI anterior fue detenida al publicarse esta corrección; este nuevo SHA debe volver a ejecutar los cuatro jobs completos antes de considerar el adaptador verificado.

## 2026-12-29 — Registro de runtimes y fan-out concurrente (sin conexión live)

Se añade `multibranch_runtime::RuntimeRegistry`: lee endpoints IPv4 loopback, SHA y claves HMAC por rama; exige activación explícita por variable `MATTER_WA_MULTIBRANCH_<BRANCH>_ENABLED=1`; por defecto no configura ni habilita ningún runtime y conserva Stable como default. Rechaza direcciones públicas, SHA/keys inválidos y reutilización de endpoint o clave. Resuelve el selector contra BranchPolicy, firma un evento independiente por rama, ejecuta entregas concurrentes, valida respuestas correlacionadas y conserva resultados/errores independientes en orden Stable/Beta/Alpha. El controlador hace replay persistente por su propio store; la primitiva `DedupLedger` permanece de planificación offline, no se usa como deduplicación durable.

Auditoría de ramas fuente: `stable` contiene solo el núcleo base y no tiene `src/control_ipc.rs`, `src/whatsapp_bridge.rs` ni proveedor WhatsApp. `beta` conserva un proveedor antiguo `providers/whatsapp-rust` y un controlador legado. `alpha` es la única rama con `providers/baileys-rust` y el controlador actual. Por eso no se iniciarán los proveedores antiguos ni se fingirá que tres builds idénticos son tres versiones: todavía hay que construir adaptadores/runtime code nuevos para Stable y Beta sobre el protocolo actual. El registro y fan-out aún no están conectados al callback live de Alpha ni envían respuestas por WhatsApp. No activar ni arrancar.

## 2026-12-29 — Runtime build identity and TCP listener regressions

Se exige SHA de compilación distinto para cada rama habilitada, además de endpoints y claves únicos; evita registrar accidentalmente el mismo ejecutable como Stable, Beta y Alpha. Se agregan pruebas de rechazo de SHA repetido, listener TCP loopback real con evento firmado y respuesta correlacionada, y rechazo de bind público. El fan-out mantiene concurrencia y orden determinista en los resultados.

## 2026-12-29 — Corrección de fixtures de SHA por runtime

Se corrigen los valores de SHA en las fixtures de configuración: la prueba de duplicación usa intencionalmente el mismo SHA para comprobar rechazo; la prueba de fan-out asigna un SHA diferente a cada runtime y firma/verifica la respuesta con el SHA correspondiente. No cambia la lógica de producción.

## 2026-12-29 — Ajuste final de rustfmt en pruebas TCP

Se aplica el formato requerido por rustfmt a la regresión del listener TCP. La lógica de prueba no cambia; el siguiente workflow verifica el SHA actualizado.

## 2026-12-29 — Separación estricta entre cuenta del bot y Owner global

El adaptador de runtime ya no convierte mensajes `from_me=true` de la cuenta conectada en actor Owner. Los eventos originados por el propio bot se rechazan como entrada de comandos. Para mensajes entrantes, el actor es el sender PN/LID autenticado y el `WhatsAppControlBridge` conserva la comprobación Vault global antes de autorizar controles privilegiados. Se actualizan pruebas para cubrir el rechazo de mensajes originados por el bot. Esta corrección es requisito para que el número del bot no sea considerado prueba de identidad del Owner.

## 2026-12-29 — Ingreso multirrama autenticado y primer fan-out live

Se integra `RuntimeRegistry` en la configuración del proveedor y se añade una admisión específica para eventos entrantes: exige callback con `from_me=false`, JID de sesión válido, chat/sender canónicos, message ID y timestamp; genera un event ID determinista y conserva el texto original normalizado. No eleva permisos: el evento firmado llega al controlador y Vault decide si el sender es Owner global. Los mensajes originados por el propio número del bot se descartan y nunca se convierten en actor Owner.

El callback normal reconoce `S=/>`, `B=/>`, `A=/>`, `C=/>` y `=/>`; cuando hay runtimes habilitados, envía el mismo evento a los seleccionados y recoge respuestas separadas, con `〔B〕`/`〔A〕`. Si todos están apagados, solo `=/>status` conserva el camino de estado global. `C=/>` se limita a consultas de lectura para impedir que tres controladores ejecuten una mutación compartida de Vault; operaciones mutables requieren selector de una sola rama. El fan-out ya está conectado al flujo normal, pero aún no se han configurado builds reales de Stable/Beta ni probado WhatsApp real. `=/>set branch` y persistencia del default global siguen pendientes. No arrancar.

## 2026-12-29 — Compatibilidad de JID de grupos WhatsApp

La validación del protocolo acepta ahora el guion en la parte local de JIDs `@g.us`, manteniendo los dominios y límites estrictos para sender PN/LID. Esto evita descartar grupos WhatsApp válidos durante la admisión multirrama. Se actualiza la regresión de protocolo con un JID de grupo con guion.

## 2026-12-29 — Regresión de admisión multirrama y JID de grupo

Se añade una prueba de admisión de evento entrante que comprueba que el sender externo se conserva, que `from_me=true` se rechaza y que un JID de grupo con guion puede firmarse/verificarse en el protocolo. Se normaliza la línea de validación del JID para satisfacer rustfmt. La ejecución completa CI del SHA integrado sigue pendiente.

## 2026-12-29 — Política de fan-out reforzada en el registro

La restricción de C=/> de solo lectura se aplica ahora también dentro de `RuntimeRegistry::dispatch`, no únicamente en el callback principal, de modo que ningún otro consumidor del coordinador puede saltársela. Se añade prueba de rechazo de mutaciones aun cuando no haya runtimes configurados. La admisión limita los JIDs de grupo al mismo máximo de 64 caracteres del protocolo.

## 2026-12-29 — Fixture de comando fan-out

La regresión del rechazo de mutaciones usa ahora el comando real `=/>set branch alpha`, sin normalización artificial de espacios.

## 2026-12-29 — Corrección de fixture de fan-out

La prueba concurrente del registro ahora usa el prefijo canónico `=/>status`, requerido por la política de solo lectura de `C=/>`. El fallo anterior era de fixture de prueba, no del transporte TCP ni de la verificación HMAC.

## 2026-12-29 — Default de rama persistente y control global por Vault

Se añade el plano de control Alpha independiente del estado enabled de su rama: puede permanecer configurado como listener de administración mientras Stable/Beta/Alpha siguen deshabilitadas. El registro acepta endpoints configurados pero desactivados y expone `dispatch_control` para eventos globales.

`=/>set branch stable|beta|alpha` se envía siempre al controlador Alpha, sin importar el selector usado. El controlador exige `VaultClient.require_global_owner` sobre el sender autenticado y guarda el valor en `whatsapp-multibranch-default-v1`; sólo una respuesta HMAC válida permite al proveedor actualizar su política en memoria. Al iniciar, el proveedor consulta el valor persistente a través del plano de control Alpha. Si Alpha no está configurado o Vault no responde, se conserva el fallback configurado y se registra advertencia. La consulta de inicio no abre WhatsApp ni inicia runtimes.

## 2026-12-29 — Control plane Alpha independiente de la rama activa

Se conserva un target Alpha configurado aunque `ALPHA_ENABLED=0`, sin añadirlo a la lista de ramas activas. Esto permite consultar y cambiar el default global mediante el listener de administración Alpha mientras las tres ramas siguen deshabilitadas. `=/>set branch stable|beta|alpha` se autoriza únicamente con `VaultClient.require_global_owner`, persiste en el registro de configuración Vault del socket y devuelve un token autenticado para que el proveedor actualice su política en memoria. En el arranque, el proveedor sincroniza el default consultando el listener Alpha; si no está configurado o disponible, conserva el fallback local y no activa ramas.

## 2026-12-29 — Formato de handlers de default global

Se aplica el formato rustfmt requerido a los dos handlers Vault de lectura/cambio del default global. No cambia su política ni su flujo de autorización.

## 2026-12-29 — Sincronización Vault fail-closed

El registro exige un target de control Alpha cuando se habilita cualquier runtime. Si Alpha está configurado como control plane, el proveedor debe sincronizar el default desde Vault antes de abrir la conexión WhatsApp; un listener no disponible o una respuesta no autenticada aborta el arranque en vez de usar silenciosamente un default potencialmente obsoleto. Las ramas siguen deshabilitadas hasta que se habiliten explícitamente. Los procesos de las tres ramas deben compartir el mismo socket scope Vault para el default global, pero usar stores de replay/estado separados.


## 2026-12-29 — Admisión multirrama fail-closed

La admisión de eventos multirrama exige ahora `from_me=Some(false)`. La ausencia de metadatos de dirección se rechaza, igual que los eventos originados por la cuenta del bot; no se infiere que un mensaje sea entrante cuando Baileys no aporta ese dato. La regresión unitaria cubre tanto `from_me=true` como `from_me=None`. Esta corrección endurece la frontera de admisión y no cambia la disponibilidad de runtimes: Stable/Beta siguen sin builds adaptados y no se debe iniciar WhatsApp.
## 2026-12-29 — Perfiles de runtime y builds con identidad verificable

Se incorpora `build.rs` para enlazar la identidad branch/fingerprint al binario `whatsapp-matter-control`; `--serve-runtime` ya no depende de variables compile-time inexistentes. `scripts/build-multibranch-runtime.sh stable|beta|alpha` genera tres artefactos separados y un `runtime.env` no secreto. El fingerprint de 40 hex se deriva del commit fuente y del perfil de rama.

Los runtimes comparten el protocolo/bridge nuevo, pero aplican perfiles de capacidad distintos: Stable ofrece controles básicos y aliases históricos; Beta añade roles/extensiones y ajustes; Alpha conserva el conjunto completo. No se ejecutan los controladores antiguos de Stable/Beta. Los comandos no disponibles responden con error de capacidad de rama, no con fallo de transporte. El CI compila los tres perfiles sin iniciar procesos ni abrir WhatsApp.

## 2026-12-29 — Corrección del launcher de builds multirrama

El script de build usa ahora argumentos POSIX/Bash simples y resuelve su raíz desde `$0`; no contiene escapes literales de expansión. CI valida la sintaxis y construye los tres perfiles. El script sólo crea artefactos bajo `target/multibranch/<branch>` y no inicia procesos ni toca sesiones.

## 2026-12-29 — Ajuste de formato del build identity y perfiles

Se aplica rustfmt al build script y a las pruebas de perfiles de rama; no cambia el comportamiento. La verificación de continuidad sigue registrada en los cuatro documentos de mantenimiento.


## 2026-12-29 — Auditoría de identidad de builds multirrama (distinción obligatoria)

La revisión del SHA 28e729ea9964c4a15e549458d3ba601928619b77 confirma CI verde en GitHub Actions run 52621319899: Linux, Windows, adaptador Baileys offline y proveedor LuferOS offline. Esto acredita compilación, pruebas y perfiles del código de la rama feature; no acredita conexión real a WhatsApp.

Hallazgo de arquitectura: scripts/build-multibranch-runtime.sh ejecuta tres compilaciones desde el mismo checkout y el mismo HEAD de feature/multibranch-whatsapp. El fingerprint cambia porque incorpora el nombre stable/beta/alpha, y runtime_profile_command aplica conjuntos de capacidades distintos, pero el código fuente no procede de los commits de las ramas oficiales. Por tanto, los artefactos actuales son tres perfiles aislados del código feature, no builds de las versiones reales Stable/Beta/Alpha. La identidad criptográfica de runtime no debe confundirse con identidad de revisión fuente.

Refs auditados en GitHub: stable 0a33ccdb25bb5bb46fdee482002b395619612f2b; beta 9fa08cb851ef6cebba29723759e6d02452c90193; alpha 68a52f2219ac5824c6c7688437a699f1b01fd4c2. La integración de protocolo, listener, perfil de capacidades, fan-out y control Vault permanece en feature. Aún no se ha demostrado que esos commits oficiales puedan compilarse como runtimes con el contrato nuevo.

Decisión de seguridad: no habilitar Stable ni Beta en operación real ni describirlos como versiones fuente auténticas hasta integrar y probar el adaptador/runtime compartido sobre cada revisión fuente exacta, o documentar y aprobar expresamente un cambio de arquitectura que defina perfiles de capacidad del mismo snapshot como sustitutos. No modificar ramas oficiales, no abrir sesiones WhatsApp y no desplegar. Alpha continúa como único proveedor operativo existente; la prueba de fan-out local no sustituye la prueba real.

Siguiente trabajo: separar el runtime compartido del código de capacidades de cada rama, preparar overlays/adaptadores reproducibles por SHA fuente, verificar identidad fuente + fingerprint + capacidades en el handshake, añadir pruebas de rechazo de SHA fuente incorrecto y ejecutar CI de cada artefacto. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## Estado de builds multirrama (2026-12-29)

El proveedor Baileys-Rust sigue siendo la implementación disponible en Alpha. El controlador/protocolo multirrama desarrollado en feature todavía no está integrado como overlay reproducible en los árboles fuente oficiales Stable y Beta, ni se ha demostrado un build de Alpha desde su SHA oficial. Por seguridad, el script de build devuelve código 3 para las tres ramas y no crea binarios. CI verifica el bloqueo, no una compilación multirrama aprobada. No iniciar WhatsApp ni pairing hasta completar los adaptadores y la verificación de Vault/Matter.


## Estado multirrama (2026-12-29)

Baileys-Rust y el controlador/protocolo multirrama de Alpha se han portado inicialmente a Beta y Stable. Cada rama debe construir su controlador desde su propio SHA y mantener una única sesión Baileys con runtimes aislados. La migración de código no demuestra todavía arranque paralelo, aislamiento completo ni funcionamiento live. Beta y Stable siguen en integración temporal. No pairing ni inicio hasta validar CI, supervisor, Vault, Matter y pruebas controladas.


## Artefacto coordinador multirrama (2026-12-29)

En pushes de Alpha, CI compila el binario `matter-baileys-rust` con la feature `code-enrollment` y el overlay code-only fijado de LuferOS/Baileys-Rust, y publica un artefacto sin credenciales ni datos de sesión. La unidad systemd de proveedor usa exclusivamente `--resume-only`; el emparejamiento por código se mantiene como operación local separada y no forma parte del arranque automático. Este artefacto es el único proceso que mantiene la conexión WhatsApp y distribuye eventos a los controladores Stable/Beta/Alpha.


## 2026-12-29 — Default inicial Alpha

Mientras Beta y Stable continúan en integración no estable, los mensajes sin selector se dirigen a Alpha. Todos los runtimes siguen deshabilitados por defecto y Beta/Stable no reciben tráfico hasta habilitación explícita. El default global se podrá cambiar con autorización Owner global y persistencia Vault.
