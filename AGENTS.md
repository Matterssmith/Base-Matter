## 2026-12-27 — CI: corrección del registro obligatorio de continuidad

La ejecución GitHub Actions 52185931078 para el commit ceda99be66c8bb1a531e3a663740be649d5ba0a9 terminó con tres de cuatro jobs aprobados. Pasaron LuferOS Baileys-Rust provider checks (incluidos matter-provider.sh --check-only y --help), Windows stable Rust y Baileys adapter offline verification. En el job Linux, formato, all-targets, tests predeterminados, doc-tests, Clippy, selector offline y metadata sintética pasaron; falló únicamente Verify mandatory decision and continuity records porque el commit anterior modificó solo providers/baileys-rust/tests/signal_retry.rs y omitió los cuatro documentos obligatorios: AGENTS.md, docs/DECISION_LOG.md, docs/DEVELOPMENT_STATUS.md y docs/WORK_CONTINUITY.md. Se corrige ahora en un único commit que actualiza los cuatro archivos simultáneamente. La validación local matter-provider.sh --provider baileys --check-only terminó con código 0 en el equipo del propietario. Este registro no declara CI global verde ni prueba operativa de WhatsApp: el nuevo SHA debe ejecutar CI nuevamente. Mantener el bot apagado, sin pairing ni despliegue; no tocar stable, beta, alpha ni defaults. README revisados: 2/2.

## 2026-12-27 — Signal retry y memoria de distribución Sender Key

La revisión del test `signal_retry.rs` encontró imports de tres funciones inexistentes en la revisión fijada de Baileys-Rust. Se reemplazaron por helpers Matter tipados y se amplió el overlay verificable del SDK (sin cambiar el pin upstream): la memoria de entrega usa un registro separado `sender-key-memory-v2` con generación y conjunto de destinatarios; solo se marca un dispositivo cuando aparece en `result.nodes` de cifrado exitoso; la generación se identifica con sender + ID + signing key del SKDM, no con iteration; la persistencia se difiere hasta que `send_node` retorna correctamente. Los reintentos conservan el atributo edit únicamente para ProtocolMessage::MessageEdit con payload visible/no vacío.

Se añadieron regresiones en el overlay del SDK y en el proveedor Matter para rotación de clave, iteración variable, distribución parcial, destinatarios fallidos y ediciones vacías/invisibles. La memoria legacy `sender-key-memory` no se elimina ni se sobrescribe; la ruta corregida usa una clave versionada nueva. El overlay todavía requiere validación de aplicación, compilación, tests completos y CI en esta rama. No iniciar WhatsApp, no desplegar ni promover. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]; SDK upstream LuferOS/Baileys-Rust permanece fijado en b536b0a64073018a2c0c633f5ddb7c585157ee4b.

## 2026-12-17 — LinkPreview activo por defecto en respuestas seguras

La configuración ahora está habilitada cuando MATTER_WA_LINK_PREVIEW no está definida; el valor explícito 0/off/false/disabled conserva un interruptor de desactivación. Se aplica a respuestas textuales de menú clásico y resumen de menús, ayuda contextual, ruta normal de comandos y reportes de mantenimiento; las familias públicas desconocidas reciben título genérico sólo si su identificador cumple el formato acotado. Se excluyen explícitamente Eval, Exec, Vault, Capture, Codex, pruebas, Ping, difusión, configuración, moderación, enlaces y descargas. Se mantienen sólo grupos, longitud acotada, texto sin enlaces previos y opciones compatibles; chats privados y contenido sensible continúan en texto normal. La tarjeta sigue usando un enlace público de App-Matter y JPEG local. Update conserva el envío/edición existente y su ACK, sin nuevos mensajes de progreso ni reintentos. Se agregan pruebas de configuración por defecto, interruptor, familias seguras y exclusiones. El commit de esta revisión dispara CI; no activar Release ni desplegar hasta CI aprobado y prueba real de visualización en WhatsApp. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Variantes visuales LinkPreview de Matterbot

Sobre 41ec2193 (Rust y Release aprobados), se integra el catálogo público App-Matter alpha 6b45b23a: 32 JPEG individuales (personajes, avatares, expresiones y mascotas), miniaturas 48 × 32 derivadas de la referencia visual del propietario. Diez variantes Global se incorporan por hash idéntico al recurso público. El menú conserva la miniatura 96 × 48; Help usa lectura, Status concentración, Update trabajo, Restart mascota trabajando, Reload diálogo, Start saludo, Stop mascota en reposo sólo con estado detenido explícito, Bot diálogo y Créditos saludo. Los informes de mantenimiento reconocen únicamente filas Estado exactas; fracaso tiene precedencia, éxito explícito usa celebración, sin actualización usa mascota alegre. No se inventa resultado desde el avance ni texto de commits. La variante Global dormida de identidad ambigua queda fuera de runtime. Las previsualizaciones opt-in se incorporan también al envío/edición ya existente de Update, sin modificar su política especial de ACK, temporización, freeze o activación. No se introduce envío adicional, descarga remota ni HTML. Continúa desactivado por defecto, MATTER_WA_LINK_PREVIEW=1 sólo para grupos y familias permitidas, con texto original si el preview no procede. No modifica sesiones, Vault, autorización, cifrado ni despliegue. Nuevas regresiones de selección y JPEG; CI del nuevo SHA y render real pendientes. Social Mati tiene catálogo, no se afirma integración de un runtime social inexistente; arte maestro de alta resolución, vistas ortogonales e iconos siguen fuera de estas miniaturas. README revisados: raíz y proveedor activo (secciones pertinentes). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Matterbot Global: LinkPreview experimental de texto

Sobre e0152b03 (CI anterior aprobado), se añade miniatura JPEG de 96 × 48, 1178 bytes, idéntica a App-Matter alpha 20495a9e (blob 67d39069f2987e156abd7ea89abd62a3a520ae92), recortada de la referencia del propietario. Con MATTER_WA_LINK_PREVIEW=1 se permite previsualización estándar del enlace público real de App-Matter en respuestas textuales autorizadas de menú/ayuda/status y reportes de mantenimiento Update/Restart/Reload; el texto incluye el enlace que coincide con matched_text. Sólo grupos; por defecto desactivado hasta prueba real. La imagen va como jpeg_thumbnail local en la edición del mensaje visualmente vacío, no como adjunto, sin descarga remota en runtime, identidad publicitaria, HTML ni cambios de SDK. Se conserva el texto si no procede, hay otro enlace, se supera el límite o se usa una opción incompatible. No cambia la ruta especial de progreso ni ACK de Update, ni reintentos, permisos, Vault, sesión, cifrado o activación. Pruebas unitarias de payload y exclusión añadidas; CI de esta revisión y render en WhatsApp pendientes. Faltan catálogo completo de ilustraciones y mascotas, variantes por estado y extensión tras validación. No desplegar ni promover. README revisados: raíz y proveedor activo (secciones pertinentes). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Social Mati: mantenimiento en texto nativo

El propietario precisa que el marco clásico debe evolucionar a una presentación moderna basada en Social Mati sin HTML. Update y Restart conservan los encabezados, cierres unidos, anclas musicales de estado/sección y barra de cinco celdas sin texto adicional en su línea; secciones de revisión, resumen de archivos y runtime se distinguen con jerarquía y sangría de una columna. El informe tras reconexión conserva clasificación de rutas y comandos, límites, omisiones y añade firma visual Matter Ecosystem. No se altera la autorización, transporte, ACK, sesión, snapshot, reinicio ni rollback. Regresiones de estructura textual añadidas. README revisados: 2/2 (raíz y proveedor activo, apartados de Update). CI del SHA nuevo y visualización real pendientes; no desplegar. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Conservar diseño clásico de Update y Restart

El propietario confirma con mensajes reales de 6e32daf que desea mejorar, no sustituir, el marco original. Se restauran títulos Update/Restart, filas musicales y cierres unidos; las subramas largas y la barra usan sangría mínima. Se mantienen cinco celdas, porcentaje sin spinner en su línea, resumen y rutas Git por categoría, comandos y alias en líneas separadas, fecha real de commit y límites de transporte. La lista de archivos se emite tras activación confirmada. Los commits fa78bc6 y 59d07e1 omitieron registros obligatorios; CI 49695157421 pasó proveedor, adaptador y Windows, falló continuidad en el trabajo Linux tras pruebas y Clippy aprobados. Se corrige en este commit sin modificar el gate ni reescribir historial. Release anterior pendiente al revisar. No se altera autorización, sesión, transporte ni activación. Nuevo CI y comprobación WhatsApp pendientes; no desplegar. README revisados: 2/2 (secciones pertinentes de raíz y proveedor legacy; cambio de presentación del proveedor activo). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Update con resumen de archivos y barra compacta

A petición del propietario, Update conserva la edición en vivo y el informe confirmado después de reconexión. Se reduce la barra de ocho a seis celdas, porcentaje en la misma línea sin etiqueta larga, y se elimina la sangría de consola de los informes Update/Restart asociados. Se muestra rama alpha (el helper exige esa rama), conteos reales de archivos modificados, creados, eliminados, sin cambios y total, usando git diff --name-status -z --no-renames entre revisiones y ls-tree de la anterior; renombres cuentan como baja/alta. Después de activación confirmada se muestran rutas relativas seguras con categoría por icono, hasta 12 y presupuesto de longitud, omisiones contadas; se conservan secciones de comandos y alias en dos líneas. No se inspecciona el directorio de trabajo ni datos de sesión; el informe de archivos y comandos posactivación tolera fallo de una consulta independiente. Se añaden regresiones de conteos, rutas inválidas y barra de seis celdas. No cambia autorización, snapshot, reinicio ni transporte; CI y WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Informe de actualización legible en WhatsApp

El propietario confirmó con captura real el reinicio y la lista de cambios de 6e32daf3, y solicitó adaptar el diseño móvil: cada alias y su destino en dos líneas, descripción de comportamiento debajo del comando, secciones separadas, sangría mínima y encabezado/cierre Matter. El segundo informe usa exclusivamente texto nativo, sin dependencia de HTML. Conserva cinco entradas por categoría, omisiones contabilizadas y límite 3800 bytes; los pares de alias no se truncan. Se añaden aserciones de líneas físicas, ausencia de sangría de consola y lista extensa. Se preserva el envío de mantenimiento existente y la lógica de activación. CI nuevo pendiente; no desplegar sin verificar. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Update informa evolución de comandos

Por instrucción del propietario, el segundo informe de Update después de reinicio y Open autenticado compara revisiones Git verificadas: descriptores CommandSpec implementados, alias declarados en command_grammar y registro explícito docs/COMMAND_BEHAVIOR.tsv. Clasifica comandos nuevos, opciones ampliadas de familias existentes, alias nuevos/modificados, comportamiento documentado y opciones retiradas; no infiere cambios de comportamiento a partir de mensajes de commit. Se amplía descriptor Status y descripción Bot. Informe acotado a cinco entradas por categoría y presupuesto de transporte, con conteo de omisiones. Los errores de catálogo no cambian el resultado de activación; no se informa como aplicado antes de confirmación. Se añade regresión de clasificación, exclusión de pruebas/no implementados, límites y ausencia de catálogo. CI y prueba WhatsApp pendientes. No se modifica preparación, rollback, Vault, sesión, permisos ni despliegue. README revisados: 2/2 (secciones Update en revisión previa). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Gramática modular y selección de socket por cita

El propietario corrige el requisito anterior: bot on/off/inherit en grupo puede responder a cualquier mensaje del socket, no exclusivamente a Status. Se conserva validación de cita del mismo chat con participante PN/LID propio, administrador WA o dueño autenticado, reacciones y silencio para destino inválido con chat apagado. Se elimina dependencia de caché de Status. Se incorpora command_grammar en ingreso Baileys antes de filtros y firma; alias completos y declarados, sin invertir código ni argumentos libres, y Execute normaliza antes de validar. Status chat/full usa informe general; status bot usa consulta de activación; status server/runtime, vault y device proyectan información del Status ya autorizado, sin inventario ni credenciales; socket/global/capture conservan sus permisos y rutas. Se conserva vault status preexistente como consulta administrativa distinta de status vault (salud). Alias de menu, ping, test, help, tasks y configuraciones explícitas reutilizan rutas existentes. Historial offline sigue limitado a Status original reciente. Se corrige formato Rust detectado en CI 49682852011, adaptador/proveedor/Windows aprobados en revisión anterior. Pruebas nuevas de alias e idempotencia; no se afirma migración de otros adaptadores, pruebas reales ni CI nuevo. README revisados: 2/2 (secciones pertinentes en revisión anterior). No se despliega ni altera HTML, Vault o sesión. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Status y control de bot por reacción

En el proveedor activo Baileys, =/>bot on/off/inherit de grupo requiere citar una respuesta Status real del socket y chat actual, correlacionada con la caché privada existente (24 h, 512 entradas, reinicio invalida). Se conserva autorización de administrador WhatsApp verificado o dueño autenticado del socket; rango global no sustituye esas comprobaciones. Destino inválido: silencio con política del chat apagada, advertencia con política activa; éxito, denegación e incertidumbre mediante reacción única, sin fallback textual. Los controles privados de ámbito y la reactivación administrativa del runtime conservan sus contratos independientes. Status mantiene la excepción de lectura en chat apagado y su fallback local usa el envío textual editado. Se agregan pruebas del controlador para destino inválido, propietario y miembro; CI y validación WhatsApp pendientes. No se cambia HTML, Vault, sesión ni despliegue. README revisados: 2/2 (secciones de activación y suspensión). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## Regla de identidad Matter — obligatoria en todo el ecosistema

Por instrucción expresa del propietario (2026-12-14), no usar nombres, marcas, alias o identidades de bots externos como etiquetas, nombres de funciones, comandos, archivos, ejemplos, referencias editoriales, documentación, mensajes, menús, diagnósticos, telemetría ni créditos de Matter. Usar nomenclatura propia de Matter o descripciones técnicas neutrales. La investigación técnica no implica afiliación ni copia de identidad. Conservar exclusivamente las atribuciones legales exigibles, licencias y datos de procedencia indispensables en registros privados o avisos de terceros, sin trasladarlos a la marca del producto; no falsear autoría, ni alterar permisos, credenciales, rutas de infraestructura o historial Git. Esta regla se aplica a cada repo, rama futura y nueva contribución. Créditos propios: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Control inline basado en paquete de referencia aportado

El propietario aporta un paquete Go de seis archivos. README y tests describen inline con response_id y dos secciones tipadas GenAIUnifiedResponseSection (HTML y texto metadata), documento HTML completo y envío sin cita ni edición explícita; informa visualización inline y fallo de pantalla completa. No incluye constructores principales ni protobuf capturado, por lo que no acredita equivalencia wire ni render Matter. Se implementan =/>test html inline y =/>test html inline viewonce: mismo documento Matter local sin red, dos secciones tipadas, escape HTML JSON, sin submensajes/cita ni edición posterior, preservando metadata SDK propia; único cambio entre ambos es ViewOnce. Diagnóstico fijo Owner global, grupo y admisión firmada, sin suplantar origen, importar certificados ni copiar marca externa. Producción conserva ViewOnce y edición; no se modifica sesión, Vault ni permisos. Regresiones de admisión y estructura. README revisados: 2/2 (secciones pertinentes revisadas en diagnóstico previo, sin cambio de arranque). CI y render pendientes; no desplegar ni promover. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-15 — Trazas de ingreso y ACK por variante Rich; control de hoja SDK

El propietario informa en 87700eae (CI 49469252525 y Release 49469252519 aprobados) que direct initial y direct sdk reciben ACK, sin confirmación visual; inner/v2 no tienen respuesta ni traza aportada. No se identifica un segundo filtro: ambos ya pasan admisión offline. Se agregan alias exactos =/>test html inner y =/>test html v2; trazas de recepción LIVE/OFFLINE, rechazo por destino/pausa/filtro y ACK con nombre específico de variante, sin IDs ni datos sensibles. Se añade =/>test html leaf: control SDK sin BotForwarded, ViewOnce ni edición, eliminando solo la envoltura exterior y preservando hoja y metadata raíz; el SDK fijado permite explícitamente wrap_bot_forwarded(false). Excepción de diagnóstico Owner global, grupo, admisión firmada; no modifica flujo normal, ViewOnce de producción, permisos, cifrado o sesión. Regresiones de admisión, bytes de hoja y ACK. No afirmar que la ausencia de respuesta sea por envoltura o que el cliente renderice. CI nuevo pendiente, no desplegar ni promover. README revisados: 2/2 (secciones pertinentes). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Evidencia de tarjeta incompatible y matriz de envolturas Rich

El propietario confirma en a35128ae que los cuatro controles reciben ACK; ViewOnce inicial, SDK y editado no muestran tarjeta; direct sin ViewOnce sí muestra aviso de mensaje incompatible en Android. No se confirma render. SDK fijado b536b0a, WAProto/WAProto.proto y src/Utils/messages.rs definen viewOnceMessageV2 y normalización de BotForwarded/ViewOnce; se prueban posiciones existentes sin inventar enums. Se añaden controles explícitos =/>test html direct initial (Matter sin edición), =/>test html direct sdk (SDK intacto sin edición), =/>test html direct viewonce inner (BotForwarded exterior, ViewOnce interior) y =/>test html direct viewonce v2 (ViewOnceV2 exterior). Los dos últimos mantienen ViewOnce y mismos bytes de hoja y metadata raíz; los dos direct son excepciones de diagnóstico, no producción. Todos iniciales, Owner global, grupo y admisión firmada; regresiones de wire roundtrip y admisión. No se altera flujo normal, identidad, permisos, sesión, Vault ni Signal. No afirmar compatibilidad. CI nuevo y pruebas reales pendientes; no desplegar ni promover. README revisados: 2/2 (secciones pertinentes). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Reparar admisión previa de controles Rich directos

El propietario prueba 9168ebee: las tres variantes direct no muestran respuesta ni traza; el control Rich sin HTML sí obtiene ACK del servidor, sin evidencia visual. CI principal 49452785585 y Release 49452785852 aprobados. Causa de código comprobada: signed_public_readonly acepta test html/native/rich, pero no direct; el mapeo a test html se realizaba después de admit_effective_text, por lo que eventos de terceros (incluido Owner global) se descartaban antes de IPC. Se normalizan exclusivamente las cuatro variantes fijas antes de firmar, conservando actor, ID, grupo y firma; se rechazan histórico, privado y replay. El despacho conserva confirmación Owner global por controlador y HTML activo; se elimina la firma redundante y se registran etapas de admisión sin IDs. Se añade prueba de evento entrante firmado, sin elevar rango, y rechazo de variantes inválidas. No se modifica transporte Rich, ViewOnce, edición normal, Vault ni sesión. El ACK sin tarjeta sigue sin demostrar render; nuevo CI y pruebas reales pendientes. No desplegar ni promover. README revisados: 2/2 (secciones pertinentes). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Aislar la edición y el JSON de la tarjeta Rich

El propietario confirma que las pruebas siguen sin visualizarse. HEAD 8851c69a, CI principal 49445959261 aprobado; Release 49434083371 aprobado en 3a97fe5f (solo registros documentales posteriores). SDK main sigue fijado en b536b0a; revisados src/Socket/messages_send.rs y src/Utils/ai_rich.rs: send_ai_rich genera y envía una vez, sin edición posterior. Los controles direct anteriores compartían transformación JSON y edición; no distinguían causas. Se mantienen y se añaden =/>test html direct viewonce initial (mismo JSON Matter, sin edición posterior) y =/>test html direct viewonce sdk (JSON SDK intacto, sin edición posterior). Solo diagnóstico explícito, Owner global, grupo, admisión firmada y HTML activo. Ambos conservan ViewOnce, identidad propia y cifrado; no se modifica el flujo de edición normal, menús, Eval, sesión ni Vault. Regresión verifica bytes del payload normal/initial iguales para el mismo mensaje y SDK intacto; no afirmar render. Trazas distinguen inicial aceptado y edición omitida. CI nuevo y prueba de cliente pendientes, no desplegar ni promover. README revisados: 2/2 (secciones pertinentes). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Corregir E0277 de Rich y completar continuidad

En 3a97fe5f se reemplazaron los dos operadores ? sobre Option en apply_matter_rich_presentation por and_then(Value::as_str) y ok_or_else(anyhow), preservando response_id del payload, ViewOnce, edición, sesión y permisos. CI Rust 49434083417: Windows, proveedor y adaptador aprobados; núcleo supera pruebas y Clippy, falla únicamente check_continuity.py (job 152166430448) por omitir estos cuatro registros. Release 49434083371 aprobado. Se registra la decisión en un único commit documental, sin alterar el control obligatorio ni el código. README revisados: 2/2 (secciones pertinentes de Rich y Update). CI del nuevo HEAD pendiente, visualización real y Update en vivo sin verificar; no desplegar ni promover. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Identidad propia de Matter y diagnóstico Rich

Se renombra el perfil Rich compatible, funciones, etiquetas, pruebas y documentación; el comando de comparación pasa a =/>test html direct y =/>test html direct viewonce. Se mantiene el protocolo, autorización de Owner global y comportamiento ViewOnce. Se normalizan menciones editoriales a implementaciones externas y equipos de pruebas, sin atribuir su código a Matter. CI y render pendientes; no desplegar. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Integrar perfil Rich compatible en transporte real y aislar ViewOnce

El propietario confirma que HTML sigue invisible tras 11eb3aa y solicita corregir. Fuentes: Rich compatible repositorio externo df20603e cmd/games/ajedrez.ts líneas 1132–1179; Bail 93c2ef80 src/Builders/ai-rich.ts líneas 731–875. AIRich usa JSON response_id/sections, footer como sección, escape UTF-16, BotForwarded y relay de edición sin atributo edit explícito. Se activa la conversión JSON Rich compatible sobre el protobuf SDK ya generado en send_rich, compartido por menú, pruebas y Eval, sin regenerar secretos; controles sin HTML y hojas conservan SDK. Se alinea relay de edición al código JS, sin falsificar procedencia Meta ni verificationMetadata. ViewOnce global se conserva; única excepción es prueba mínima =/>test html direct en grupo, Owner global con admisión firmada y HTML activo; =/>test html direct viewonce usa el mismo contenido con wrapper. Sin reintentos ni cambios de sesión, Vault o Signal. Pruebas offline añadidas para JSON y ambos wrappers. CI y render real pendientes; no desplegar ni promover. README revisados: 2/2 (revisión previa de secciones Rich y Update, sin cambios de arranque). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Atributo de edición Rich y registros de continuidad

El propietario reporta HTML invisible sin error. En a4fdc2ae se corrige la omisión del atributo de stanza edit=1 al enviar manualmente el protocolo Rich: relay_message conserva la envoltura existente, ViewOnce, clave original y cifrado SDK; se añade prueba del atributo y trazas de etapas sin secretos. CI 49423774935: adaptador, proveedor LuferOS y Windows aprobados; núcleo completó pruebas y falló únicamente por omisión de estos cuatro registros (job 152130684688). Se documenta ahora en un commit atómico sin alterar código ni el control obligatorio. README revisados: 2/2 (raíz y proveedor, secciones Rich y Update). Nuevo CI y confirmación visual en grupo pendientes; no desplegar ni promover. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Reparar import protobuf de la edición Rich

CI de a6d67c9: núcleo, Windows y adaptador aprobados; proveedor y Release fallaron E0432 (jobs 152036915808 y 152037101906). Revisado el SDK Rust fijado b536b0a, src/Utils/messages.rs: ProtocolMessage y protocol_message se exportan bajo proto::message, no proto raíz. Se corrige únicamente la importación, sin cambiar la edición Rich, ViewOnce, Signal ni sesión. CI nuevo pendiente; no desplegar ni promover antes de aprobación. README revisados: 2/2 (revisión registrada previamente). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Port Rust de AIRich sendEdit solicitado por el propietario

Referencia revisada Bail 93c2ef80 src/Builders/ai-rich.ts buildEdit/send: envío Rich y luego BotForwarded→ProtocolMessage MESSAGE_EDIT con el payload exacto ya enviado y una nueva ID de transporte dirigida a la ID original. Se centraliza send_rich en Rust para menú web, full menus, Social Mati, controles Rich/HTML/native y Eval Rust/JS/hojas; conserva ViewOnce y metadatos exteriores de 90593d2. La edición usa exclusivamente la clave propia confirmada por SDK, mismo chat, copia exacta del protobuf generado (incluida cita y secretos), opciones nuevas sin volver a aplicar ViewOnce ni una segunda edición genérica. No hay reintento manual automático ni fallback de texto si falla la edición; se registra etapa inicial y edición aceptada/rechazada sin IDs ni secretos; los ACK no demuestran render. No se copia identidad Meta, verificación externa ni credenciales. El envío Rich inicial sigue siendo el payload Rich (no se afirma edición desde texto vacío); el contrato texto vacío→edición permanece intacto. Regresiones de destino, tipo de protocolo, payload exacto y rechazo de clave ajena, sin conexión. CI y prueba de cliente pendientes; no desplegar ni promover. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Diagnóstico Rich invisible tras ViewOnce; comparación con implementación externa

El propietario confirma que la revisión con ViewOnce obtiene SERVER_ACK y PARTICIPANT_RECEIPT para HTML_MENU/NATIVE/TEST pero ya no aparece ni el mensaje incompatible. Revisados implementación externa master df20603e y Bail master 93c2ef80, src/Builders/ai-rich.ts build/buildEdit/send: el builder JS deja messageContextInfo en raíz, botForwardedMessage contiene Rich y send hace edición posterior por bypassDownload=true; ese builder no aplica ViewOnce explícito. El menú normal de Rich compatible usa extendedTextMessage, no es evidencia HTML. El SDK Rust fijado b536b0a con options.view_once mueve toda la raíz bajo ViewOnce, incluso secretos y botMetadata; relay usa message_context_info exterior. Hipótesis de compatibilidad: construir explícitamente una sola envoltura ViewOnce sobre el contenido Rich, conservar metadatos originales en raíz, cita y opciones SDK, sin copiar verificación fabricada, identidad ajena ni forwardOrigin. Todos los envíos Rich activos usan la misma función, sin modificar texto vacío→edición, Signal, permisos, límites o sesión. Regresión protobuf comprueba metadatos exteriores, contenido idéntico y ausencia de doble envoltura. La edición adicional de Rich compatible queda como siguiente experimento separado: no se añade envío duplicado ni edición no verificada en este cambio. No afirmar render ni compatibilidad, no desplegar hasta CI y prueba autorizada. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — ViewOnce obligatorio y reparación de Update

El propietario reportó Update fallido en pruebas/compilación con versión activa 0e16825 y sesión conservada. CI de 0b6dc2b: proveedor y Release fallan con Cargo 101, contexto TEST:PANIC:social_mati_menu_and_probe_cards_share_design_not_identity (jobs 152013909714 y 152013911177); el núcleo supera pruebas y Clippy pero el control documental rechaza los tres registros omitidos (job 152013910239). Se corrige la expectativa de la prueba para exigir el catálogo HTML escapado (= / > sin espacios, serializado como =/&gt;status) y rechazar el carácter > crudo en ese comando; no se modifica el escape productivo ni se elimina la prueba. Se mantiene ViewOnce obligatorio a través de rich_send_options para todos los envíos AI Rich del proveedor activo (menús, full menus, Social Mati, pruebas y Eval/hojas), sin afectar texto vacío→edición, Signal, identidad, permisos ni sesiones. No se afirma soporte real del cliente, tipo 14 ni ejecución JavaScript verificada. CI nuevo pendiente; no desplegar ni promover hasta aprobación y prueba real autorizada. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Regla global Rich/ViewOnce (LuferOS)

Por instrucción del propietario y recomendación de LuferOS compartida por WhatsApp el 14/12, todos los nuevos envíos AI Rich del proveedor activo Baileys-Rust pasan por `rich_metadata::rich_send_options`, que fuerza la opción tipada `view_once` del SDK fijado b536b0a. Abarca menú web, full menus, Social Mati (ambas tarjetas), pruebas HTML inline/nativo y Rich sin HTML, Eval Rust/JS/AIRich y hojas embebidas. Los payloads HTML conservan CSS y JavaScript local integrado ya autorizado; no se incorpora un motor Node al runtime Rust ni se amplían sandbox, trusted_sources o permisos. La mención oral «tipo catorce» no identifica inequívocamente un campo del protocolo: no se fuerza el valor 14 ni se falsea identidad/metadata. Se preserva el payload SDK completo, su cita y secretos generados; no aplicar ViewOnce a texto normal ni a ediciones de protocolo, y no envolver dos veces. Los saludos, diagnósticos y continuaciones textuales mantienen vacío→edición. Regresión offline de generación y protobuf para inline, nativo, Rich sin HTML, hoja y texto normal; CI, comportamiento ViewOnce en cliente, render e interacción reales pendientes. No desplegar ni promover. Las rutas nuevas de Rich deben utilizar esta frontera de envío. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]. Referencia técnica: LuferOS.

## 2026-12-14 — Port Rust del diseño final Social Mati

Por instrucción del propietario se traslada la referencia JS aprobada a plantillas y generador Rust, sin ejecutar Node ni descargar recursos en runtime. JPEG idénticos al App-Matter fijado, incluidos como bytes y Base64; CSS original, dos tarjetas con siete acciones locales. Menú web y test html / native envían saludo normal (vacío→edición), tarjeta principal citada y tarjeta complementaria con el mismo SDK autenticado; pruebas conservan diagnóstico adicional, ACK individual y control test html rich sin HTML. Full menus conserva su único slot Web combinado. Catálogo autorizado escapado y visible en primera tarjeta, sin inventar progreso real ni ejecutar comandos desde HTML. Límite específico Social Mati 48.000 bytes entre tarjetas fijas, catálogo previo 3.800 bytes, límite Eval arbitrario y JSON global intactos. No se modifica SDK, Signal, roles, admisión, credenciales ni identidad; rutas Rich nativas siguen experimentales y no se afirma que implementen vacío→edición. Pruebas offline añadidas; CI y render/interacción reales pendientes. No desplegar ni promover. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Social Mati: referencia final de Eval elegida por el propietario

Se conserva íntegro `examples/social-mati/rich-html.eval.txt`, idéntico a [App-Matter](https://github.com/Matterssmith/App-Matter/blob/f95dbafeb128d4abb414848c0414266fe2f26c3e/examples/social-mati/rich-html.eval.txt) (blob f895aa1c06590c4ccf12f93ee97309daa7403689). Tres envíos explícitos: saludo normal con negritas, tarjeta Accesibilidad rápida (banner y 4 botones), tarjeta complementaria (avatar y 3 botones); retorno de Eval conservado, que el host podría mostrar aparte. JPEG fijados a b1012915787026feff61956b8f3d3e7e78a6e7c5, incorporados como Base64; CSS y acciones locales de demostración intactos. No sustituir por un solo mensaje ni cambiar el transporte del ejemplo sin instrucción del propietario. Es referencia manual y visual, no dependencia del runtime Rust ni excepción al contrato vacío→edición de Matter. Se observaron duplicación y desaparición posterior de Rich en implementación externa; estabilidad, botones y compatibilidad Rust no confirmados. Leo investiga AI Rich; no modificar proveedor, CSS productivo, roles, credenciales ni despliegue. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Referencia visual obligatoria: Social Mati

El propietario reafirma con una captura conceptual de Social Mati Bot que el menú y las pruebas de presentación deben seguir su diseño claro, azul brillante, blanco y lavanda, no el panel oscuro genérico. Cabecera/banner con mascota Mati (cabello blanco/lavanda, ojos violetas, capucha azul de orejas de gato y osito), cielo azul y mensaje de comunidad inclusiva. Tarjeta redondeada de Accesibilidad rápida, texto breve y cuadrícula de cuatro controles grandes: Abrir menú (azul con contorno amarillo), Ver progreso, Lectura fácil y Ayuda (lavanda claro). Acciones complementarias: Explorar la comunidad, Aprender con Mati y Ajustes de accesibilidad. Mantener adaptación al dispositivo, contraste, foco visible, texto alternativo y movimiento reducido; los datos de demostración no son servicios reales. No reproducir chrome de WhatsApp como parte del payload. Las pruebas mínimas de transporte pueden mantenerse separadas de las pruebas de presentación para aislar fallos. Esta decisión documental no altera código HTML ni Signal mientras Leo investiga AIRich; no desplegar. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Compactar barra de Update

El propietario solicita reducir un poco el ancho de la barra de preparación, visible en captura WhatsApp. Se reduce de diez a ocho celdas (20%), con fracciones de octavo, porcentaje exacto y 100% visual reservado a la finalización. La función compartida cubre inicio, progreso, informe final y fallo. Se preservan animación, intervalos, hitos, diseño restante, sesión y transporte vacío→edición; sin cambios de SDK, cifrado, HTML ni reinicio. Regresión offline para todos los valores u8, ancho constante, monotonía y saturación. CI previo 0e168259 aprobado 3/3; el propietario mostró Update preparado con sesión conservada, sin confirmar aquí la activación ni el render HTML. CI nuevo pendiente; no desplegar. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Separar ACK real, tarjeta Rich y render HTML

El propietario informa que HTML sigue invisible después de 6204d9a; CI Rust 49326651782 aprobado, Release no disparó por filtro de rutas. SDK upstream main sigue b536b0a, 0.2.0. Se mantiene el formato original del SDK, la identidad autenticada y la sesión recuperada. Se añade control explícito =/>test html rich sin HTML (Markdown y texto de respaldo internos) con la misma envoltura y autorización de las pruebas HTML existentes. Los tres controles notifican una sola vez el MessageAck correlacionado por chat, ID y from_me, sin afirmar render; BadAck conserva código acotado; no se envía éxito a menús normales. El aviso usa send_text (vacío y edición). No se altera cifrado, permisos, roles, credenciales ni se añade identidad externa. Regresiones de control y ACK; ampliar trigger Release a código del proveedor/controlador y overlay de entrega. CI pendiente. No desplegar hasta verificaciones; distinguir recepción del aviso, ACK, respaldo textual dentro de la tarjeta y HTML realmente renderizado. Si Rich tampoco se ve con ACK, investigar compatibilidad del cliente/envoltura; no cambiar Signal ni afirmar solución. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Verificación real de texto y controles HTML según SDK 0.2.0

El propietario confirma que los mensajes antes afectados por «Esperando mensaje» ya son visibles después de las correcciones de alpha 5d032c51; CI Rust 49312605018 y Release 49312605024 aprobados. HTML sigue sin renderizar. GitHub upstream main de LuferOS/Baileys-Rust confirma HEAD b536b0a64073018a2c0c633f5ddb7c585157ee4b, 2026-12-08, versión 0.2.0; coincide con el pin de Matter. Revisadas README §10.6/§12.1–12.6 y examples/bot.rs (.aihtml, .ainative), ai_rich.rs y generación/envío. Las pruebas Matter anteriores usaban CSS MSEL y los menús/Eval alteraban unified_response al perfil Rich compatible; se aíslan controles mínimos =/>test html y =/>test html native basados en ejemplo upstream, sin CSS propio salvo padding nativo, conservando JID autenticado (no identidad AI externa), cita y fallback automático. Menú web conserva diseño MSEL y usa HTML inline sin URL vacía ni reescritura; Eval HTML, nativo, AIRich y hoja embebida usan salida SDK completa con wrapper, tipo, respuesta, secretos frescos y submensajes de respaldo. Se conserva perfil Rich compatible como fixture de investigación, no ruta por defecto. Sin stanza bot ni atribución externa; sin cambios en cifrado, sesiones, reglas, roles, permisos ni live_progress. Tarjetas Rich continúan como payload nativo experimental del SDK, no se convierte la ruta textual vacío→edición a envío directo ni se afirma que un cliente admita edición de Rich. Prueba offline de generación completa y metadata, CI nuevo pendiente. Prueba real: primero controles mínimos, luego =/>menu web; distinguir texto fallback, tarjeta y render HTML; ACK no prueba render. No desplegar antes de CI ni abrir socket adicional. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]; SDK original LuferOS, Apache-2.0.

## 2026-12-14 — Preparar prueba WhatsApp: edición en retry y generación de clave grupal

Auditoría histórica desde 4b2e6084 (SDK d8e1d41d) hasta alpha 82f24c13 confirma los dos defectos Signal anteriores a rangos y falta de reenvío en los SDK anteriores a 0.2.0. CI de 82f24c13: Rust 49308263580 y Release 49308263653 aprobados. Hallazgos adicionales en b536b0a: send_message agrega edit=1 pero relay_message por retry no lo restaura; la memoria sender-key se invalidaba por identidad emisora, no por generación real. Overlay de segunda etapa conserva edit=1 únicamente para protocolo MessageEdit con contenido y distingue ID y clave pública de firma de la distribución, no su iteración; no toca claves privadas, destinatarios, permisos, credenciales ni contenido vacío/editado. Upgrade acepta upstream limpio o la etapa exacta anterior; no cambios arbitrarios. Dos regresiones offline nuevas, CI pendiente. Prueba real tras CI y autorización: en grupo de prueba, ping ordinario, consulta de varias páginas, y respuesta citada desde dos dispositivos, incluido afectado; observar placeholder y edición visibles, registrar si persiste Esperando mensaje y errores retry sin volcar IDs ni sesiones. No abrir otro socket con la misma sesión, no borrar auth, no desplegar ni promover. El contrato global vacío→edición permanece obligatorio; no se afirma cobertura de rutas especiales preexistentes ni render Rich. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]; SDK original LuferOS, Apache-2.0.

## 2026-12-14 — Corregir distribución parcial de claves de grupo

Auditoría del SDK fijado b536b0a: encrypt_participant_nodes omite dispositivos cuyo cifrado falla si al menos uno tiene éxito, mientras relay_message registraba todos como cubiertos en sender-key-memory antes del cifrado y del envío local. Esto permite que dispositivos omitidos no reciban la clave de grupo en mensajes posteriores. Se añade overlay de blob exacto messages_send.rs: solo marcar destinatarios intentados con nodo de cifrado efectivamente construido; persistir la memoria después del envío local exitoso; migrar marcas anteriores no confiables una vez por identidad emisora, conservando las sesiones, claves Signal, credenciales y lista autorizada de participantes. La marca indica intento local, no recepción ni descifrado confirmado. Se agrega regresión offline de cifrado parcial y migración de marcas. No se modifica live_progress, mensaje vacío seguido de edición, roles, permisos ni proveedor fijado. CI y prueba real pendientes; no desplegar. No se garantiza que sea la única causa de «Esperando mensaje». README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]; SDK original LuferOS, Apache-2.0.

## 2026-12-14 — Preservar envío vacío y edición obligatorios

El propietario confirma que el mensaje visualmente vacío seguido de edición es una regla permanente para todos los mensajes del bot, incluidas continuaciones. Se restaura exactamente el transporte de live_progress.rs y main.rs anterior al intento 4eeaa700; no se adopta el envío directo como mitigación de «Esperando mensaje». Se conserva la política específica de Update ya existente, sin extender cambios a otras rutas hasta verificar su contrato. La correlación temporal con roles del 8 de diciembre no prueba causalidad; investigar cifrado por dispositivo, sesiones y retry sin modificar permisos, credenciales ni pairing. CI de esta restauración y prueba real pendientes. README revisados: 2/2 (sin cambios de instalación). No desplegar. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Aislar regresión de entrega de mensajes de texto

El propietario sitúa «Esperando mensaje» después de la ampliación de roles. Auditoría alpha 1c489488: los commits ef6ec66, bf43e29 y 6883a94 no modifican el adaptador ni cifrado; 5c449af incorpora ranking y menciones con roster autenticado, sin alterar destino del grupo. Se identifica una fragilidad independiente en live_progress: cada texto ordinario dependía de cifrar un placeholder y editarlo inmediatamente. Se envía el cuerpo real en una única operación, con cita, menciones y destino originales; las páginas iniciales y continuaciones también llevan cuerpo real y clave propia verificada. Ping detallado conserva la edición explícita y usa el aviso de medición ya preparado en vez del placeholder. Update mantiene su política de ACK y edición separada. No se cambia la autorización, resolución de identidades, almacenamiento de claves, proveedor fijado ni pairing. Los CI 49041636865 y 49041636864 del SHA anterior aprobaron; compilación y CI del nuevo SHA, comparación con clientes afectados y prueba real de retry siguen pendientes. Esta mitigación no demuestra causa raíz ni recupera mensajes antiguos. No desplegar. README revisados: 2/2 (sin cambios de instalación). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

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

## 2026-12-12 — Regresión de admisión Status offline

Se añade prueba determinista de Status/Estado recientes y rechazo de timestamps ausentes o fuera de 120 segundos, reloj inválido, Start, Stop, Stop full, Eval, Exec, Update y variantes no autorizadas de Status histórico. No modifica runtime ni amplía permisos respecto de la revisión anterior. CI y ejecución real pendientes. README revisados: 2/2 (sin cambios adicionales). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-12 — Status permanente durante STOP

Por instrucción expresa del propietario, STOP y STOP FULL detienen los comandos normales, conservan una sola conexión Baileys de diagnóstico y mantienen la autorización de Owner principal. START limpia el marcador privado persistente de STOP; SUSPEND/HIBERNATE conservan sus modos. Solo Status/Estado originales sin argumentos de hasta 120 segundos pueden entrar desde la recepción offline normal, con timestamp original, HMAC, autorización y replay del controlador; no se admite ningún otro comando histórico ni Capture automático en esa ruta. Si falla IPC, un Status vivo firmado devuelve únicamente el estado local y señala los datos no verificados; no hay fallback histórico sin replay. Prueba del marcador añadida. No se garantiza respuesta si el proceso, WhatsApp o el servidor físico están apagados; un control externo y recuperación de alta disponibilidad siguen pendientes. CI y prueba real en equipo de pruebas pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-10 — Verificación Release de Update sin servidor

CI principal 48671450064 de 5c39699: cuatro trabajos aprobados, incluido SDK fijado y pruebas de mantenimiento; interoperabilidad Base–Vault con claves efímeras y systemd también aprobada. Se añade CI público puntual para ejecutar la ruta real --build-only de Baileys sobre el SHA exacto de alpha y comprobar snapshot, hashes, bibliotecas Eval, protocolo de salida y rechazo de alteración de la revisión, sin arrancar WhatsApp ni utilizar Vault o sesiones reales. Se activa sólo al modificar el workflow de diagnóstico; no sustituye los CI existentes ni modifica runtime o despliegue. Resultado Release pendiente; el servidor no está disponible. No autorizar Update hasta comprobar la revisión, preflight y activación real. README revisados: 2/2 (secciones pertinentes). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-10 — Recuperación exacta del SDK fijado

CI 48398599765 de c52b7a1: núcleo, Windows y adaptador aprobados; proveedor falló en checkout del SDK con código 128 antes del overlay y las pruebas code-enrollment. La API confirma el SHA fijado b91d902fddd1eb8856dadc2d64911d700bab4dab y el blob original esperado; HEAD upstream b536b0a no comparte ancestro. Se solicita explícitamente solo el SHA fijado si falta su árbol tras clone, se verifica que el árbol exista y se conserva checkout detached, hash del socket y overlay exacto, sin fallback a HEAD. La recuperación de un SHA no anunciado se comprobó con un repositorio Git sintético local; el fetch remoto real no se pudo ejecutar desde el entorno por DNS. CI de la nueva revisión pendiente; si el remoto deniega el SHA, sigue bloqueado y requiere recuperación autorizada o migración comprobada. Vault, integración y clientes reales no verificados. README revisados: 2/2 (secciones pertinentes; arranque sin cambios). No desplegar. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-09 — Mati · personajes coleccionables y personales

Por solicitud del propietario se establece el contrato de diseño de Mati como mascota oficial y asistente predeterminado, reutilizando los recursos existentes una vez verificados. Los personajes coleccionables obtenidos podrán seleccionarse como asistentes transversales; cada usuario podrá crear mediante un flujo guiado su propio personaje no coleccionable, separado del asistente y del inventario. Las acciones sociales (ejemplo conceptual: /saludar) representarán al personaje personal y, cuando corresponda, al destinatario autenticado. Mantener permisos, identidad, privacidad y capacidades independientes de la apariencia; prever fallbacks accesibles y movimiento reducido. Extender el diseño a Social Mati, aplicaciones y web, con Rust provisional y MSEL como destino estable. Especificación y criterios pendientes: `docs/MATI_CHARACTER_SYSTEM.md`. README revisados 2/2 en secciones pertinentes, sin cambios de instalación. Recursos históricos por localizar en ramas vigentes; implementación, CI y clientes reales no verificados. Sin cambios de runtime ni despliegue. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-08 — Matter · MSEL Design para HTML

Se unifica la presentación HTML del menú, full menus, pruebas inline/nativa y fixture de hoja interactiva: barra de título, estado textual, contraste, reflujo, foco, controles táctiles y movimiento reducido. La vista anterior usa la hoja visual común y conserva su fallback y presupuesto. Rust implementa provisionalmente la primera versión; MSEL define el destino de la segunda. Los payloads Eval aportados por el usuario no se reescriben. Se conservan identidad autenticada, esquema, URL de compatibilidad nativa, permisos, límites y sesiones; no se afirma render real. Se añade regresión de escape y diseño. README revisados: 2/2 (secciones pertinentes). CI, accesibilidad visual y clientes reales pendientes. No desplegar. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-08 — Restauración atómica de continuidad de Founder

CI 47995005658 de 26dee42: Windows, adaptador y proveedor Baileys-Rust aprobados; núcleo aprobó formato, compilación, tests, doctests, Clippy y diagnósticos sintéticos, pero el gate de continuidad falló por tres registros omitidos. Se restauran los cuatro registros juntos sin cambiar código, permisos, sesiones ni pruebas. Founder permanece honorífico; no concede autoridad. La interoperabilidad con Vault, misiones automáticas, beneficios VIP y cobros reales no están verificados. Marketplace y Automation tienen CI fallido y descarga de logs 404. README revisados: 2/2 (secciones pertinentes; sin cambios de instalación). No desplegar hasta confirmar CI compatible y pruebas de integración. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Auditoría previa a actualización: catálogo visible

CI principal 566f1b8 (47949187672) aprobado en sus cuatro trabajos, proveedor Baileys-Rust 129 pruebas aprobadas (47+64+18); verificación legacy aún en curso al revisar. Se detectan descriptores existentes de set menu/device/oficial/ping/eval fuera de las categorías visibles y Capture sin descriptor. Se registran bajo config/utils respectivamente, sin conceder permisos ni cambiar rutas; se corrigen metadatos de roles y Update y se añade regresión del catálogo. Pendientes funcionales conocidos: update Vault independiente, inventario/selección multisocket general, enlaces oficiales con refresco periódico/global, almacenamiento remoto Capture autorizado y render real HTML; no se declaran terminados. CI del nuevo SHA pendiente; no se despliega. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Nuevos comandos en confirmación posterior a Update

Tras reconexión autenticada y coincidencia del SHA candidato con la versión activa, el segundo mensaje de Update/Restart presenta Actualización completada, Bot reiniciado y un bloque Comandos nuevos con formato WhatsApp (negrita, cursiva y código). Compara las sintaxis de descriptores implementados en los árboles Git de las dos revisiones verificadas, no mensajes de commit ni fuentes modificadas localmente. Incluye nuevas variantes registradas, sin duplicados; máximo 16 y recuento restante, o aviso explícito si no hay novedades o no se puede comparar. Se registra all ping en catálogo. Reload, fallo, rollback, reinicio manual y progreso conservan sus rutas; no se afirma activación antes de verificar. Lectura del catálogo en worker con espera acotada, sin bloquear el resultado si falta historial. Pruebas unitarias añadidas; CI y WhatsApp real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Separación de alcance all y presentación full

Por corrección del propietario, `=/>full menus` es el único comando para enviar los formatos habilitados Classic, Web Rich y Buttons; no se admite `full menu`, ni los alias anteriores `all menu(s)`. Se conserva `menu all` para catálogo de comandos. `more` queda reservado sin función asignada. `all` se reserva como selector de sockets del chat; primera ruta habilitada: `=/>all ping [nivel]` solo en grupos normales, desde el mensaje vivo original, sin reenvío ni suplantación, con autorización, política y replay por socket. Los demás comandos all permanecen sin admitir hasta diseñar selección y coordinación; no se promete inventario completo ni exclusividad del ping ordinario. No hay fan-out a chats privados o a sockets desconectados. Se agregan pruebas de sintaxis y nivel predeterminado. CI y prueba con múltiples sockets reales pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Visualización de todos los formatos de menú

`=/>all menus` y `=/>all menu` envían Classic, Web Rich y Buttons disponibles desde una única consulta autenticada de `menu buttons`, conservando política del chat y replay. No cambian preferencias, reglas por dispositivo ni `menu all`, que sigue mostrando el catálogo de comandos. Se respeta el estado habilitado de HTML/Buttons, se informan envíos no confirmados sin afirmar render y no se reintentan tarjetas. Se cita el comando original en la primera respuesta y el resumen final; los envíos intermedios no llevan cita. Se agregan ayuda y prueba de alias exactos. CI principal de 2338f97 aprobado (47942743121); nueva revisión pendiente de CI y prueba WhatsApp. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Inspección y restablecimiento de reglas Device

`set device` y `set device list` muestran las cinco clases de dispositivo, incluidas las que heredan. `set device TIPO [menu]` consulta una clase; `set device TIPO menu inherit` conserva el restablecimiento individual. `set device reset` y `set device all menu inherit` eliminan todas las excepciones del socket con una escritura autenticada del registro device-menu-v1, sin modificar `set menu`. No se admite configurar `all` o `default` como segundo valor general. La autorización de Owner global, política del chat y replay se conservan. Se añaden pruebas puras de consulta, restablecimiento e idempotencia. CI principal de 26070a7: aprobado (47941892941); CI de esta nueva revisión pendiente. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Un único menú predeterminado

Por instrucción del propietario se elimina `set device default menu`: `set menu` sigue siendo la única configuración predeterminada del socket. Las reglas de dispositivo son excepciones explícitas; `inherit` retira una excepción. Las claves `default` antiguas se ignoran desde la lectura y desaparecen al guardar la siguiente modificación autorizada, sin perder las reglas específicas. Se actualizan ayuda, catálogo y prueba de admisión. También se aplican los siete cambios de formato reportados por CI de 3c80a11 (jobs 147054788703 y 147054788587). CI de esta nueva revisión pendiente; no recomendar actualizar antes de confirmar. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Link, directorio oficial y menú por dispositivo

`link` consulta la invitación actual del grupo (Owner global y permiso del SDK), el enlace corto Business registrado o el enlace privado PN si el SDK no identifica un perfil Business; no se deduce un número a partir de un LID. `link oficial [NOMBRE]` consulta el directorio autorizado. `set oficial NOMBRE [URL]` registra o sustituye y `set oficial delete NOMBRE` retira; enlaces WhatsApp únicamente, 12 entradas y límite Vault de 2048 bytes. Registro del grupo actual y refresco al consultar su enlace mediante segundo mensaje interno firmado, con verificación de autoridad y replay independiente. Se guardan en Vault-Matter cifrado por socket, sin fuentes ni datos privados en Git. No se automatiza recreación tras expulsiones o bloqueos, ni adición de usuarios; la pérdida de acceso no prueba eliminación. Pendientes: vigilancia periódica de enlaces, sincronización global, detección confirmada de eliminación y recuperación con autorización y reglas de plataforma; enlace Business automático no soportado por SDK. `set device TIPO menu MODO` configura por socket y `default` sirve de regla alternativa; detección estimada por ID y selección solo del menú sin argumento. Se corrige colisión del directorio temporal de pruebas de Baileys mediante contador atómico. CI y prueba real pendientes; no actualizar hasta verificar SHA. Música y wallpaper operativos, cita terminal y almacenamiento Capture remoto pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Power, device y tareas

Stop/stop full terminan únicamente Matter actual (Owner principal verificado por Vault); salida interna 80 se traduce a 0 tras cerrar conexión, preservando sesión. Suspend conserva conexión; hibernate pausa y libera caches de diagnóstico, no hiberna Linux. Start reactiva ambos. Tasks bot informa trabajos y tasks server (Owner principal) muestra hasta 12 nombres/PID/estado/RAM de procesos, sin argumentos ni entorno. Device estima formato del identificador de la cita. Primera respuesta normal y primera tarjeta citan el comando. Se aplican diez diferencias rustfmt del CI 47936538059. No se despliega ni se afirma CI aprobado. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Diagnóstico de admisión de mantenimiento y plazo IPC

El propietario informa Update bloqueado antes de iniciar mantenimiento. Se confirma desajuste de plazos: transporte IPC 4 s para update/restart/reload/capture, mientras Vault puede esperar 5 s por autorización; se amplía a 15 s para estas rutas, exec y status capture, sin reintento ni bypass de permisos. El aviso de mantenimiento distingue denegación, timeout, conexión local y respuesta inválida mediante categorías acotadas, registra duración sin datos privados. No se ha confirmado cuál causó el incidente del host. Se corrige además el fallo real de cargo fmt de f5f0688 en dos brazos match de whatsapp_bridge.rs según log CI 146945957341. No se cambia política Vault, sesión, compilación o supervisor. CI y host pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Capture: consultas directas y visualización explícita

El propietario informa que las demás consultas no funcionan y solicita visualizar código. Se elimina la dependencia de editar un placeholder para consultas Capture autorizadas; envío directo de texto al chat original. List admite páginas de 16 y diferencia perfiles/código; analyze acepta ID y compare admite dos IDs. `=/>capture show CAP-ID [página]` requiere Owner principal vía Vault, conserva fuente textual archivada sin render decorativo ni ejecución, páginas UTF-8 de hasta 1800 bytes y filtro de posibles credenciales. Para impedir divulgación entre grupos se guarda solo hash de ámbito del chat en nuevas capturas manuales de código; registros antiguos sin ámbito requieren nueva captura en el chat de origen. No se recupera fuente de perfiles automáticos ni se muestra fuente automáticamente. Los demás permisos, HMAC, replay, STOP, sesiones, límites y reacciones se conservan. Los errores de consultas autorizadas mantienen categorías acotadas. Regresiones de paginación, aislamiento y fuente añadidas; CI y prueba en WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Update: intervalo de edición ×15

Por instrucción del propietario, el intervalo nominal de edición pasa de 250 ms a 3750 ms (3.75 s). El indicador utiliza el nuevo intervalo y conserva duración con tres decimales y milisegundos. Se ajusta la regresión temporal. Se conservan el informe completo, ACK previo, suspensión de ediciones ante rechazo/timeout, ausencia de continuaciones durante progreso, notificación terminal, sesión y rollback. CI y prueba real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Update: una sola página de progreso sin spam

El propietario informa múltiples mensajes cuando falla la edición. Se separa Update del mecanismo de páginas Eval/Exec. Inicio directo con texto completo, no placeholder; los ticks de 250 ms solo editan la clave original autenticada cuando el ACK de la operación anterior llegó. Un rechazo, timeout de ACK de 5 s o ventana expirada congela las ediciones, sin crear continuaciones durante progreso. El resultado final intenta editar si es seguro; si no, se envía una sola copia completa nueva, que sustituye el aviso corto (evita duplicación). Si el resultado final fue editado y confirmado, se conserva una notificación nueva corta de éxito/error. Activación mantiene ACK obligatorio y solo una recuperación terminal directa si el informe editado fue rechazado; conserva confirmación Restart/Reload. No cambia sesión, Vault, permisos, compilación, porcentaje ni datos del informe. Prueba de estado ACK/rechazo/timeout añadida; CI y prueba real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Reparación del renderer de Capture

El propietario confirma status Capture operativo con 6 registros automáticos, pero capture/help/list/analyze reaccionan rojo y no muestran informe. Causa confirmada en código: `report_text` pide título Capture y `render_report_blocks` lo rechazaba por no figurar en el selector ni tema. Se registra el título y layout canónico, con regresiones del renderer compartido y proveedor en ambos estilos. Se acota la lista de rasgos de análisis conservando el total, para evitar límite de transporte; errores de consultas ya autorizadas muestran diagnóstico fijo y reacción roja, con log tipado sin datos privados. No se cambian permisos, grupos, reacciones de captura automática/manual, registros, sesión, Vault ni Update. CI y prueba real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Update subsegundo, datos completos y aviso terminal

El propietario solicita milisegundos y decimales sin quitar información, más mensaje nuevo al fallar. Se usa tick nominal 250 ms, duración exacta a tres decimales y milisegundos, sin cola de ticks ni progreso porcentual ficticio. Se conservan revisión activa/candidata, commits, archivos, cambios (máx. 5), etapa, compilación, sesión, verificación, política y bot durante la edición; datos Git pendientes hasta que FETCH termina y un worker bloqueante separado calcula metadatos acotados, sin afirmar activación. El resultado final conserva diagnósticos y pruebas. El aviso nuevo de error (y éxito sin reinicio) se envía al grupo de origen, no sustituye informe; restart/reload mantienen sus avisos existentes. Ediciones serializadas y rollover limitado a uno cada 10 s para no multiplicar mensajes tras rechazo; latencia efectiva depende de SDK/WhatsApp. Sin cambios de sesión, permisos, Vault, rollback o barrera ACK. Pruebas de formato y duración añadidas; CI y activación real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Barra de preparación de Update en vivo (1 s)

Por solicitud del propietario se incorpora una barra Unicode de diez celdas y porcentaje por hitos observados en el informe existente de `=/>update`: inicio/preflight 0%, fetch 20%, build 40%, snapshot 80%, verified 90%, informe de preparación verificada 100%. No se estima progreso de Cargo por tiempo; indicador de actividad giratorio y duración se actualizan con tick de un segundo (antes cuatro), sin acumular ticks perdidos. El progreso no retrocede ante lecturas vacías y conserva la última etapa al fallar, sin declarar 100%. El 100% se refiere a preparación, no activación; se conserva confirmación separada por ACK y reconexión, política restart/reload/manual, fallback de edición, sesión y rollback. El intervalo es nominal y depende de la latencia del transporte. Pruebas del render y límites añadidas; CI y prueba real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Capture: consultas en el grupo de origen

El propietario aclara que no usa chats privados: las funciones deben operar también en grupos. Se retiran las dos barreras de consultas privadas de Capture; `=/>capture` sin cita y `=/>capture help` muestran ayuda, mientras la captura citada y automática conservan exclusivamente las reacciones silenciosas. List/analyze/compare/info/test requieren Owner global autenticado y delete/captura manual mantienen Owner principal, HMAC y replay. Status autorizado responde con contadores en el chat de origen, sin enviar mensajes privados; usuario normal recibe estado general. Los informes explícitos de grupo son visibles para sus miembros: solo identificadores CAP opacos, rasgos normalizados, recuentos y estado, nunca fuentes, identidades ni secretos. No cambia el almacenamiento por socket, STOP, políticas, sesión ni ejecución estática. Regresión del selector ayuda/cita añadida; CI y activación en equipo de pruebas pendientes. Preferencia de trabajo del propietario: permitir funciones de consulta en grupos, sin exigir privados. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Capture silencioso por reacciones

El propietario define 🔵 detección, 🟢 procesado/guardado/adaptado, 🟡 advertencia, 🔴 error y 🟣 otras notificaciones. Se separan preparación validada y persistencia, con estado tipado. Las capturas autorizadas reaccionan únicamente al mensaje del comando, sin texto ni fallback, independientemente de configuración global; duplicado púrpura, perfil parcial o capacidad amarilla, error de almacenamiento rojo, verde solo tras guardar el perfil estático. Denegación previa permanece silenciosa; consultas privadas deliberadas mantienen informes de metadatos. No se ejecuta ni integra automáticamente código ajeno ni se afirma render. CI principal ba2ecd1 (47878958164) success; CI nueva revisión y activación en equipo de pruebas pendientes. README revisados: 2/2 (sin cambios de instalación). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Capture predeterminado y primera versión Rust

El propietario solicita guardar también código sin bloques Markdown, desde cualquier chat admitido, y priorizar la primera versión funcional del ecosistema Rust hasta que MSEL sea estable. Capture reconoce texto de código en una respuesta explícita autorizada, sin necesitar subcomando code, y conserva sus filtros y límites; no recopila automáticamente código de terceros ni ignora la política de chat. Agrega status privado e inventario combinado de rasgos estáticos, sin exponer fuentes ni ejecutar código. Se aplica el diff exacto de rustfmt del job 146836718527 (guard de ID). CI y activación real siguen pendientes; no se modifica sesión ni transporte. Ver docs/references/MATTER_CAPTURE_ENGINE.md. README revisados: 2/2 (revisión de secciones actuales). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Matter Capture Engine y verificación de HTML

El propietario aporta capture base.zip, extracto Go de equipo de pruebas .ext, y solicita Capture privado para comparar mensajes y código autorizado. Se implementa un módulo Rust propio, no se redistribuye el ZIP. Capture se autoriza exclusivamente mediante Vault primary owner, firma y replay; acepta respuesta directa del mismo chat, evita vista única, efímeros, ediciones y medios. Cache RAM de perfiles Rich 120/15 minutos, archivo privado por socket 0700/0600 con 128 registros, límites de código y filtro conservador de posibles secretos. Se guardan rasgos conocidos y fragmentos textuales solo con comando capture code y autorización del autor; no se devuelve contenido, no se fusiona ni ejecuta código, test es análisis estático. No hay cifrado adicional ni sincronización Vault; Vault autoriza. Análisis de similitud y combinación de rasgos, no de fuentes ejecutables. Registro técnico docs/references/MATTER_CAPTURE_ENGINE.md. SHA f3b7399: gate formato fallido; se ajusta formato y se restaura continuidad atómica. SHA 8c0b850: CI proveedor, Windows y pruebas núcleo aprobados, gate documental fallido; HTML todavía no visible según propietario. No se desactivan pruebas, no se cambia sesión ni se despliega automáticamente. CI de esta revisión y verificación real pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]. Referencia técnica: equipo de pruebas.

## 2026-12-07 — Diagnóstico separado Embedded Screen

El propietario aporta registro equipo de pruebas con SHA activo b346aa717f16f2d2139ba2899039044eed64bfbc y múltiples PARTICIPANT_RECEIPT bajo HTML_NATIVE. No prueba render ni distingue hoja de HTML nativo porque ambas acciones comparten etiqueta. Se separa HTML_SHEET para Eval Rust y JS, se informa formato en respuesta y SDK_RETURNED en consola al correlacionar envío propio. Se añade regresión de rechazo correlacionado; sin cambiar payload, identidad, permisos, sandbox, sesiones ni transporte. La causa visual permanece sin confirmar; CI y prueba real de esta revisión pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Verificación Embedded Screen y continuidad

El propietario informa que la prueba aún no funciona, sin reporte de Eval ni ACK de esta revisión. CI b346aa7 (47856679468): proveedor LuferOS offline 45 + 44 + 18 pruebas aprobadas, incluidas embedded_sheet_wire_payload_preserves_schema y validates_action_boundary; Windows y núcleo aprobados; gate documental fallido por AGENTS.md y DECISION_LOG.md omitidos. Se completa el registro, sin alterar transporte, permisos, sesión ni afirmar render. Próximo diagnóstico: confirmar SHA activo, salida del Eval y ACK/recepción de la hoja. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-06 — Control de compatibilidad AIRich con alternativa textual

El propietario confirma aviso de mensaje no compatible para HTML y logs SERVER_ACK y PARTICIPANT_RECEIPT en ambas variantes. Se incorpora una subrespuesta textual real y fija exclusivamente al control Eval JS AIRich, para distinguir si el cliente interpreta el fallback aunque no interprete HTML. Las rutas test html, test html native, menú y Eval Rust conservan el perfil previo como controles. No se atribuye identidad externa, no se generan pruebas de firma ni se modifica el transporte de seguridad. El fallback no garantiza compatibilidad ni render; si el cliente rechaza el contenedor completo, permanece el informe de texto ordinario. Se agrega regresión offline de preservación de submensaje al serializar el perfil Rich compatible. CI de fb44dcf: success (Matter-Base Rust verification). Respaldo original intacto. CI de esta revisión y prueba real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-06 — Diagnóstico AIRich después de importación exitosa

El propietario confirma Eval JS e importación AIRich funcionales pero el HTML mínimo no aparece. No se confirma aún si la acción fue rechazada, el SDK retornó sin ACK, o el cliente no renderizó. Se añaden etapas explícitas de validación, envío y retorno SDK en Eval AIRich; el timeout y la deshabilitación HTML se distinguen de parámetros inválidos. Se mantiene el perfil experimental de presentación, sin ampliar confianza, identidad, permisos ni sandbox. Respaldo anterior: backup/rich-metadata-before-rich-compatible-20261206. CI de 7493038: proveedor offline, Windows, formato, pruebas y Clippy del núcleo aprobados; gate de continuidad fallido (run 47721465056). Esta revisión registra continuidad; compilación y prueba real pendientes. README revisados: 2/2 (raíz y proveedor Baileys-Rust). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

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

## 2026-12-01 — Reparación de permisos Eval

El log del propietario muestra IPC DENEGADO antes de ejecutar JavaScript. Se elimina el opt-in y las listas de JID/ grupo del Eval; exclusivamente owners globales activos (principal/secundario) verificados por Vault, en chat habilitado. No hay elevación para admins ni fallback local. Se reconoce el verbo en consola sin imprimir código. Prueba negativa del bridge sin autoridad Vault añadida. CI del commit previo: compilación, tests y Clippy del núcleo pasan, verificación de continuidad falla; se actualizan los cuatro documentos. CI del nuevo commit e equipo de pruebas pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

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

## 2026-12-01 — ACK y diagnóstico privado de mantenimiento

Se registra la separación de ACK Row/UI/Legacy y de html native; el informe completo de Update precede al reinicio y exige ACK correlacionado. Base genera diagnóstico estructurado privado sin datos de sesión ni logs brutos para el uploader aislado de Vault-Matter. CI del ACK aprobó compilación y pruebas offline; falló el requisito de continuidad, corregido en esta revisión sin omitir el gate. Se añaden pruebas del exportador al workflow. Activación real y despliegue de Vault pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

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

## 2026-11-29 — Set contextual y verificación obligatoria

El propietario solicita que =/>set sin cita en grupos consulte el chat; cita del propio socket consulta --mod y cita de otro participante consulta su estilo personal mediante la identidad verificada y Vault. El socket exige owner local u owner global verificado. El chat muestra bot, origen, antis, cantidad de dominios, estilo y prioridad. En privado se conserva el resumen previo; --chat selecciona explícitamente el chat. No se amplían permisos de escritura ni se enumeran identidades de otros owners. Sin registro de otros sockets, una cita de otra cuenta se trata como participante. Se aplican las tres diferencias exactas de rustfmt del CI 46329788341, job 141556710770, y se corrige la omisión de los cuatro documentos obligatorios en las revisiones anteriores; no se desactiva ningún gate. El CI de d256cc2 aprobó formato, check, pruebas y Clippy, pero rechazó continuidad. README revisados: 2/2. Nuevo CI y prueba real pendientes.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Reparación de gates del diagnóstico de actualización

Se aplica la diferencia exacta de rustfmt del proveedor (CI 46284316628, job 141413369646, maintenance.rs:511). El núcleo de 7e9834b superó formato, check, pruebas, Clippy y smoke de proveedor; Windows y Baileys aprobaron. El gate final de continuidad (CI 46284316615, job 141413369733) rechazó la ausencia de tres documentos obligatorios en ese commit; se actualizan los cuatro registros de continuidad sin desactivar el gate. Quedan vigentes el Pong compacto con símbolos, nivel 2 de fábrica, set ping 1–4 persistido por socket en Vault y diagnóstico seguro por etapa en Update/Restart. No se cambian permisos, sesión, pairing, transporte ni mediciones. Nuevo CI y activación real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Ping: cuatro niveles definitivos

Por solicitud del propietario se reduce =/>ping a cuatro niveles. Nivel 1 TOTAL; nivel 2 Socket/Process/Local/Send y TOTAL; nivel 3 añade Anti y Prep; nivel 4 añade estados ACK no observado y edición excluida. =/>ping sin argumentos y detalle equivalen al nivel 4. Nivel 5 ya no se admite. Se conserva =/>ping quick para comparación local sin edición; prefijo único =/>. Sin cambios en métricas, curva porcentual, estilo, permisos, sesiones ni seguridad. Se retira la plantilla intermedia redundante y se actualizan las pruebas. CI y prueba real del nuevo commit pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Ping: cinco niveles de detalle

Por solicitud del propietario se amplía =/>ping a cinco niveles con el único prefijo =/>. Nivel 1 TOTAL; nivel 2 Socket/Process/Local/Send y TOTAL; nivel 3 añade Anti; nivel 4 añade Prep; nivel 5 añade estados ACK no observado y edición excluida. =/>ping sin argumentos y detalle equivalen al nivel 5. =/>ping quick conserva la medición local sin edición para comparación diagnóstica. Todos los niveles conservan los valores reales disponibles, porcentajes, alineación y estilo Matter; las fases internas no instrumentadas no se inventan. No se cambia la ruta autenticada, permisos, sesiones ni seguridad. Se añaden pruebas de niveles, rechazo de argumentos inválidos y presentación; CI previo 0011516 aprobado en núcleo y proveedor. Nuevo CI y prueba real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Regla de prefijo único para controles Matter

Por instrucción expresa del propietario, usar exclusivamente =/> para los comandos de control de Base-Matter; no presentar ni admitir alias de Ping con punto. Esta regla sustituye decisiones anteriores de alias .p y .ping. =/>ping sin argumentos equivale a =/>ping 3 (detalle), 1 muestra TOTAL y 2 el resumen general. =/>ping quick conserva explícitamente la medición local anterior sin edición, para comparación diagnóstica. No cambiar permisos, sesión, seguridad ni curvas porcentuales. Pruebas de aceptación del prefijo y rechazo de alias añadidas; CI del nuevo commit pendiente. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Ping: tres niveles y alineación

Por solicitud del propietario, .ping 1 muestra solo TOTAL, .ping 2 Socket/Process/Local/Send y TOTAL, .ping 3 equivale a .ping sin argumentos y conserva Anti, Prep, ACK y edición excluida. Se aceptan los mismos niveles con .p y =/>ping; sin argumentos estos dos conservan el Pong rápido anterior. Alias de Ping insensibles a mayúsculas, argumentos exactos. Los niveles 1–3 envían una plantilla breve de medición y editan el mismo mensaje tras retorno correcto del SDK; si falla la edición puede permanecer la plantilla inicial, no se envía otro mensaje ni se inventa TOTAL. Las etiquetas decorativas usan guías de puntos uniformes y los números normales espacios de cifra U+2007 con ancho mínimo para alinear decimales y porcentajes; WhatsApp usa fuentes proporcionales, la alineación visual exacta depende del cliente. Se conserva curva porcentual, seguridad, sesiones y estilo none. Pruebas de niveles y alias añadidas; CI previo 6c9ebe3 aprobado en núcleo y proveedor. Nuevo CI y comprobación real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Ping detallado: tipografía mixta

Por solicitud del propietario, se conserva la tipografía Matter exclusivamente en encabezado y etiquetas de .ping. Los valores después de los separadores se representan en texto normal: números ASCII, ms, porcentajes, N/A y estados después de dos puntos. No se aplica negrita adicional a dichos valores; TOTAL conserva su última fila y etiqueta destacada. Se retira el conversor de dígitos decorativos y se actualizan las pruebas de presentación. Se conservan las siete categorías de color, la curva porcentual, el modo rápido, el estilo none, el transporte, las mediciones, la seguridad y la sesión. CI del proveedor anterior 46234264011 aprobado; núcleo anterior aún en ejecución al revisar. Nuevo CI y prueba real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Ping: índice porcentual continuo y tipografía Matter

Se sustituye la escala 1/5 por un índice orientativo de 0.0–100.0% con interpolación lineal y siete colores. TOTAL, IPC, local y envío: puntos (ms, %) 0/100, 1/98, 10/85, 25/70, 50/55, 100/40, 250/20, 1000/0; proceso y Anti normalizan 2 ms a 10 ms, preparación 0.5 ms a 10 ms. Colores verde >=95, azul >=80, violeta >=65, amarillo >=50, naranja >=30, rojo >=10, negro <10; gris/blanco N/A sin puntuación. No es porcentaje de disponibilidad ni reducción medida, no se promedian fases. Se conserva el marco original, negrita matemática en etiquetas, números y unidad del modo Matter, y ASCII en estilo none. TOTAL sigue al final; ACK no observado y edición excluida. Se reemplaza el test que falló rustfmt en CI 46233939404 (job 141255648640); núcleo anterior aprobado. Se añaden pruebas de interpolación, límites, colores y tipografía. Sin cambios en permisos, cifrado, sesión, transporte o mediciones. Nuevo CI y prueba real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Pong detallado: estilo original y escala por fases

Por solicitud del propietario, .ping abre el diagnóstico detallado; admite también .ping detallado/detail/detalle. .p y =/>ping conservan el modo rápido; las variantes detalladas se normalizan antes de firmar. Se conserva la decoración original de Matter, con TOTAL callback→retorno SDK como última fila destacada. Cada fase medida recibe una puntuación orientativa de 1 a 5 (5 verde, 4 azul, 3 amarillo, 2 naranja, 1 rojo); presupuestos iniciales en ms, límites inclusivos 5/4/3/2: IPC y local 5/15/30/60; proceso y Anti 1/5/15/30; preparación 0.5/1/3/10; envío SDK 50/150/350/750; total 60/200/400/850. No se promedian puntuaciones ni se interpretan como SLA. Anti no aplicable en privado y ACK no observado no reciben puntuación; Anti grupal incluye la ruta de observación dentro del proceso. Edición excluida. Pruebas de alias, límites, estilo, total final y N/A añadidas. CI del commit previo 7b5364c: proveedor y núcleo aprobados; nuevo CI y prueba real pendientes. Sin cambios en sesiones, Vault, permisos ni transporte. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-29 — Ping: diagnóstico por fases y alias

Se conserva =/>ping como ruta rápida y .p como alias exacto. =/>ping detail y =/>ping detalle (también .p detail/detalle) se normalizan antes de firmar al mismo comando de solo lectura: mismos permisos, Anti, antirreplay y política de chat. El proveedor mide con reloj monotónico IPC, procesamiento local (Anti incluido), preparación, retorno del SDK y callback→retorno original; la consola registra las fases incluso en Ping rápido cuando DIAG está habilitado. En modo detalle solamente se intenta editar el Pong original una vez tras un retorno correcto del SDK, sin mensaje adicional ni reintento. El SDK no certifica ACK del servidor ni entrega/render; se muestra ACK WA no observado. La edición se excluye de las mediciones. Sin cambios en transporte, sesiones, Vault, claves o persistencia. Las fases internas del SDK, cola anterior al callback y ACK requieren instrumentación adicional; no se inventan tiempos. Se añaden pruebas de normalización, formato y semántica. Compilación, CI y mediciones reales pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Selector Baileys con comprobación offline

El selector distingue ADAPTER_OFFLINE de LIVE_DISABLED. --provider baileys --check-only ejecuta únicamente pruebas locales Node del adaptador; run/build-only quedan bloqueados, sin conectar ni tocar Vault o sesiones. El adaptador valida tipos de identidad explícitamente. Las pruebas del proveedor y selector se ejecutan en un job CI independiente, sin instalar upstream ni esperar la compilación Rust. CI del commit anterior 9a8d210: pruebas offline, selector, Rust Linux y Windows aprobados (run 46227874198); verificación del nuevo commit y despliegue pendientes. No afirmar render HTML ni conexión. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Adaptador Baileys-next, fase 2 offline

Se fija LuferOS/Baileys-next 7.1.1 (15b5391f95cdae75711f961a32224b6a9c4d8f33), upstream MIT, Node >=20, con puente whatsapp-rust-bridge 0.5.4. Se implementa providers/whatsapp-baileys/src/adapter.mjs: firma HMAC v1 compatible con el vector Rust, cliente TCP loopback con EOF y límites, interpretación de ACK, adaptación de messages.upsert a status/menu classic de chat propio PN exacto. Pruebas Node sin dependencias externas y CI; resultados pendientes. No se ejecuta npm install, no hay lock de dependencias transitivas ni bootstrap de sesión; el adaptador requiere socket autenticado e inyectado. No se habilita arranque real, no se reutilizan credenciales Rust, no se implementa autorización de grupos o cambios remotos todavía. Se conservan supervisor, Vault, pairing y archivos del proveedor Rust. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Selección local de proveedores, fase 1

Por decisión del propietario, se conserva WhatsApp-Rust como transporte predeterminado y se prepara una entrada separada para Baileys-next de LuferOS. El lanzador Cargo delega en scripts/matter-provider.sh; sin argumentos conserva el supervisor Rust, --check-only/--build-only conservan las verificaciones. --provider rust selecciona Rust; --provider-status/--provider-list muestran selección y disponibilidad del código, no conexión activa. MATTER_WA_PROVIDER es una elección local por proceso, no una preferencia persistente. Baileys se rechaza antes de tocar sesión o Vault hasta integrar y verificar su adaptador; ningún fallback silencioso. No hay comando remoto =/>provider todavía. Los archivos del proveedor Rust quedan intactos y el snapshot de investigación HTML es 4398949d4a131a9fe44492c0e76893adcfc4a41f. Pruebas offline del selector con dobles de lanzador aprobadas localmente; CI completo, compilación y despliegue pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Registro persistente de compilación y reparación HTML

CI 46224861076 (job 141227513358): aplicados los dos diffs exactos de rustfmt en main.rs. CI 46224861067: restaurados los cuatro registros de continuidad. Se registra stdout/stderr de --build-only en ~/.local/state/base-matter/build-logs/latest.log y se conserva last-failed.log tras fallos, incluso si una compilación posterior resulta correcta. Se preserva el código de retorno de Cargo y tee, los gates y la recuperación. El supervisor intenta verificar una revisión nueva también al arrancar manualmente tras git pull; no registra sesión, Vault ni tráfico WA. Directorio 0700, archivos privados. Render Android y nuevo CI pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Formato de selección del socket

CI 46223216595: rustfmt rechazó dos líneas en src/whatsapp_bridge.rs y tests/whatsapp_bridge.rs. Aplicados literalmente ambos diffs del job 141222359347. Proveedor 46223216551 y Windows stable correctos. El servidor recuperó 112de90 por el gate de formato. Sin cambios semánticos, sin omitir gates ni alterar sesión, Vault o recuperación. CI nuevo pendiente; ambos README revisados.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Selección explícita del socket en grupos

El dueño del socket conserva autoridad directa local; un administrador WA o owner global externo solo modifica bot on/off/inherit del grupo al responder a un mensaje del bot de ese socket. Se compara la identidad PN/LID propia de la sesión con el participante de la cita y el chat, sin aceptar una mención como autorización de cambio. Una mención al propio bot sin cita o un comando sin destinatario devuelve instrucciones al administrador verificado sin mutación; otros destinatarios se ignoran. El HMAC distingue admin-reply, admin-help y reply; no concede roles ni acceso a otros sockets. La cita se valida por metadatos, no por búsqueda histórica del mensaje. Se aplica también el diff de rustfmt del CI anterior en activation.rs. No se altera la precedencia existente de las demás configuraciones, Vault, HTML ni sesión. CI y prueba multibot pendientes; README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Reactivación de grupo y diagnóstico de Owner global

El propietario reporta bot on ignorado en otros grupos y rango Matter sin verificar. La admisión de grupo tiene una excepción exacta para bot on/off/inherit (y alias existentes): dueño de socket, owner global verificado en Vault o administrador WA atestiguado mediante metadatos del grupo y HMAC. La operación queda limitada al grupo actual, registra el actor real y no despierta un socket apagado ni modifica políticas globales; los demás comandos permanecen silenciados. El diagnóstico local consulta Vault también para comandos ignorados autenticados, y el proveedor acepta el rango en ACK ignorado válido sin convertirlo en éxito. Sin cambios en sesiones, claves, roles ni transporte HTML. CI y prueba real pendientes; README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Verificación de navegación Web sin NativeFlow

CI del proveedor 46219181958: formato y compilación correctos, 13/14 pruebas UI correctas; la prueba each_mode_links_only_to_the_other_two_and_roundtrips todavía exigía construir NativeFlow para Web. Se corrige el contrato: Classic/Buttons conservan dos destinos, Web se resuelve como RichResponse sin conversación, texto extendido ni InteractiveMessage. Se conserva la prueba explícita de rechazo de Web/modern por NativeFlow. No se omiten gates ni se modifica el transporte, la sesión o Vault. El supervisor puede recuperar un ejecutable anterior ante un fallo de pruebas; comprobar MATTER_RUNTIME antes de probar. Nuevo CI y render Android pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Menú Web exclusivamente Rich HTML

El propietario confirma que Android solo muestra el aviso de NativeFlow, aunque el proveedor registra HTML:OK. Se elimina la segunda navegación y todo aviso textual de Web, tanto en envío aceptado como en fallo, timeout o HTML desactivado. La ruta Web termina antes de Classic/Buttons y el constructor NativeFlow rechaza explícitamente web/modern. El selector nativo sigue disponible en Classic y Buttons; el render HTML no se presume confirmado y los errores quedan en consola. Prueba de regresión sustituye la expectativa anterior de aviso. No se modifica el envoltorio experimental, Vault, permisos ni sesión. CI y prueba Android pendientes; README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-28 — Rich HTML: sección inline y correlación real

Comparado con GamesWhats (src/html-transport.ts, blob 8c338dd7782a88c7724571d305bb60a0872ef842), Casileys y waproto 0.7. El envío experimental usa una sección inline con tipos JSON explícitos, ID propio correlacionado en BotMetadata y secreto de mensaje aleatorio de 32 bytes. No duplica HTML en embedded_screens (se conserva en la vista previa offline) ni codifica Base64 dos veces: protobuf bytes recibe JSON UTF-8. No se atribuye JID de Meta AI ni se falsean reenvíos; permisos, flags, fallback, sesiones y Vault intactos. Pruebas de correlación, unicidad, sección única y límites. Referencias: https://github.com/Gh0stDeveloper/GamesWhats y https://github.com/kyleee-max/casileys. La aceptación y el renderizado del formato sin procedencia ajena no están confirmados; compilación y prueba Android pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-27 — Mantenimiento remoto supervisado

`=/>update` y `=/>restart` admiten exclusivamente owners globales comprobados en Vault en cada comando, con firma, antirreplay y política de chat vigente. Sin argumentos, sin shell remoto ni URL elegible. El supervisor local `bash scripts/matter-supervised-run.sh` arranca desde la compilación verificada; `restart` reinicia controlador y proveedor con la misma sesión; `update` detiene ambos, actualiza solo alpha por fast-forward desde origin y ejecuta todos los gates antes de reanudar. Ante fallo queda detenido y no se solicita pairing. No reinicia Vault ni otros sockets/servidores. El proveedor confirma inicio de mantenimiento, no su finalización; un ACK de transporte no prueba visualización. Sin supervisor los comandos no detienen el proceso. CI y prueba real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-27 — HTML acotado y estilo efectivo del proveedor

El IPC adjunta el estilo efectivo de Vault únicamente tras admitir comandos de menú/Pong y respuestas generadas por el proveedor; `none` elimina el marco de Pong y los informes del proveedor y conserva HTML sin decoración en Web. Se conserva Matter como fábrica, las mediciones reales y los permisos existentes. El JSON RichResponse mantiene su jerarquía experimental y usa HTML compacto cuando duplicar el layout completo excedería el presupuesto de 16 KiB; el aviso independiente no afirma que un timeout haya sido aceptado ni que el dispositivo haya renderizado. Se añaden pruebas de HTML largo, HTML sin tema, ACK y botones. No se activa pairing ni se publica un servidor web. Android, compilación y CI pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-27 — Menú Classic, Web y estilo Matter independientes

`menu classic` vuelve a identificar el menú textual; `menu web` (alias `modern`) identifica Rich HTML y `menu buttons` las tarjetas nativas. `menu matter` y las selecciones antiguas siguen funcionando como compatibilidad de solo lectura. `set menu classic|web|buttons` selecciona el formato predeterminado; las preferencias anteriores conservan sus valores de almacenamiento y `set style matter|none|inherit` sigue seleccionando el tema visual, no el transporte. El proveedor ofrece un selector de formatos con cuerpo visible para Web, sin presentar texto Classic como HTML; si el transporte falla o el cliente ignora RichResponse, el aviso ofrece `=/>menu classic`. No se considera verificada la visualización por un ACK. No se modifican permisos, Vault, sesiones ni claves. Compilación, CI y prueba real de Android pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Consola Matter compacta sin contador repetido

Por solicitud del propietario, el evento correlativo aparece únicamente en el encabezado; usuario e ID comparten fila y WA/Matter comparten otra con colores semánticos independientes. IPC conserva latencia, resultado y duración; TX conserva sus etapas; Vista WA: sin verificar conserva la advertencia de entrega no visualmente comprobada. No se reducen ni amplían permisos ni se cambia identidad, Vault o sesión. Pruebas de filas compactas y rangos añadidas/ajustadas; CI, formato y ejecución real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Rangos WA y Matter independientes en consola

Por solicitud del propietario, la terminal muestra Rango WA, Rango Matter e ID en filas independientes de la plantilla compartida. El rango WA procede de metadatos del grupo; Matter muestra Owner global únicamente con ACK positivo del controlador, Owner socket cuando corresponde o Sin verificar si no hay confirmación. No se confunde ausencia de confirmación con ausencia de autoridad global. No se cambian permisos, resolución de identidad, autenticación, sesiones ni Vault. Prueba de regresión añadida; compilación, CI y comprobación de la identidad real en equipo de pruebas pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Rango global verificado en consola

El proveedor ya no imprime el rango antes de recibir el resultado IPC. Con MATTER_WA_DIAG=1 el controlador comprueba nuevamente la firma HMAC del remitente de un comando admitido o denegado y pide a Vault una confirmación actual, con timeout de lectura/escritura diagnóstico de 250 ms. El ACK local opcional global_owner_verified=true solo cambia la etiqueta de consola a Owner global, con prioridad sobre Owner socket y Admin WA, sin alterar la aceptación o denegación del comando. Nunca se consulta para observaciones Anti, mensajes ignorados o duplicados, nunca se incluye el rango en la respuesta WhatsApp, no se cachean owners ni se confía en nombres. Los dos owners globales son pares. Si Vault no confirma el JID exacto, se conserva el rango local, no se afirma que el actor carezca de rango global. La resolución PN/LID de terceros y la mutación de roles no cambian en este checkpoint; verificar las identidades reales por separado. Pruebas de parsing de ACK y precedencia añadidas; CI/formato/compilación y prueba real pendientes. No se toca la sesión ni el servicio instalado. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Formato de la lectura offline de Vault

Se aplican los ocho diffs exactos de rustfmt del job 140260885962 (badf5fe), sin omitir las pruebas. Nuevas comprobaciones pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Respuestas cerradas y lectura cifrada fuera de línea

Por decisión del propietario, las respuestas individuales usan el cierre Matter completo; solo menús conectados y terminal conservan sus marcos independientes. El cliente de configuración Vault mantiene instantáneas XChaCha20-Poly1305 de las lecturas/ACK confirmados para estilo, idioma, modo y Anti, con clave derivada de la credencial local mediante HMAC, contexto vinculado al cliente/tenant/bot/socket/registro, ficheros privados y sustitución atómica. Solo se consultan ante socket ausente o conexión rechazada; no ante denegación, permisos, autenticación inválida ni corrupción. Las ausencias confirmadas también se registran. El comando de estilo identifica lecturas en caché y ausencia de copia; no se inventa un valor guardado. Las escrituras siempre usan get/put o global_style_set en vivo, sin cola offline. No se cachean owners, permisos, secretos, credenciales ni health. El arranque permite modo offline solo para servicio no alcanzable, conservando controles de identidad, sesión y archivos privados; un handshake denegado con socket alcanzable sigue bloqueando. Las lecturas offline pueden estar desactualizadas, y necesitan copia previa; CI y prueba de servidor pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Formato CI de configuración Vault

Aplicados exactamente los diffs de rustfmt de los jobs 140247506586 y 140247505975 del SHA fd534ff. No se desactivan validaciones ni se modifica la política de configuración. Nuevos CI pendientes; README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Configuración en Vault y estilo Matter por ámbito

Decisión del propietario: todos los `set` y las configuraciones persistentes pertenecen a Vault-Matter; nunca confirmar como guardado un cambio local no sincronizado. `status` utiliza el cierre completo del tema Matter. El nombre público `classic` se retira de estilo y selector de menú; las preferencias SQLite históricas se traducen al nombre Matter cuando se abren, sin alias público. `set style [matter|none|inherit]` acepta ámbitos de chat, `--mod` (socket), `--global` (ecosistema); las escrituras de grupo exigen admin WA verificado por metadatos frescos o propietario autorizado, las del socket dueño/global y las globales un owner verificado en Vault. Precedencia chat > socket > global. El marcador interno está firmado por HMAC y no autoriza otros comandos. Vault alpha 435e982 añade lectura/escritura global. Las preferencias visuales (estilo, idioma, modo) y las reglas/listas Anti operativas de chat/socket usan registros Vault cifrados con revisión; sin Vault se rechazan escrituras, no hay persistencia local alternativa. La base de menú de producción se mantiene en memoria para la interfaz de render; archivos SQLite antiguos no se borran ni se importan automáticamente. Los permisos de roles globales siguen en Vault; las mutaciones de roles locales siguen bloqueadas en el controlador WA sin registro autorizado. Persisten pendientes: migrar preferencias antiguas de menú/Anti a Vault de forma controlada, configuración global Anti/idioma/modo, activación y políticas de bot/socket, auditoría y configuraciones de otros componentes. No se afirma migración integral del ecosistema. CI, revisión rustfmt y prueba real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Identidad oficial: estilo Matter

El propietario corrige la nomenclatura: el estilo visual propio es Matter, no Classic. `templates/menu/theme.json` declara `theme: matter`, `matter_frame` y `matter_templates`, con consola independiente en el mismo archivo. `set style matter|none` es la interfaz oficial; `classic` y `default` siguen admitidos por compatibilidad y el valor histórico SQLite `classic` se conserva para no migrar preferencias innecesariamente. El modo de presentación `menu classic` permanece separado del nombre del estilo. Los veinte layouts unificados conservan contenido y símbolos. Se aplican exactamente los dos diffs de rustfmt del proveedor registrados por CI de fcf6f63; el CI de núcleo de ese SHA completó pruebas y Clippy pero falló por omisión de los cuatro documentos de continuidad, corregida aquí. Nuevos CI pendientes; no se omiten validaciones. HTML experimental, permisos, sesiones y Vault sin cambios. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Consola como referencia oficial del estilo Classic

El propietario prefiere el diseño de la consola y exige que su presentación también proceda de la plantilla. templates/menu/theme.json define el emblema único, prefijo del encabezado, ramas, líneas, cierre conectado con ✦ y conector centrado. Console, menú Classic y marco de control usan el mismo cierre conectado. El prefijo de las filas de comandos se comparte con las ramas de consola; las secciones informativas conservan su estructura y Pong su cierre histórico 🌀. La paleta ANSI, etiquetas y distribución de los datos de consola ahora también están en el JSON; la lógica solo selecciona colores semánticos y aporta datos. No se emiten secuencias ANSI en WhatsApp. Se aplicaron las cinco diferencias únicas de rustfmt de los CI del núcleo y proveedor del SHA 50905c6; también se adaptaron las dos aserciones del catálogo que exigían el cierre y conector antiguos, verificando su composición mediante la plantilla compartida. No se desactivan pruebas. CI nuevo pendiente; verificar ambos workflows antes de declarar aprobado. Cambiar las plantillas exige recompilar; se mantiene la alineación de dos celdas del emoji. No se modifican permisos, sesiones, Vault ni MSEL. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Plantilla clásica compartida y centrado del emblema

El propietario exige que los cambios de plantilla se propaguen a los consumidores del diseño clásico. La fuente común de adornos es templates/menu/theme.json (classic_frame y decoration); src/classic_template.rs la expande antes de insertar datos y se comparte con el proveedor autónomo. Menú Classic dinámico, menú de control heredado, marco de control, marco de mensajes, Pong y consola consumen esos componentes. Los layouts propios declaran contenido y estructura; los datos no se reinterpretan como adornos. El cierre conectado y el conector se centran en columnas 4–5, contando desde 1, suponiendo un emoji de dos celdas. Se añade el mismo patrón de ramas del menú a la consola. El menú plain y temas personalizados no se modifican. Los binarios deben recompilarse al modificar la plantilla; no hay hot reload. No se cambian permisos, Vault, MSEL ni sesión. El CI del SHA 53687dc aprobó ambos workflows; el nuevo cambio requiere verificación de formato, compilación y render real en SSH/WhatsApp. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Pong oficial Matter-Bot en el control WhatsApp

Solicitud del propietario: utilizar la plantilla exacta de docs/MATTER_BOT_PING.md en =/>ping. El proveedor muestra un solo Pong con Socket (RTT IPC local autenticado), Process (verificación local más procesamiento posterior al ACK, sin consulta diagnóstica) y Total (suma), medidos con reloj monotónico y tres decimales; excluye el formateo y envío posteriores. No equivale a RTT remoto de WhatsApp. Se evita el marco Control adicional únicamente para este Pong; otros comandos conservan sus temas. Solo un ACK aplicado permite responder; en chat apagado ping permanece silenciado, sin modificar admisión, permisos, Vault ni sesión. El futuro #ping del bot sigue separado. Prueba exacta del marco y valores añadida. CI del SHA 9eb25de aprobado en núcleo y proveedor; CI nuevo y prueba real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Identidad visual Matter y formato del proveedor

El propietario solicita conservar el símbolo 💠, la tipografía 𝗠𝗮𝘁𝘁𝗲𝗿 y el marco original de consola. Se restauran el encabezado, las líneas │·♪· y el cierre ╰─╮╭────⟨ ✦, manteniendo los límites, rangos verificados y colores de la consola compacta. Se separa el rango del nombre para reducir desbordamientos. Aplicadas las ocho diferencias exactas de rustfmt del CI del proveedor para a6c52e3, incluida la aserción reportada en equipo de pruebas. CI del núcleo de ese SHA aprobado; proveedor bloqueado en formato antes de compilar. Nuevo CI pendiente; no se modifica la admisión, las sesiones ni Vault. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-26 — Consola compacta de comandos para SSH

Por solicitud del propietario, MATTER_WA_DIAG=1 muestra encabezado con evento y hora UTC, origen, comando con argumentos de vocabulario permitido (máximo 24 caracteres), usuario hasta 18 caracteres, grupo hasta 20, identificadores abreviados, rango del socket verificado por el proveedor o administrador/miembro de WhatsApp según metadatos; el rango global Vault no se infiere y queda sin verificar cuando no hay dato. ANSI brillante por campo y resultado, sin ANSI con NO_COLOR, TERM=dumb o salida no TTY. IPC/TX separados y acotados; aceptación no confirma visualización en el teléfono. Tokens desconocidos y argumentos sensibles se ocultan; no se registran cuerpos ni secretos. No se cambian permisos, comandos, menús, sesiones ni Vault. El CI anterior 061908a pasó pruebas Linux/Windows y Clippy del núcleo y proveedor; falló exclusivamente el gate documental por no actualizar los cuatro registros obligatorios. Este commit los actualiza y conserva la política status-only. Nuevas pruebas y render real pendientes. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-25 — Rustfmt del catálogo compartido

CI del SHA 0a2b1e6 y servidor equipo de pruebas detuvieron el arranque en formato. Aplicadas todas las diferencias exactas de rustfmt de los dos workflows Linux: src/menu.rs, src/control_ipc.rs y proveedor src/lib.rs y src/ui.rs. Sin cambios de comportamiento, permisos, sesión ni Vault. README revisados: 2/2. Nuevo CI pendiente; no declarar aprobación hasta comprobar resultados.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-25 — Vistas independientes y categoría compartida

Solicitud del propietario: web sin texto de respaldo ni marca en el selector; Buttons no debe copiar el clásico; un ID canónico por categoría con presentación según el formato. El controlador deriva descriptores de botones del mismo CATEGORIES/CommandSpec y los adjunta únicamente al ACK autorizado. El proveedor muestra respuestas rápidas de hasta tres por tarjeta y selector final exclusivo «Otros menús». Los ID de navegación Buttons contienen el ID canónico y conservan el contexto al pulsarlos incluso desde una tarjeta anterior; el último formato se recuerda por chat/remitente en memoria acotada para los comandos escritos. Los botones de comandos sin argumentos seguros muestran ayuda explícita, no mutan configuración. Todo agrega navegación por categorías; las páginas de una categoría conservan su identificador. El catálogo web por categoría queda pendiente: las consultas desde web siguen usando clásico mientras no se verifique el HTML. Web no tiene cuerpo nativo textual; HTML y selector son transportes separados, sin garantía de renderizado del selector sin cuerpo. No se modifica Vault, autenticación ni sesiones. README revisados: 2/2. CI, formato y prueba real pendientes.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-25 — Clippy del proveedor y verificación del formato web

CI del SHA e076cfd: núcleo aprobado y proveedor pasó formato, compilación y pruebas antes de fallar en Clippy por single_match (main.rs). Se sustituye el match exterior por if let sin cambiar la admisión, los ACK ni el silencio ante rechazos. Se mantiene la corrección rustfmt de tests/ui.rs. README revisados: 2/2. Nuevo CI pendiente; no se modifica la sesión ni Vault.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-25 — Formato de la prueba de menú web

El propietario reportó bloqueo MATTER_GATE=FORMAT en equipo de pruebas. Se aplica exactamente la diferencia de rustfmt en providers/whatsapp-rust/tests/ui.rs; no cambia el comportamiento, la sesión ni Vault. README revisados: 2/2. CI y arranque pendientes de confirmación.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-25 — Separar HTML real del menú clásico

El propietario informa que web muestra el marco clásico precedido por «Menú web». Se retira ese encabezado y la copia del cuerpo clásico del NativeFlow web. El proveedor vuelve a intentar el RichResponse HTML real con el contenido autorizado del controlador, solo para el propietario de la sesión autenticada en chat propio o grupo habilitado; requiere MATTER_WA_RICH_HTML=1 y, para el menú raíz automático, MATTER_WA_HTML_AUTOSEND=1. El selector nativo «Otros menús» conserva exclusivamente los formatos alternativos y un cuerpo mínimo de marca. **Excepción de transporte:** web puede enviar dos mensajes (HTML experimental y tarjeta nativa de navegación), ya que no hay representación combinada verificada; classic/buttons siguen con una sola tarjeta. Si HTML no se representa, no se suplanta con el clásico. La aceptación del envío no confirma el renderizado del cliente. Prueba de regresión del cuerpo web añadido; CI y dispositivo pendientes. Sin cambios en Vault, permisos ni sesiones. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-25 — Consola sin spam de recepción

Por solicitud del propietario, el proveedor WhatsApp ya no imprime callbacks generales, respuestas interactivas desconocidas, ediciones, candidatos, rechazos previos de firma ni ACK ignorados o duplicados. El flujo de comandos retorna temprano para texto sin prefijo de control y registra una sola confirmación al recibir ACK aplicado del controlador; el diagnóstico distingue una selección interactiva aceptada sin registrar contenido ni identificadores. La observación pasiva necesaria para antis permanece intacta y silenciosa en operación normal; una caída de transporte se informa una vez hasta recuperación. Se conservan errores operativos de comandos y pruebas explícitas, identidad, firma, antirreplay, Vault y sesión. README revisados: 2/2. CI y despliegue pendientes.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-25 — Selector exclusivo «Otros menús»

Corrección solicitada por el propietario: la tarjeta conserva su contenido y un único selector final «Otros menús». No se muestran categorías, páginas ni accesos a categorías en ese selector. Cada formato explícito ofrece los otros dos; la vista sin formato específico ofrece los tres. Las categorías y los comandos manuales del catálogo se conservan. El proveedor conserva el contenido real del controlador en web/buttons como respaldo textual, no HTML real, y resuelve correctamente el modo clásico persistido. El receptor admite variantes de ID de selección y nombre NativeFlow ausente, siempre limitados a la lista de comandos de lectura existente; mantiene HMAC, identidad y antirreplay. Se agregaron pruebas de ida y vuelta de cada formato, variantes de respuesta y rechazo de mutación. El diagnóstico no registra contenido ni identificadores privados. README revisados: 2/2. CI, instalación y prueba de selección real en WhatsApp pendientes; no se cambian sesiones ni Vault.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-24 — Auditoría CI: enlaces del README del proveedor

La última ejecución pasó formato, compilación, pruebas del núcleo, documentación, Clippy y registros de continuidad; la auditoría de enlaces detectó una ruta relativa incorrecta en `providers/whatsapp-rust/README.md`: `docs/ENGINE_EXTENSION_REFACTOR_PLAN.md` no se resuelve desde la carpeta del proveedor. Se corrigió a `../../docs/ENGINE_EXTENSION_REFACTOR_PLAN.md`, cuyo objetivo sí existe. Sin cambios de permisos, sesiones, Vault, conexión ni proveedor de WhatsApp. El menú sigue unificado en una sola tarjeta con el selector final y respaldo visible para `menu web`. CI de este commit pendiente.

README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-24 — Menú WhatsApp unificado: un mensaje y selector al final

**Decisión:** cada vista (`=/>menu`, `=/>menu web`, `=/>menu classic`, `=/>menu buttons`, `=/>menu all` y categorías) responde con **un único NativeFlow**; elimina tarjetas extra, quick replies de cambio de formato y audio automático. Un solo botón «Seleccionar categoría» al final abre una lista de categorías implementadas y, en sección «Otros menús», `Menu Classic`, `Menu Web`, `Menu Buttons`; paginación 6+4 categorías para respetar las diez filas por lista. Los IDs son los mismos allowlist de lectura y cada selección conserva autorización del controlador y protección antirreproducción.

**Corrección de visibilidad:** el modo web ya no utiliza cuerpo invisible U+200B ni envía automáticamente `AIRichResponseMessage`; muestra texto compatible en la misma tarjeta que contiene el selector. HTML arbitrario no está garantizado por WhatsApp y el único experimento explícito sigue siendo `=/>test html`. Un `send_message` aceptado no equivale a renderizado. Los cuatro logs anteriores `buttons category card X sent` indican que en `equipo de pruebas` sigue cargado el **binario viejo**, no esta revisión.

**Despliegue:** rama `alpha`, sin tocar Vault ni sesiones. `cargo run` solo reanuda cuando formato, check, test, build y preflight pasen; no iniciar otra instancia. README revisados: 2/2. Pruebas CI de la última revisión pendientes de resultado final.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-23 — Arquitectura aprobada: Engine-Matter y Extension-Matter

El propietario dispone que WhatsApp-Matter se renombre a **Engine-Matter** (núcleo de sistemas Matter sin soporte directo WhatsApp/Telegram/Discord) y Telegram-Matter se renombre a **Extension-Matter** (conectores externos WhatsApp/Telegram/Discord y futuras redes). Discord-Matter será retirado de forma controlada con respaldo. **Matter-MSEL/** tendrá su ubicación en Engine-Matter como integración del lenguaje oficial independiente MSEL. Social-Matter es sistema propio del motor; Bot-Matter sigue bloqueado. **Extensions-Matter** (plural) no es el nuevo Extension-Matter y continúa separado. Se conserva Base-Matter como biblioteca y contratos sin dependencias cíclicas.

La preparación actual modifica solo documentación de `alpha`: no mover el runtime/proveedor WhatsApp, no tocar sesiones, cifrado, comandos ni generar nuevos sockets. Plan completo en [docs/ENGINE_EXTENSION_REFACTOR_PLAN.md](docs/ENGINE_EXTENSION_REFACTOR_PLAN.md). Revisados README de raíz y de proveedor; ningún despliegue realizado.

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-23 — Control del ingreso WhatsApp: rechazo estricto de variantes de lectura

El CI del SHA cec5997 reportó 17/18 pruebas del proveedor correctas y fallo en incoming_readonly_commands_bind_real_sender_and_never_gain_owner_authority. Causa: el fallback genérico de signed_public_readonly admitía variantes rechazadas por el catálogo (por ejemplo =/>menu unset, =/>status --debug, =/>test run). Se limita ese fallback a verbos con potencial de mutación que el controlador y Vault autentican; todas las rutas de menú, estado, ayuda, prueba visual, Vault y crédito usan patrones explícitos de admisión. Se conserva verificación de remitente, HMAC, alcance de socket y ausencia de privilegios automáticos para terceros. Prueba real de vinculación no realizada, nuevo CI pendiente. No tocar sesiones, bases SQLite ni servicios equipo de pruebas. README revisados (2/2).

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-23 — Test de menú corregido para etiqueta de plantilla

CI Linux de 0fa6284 verificó Rustfmt y compiló; 6/7 pruebas de menu_catalog pasaron y una conservaba la etiqueta literal obsoleta «Comandos de catálogo» pese al contrato nuevo @LabelCommands: @Commands. La prueba ahora valida Comandos: [menu::command_count()] en vez de un texto anterior. No cambia fuente de datos ni estilos, no hay despliegue WhatsApp. README revisados: 2/2. Mantener registros continuos y MSEL P0. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-23 — Compilación del motor de menú: corrección de préstamo mutable

GitHub Actions para 8bd87f verificó cargo fmt, pero cargo check identificó E0499 en src/menu/theme.rs: el argumento de v.insert("Pagination", if...) intentaba modificar v dentro de otro préstamo mutable. Se calcula pagination primero y se inserta después, sin cambiar estilos, comandos ni permisos. CI del nuevo SHA pendiente; no se instaló en WhatsApp. README revisados: 2/2, continuidad sincronizada por commit. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-23 — Ajuste exacto de rustfmt al motor de plantillas

El CI Linux del SHA 7606e5a mostró únicamente diferencias de formato en src/menu.rs, src/menu/theme.rs y src/menu/telemetry.rs; este commit incorpora los 28 cambios exactos de rustfmt de GitHub Actions. Se conserva la separación de diseño en templates/menu/, datos dinámicos y seguridad; no hay cambios en sesiones WhatsApp, Vault o permisos. No declarar aprobación hasta verificar CI del SHA actualizado. README revisados: 2/2. Continúa MSEL P0. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-23 — Menú por plantillas y variables, sin estilo de bot externo

La rectificación prioritaria del propietario prohíbe copiar el estilo visual mostrado por otro bot. En Base-Matter/alpha, toda la estética del menú dinámico debe estar en templates/menu/theme.json y templates/menu/{classic,plain}/*.txt; el código src/menu/theme.rs sólo interpola variables @Commands, @CategoriesActive, @CategoryName, @Usage y otras, alimentadas por el catálogo y el host. No duplicar nombres de categorías por nombres de carpetas ni hardcodear números: Category.es/en pertenece a metadatos registrados de los comandos. El tema controla encabezados, fuentes, rama izquierda de comandos, separación, etiquetas y páginas; los valores llegan de runtime. El menu legado está separado y NO es la vista dinámica de producción. Seguridad: los indicadores host/RAM/uptime solo para propietario de socket verificado; nunca confundir autoridad de socket con rango Vault. Ver docs/MENU_TEMPLATE_ENGINE.md; conservar alpha, MSEL P0, no desplegar binarios o cambiar sesiones sin CI. README revisados: 2/2.

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-23 — Continuidad validada del menú Matter

Para toda nueva modificación de Base-Matter, guardar en el mismo commit AGENTS.md, docs/DECISION_LOG.md, docs/DEVELOPMENT_STATUS.md y docs/WORK_CONTINUITY.md; revisar ambos README (2/2). En el menú el usuario solicitó datos inspirados en un ejemplo de implementación externa, pero se implementan con fuentes reales, sin copiar identidad ni estadísticas. Solo mostrar host, memoria y uptime del controlador a un socket owner autenticado; no confundir con el proveedor WhatsApp. Estado del SHA 73311eba: fmt, cargo check, tests y Clippy Linux pasaron; fallo la regla per-commit de continuidad. Este commit sincroniza el registro. Mantener alpha, no desplegar a procesos en producción.

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-23 — Menú de información Matter con telemetría bajo permisos

Se añade en Base-Matter/alpha una sección dinámica de información inspirada únicamente en campos de un ejemplo externo, conservando el diseño y la identidad Matterssmith. `src/menu/telemetry.rs` recoge fecha, OS, hostname, memoria del servidor, RSS y uptime del **proceso de control**, no del proveedor WhatsApp; `src/menu.rs` muestra datos públicos y limita los datos del host al propietario del socket autenticado. No se copian cifras de implementación externa. Ver `docs/MENU_TELEMETRY_AUTOMATION.md`: quedan pendientes los conteos reales sub-bot/premium, URL por instancia, uptime/RAM del proceso proveedor e integraciones Telegram/Discord. No requiere nuevas sesiones ni cambia permisos. Validación Rust/CI y prueba WhatsApp siguen pendientes. No desplegar en producción automáticamente. Revisar README de raíz y proveedor.
Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-21 — Rustfmt CI import ordering

La verificación Linux del SHA `aaea9f45205c` detectó únicamente el orden rustfmt de imports condicionados a Linux en `tests/msel_bridge.rs`. Aplicada la corrección exacta de GitHub Actions `44954393053`. Se conservan importaciones condicionales en Windows, pruebas de host MSEL real opt-in, permisos y scripts originales. README revisados: 2/2. Nuevo SHA pendiente de confirmación CI.

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-21 — Windows Clippy MSEL test imports

En CI de Base-Matter Windows, `cargo check` y todas las pruebas Rust terminaron correctamente para el SHA `1cb11f4`, pero Clippy `-D warnings` detectó dos imports sin uso (`MselCommandRunner` y `PathBuf`) en `tests/msel_bridge.rs`, ya que el test que los usa es solo Linux. Se limitan los imports a `#[cfg(target_os = "linux")]`, conservando las pruebas multiplataforma y el test original opcional. No cambia el motor MSEL, sesiones WhatsApp ni Vault. README revisados: 2/2. [CI de diagnóstico](https://github.com/Matterssmith/Base-Matter/actions/runs/44954149724). Nuevo CI pendiente.

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-21 — Test real opt-in Base → lenguaje MSEL

El pipeline Base-Matter Rust en Linux finalizó **SUCCESS** para el commit `1cb11f4b2f36fe963e3d00a6e324c7f6af2c1e0c` ([ejecución 44954149724](https://github.com/Matterssmith/Base-Matter/actions/runs/44954149724), job Linux). Se añade test explícitamente ignorado por defecto `original_msel_checkout_e2e` para conectar **el host Rust de Base** con la **biblioteca nativa C++ real de MSEL privado** en el servidor del dueño, sin copiar ni exponer su código. Requiere `MATTER_MSEL_CHECKOUT` y compilación de `build/libmsel_embed.so`. El nuevo test no afirma ejecución verificada hasta que se ejecute. Ninguna sesión, llave ni transporte WhatsApp se abre o cambia. README revisados: 2/2. Bot-Matter bloqueado.

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-21 — Reparación de compilación del puente MSEL

GitHub Actions detectó error Rust E0451 en `tests/msel_bridge.rs`: el test intentaba usar sintaxis de actualización de struct que accede al campo privado `allow_reply`. Corregido asignando `timeout = Duration::ZERO` a una instancia creada mediante el constructor público y conservando `allow_reply` privado para evitar concesión de permisos por campos. Es corrección de compilación/test, no modifica sesión ni comandos de WhatsApp. Pruebas del nuevo SHA y CI pendientes de confirmar. README revisados: 2/2. Se preservan todas las instrucciones previas y créditos.

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-21 — Integración original de MSEL sin duplicación de lenguaje

Solicitud tras respaldo del usuario: conectar `MSEL/alpha`, `Base-Matter/alpha` y `WhatsApp-Matter/matter`. Código MSEL original permanece exclusivamente en repositorio privado MSEL. Base añade módulo `msel_bridge` con ejecución por CLI/ABI nativa y `InboundGateway.ingest_msel` separado de controles, tras autenticador, autorización y antirreplay. WhatsApp-Matter exporta exclusivamente datos sin autoridad. Sin permisos de sesión/clave en proceso, sin conexión live de envío MSEL. Referencia [docs/MSEL_WHATSAPP_INTEGRATION.md](docs/MSEL_WHATSAPP_INTEGRATION.md). Revisar y mantener ambos README en cada commit; Bot-Matter sigue bloqueado. Pruebas pendientes de confirmación CI.

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## Regla superior de continuación — 2026-11-21

Si el propietario escribe **«continúa el proyecto Matter, lee las instrucciones»**, se debe **abrir primero el repositorio privado [Matterssmith/MSEL](https://github.com/Matterssmith/MSEL/tree/alpha)** y leer `AGENTS.md`, `docs/CHANGE_PLAN.md`, `docs/DEVELOPMENT_STATUS.md`, `docs/OFFICIAL_LANGUAGE_STANDARD.md` y `docs/ROADMAP.md`. El trabajo principal será perfeccionar **MSEL, lenguaje propio P0** (lexing, parser, tipos, IR, intérprete/compilador Rust, CLI, conformidad). **A continuación**, mejorar **Matter-MSEL**, motor/integración para bots y sistemas escritos en `.msel` (WhatsApp/Telegram/Discord y otros proveedores). **Después** revisar Base-Matter y demás tecnologías, excepto orden diferente del propietario o corrección crítica de seguridad/producción. Nunca confundir MSEL y Matter-MSEL.

**Documento de control para cambios del lenguaje:** `Matterssmith/MSEL/docs/CHANGE_PLAN.md`: plan en GitHub ANTES de editar código, resultados y pendientes en CHANGELOG/DEVELOPMENT_STATUS DESPUÉS; no tocar `stable` por defecto. Evitar duplicar el lenguaje dentro de Base-Matter.

## 2026-11-21 — Rectificación de prioridades: MSEL es el lenguaje oficial (P0)

- **MSEL (Matter Script Extension Language)** es el **lenguaje de programación propio de Matter**, no un sinónimo de Matter-MSEL. **Prioridad P0 actual: diseñar, implementar y probar MSEL como lenguaje autónomo hasta que ejecute programas reales.**
- **Matter-MSEL** es el componente posterior de **integración/soporte de MSEL con Matter Ecosystem**, comparable a Matter-Rust; no sustituye el núcleo del lenguaje ni recibe la etiqueta P0.
- **Orden obligatorio de trabajo nuevo:** L0 especificación y gramática → L1 lexer/parser localizado → L2 AST, tipos e IR → L3 intérprete/compilador y CLI → L4 ejecución independiente verificada → I0 Matter-MSEL y SDK → I1 bots con Base-Matter → I2/I3 interoperabilidad con 32 entradas tecnológicas.
- Mantener la matriz de 32 entradas y las extensiones .msel y .<idioma>.msel; Rust se repite en la lista original. No declarar ninguna integración terminada sin tests. Los servicios y correcciones de seguridad existentes de Base-Matter/Vault-Matter siguen siendo atendidos.
- **Documentación normativa:** [README.md](README.md), [MATTER_MSEL_MASTER_SPEC.md](docs/MATTER_MSEL_MASTER_SPEC.md), [MSEL_LANGUAGE_V0_DESIGN.md](docs/MSEL_LANGUAGE_V0_DESIGN.md). En AGENTS.md de raíz los enlaces de esta línea son informativos; las rutas canónicas son README.md y docs/*.md.
- **Estado:** documentos corregidos en rama alpha; no se ha escrito, compilado o probado un intérprete de MSEL en este cambio. README revisados: raíz y proveedor WhatsApp. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — CI: enlace de permisos globales con WhatsApp

- Se aplicaron las diferencias exactas `rustfmt` al filtro de comandos del proveedor. El controlador Linux ya superó formato, pruebas y Clippy.
- Los owners 1 y 2 poseen igual autoridad una vez autenticados mediante JID firmado y cliente Vault. Los remitentes no autorizados permanecen read-only.
- README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Igualdad real de privilegios de ambos owners globales

- La autoridad de global owner 1 y 2 es idéntica. No existe rango subordinado: ambos pueden ejecutar los controles de Base en cualquier socket Matter cuyo proveedor valide el JID y cuyo cliente privado Vault verifique la membresía global del remitente.
- `WhatsAppControlBridge` añade un adaptador global verificado **antes** de la ruta de lectura pública. Sólo el sender externo autenticado con HMAC + `VaultClient::require_global_owner` obtiene permiso delegado para los controles del socket; el resto queda en `dispatch_public_readonly` sin mutación. Los controles de administración y grupo siguen las reglas funcionales existentes, como destino/argumentos y estado del bot.
- `whatsapp-rust` puede firmar comandos administrativos recibidos de otros usuarios en chats/grupos sin dar privilegios automáticamente: sólo Vault puede elevar a uno de los dos owners globales. Ningún comando de texto, alias o rol de grupo supera la comprobación.
- `=/>set role owner --global NUMERO` acepta owner global 1 o 2, con alcance de chat privado para esta modificación. El cliente deja de informar erróneamente que los roles/controles globales están siempre bloqueados. Revocación cruzada en el servicio Vault en rotación de owner 2.
- **Límite real:** sólo controles que existen en Base quedan ejecutables. Telegram/Discord no tienen todavía proveedores operativos ni callback firmado; no se puede proclamar que ya manejen comandos. No se ha desplegado este SHA en instabox-se.
- Pruebas de seguridad deniegan escalamiento por un sender firmado sin membresía Vault. README revisados: 2/2, los cuatro documentos de continuidad actualizados de forma atómica.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Rustfmt: concesión global owner 2

- Se aplicaron automáticamente los cambios exactos de rustfmt detectados en CI al cliente Vault, puente WhatsApp, pruebas de aislamiento y proveedor Rust. Sin nuevas capacidades ni cambios de secretos.
- El comando `=/>set role owner --global NUMERO` se autoriza sólo desde el owner 1 autenticado por Vault en chat privado. Tests y binarios nuevos deben terminar con CI success antes de instalarlos.
- README revisados: 2/2; documentación de continuidad actualizada. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Real Vault =/>set role owner --global

- Ruta global tipada: `=/>set role owner --global NUMERO` en chat privado, con PN auténtico firmado por WhatsApp y validado en el puente; la operación se envía exclusivamente al servicio privado Vault como `owner_grant_secondary`. El owner del socket no hereda autoridad global.
- El servicio Vault restringe la mutación al principal global slot 1 previamente enrolado, asignando sólo slot 2 / WhatsApp. Rechaza autoasignación, dueño de bot, otros remitentes, números no canónicos y grupos. El slot 1 no se puede modificar desde WhatsApp.
- Sin número, devuelve el uso al principal autorizado, sin cambio de roles. La respuesta satisfactoria no muestra el número destino; la prueba procesal sin Vault debe denegarlo. No se incluyen números reales en repositorios.
- **No se ha instalado la versión nueva en instabox-se**. Se requiere compilar Vault y Base desde los SHAs CI aprobados, reemplazar control/proveedor con sesión detenida y registrar primero el PN global 1 de forma privada. No se han implementado otros roles globales ni los adaptadores Telegram/Discord.
- README revisados: 2/2, cuatro documentos de continuidad actualizados; créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Política owner global principal en todas las redes

- Ancla privada: el teléfono público del propietario es el principal global 1 en Vault, sin colocarlo en el repositorio público. Cada bot y plataforma deben comprobar la identidad real del evento y consultar `owner_check` cifrado antes de responder `=/>vault`.
- WhatsApp prueba su JID; Telegram y Discord requieren vincular sus identificadores estables una vez, no conceder privilegios por un número o nombre que alguien escriba. El owner 2 mantiene identidades diferentes, seleccionables por plataforma.
- Se aplican dos ajustes rustfmt detectados por CI para el cliente v2 de plataforma. La compatibilidad de cliente v1 sigue limitada a WhatsApp y Vault se mantiene privado. El servidor no se ha actualizado.
- README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Cliente global de Vault con identidad inmutable por red

- Base-Matter introduce `require_global_owner_for_platform(platform, subject_id)` para el contrato v2 de Vault, con `whatsapp` PN/LID real, `telegram` user.id y `discord` user.id. Username/nickname es solo un alias visual y no se convierte en principal por texto.
- `require_global_owner` existente sigue soportando WhatsApp. Toda autorización usa paquete cifrado autenticado al servicio privado y compara la respuesta de forma estricta. Identidades erróneas o plataformas no autorizadas fallan sin filtrar nombres.
- Nuevo diagnóstico CLI `matter-vault-client owner-check-platform SOCKET CLIENT KEY TENANT BOT SOCKET_ID PLATFORM` lee únicamente `subject_id` por stdin, no imprime números ni IDs. La cuenta pública del operador se introduce al registrar Vault local; no existe número fijo en código.
- Contratos disponibles para Telegram/Discord sin afirmar integraciones en ejecución. En WhatsApp el proveedor usa los JID obtenidos de eventos autenticados. Nunca confiar en un @username escrito en un mensaje.
- Requiere actualizar binarios de Vault y Base tras CI y enlazar cada bot adicional con su propio grant. README revisados: 2/2 y cuatro documentos de continuidad sincronizados. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Verificación host-local de owner global desde stdin

- El cliente público `matter-vault-client owner-check` lee un JID canónico de stdin, verifica por AEAD contra el registro cifrado de Vault-Matter y devuelve solo `global_owner_authorized` o error genérico. No acepta el JID en argv, no imprime números, no consulta registros de roles.
- Usado para E2E con dos identidades sintéticas. En producción las dos identidades reales se enrolan exclusivamente bajo el UID privado `matter-vault`; no introducirlas en Git ni en chat.
- README revisados: 2/2 y cuatro documentos de continuidad actualizados en el mismo commit; créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Protección de replay en comandos Vault globales

- El puente autentica al JID global con el servicio privado, reclama `message_id` durable contra replay, y **solo después** permite `=/>vault test` (escritura sintética). Repite autorización antes de ejecutar para negar si se revocó el principal entre ambos pasos. Replays y terceros no pueden provocar un nuevo write.
- Sin cambios de scopes, roles, secretos, permisos de grupos ni registro público. README revisados 2/2, documentos de continuidad sincronizados en este commit; créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Correcciones de formato Rust de autoridad global

- CI original: Rustfmt falló antes de compilar en las rutas del puente/cliente y una prueba; se aplicaron los diffs exactos del log. La comparación de la prueba de respuesta AEAD usa `is_some_and` para evitar ambigüedad del patrón de slice.
- Ningún cambio de privilegios, números, claves ni roles. Servicio Vault privado y controlador público continúan pendiente de despliegue coordinado y enrolamiento de dos identidades.
- README revisados: 2/2 y documentación de continuidad actualizada en este mismo commit. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Acceso Vault reservado al owner global de dos números

- El servicio privado Vault-Matter implementó `set-global-owners` y `owner_check` bajo autoridad cifrada (commit `e7134ce4d81193f0f34e3c434c81d77c860baa9e`); ningún número aparece en Base público ni en docs. Requiere enrolar **exactamente dos JID verificados**, en el host, antes de habilitar.
- Base incorpora `VaultClient::require_global_owner`: petición AEAD de exacta identidad WhatsApp al servicio privado, sin permitir que el cliente elija su socket; no concede rangos ni otras acciones.
- `WhatsAppControlBridge` dirige sólo `=/>vault [status|test]` a ese cliente en chats privados: permite al owner global desde el chat propio de cualquier bot Matter enrolado, incluso como remitente externo, siempre con HMAC firmado por el proveedor y autorización positiva del Vault. Dueño del socket ≠ owner global. Grupos, terceros, alias y permisos de roles continúan denegados.
- El proveedor whitelist permite mensajes privados entrantes `=/>vault` sin conceder control de socket. La respuesta negativa a un tercero es silencio; ninguna lista de números, secretos o configuraciones se expone. La ejecución de pruebas de escritura sigue limitada al registro sintético del grant del bot/socket.
- Se sustituyó el antiguo handler local de Vault por la ruta de autorización global. Las pruebas de controlador sin Vault ahora exigen `denied` en lugar de aceptar un status falso. Un sender PN y otro LID no se equiparan automáticamente: el operador debe verificar la correspondencia en WhatsApp y enrolar el identificador que realmente llega, sin asumirla.
- Sin implementación ni integración automática de nuevos bots: cada bot deberá enrolar su propio cliente Vault (sin copiar el secreto de alpha) antes de usar el comando. No hay despliegue en instabox-se de esta revisión ni números enrolados.
- README revisados: 2/2; documentación de continuidad AGENTS, DECISION_LOG, WORK_CONTINUITY y DEVELOPMENT_STATUS sincronizada en este commit. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Corrección real de =/>vault en WhatsApp: allowlist del puente

- Diagnóstico confirmado con usuario: `wa-alpha` está autenticada a WhatsApp, nuevo cliente Vault `base-wa-alpha` pasó `vault_roundtrip_verified revision=1`, y el preflight imprime `ALPHA_VAULT=AUTHENTICATED_CONFIGURATION_ONLY`. Sin embargo, `=/>vault` y `=/>vault test` devolvían rechazo genérico.
- **Causa raíz identificada:** `providers/whatsapp-rust/src/lib.rs` ya autorizaba `=/>vault` en el chat propio, y `src/bin/whatsapp_control.rs` lo registraba; sin embargo, **`src/whatsapp_bridge.rs` omitía `=/>vault` de su allowlist de controles privados**, rechazándolo antes de ejecutar el handler o cualquier IPC. El cambio de timeout en el proveedor no podía solucionarlo.
- Solución: admitir exactamente el verbo `=/>vault` en el allowlist de mensajes privados ya autenticados por HMAC y dueño del socket. No admitirlo en grupos, invitados, bots externos ni prefijos alternativos. `=/>vault` y `=/>vault test` siguen en estado de configuración únicamente; roles, registro y comandos privados bloqueados.
- Regresión: `tests/whatsapp_process.rs` verifica **proceso controlador Rust real** y respuesta `applied` + texto sin configurar en ambos comandos aun con bot OFF; elimina toda variable Vault heredada para no utilizar secretos del runner. `tests/whatsapp_bridge.rs` prueba rechazo a grupo y remitente no dueño.
- **Despliegue pendiente:** reconstruir/descargar desde GitHub Actions el controlador `whatsapp-matter-control` del nuevo SHA, validar hash y `BUILD_INFO`; detener único proveedor, sustituir únicamente el controlador y reanudar `wa-alpha` con `--vault-env`. No re-enrolar, no tocar SQLite ni claves. Confirmar respuesta en chat propio tras CI.
- README revisados: 2/2 (`README.md` y `providers/whatsapp-rust/README.md`); AGENTS/DECISION_LOG/WORK_CONTINUITY/DEVELOPMENT_STATUS actualizados conjuntamente en este commit.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Formato CI del diagnóstico Vault

- El CI del commit anterior rechazó únicamente el formato de una línea de la prueba de aislamiento en `providers/whatsapp-rust/src/main.rs`; se aplicó el diff exacto de rustfmt.
- No se alteran claves, políticas, estado de WhatsApp, autoridad Vault ni comportamiento del comando. Se revalida CI y solo se instala un proveedor si el workflow finaliza success.
- README revisados: 2/2; cuatro documentos de continuidad actualizados en el mismo commit. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Diagnóstico de respuesta =/>vault por WhatsApp

- La conexión real Vault del socket wa-alpha se confirmó por el operador: `ALPHA_VAULT_ENROLLED=YES`, `ALPHA_VAULT_IPC=AUTHENTICATED`, `vault_roundtrip_verified revision=1`. El preflight alpha verificó `ALPHA_VAULT=AUTHENTICATED_CONFIGURATION_ONLY`. WhatsApp reconectó y respondió `WhatsApp session connected. Base-Matter owner control available.`.
- Problema reportado: `=/>vault` no devuelve respuesta visible. El proveedor actual registraba solamente `Base-Matter control denied or unreachable` si el IPC fallaba, sin notificar al propietario. También fijaba 4 segundos para cualquier consulta no-IA.
- Corregido `providers/whatsapp-rust/src/main.rs`: sólo para `=/>vault` originado en el chat privado autenticado del propietario, el IPC dispone de 12 segundos; errores reciben un aviso genérico sin secretos ni roles; el envío aceptado se registra sin el contenido. El acceso a grupos y a terceros sigue denegado. Agregada prueba Rust de aislamiento contra comandos falsos, grupos y remitentes externos.
- Estas modificaciones son código en GitHub; **requieren descargar/verificar el binario nuevo del proveedor desde CI y reemplazarlo sólo con la sesión detenida**. No se ha ejecutado esta sustitución ni demostrado todavía la respuesta por WhatsApp. No tocar credenciales ni sesión SQLite.
- README revisados: 2/2 (`README.md` y `providers/whatsapp-rust/README.md`), cuatro documentos de continuidad actualizados atómicamente. Bot-Matter permanece bloqueado, roles y Github sync independientes.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Etapa Vault: continuidad y revisión documental del cliente wa-alpha

- WhatsApp real: el propietario confirmó que `=/>status`, `=/>menu` y `=/>help` funcionan en la sesión alpha conectada.
- Base-Matter alpha modifica únicamente el lanzador existente `scripts/whatsapp-alpha-existing.sh` con opt-in `--vault-env /etc/base-matter/vault-alpha.env`. Sin opt-in, Vault permanece aislado. Con opt-in: `base-wa-alpha`, llave `alpha-client.key`, `wa-alpha`, ruta IPC y ping autenticado. Nunca mezclar con `base-wa-test-1` o con la base de sesión original.
- Vault-Matter privado incorpora instalador para el nuevo grant y sincronización de tar de ciphertext a GitHub usando cuenta separada, token externo, validación y timer; el repositorio público no recibe código ni token Vault.
- EVIDENCIA LIMITADA: los commits están en GitHub. No consta todavía ejecución del nuevo enrolamiento en instabox-se, `=/>vault` real en alpha ni subida remota de una copia cifrada. La autoridad de roles, registros y ejecución privada continúa bloqueada.
- Pruebas requeridas antes de declarar conexión: CI Linux/Windows y proveedor, enrolamiento real sólo de cliente alpha, self-test y preflight (sin segundo proveedor), reconexión controlada y WhatsApp self-chat `=/>vault`.
- README revisados: 2/2 (`README.md` y `providers/whatsapp-rust/README.md`); cambios y decisiones sincronizados en AGENTS/DECISION_LOG/WORK_CONTINUITY/DEVELOPMENT_STATUS en el mismo commit.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Sesión WhatsApp alpha recuperada y autenticada en host real

- Evidencia enviada desde `instabox-se`: en `/home/Sakura/Base-Matter`, el script `scripts/whatsapp-alpha-existing.sh --check` pasó `Base-Matter control settings checked`, `whatsapp-rust pairing settings checked`, `ALPHA_PREFLIGHT=OK`, `ALPHA_VAULT=ISOLATED_NOT_ENROLLED`, `ALPHA_PAIRING=DISABLED`.
- Luego se ejecutó una única prueba `--resume-only` con los binarios previamente verificados `e073b1b5ebc3ad89cec5a9ce8a71647312aebb64`: `ALPHA_SNAPSHOT=VERIFIED_PRIVATE`, `ALPHA_CONTROLLER=STARTED`, `ALPHA_PROVIDER=RESUME_ONLY`, `PN=true`, `LID=true`, **`WhatsApp session connected. Base-Matter owner control available.`**. El proceso quedó en primer plano. No se solicitó código ni QR.
- Esta señal **acredita autenticación y conexión real de la sesión aislada alpha**, distinta del `wa-test-1` original que recibió `AUTH_REJECTED_LOGGED_OUT`. No acredita aún respuesta del bot a un comando ni integración Vault para `wa-alpha`. Conservar originales, respaldos privados, puertos y archivos separados. No copiar archivos entre sesiones.
- Próxima prueba SIN detener el proveedor en curso: en WhatsApp > chat propio, enviar `=/>status`, luego `=/>menu` o `=/>help`; comprobar respuesta real y evento `Base-Matter owner control applied`. Si no responde, inspeccionar sólo errores genéricos del terminal sin publicar JID, teléfono o tokens. No probar `=/>vault test` en alpha hasta enrolar su cliente IPC independiente y verificar concesiones.
- Vault-Matter en `wa-test-1` continúa con última evidencia `vault_roundtrip_verified revision=2`; **no atribuir** esa concesión al socket `wa-alpha`. Ramas beta/stable intactas y Bot-Matter bloqueado hasta criterios de preparación.
- README revisados: 2/2.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Recuperación segura y separada de dispositivo alpha

- Base alpha y socket original tienen PN/LID de la misma cuenta, pero las claves y JID de dispositivo difieren. La sesión original fue rechazada; alpha todavía no está probada en el servidor.
- Creado `scripts/whatsapp-alpha-existing.sh` exclusivamente para el estado `branches/alpha/whatsapp-test`, con `--check` sin cambios y `--resume-only` que exige bases/configuración existentes, puerto y ruta aislados, crea snapshot SQLite privado, desactiva entorno Vault heredado y jamás solicita códigos ni Cargo ni `--init`.
- CI prueba sintaxis y escenarios con binarios simulados: check seguro, snapshot, rutas equivocadas, socket original y configuración ausente. WhatsApp móvil no se ha reconectado.
- README revisados: 2/2. Actualizada continuidad y decisión. Bot-Matter sigue bloqueado; ramas beta/stable no modificadas.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Comparación de cuenta sin sufijos de dispositivo

- Las bases WhatsApp original `whatsapp-test` y aislada `branches/alpha/whatsapp-test` tienen `device.id=1`, pero PN, LID, claves y account difieren. No tratarlas como respaldos intercambiables. Un JID distinto puede deberse a `:n` y representar otro dispositivo de la MISMA cuenta.
- Comparador offline amplía solo el informe con `SAME_PN_ACCOUNT` y `SAME_LID_ACCOUNT` calculados en SQLite (no salen JIDs/secretos), con `unknown` en formato no reconocido. Cero emparejamientos, cero cambios a sesiones, cero cambios Vault; actualizar ambos README y continuidad.
- Próximo paso: ejecutar comparador tras `git pull`, verificar si ambas identidades pertenecen a una misma cuenta y a partir de allí diseñar recuperación aislada; Bot-Matter bloqueado.
- README revisados: 2/2.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Dos bases WhatsApp distintas: comparar sin mover credenciales

- Inventario operador: `whatsapp-test/session.db` original de 475136 bytes y `branches/alpha/whatsapp-test/session.db` de 630784 bytes. La segunda no es una copia verificada ni evidencia de conexión.
- Herramienta Python de lectura `scripts/whatsapp-stores-compare.py` con pruebas CI compara en SQLite los dos registros `device.id=1` sólo por flags de PN/LID/claves/cuenta. Nunca imprime secretos ni copia archivos.
- No mezclar rutas, sesiones, proveedores ni claves. La anterior rechazó autenticación; el teléfono todavía señalaba dispositivo vinculado. La siguiente acción depende de la comparación. Vault sigue OK; Bot-Matter bloqueado; beta/stable intactos.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Cierre de sesión WhatsApp observado con identidad y TLS válidos

- Evidencia directa: inspección de SQLite `device` con `DEVICE_HAS_PN=yes`, `DEVICE_HAS_LID=yes`, `DEVICE_HAS_ACCOUNT=yes`, `DEVICE_HAS_KEY_MATERIAL=yes`, integridad OK. `DNS_WHATSAPP=OK`, `TLS_WHATSAPP=OK` (`TLSv1.3`). El CI `0259d9f0c722dc01abfa3aa6529cdafde5eb196d` publicó binarios firmados por SHA-256 y operador los verificó.
- Lanzador existente sobre `wa-test-1`: `--resume-only` imprimió `PN=true, LID=true`, disparó **evento `LoggedOut` antes de `on_connected`** y terminó. El servicio Vault independiente permanece verificado con `vault_roundtrip_verified revision=2`.
- Revisado el código upstream `whatsapp-rust 0.7.0`: `LoggedOut` puede ser rechazo `<failure>` durante conexión (401/403/406) o stream error de remoción/conflicto (401/516). Se añade categoría anónima `WA_LOGOUT_CLASS` usando sólo `on_connect` y `ConnectFailureReason` (sin raw node, JIDs, claves, mensajes de servidor o número telefónico); pruebas Rust correspondientes.
- **No inferir** que se deba volver a emparejar sólo por `LoggedOut`; primero verificar en el teléfono la sesión de Dispositivos vinculados y si el estado de la cuenta está restringido. No repetir prueba de conexión hasta actualizar a nuevo binario de CI y validar hashes, sin tocar `session.db*`, llaves, Vault ni ramas beta/stable.
- README y continuidad auditados; Bot-Matter continúa bloqueado. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Señales de sesión local existentes; diagnóstico anónimo de transporte

- Inspector de la base real confirmó `device` singular con PN, LID, cuenta y material de claves presentes, SQLite OK; no implica autenticación WhatsApp activa. Eliminada impresión duplicada del estado offline.
- El proveedor Rust, únicamente en nuevo commit alpha después de CI, informa eventos de desconexión, rechazo de conexión, versión obsoleta, restricción temporal y error del stream sin datos personales ni claves. `--resume-only` también distingue identidad almacenada en memoria de conexión efectiva.
- La siguiente decisión depende de comprobar WhatsApp → Dispositivos vinculados y conectividad del host; no se destruye ni cambia ninguna sesión, ni se generan nuevos códigos. Vault continúa con roundtrip autenticado `revision=2`.
- Actualizados README y continuidad. Bot-Matter bloqueado; beta/stable intactos.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Diagnóstico de sesión WhatsApp (tabla singular) y salida del proveedor

- En `instabox-se`, `--resume-only` con binarios SHA verificados `6fc993b7f335f62dae8c84d91109e929a502a332` terminó inmediatamente sin `on_connected`; no se solicita más código ni se declara WA funcional.
- Inspector SQLite corregido tras revisar implementación upstream `whatsapp-rust 0.7.0`: la identidad vinculada es la tabla `device`, **no inferir autenticación de `devices` plural**. Sólo banderas de presencia de `pn/lid/account` y claves, sin extraer sus valores; prueba Python offline añadida.
- El proveedor informa sin secretos cuándo `--resume-only` termina antes o después de autenticación, y evento de desvinculación cuando es emitido. No se añaden reintentos, QR ni cambios de sesión. Manual `docs/WHATSAPP_PAIRING_DIAGNOSTIC.md`.
- Vault (proceso aislado) sigue verificado con `vault_roundtrip_verified revision=2`; no modificar repos privados/llaves. README revisados y continuidad actualizada. CI de esta revisión pendiente; beta/stable y Bot-Matter bloqueados.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Corrección rustfmt del modo resume-only

- CI del proveedor `4af6078bba1ea2dbd4885bcc4345790b54ecd78b` detectó exclusivamente el `println!` de entrada de `--resume-only` que requería múltiples líneas. Corregido de forma idéntica a rustfmt; no se modifica lógica, sesión, concesiones Vault, permisos o código de vinculación.
- Reiniciar CI Linux/Windows/proveedor para nuevo SHA y distribuir artefactos Linux emparejados sólo tras éxito completo.
- README inspeccionados y continuidad actualizada. Bot-Matter bloqueado. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Recuperación segura WhatsApp y self-test Vault en host

- Instalación en instabox-se ya acreditada con IPC autenticado y ahora `vault_roundtrip_verified revision=2` del cliente real Base; servicio `matter-vault.service` `active`.
- Inspector sin secretos confirmó sesión `session.db` SQLite `OK`, 20 tablas y fila de dispositivo existente, no autenticación vigente de WhatsApp.
- Agregado modo `--resume-only` al proveedor Rust; el lanzador seguro del socket legado `wa-test-1` lo usa por defecto, omitiendo peticiones de código y refresh. Rechazo si condiciones no se cumplen, nunca borrar sesión, jamás generar QR. Prueba Rust para presencia/ausencia de opción de emparejamiento.
- CI nuevo de alpha aún por confirmar; binarios anteriores del proveedor no conocen `--resume-only`. Sólo distribuir los artefactos del SHA que pase Linux/Windows/proveedor. A continuación comprobar `WhatsApp session connected` y mandar `=/>vault` en self-chat. No hay prueba WhatsApp positiva aún.
- Guía: `docs/WHATSAPP_PAIRING_DIAGNOSTIC.md`. README raíz y proveedor inspeccionados; beta/stable y Bot-Matter intactos. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Formato CI de prueba Vault y comando diagnóstico correcto

- `whatsapp-rust-ci` del commit `83668775362311ea3c87a6fcc933b910083556b3` falló únicamente en `cargo fmt --check` por una expresión `assert_eq!` larga en prueba nueva. Aplicado exactamente formato indicado por rustfmt. Los tests de lógica todavía deben pasar en nuevo CI.
- Guía de pairing corregida para ejecutar únicamente el inspector Python de sesión, sin proponer `--help` al lanzador productivo. No se ha relanzado ni regenerado WhatsApp en Debian, y el servicio Vault sigue operativo.
- Ambos README revisados, documentación de continuidad y seguridad preservada. CI nuevo pendiente, beta/stable y Bot-Matter intactos.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — WhatsApp pairing no completado; defecto del whitelist Vault corregido

- El operador ejecutó `scripts/whatsapp-vault-existing.sh` como Sakura con grupo IPC heredado. Ambas comprobaciones `--check` pasaron y el controlador inició, pero el proveedor informó solicitud de pairing fallida. No se logró reconexión WhatsApp ni prueba `=/>vault` en teléfono; NO confundir con fallo IPC Vault ya autenticado.
- Corregida lista de comandos firmables: `=/>vault` ahora sólo en self-chat propietario, nunca grupos/terceros. Prueba de firma/rechazo añadida al proveedor.
- Diagnóstico de rechazo de pairing categorizado sin imprimir secretos; inventario Python de SQLite/archivos de sesión **sólo lectura** y sin filas. No se borran ni regeneran credenciales, no se automatiza re-pairing.
- Archivo operativo `docs/WHATSAPP_PAIRING_DIAGNOSTIC.md`. CI de nuevo commit pendiente, no desplegar proveedor hasta pasar CI y recompilar artefacto en GitHub, no en Debian de 16 GB.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Corrección estricta de final de YAML CI

- El job Linux en el commit anterior llegó a `Verify whitespace` y falló al detectar un salto vacío al final del archivo workflow (verificación `git diff --check HEAD^ HEAD`). Se eliminó el salto excedente, sin cambiar código Rust ni sesiones.
- Se solicita un nuevo CI Linux, Windows y proveedor sobre el mismo SHA de empaquetado; ningún artefacto se declara aprobado antes de `success`.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Ajuste de workflow del empaquetado Base CI

- Se detectó que los pasos de empaquetado del controlador quedaron bajo el job Windows por ubicación YAML. Trasladados al job Linux `rust` **después de las pruebas** y añadida comprobación de sintaxis del lanzador sin Cargo. El proveedor revalida su mismo SHA con cambio mínimo en workflow.
- Sin cambio en runtime, sesión ni instalación Vault del servidor. No se consideran listos los nuevos binarios hasta que CI Linux/Windows y proveedor finalicen correctamente y ambos artefactos compartan SHA.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-20 — Binarios CI y prueba WhatsApp/Vault en servidor sin espacio

- Evidencia del usuario: `instabox-se` recuperó 4.7 GB, descargó y verificó SHA-256 de Vault/cliente del CI `44664373277` y ejecutó instalador root con resultado `CONEXIÓN REAL CONFIRMADA`, para `wa-test-1`. **La autenticación IPC en servidor está confirmada; `self-test` y WhatsApp reales pendientes.**
- Desacople identificado: lanzador Cargo por rama usa ruta `branches/alpha` y socket distinto; se prohíbe mezclar con el estado original `whatsapp-test` asociado a Vault.
- CI de Base alpha emite dos artefactos x86_64 por SHA del commit, después de pruebas: controlador y proveedor Rust sin claves/sesiones; lanzador opcional `scripts/whatsapp-vault-existing.sh` sólo reutiliza el entorno original, exige identidad Vault igual al socket y nunca compila, registra otro socket ni inicia segundo proveedor activo.
- Ver `docs/WHATSAPP_VAULT_PREBUILT.md`. CI de este commit aún por verificar; beta/stable intactos, Bot-Matter bloqueado. Autoridad Vault de roles y backup remoto siguen pendientes.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Estado cruzado de integración con Vault-Matter privado

- Cliente IPC real Base: `matter-vault-client` y `=/>vault` / `=/>vault test`, restringidos a identidad/socket autorizado. La conexión Vault/Base bajo UIDs Unix separados ya está verificada **en GitHub Actions**, pero **NO instalada en el Debian del propietario** ni probada mediante mensaje real de WhatsApp.
- Vault-Matter rama `matter`, checkpoint `2e87ec545073c7772c2ebc4f3c5a28d75ddbad3e`: añadió exportación/restauración local de archivos cifrados, `verify-root` y nuevas pruebas de recuperación. Resultado final de CI de ese SHA pendiente en el momento del checkpoint.
- La exportación local no es un backup remoto: está pendiente la réplica de ciphertext a GitHub privado y la custodia independiente de llave maestra. Base-Matter público **no recibe** la maestra ni GitHub token, y Bot-Matter permanece bloqueado.
- Paso operativo: instalar el servicio y el cliente en Debian bajo cuentas separadas usando la guía privada Vault; comprobar `ping` y `self-test` desde UID Base, integrar las seis variables de entorno en el controlador WhatsApp y entonces probar `=/>vault` en chat propio. Si faltan privilegios o concesiones: denegado, sin fallback.
- No se ha habilitado control privado, roles globales ni autoridad por actor WhatsApp. No promocionar `beta` / `stable` hasta las pruebas y políticas pendientes.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Conexión Base/Vault verificada en CI y paso al host pendiente

- Base SHA `98231581533bf641e46ce7f5d53a3978b95eb7ab`: Rust Windows/Linux CI `44659925103` verde, whatsapp-rust `44659925089` verde. Vault E2E `44660096430` verde para socket Unix real, cifrado, get/put CAS, revocación y arranque systemd con UIDs distintos; Base no pudo leer master.
- `=/>vault` informa estado; `=/>vault test` prueba get/put/get cifrados de un marcador reservado, propietario self-chat solamente. Necesita entorno y grupo IPC en el proceso real.
- NO está instalado en Debian del dueño; no hay copia segura de ciphertext runtime a GitHub; no habilitar roles, control global ni comandos privados. Guía pública docs/VAULT_CONNECTION_READY.md, referencia operativa en documentación privada Vault.
- Actualizados ambos README, AGENTS, DECISION_LOG, WORK_CONTINUITY y DEVELOPMENT_STATUS sin cambiar Rust; beta/stable intactos, Bot-Matter bloqueado. CI de este commit documental pendiente.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Vault test: prueba de escritura/lectura cifrada desde Base y WhatsApp

- `VaultClient::verify_roundtrip` verifica `get -> put(CAS) -> get` sobre un registro sintético reservado, con revisión comprobada y sin mostrar el payload. No permite roles ni otra categoría de registros; se conserva la concesión tenant/bot/socket vigente y validación del gateway.
- Nuevo operador CLI `matter-vault-client self-test` y comando nativo `=/>vault test` exclusivamente en chat privado del propietario autenticado. `=/>vault` sin argumentos continúa devolviendo estado. No modificar ni probar con secretos reales.
- Requiere servicio y secretos de cliente ya provisionados bajo UIDs diferentes. Pruebas de CI Rust y E2E privado del nuevo SHA pendientes. README revisados: 2/2; AGENTS/decisiones/continuidad actualizados, alpha únicamente, beta/stable intactos y Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Corrección rustfmt del selector del proveedor WhatsApp

- CI del proveedor para SHA 15baba4be23d4bb316eedbc70a3ae2c0d89c5ff3 detectó una sola diferencia rustfmt en tests/ui.rs; se aplicó exactamente, sin modificar ni categorías ni lógica de paginación, seguridad o transporte. El test offline ahora puede ejecutarse tras fmt.
- README revisados: raíz y proveedor. AGENTS, DECISION_LOG, WORK_CONTINUITY y DEVELOPMENT_STATUS actualizados. Nuevo CI pendiente. Solo alpha; beta/stable intactos y Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Selector WhatsApp de 10 categorías (alpha)

- CI anterior del proveedor fallaba en dos pruebas: el catálogo ahora tiene 10 categorías por activar Sistema (=/>vault), pero NativeFlow mantiene un límite de 9 categorías por página. No se cambia el límite ni se eliminan categorías; las pruebas ahora comprueban la primera página con navegación y la segunda con Utils + regreso.
- Seguridad: selector continúa ofreciendo exclusivamente IDs de consulta permitidos. No se habilitan comandos de escritura por botones. Cargo del núcleo Base ya había pasado; nuevo CI provider pendiente.
- README revisados: 2/2; AGENTS, DECISION_LOG, WORK_CONTINUITY y DEVELOPMENT_STATUS actualizados. alpha únicamente; beta/stable intactos; Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Corrección final rustfmt en catálogo y prueba Vault

- Se aplicaron las dos diferencias exactas del CI Linux (array de categorías y última coma en la llamada de prueba de status). No se modificó el contrato ni la autorización del comando =/>vault.
- README revisados: 2/2; estado, decisiones, continuidad y AGENTS actualizados. Este commit requiere nuevo CI Linux y Windows; beta/stable intactos, Bot-Matter bloqueado. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Test del comando Vault y categoría Sistema

- Corregidos rustfmt en la prueba owner-only de Vault y catálogo/menu raíz de 10 categorías, incluyendo Sistema ahora no vacía. El manifiesto templates/menu-visible-categories.json refleja la misma lista real. No se amplían permisos Vault.
- README revisados: 2/2; AGENTS, DECISION_LOG, WORK_CONTINUITY y DEVELOPMENT_STATUS cambiados en el mismo commit. CI nuevo pendiente; beta/stable intactos. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Comando de estado Vault protegido en WhatsApp-Rust

- El controlador =/> integra exclusivamente lectura de salud del canal Vault mediante =/>vault y =/>vault status, en el self-chat verificado y por actor dueño del socket. Opera incluso con bot apagado; NO concede roles, configura secretos ni ejecuta comandos privados.
- La configuración del cliente toma seis variables de entorno con rutas/identificadores, NUNCA la llave maestra ni contenido de la clave. Configuración incompleta bloquea startup. Errores y salida son mínimos, sin identidad ni rutas.
- Enlaces relativos README del proveedor corregidos. README revisados: 2/2. Cambios sólo alpha, con tests y CI por verificar; Bot-Matter sigue bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Ajuste exacto de formato rustfmt en CLI Vault

- El CI Rust de Base detectó un único orden de imports en src/bin/vault_client.rs; se aplicó corrección exacta sin cambios de funcionalidad. Windows ya compila el cliente limitado; CI nuevo por verificar.
- README revisados: 2/2. Decisiones y continuidad actualizadas, sin tocar beta/stable. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Base Vault IPC: corrección de Windows y formato

- Se corrigió orden de imports rustfmt y se separó secure_write por plataforma para no introducir codigo inaccesible ni warnings en Windows. Windows deniega el transporte IPC Unix y la escritura de salida protegida; Linux mantiene la implementación real.
- README revisados: 2/2. CI del SHA nuevo pendiente; actualizados decisiones y continuidad, sin tocar beta/stable ni Bot-Matter. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Corrección de formato y compilación Windows del cliente IPC

- Modulo vault_ipc y CLI ajustados a rustfmt; imports y estructuras Unix protegidas con cfg(unix), manteniendo denegación del transporte no disponible en Windows. No se alteró la identidad, cifrado o la llave maestra.
- README revisados: 2/2. Registros DECISION_LOG, WORK_CONTINUITY, DEVELOPMENT_STATUS y AGENTS actualizados. CI nuevo pendiente; beta/stable intactos.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Cliente IPC cifrado de Vault para Base alpha

- Nuevo modulo Rust vault_ipc y CLI matter-vault-client con canal Unix AEAD, identificador de cliente y secreto de transporte independiente de la llave maestra; ping/get/put restringidos a configuration, bot y socket vinculados al grant Vault.
- Las cargas se leen/escriben en archivos y nunca via argumentos de CLI. Base publico no conoce repos privados ni importa crypto store. Falta integrar autorizacion de actor WhatsApp y despliegue bajo UIDs separados.
- Cambios en codigo y docs/VAULT_IPC_CLIENT.md; README revisados: 2/2. Se actualizaron AGENTS, DECISION_LOG, WORK_CONTINUITY y DEVELOPMENT_STATUS. CI de esta revision pendiente; beta y stable intactas; Bot-Matter bloqueado.
- Creditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Corrección de rustfmt del selector y módulos (alpha)

- Error reproducido en CI Linux: únicamente diferencias de formato en src/bot_setup.rs y orden de pub mod en src/lib.rs. Se aplicaron las diferencias exactas del log; no cambia lógica de elección provider/language/system, permisos, Vault ni bot.
- Windows y el proveedor offline pasaban en el SHA anterior; Linux quedó bloqueado por rustfmt antes de ejecutar otras etapas. CI de nuevo SHA por comprobar; ambos README revisados, beta/stable intactos, Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Frontera de servicio Vault compartida sin claves en consumidores

- Base y Bot tendrán identidades independientes frente a la autoridad Vault. Base público no depende de Bot ni lleva URLs privadas, llaves maestras o source de servicios privados. Ningún bot accede al repo cifrado ni sustituye a Vault como proxy privilegiado.
- El almacenamiento local Rust cifrado del custodio pasó CI offline inicial. El gateway mTLS/IPC, roles remotos, revocación y auditoría cifrada aún no existen; por ello el puente continúa denegando. Documento: docs/VAULT_SERVICE_BOUNDARY.md.
- Revisados ambos README; cambios exclusivamente documentales. Alpha, beta/stable intactos; Bot-Matter bloqueado. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Política obligatoria de cifrado para capacidades protegidas

- Toda información operativa que atraviese una capacidad protegida se clasifica como credencial: cifrado autenticado en tránsito/almacenamiento, claves externas y segregación por bot/socket/recurso. Sin cifrado o autoridad real se **deniega**, nunca se permite fallback en texto claro.
- Base-Matter público expone solo contratos, identificadores y solicitudes; **no conoce rutas ni nombres de repositorios privados**, no descarga implementación interna y no debe poseer claves para descifrar material privilegiado. El host confiable autoriza y transporta ciphertext opaco.
- Regla vinculante: `docs/PROTECTED_CAPABILITY_ENCRYPTION.md`. Contrato existente aún no implementa canal operativo cifrado. HMAC aislado no proporciona confidencialidad. Los datos operativos y auditorías deben seguir cifrados; el descifrado temporal solo ocurre en el proceso autorizado.
- Corrección documental, no modifica runtime/WhatsApp ni demuestra cumplimiento criptográfico. No promover `alpha` hasta pruebas Linux/Windows, seguridad y proveedor. Bot-Matter sigue bloqueado. Ambos README y registros de continuidad revisados.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Política obligatoria Vault-D019: protección equivalente a credenciales

- **Regla permanente del ecosistema:** TODOS los activos administrados por Vault — roles, permisos, decisiones, credenciales, políticas, metadatos, evidencia, auditoría, caché, respaldos y estados — deben cifrarse/autenticarse en reposo y transmitirse por canales cifrados y autenticados. Descifrado temporal sólo en memoria confiable; claves fuera de Git, nunca textos sensibles en logs, respuestas públicas ni archivos temporales.
- Base pública: sin rutas, URLs ni dependencias a repositorios privados. El selector provider/language/system y los puentes emiten solicitudes sin credenciales; todo dato o decisión privada del servicio Vault deberá viajar por un canal autenticado y cifrado, y jamás se persistirá en claro. No cambiar el código de runtime hasta existir gateway verificado. Al recibir un resultado mínimo autorizado, no volcarlo a logs, tests ni mensajes. `alpha` solamente; beta/stable intactos.
- La norma principal se mantiene en la política privada VAULT-D019. Esta actualización es documental y no acredita gateway Vault, ejecución privada o migración de sesiones. No conceder permisos sin verificación y no afirmar pruebas funcionales.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Selector público neutral para crear bots (alpha)

- Se añadió `src/bot_setup.rs`: contrato de selección `provider/language/system` con defaults virtuales `default/rust/host`. El núcleo NO lleva URLs, rutas ni dependencias hacia implementaciones privadas; proveedor real y permisos los resuelve un catálogo autenticado del host. Sin catálogo se deniega.
- Se añadió `matter-bot-init` como CLI **offline de solo descriptor JSON**; no genera runtime, no concede credenciales y no importa fuentes privadas. Guía: `docs/BOT_SETUP.md`.
- WhatsApp-Matter ya tiene extracción separada del proveedor Rust; no se realizó corte de sesiones ni borrado del proveedor que hoy utiliza el lanzador de Base. El gateway privado no existe aún. Bot-Matter continúa bloqueado.
- Revisar `cargo fmt --all -- --check`, `cargo check --all-targets --locked`, `cargo test --all-targets --locked`, CI Linux/Windows y proveedor tras este commit. README raíz y del proveedor actualizados, sin modificación beta/stable.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Corrección de rustfmt en puente privado (alpha)

- El CI Rust de SHA 5d0897cd8c71a895d5e7dc76777494e2ce7ffceb falló exclusivamente en etapa inicial rustfmt del puente `src/capabilities/mod.rs` y las pruebas `tests/private_capability_bridge.rs`; Windows y proveedor independiente estaban verdes. Se aplican únicamente las diferencias exactas del registro GitHub Actions, sin cambiar funcionalidad, reglas, autorización ni secretos.
- Continuidad: mantener `on|off|inherit`, `set` solo configuración; migración funcional de modos Anti pendiente. WhatsApp-Matter ya contiene copia separada de proveedor Rust y contratos Go, TS, JS; el corte de sesión no está autorizado ni probado.
- Revisados README raíz y proveedor. CI de este SHA nuevo pendiente, beta/stable intactos; Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Corrección de sintaxis Anti: on|off|inherit

- **Decisión actual:** los tres operadores de activación son exclusivamente `on|off|inherit`, tanto por filtro como por modo. El guion `-` queda DESCARTADO como operador; no implementarlo, mostrarlo ni usarlo como alias.
- `inherit` elimina únicamente el override del ámbito autorizado y hereda el valor superior. `set` permanece reservado a configuración; `anti` a consulta y activación. Se conserva `--include` / `--except` para selección dentro de modos.
- Especificación rectoría: [docs/ANTI_COMMAND_CONVENTIONS.md](docs/ANTI_COMMAND_CONVENTIONS.md). Corrección documental, **no** parser Rust, ni cambios de permisos, ni pruebas WhatsApp. Migrar runtime, help y menú antes de declarar el comando funcional. Beta/stable intactas. Bot-Matter sigue bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Reglas definitivas propuestas: Set configura; Anti activa y hereda

- **Diseño pendiente, sin cambio Rust:** `set` se reserva para configuración. `anti [regla] on|off|-` controla activación o retiro de override para heredar el valor superior; `set anti link on` queda descartado de la gramática objetivo.
- `anti --<mode> on|off|-` opera sobre un modo completo, opcionalmente limitado por `--include` y `--except` a filtros registrados (no archivos del servidor). Modos previstos: `--security` como subconjunto Anti y `--multimedia`, sin confundir Matter Security con filtros Anti.
- `--mod` conserva ámbito del socket; `--global` es predeterminado general y no puede editarse en modo vivo sin Vault. `-` nunca borra la política global. Actuaciones masivas requieren autorización y transacción/auditoría; en fallo se deniegan.
- Documento rector de continuidad: [docs/ANTI_COMMAND_CONVENTIONS.md](docs/ANTI_COMMAND_CONVENTIONS.md). Hay que actualizar router, ayuda, menú y pruebas en tarea posterior. No declarar implementado ni probado; `alpha` documentación solamente, sin modificar `beta`/`stable` y Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Puente público para capacidades protegidas (alpha, no desplegado)

- Se creó la API Rust de invocación anti.link en src/capabilities/anti_link.rs; sólo arma peticiones, no contiene implementación privada, claves ni permisos. Ausencia de gateway = rechazo. Los antis y =/>anti link existentes no cambian.
- Integradores podrán asociar su comando #antilink al puente mediante un gateway autenticado cuando exista, sin recibir código de ejecución ni acceso a repositorios privados. El ejecutor protegido deberá comprobar decisiones actuales y verificadas por alcance; los datos públicos de contexto no autentican a nadie.
- Scope: grupo, socket (--mod) y valores generales de lectura (--global). No se permiten mutaciones generales. Especificación: docs/PRIVATE_CAPABILITY_BRIDGE.md.
- README raíz y del proveedor revisados; pruebas unitarias de contrato añadidas. CI y pruebas reales pendientes; gateway privado y autoridad remota todavía NO desplegados. Alpha solamente, beta/stable intactos; Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Corrección del menú estático por ámbito

- Base previa c8554033bb0594886443a90c14dd0811576021c8. La plantilla `templates/matterssmith-menu.txt` mostraba el socket como `status --global`, heredado de una convención retirada. Se sustituyó por `status --mod`, se añadió consulta de predeterminado general `status --global` y se renombró el encendido por defecto del socket como `bot --mod on/off`.
- El cambio es de presentación; no modifica estado, privilegios ni políticas. `tests/control_style.rs` comprueba el nuevo encabezado; el contrato `help` mantiene los ámbitos equivalentes. Estado sin argumentos de los comandos implementados continúa siendo consulta, no guía.
- README revisados: 2/2. CI de este SHA pendiente; no desplegar en WhatsApp hasta completar Linux, Windows y proveedor. Beta/stable no se modifican. Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Ajuste de Rustfmt en pruebas públicas Anti

- Base previa 01822a6d32e43839c809ba0580b2b9564d931087. Se aplicaron las dos diferencias exactas de Rustfmt en `tests/whatsapp_public_readonly.rs` para las llamadas de propietario y comprobaciones de rechazo; sin cambios de lógica, autoría ni autorización.
- El controlador mantiene el estado sin argumentos para comandos realmente implementados, con ámbitos `--mod` de socket y `--global` de predeterminado general en los módulos que los soportan. Consultas públicas Anti no ejecutan acciones.
- README revisados: 2/2. CI del SHA nuevo pendiente y validación WhatsApp real pendiente. Beta/stable intactos. Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Verificación de consultas públicas Anti y estado sin argumentos

- SHA anterior f3c308ab3683693b80b05cdae1d569bcc04a2112. Las suites Linux/Windows habían superado el transporte y la mayor parte de los comandos, pero la nueva prueba de estado sin argumentos esperaba un encabezado anterior. Se ajustó la aserción a «Antis del grupo» conservando una respuesta real y distinguible del chat privado.
- Se incorporó una prueba de WhatsApp que habilita un grupo firmado y verifica que un usuario normal puede consultar `anti`, `anti link`, `anti --mod link` y `anti --global link` sin concesión de permisos, y que `anti link on` / `set anti link on` son denegados.
- Persistencia de políticas: todos OFF de fábrica, `--mod` socket, `--global` solo general sin Vault configurado. Ninguna consulta crea escrituras o acciones de moderación.
- README revisados: 2/2; CI del nuevo SHA pendiente, beta/stable sin cambios, Bot-Matter bloqueado. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Migración de pruebas HMAC/IPC al ámbito del socket

- Base previa baa59b01be636593b6742f78e66ddfcb53804db6. Se ajustaron las pruebas de `tests/control_ipc.rs` y `tests/whatsapp_bridge.rs` que enviaban el alias heredado `bot --global on` y consultaban `status --global` como si pertenecieran al socket. Las nuevas comprobaciones usan `bot --mod on` y `status --mod`, sin alterar el transporte HMAC, el antirreplay ni las firmas.
- La opción `--global` queda reservada al valor predeterminado general; en modo vivo no concede escritura global y requiere backend autenticado para guardar cambios. `--mod` es el socket propio, nunca otro.
- README revisados: 2/2. La integración de un resolvedor seguro de usuarios por respuesta/mención sigue pendiente. CI del nuevo SHA pendiente; beta/stable intactos, Bot-Matter bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Corrección compatibilidad de estado Anti y proveedor

- Base previa: 83e0a17b47c80c595a43b0d0168d0df74cdf6675. CI Linux y Windows encontraron una sola aserción heredada en `tests/anti.rs`: la etiqueta del grupo dejó de decir «Antis del grupo». Se restaura esa etiqueta; «chat privado» distingue DM, y «socket actual» sustituye al antiguo término ambiguo «socket global».
- Se aplicó la diferencia exacta de Rustfmt del proveedor `whatsapp-rust/src/lib.rs`, sin cambiar autorización ni contenidos.
- Consultas sin argumentos devuelven estado cuando existe: bot, anti, status, set y ajustes implementados. No crear respuestas ficticias de módulos pendientes o de usuarios sin metadatos verificados.
- README revisados: 2/2. CI del nuevo SHA pendiente; no integrar en beta/stable. Bot-Matter sigue bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — CI de consultas sin argumentos, formato y controles globales

- SHA anterior: 5b229870eea827864f48961fefb2278beca8bf33. Se aplicaron 21 ajustes exigidos por Rustfmt (despachador, consultas de estado y pruebas); `bot --mod on` ahora usa el tipo Rust correcto del token `action`.
- En modo WhatsApp unificado quedan bloqueadas **ambas** formas de escritura global: `bot --global on` y `bot on --global`; `bot --mod on` es la escritura local del socket autenticado. La prueba cubre el bypass de orden de argumentos.
- Se mantiene el comportamiento: comandos con estado, sin argumentos, muestran su valor actual; `help` explica la sintaxis sin ejecutar comandos. Anti permite consulta read-only en chat activo y registra solo configuración, no moderación.
- README revisados: 2/2. CI del nuevo SHA aún pendiente; no promover a beta/stable ni confirmar WhatsApp real. Bot-Matter sigue bloqueado.
- Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Consultas de estado sin argumentos y ayuda por ámbito

- La consulta de estado es el comportamiento predeterminado de las familias **con estado**: `=/>bot`, `=/>anti`, `=/>status`, `=/>set`, `=/>set style`, `=/>set lang`, `=/>set anti` y `=/>set anti link`. En un chat privado verificado, Anti consulta la configuración de ese chat. En un chat de grupo, la de ese grupo. Comandos meramente informativos o pendientes sin estado real mantienen sintaxis de ayuda o indisponibilidad.
- `--mod` identifica **este socket**; `--global`, **el valor predeterminado general**. No mezclar ambos: el socket no es global. Para Anti, `--global` muestra el fallback inmutable OFF/warn y no un registro Vault. Para status/bot en modo vivo, `--global` solo informa la disponibilidad del fallback general y jamás el socket. `bot --global on/off` se rechaza en WhatsApp vivo; `bot --mod on/off` configura el socket.
- `=/>set` y sus variantes sin valor consultan preferencias reales de menú; `=/>set --global` reporta los valores de fábrica, no una preferencia remota configurable. Los comandos `set anti` con argumentos son escrituras verificadas; sin argumentos solo consultan. `set anti link` sin operación muestra estado y lista de dominios actual.
- En chats habilitados, usuarios normales pueden leer estado Anti mediante un canal dedicado **sin escritura**, para `anti`, `anti <tipo>`, `anti --mod`, `anti --global`; el proveedor solo firma consultas limitadas, nunca `anti link on/off`. Los detalles privados del socket y los rangos globales no se divulgan.
- Los nombres/respuestas/menciones/números para consultar usuarios siguen **pendientes de resolvedor autenticado**; este cambio no simula estados de terceros.
- Los cambios de catálogo describen `--mod` cuando la familia lo soporta y eliminan la documentación errónea «--global = socket». No anunciar soporte universal de ámbitos en comandos pendientes.
- Pruebas añadidas/ajustadas: estado sin argumentos, ámbitos, no escalada, consultas públicas, contrato de help y compatibilidad. CI Linux/Windows y proveedor siguen siendo requisito antes de activar en servidor.
- README revisados: 2/2; sin promocionar a beta/stable, Bot-Matter bloqueado. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-19 — Control de ámbito estandarizado y seguridad de consulta por usuario

- Base anterior: `c584b3d55569`. Se aplicaron ajustes de Rustfmt a `src/control_scope.rs` y orden de `src/lib.rs` sin cambiar la autorización.
- El contrato `docs/CONTROL_SCOPE_CONTRACT.md` define: chat actual, `--mod` socket actual, `--global` predeterminado general; dos banderas son inválidas. Un ámbito no otorga permisos.
- El resolver de usuario por respuesta, mención, número o `user` es un pendiente de integración con metadatos verificados, no una función pública activa. No conceder por texto un rol ni divulgar identidad privada.
- Continuidad actualizada y READMEs revisados: 2/2. Verificación CI de este SHA pendiente. `beta`/`stable` intactos. Bot-Matter bloqueado.

## 2026-11-19 — Formato de resolver de comandos en ayuda

- Base alpha anterior 97472dbdca9a5a8a7f6f535fa91d73bccb9abbe4. La verificación Rustfmt solicitó reducir el filtro de nombre exacto o prefijo en `src/menu.rs` a una línea.
- Corrección puramente de estilo; ya está escrita la prueba de la ayuda por cita y de los subcomandos, y el transporte Whatsapp sigue sin ejecutar mensajes citados.
- README 2/2 revisados. CI del nuevo commit pendiente.

## 2026-11-19 — Resolver nombres de subcomandos en help

- SHA previo 42c95c8452528d70dcce19ae82b0dad187545610. El test de ayuda citado reveló que `help set role` intentaba interpretar `role` como un número de página de categoría.
- Solo una segunda palabra numérica selecciona página. Las consultas `help anti audit`, `help set role` y las citas con subcomandos ahora buscan el descriptor específico más largo; no ejecutan nada.
- Test ampliado. READMEs 2/2 revisados; CI de nuevo SHA pendiente.

## 2026-11-19 — Corrección final de formato y Clippy en ayuda citada

- Base alpha anterior 61d7af72039aa9b810a29396e263bc553ed71162. Se aplicaron diferencias exactas de Rustfmt en `src/menu.rs` y `clippy::unnecessary_lazy_evaluations` en el proveedor WhatsApp Rust (respuesta citada).
- `=/>help`, `=/>help anti`, `=/>help set anti link` y el uso respondiendo a un comando conservan seguridad y requisitos de habilitación.
- Archivos READMEs revisados 2/2; CI del nuevo SHA pendiente, aún sin verificar teléfono físico.

## 2026-11-19 — Prioridad de comandos sobre categoría de igual nombre

- SHA anterior: c41fdeb6f2fdefbaf1329376dc0f6418cc9c9a3e. Prueba real de Linux identificó un conflicto: `help anti` tomaba la categoría Anti y no la ficha de comando; también la antigua aserción `Ayuda: antilink` ya no corresponde a la nueva ficha `Ayuda completa`.
- Exactitud: el nombre exacto de comando tiene prioridad en `help`; para categorías siguen `help antis`, `help antis 1`, etc. El menú mantiene categorías sin cambios. Un comando citado se resuelve a metadata, no a ejecución.
- READMEs 2/2 actualizados y pruebas del cambio pendientes. El acceso sin registro y Anti OFF se mantienen.

## 2026-11-19 — Compatibilidad estricta del test de citas

- Base alpha anterior: 425bb2df3ac7a4541ce5a06f6eb4867e32259918. Rust provider 0.7 requiere el trait `MessageBuilderExt` para `Message::text`; en prueba `no_quote` se usa directamente el constructor explícito de `wa::Message`, sin dependencia adicional.
- READMEs 2/2 revisados. Comportamiento de consulta de ayuda citado sin cambios, y sin conceder ejecución por texto citado.
- Pruebas Linux/Windows/proveedor pendientes para el SHA de esta corrección.

## 2026-11-19 — Finalización de Rustfmt en prueba de ayuda por cita

- SHA anterior: 79b3335c521eaab335ad8f8167ae91aef34c847d. El comprobador solicitó solo el orden de imports en `tests/menu_catalog.rs`; se aplicó sin alterar lógica.
- `help <comando>` y `help` respondiendo al mensaje consultan metadatos, nunca ejecutan el comando citado. Anti sigue con ediciones/camuflaje en modo pasivo.
- README revisados 2/2; CI nuevo pendiente. No actualizar Debian hasta Linux, Windows y provider verdes.

## 2026-11-19 — Corrección CI de ayuda en mensaje citado

- SHA anterior 6e0a2956a035e7fb1f05d4f3217cb322b7aac7e7. Se corrigió la importación local de `matter_base::menu` en la prueba de ayuda por cita, sin cambiar el contrato.
- Se aplicó Rustfmt del proveedor: módulo help_reply, match del firmante read-only y orden de imports en main.rs.
- `help` citado devuelve **solo metadatos** y no ejecuta órdenes; se mantiene control por chat, tipo de remitente, HMAC, antirreplay y filtrado de manipulación.
- READMEs 2/2; esperar CI Linux/Windows/proveedor del SHA nuevo antes de probar en WhatsApp.

## 2026-11-19 — Formato y cobertura de ayuda contextual

- Base `alpha` anterior: 80eb18be86e5d35c87101164508e618906575176. Rustfmt exacto aplicado en `src/menu.rs` y `tests/menu_catalog.rs` según CI.
- `help` en respuesta a un mensaje usa citas de WhatsApp Rust sin ejecutarlas; quitada lógica duplicada en el proveedor y dependencia de test aislada bajo `#[cfg(test)]`.
- El acceso público a ayuda específica acepta `help set anti link`, `help anti audit`, `help set role`; las respuestas son solo metadatos. Reglas de bot OFF y Vault sin cambios.
- READMEs 2/2 revisados; esperar CI antes de actualizar servidor.

## 2026-11-19 — Ayuda completa y respuesta al mensaje citado

- Base alpha anterior: 9aa97bdda1113181785768da2d8ae7869f8dec52. `=/>help` solo ofrece el uso y explica la opción de responder a un comando; no muestra categorías.
- `=/>help <comando>` ahora expone categoría, descripción, estado real de catálogo, todas las formas de uso y restricciones documentadas; `help set anti link`, `help anti`, `help register` y `help set role` destacan su estado operativo.
- Proveedor WhatsApp Rust 0.7: al RESPONDER a un mensaje que contenga un comando con `=/>help`, extrae `extended_text_message.context_info.quoted_message` del mensaje recibido, rechaza otra conversación, limita longitud y envía solo `=/>help --quoted <base64url>` firmado por HMAC. El núcleo busca el nombre más específico en el catálogo, nunca ejecuta texto citado.
- Casos de prueba: quote de `set anti link`, `anti audit`, bot, registro, rol, cita cross-chat, cita ausente, contenido inválido y lectura directa. No hay delegación de permisos ni activación de comandos desde citas.
- READMEs revisados 2/2; CI SHA nuevo pendiente. Guardrails Anti conservados y Bot-Matter sigue bloqueado.

## 2026-11-19 — Ajuste Rustfmt de política Anti por grupos activos

- SHA previo d0afffdff09a5f73965f7f640b31dd7141cdf6f8. Apliqué formato de CI para `bot_admission(...).decision.enabled` de `inspect_anti_observation`; no cambia lógica.
- Monitoreo pasivo solo en grupos activados por propietario, edición cifrada sin clave permanece no inspeccionada, comandos camuflados nunca se ejecutan.
- README revisados 2/2. Pendiente CI del nuevo SHA y confirmación real en WhatsApp.

## 2026-11-19 — Privacidad y semántica de ediciones Anti

- Base previo ffb8a7a344d010f870e195571e8d0d14285e6478. La pasarela de inspección Anti registra metadatos de mensajes de grupos **solo si el propietario habilitó ese grupo** según política actual del socket. Grupos apagados se omiten; la pasarela no introduce una excepción de activación.
- Una edición clásica sin `edited_message.text_content()` ya no se marca como descifrada/legible: se considera **opaca sin inspeccionar**, igual que un sobre E2EE sin clave original.
- Sin dar permisos, ejecutar comandos normalizados ni realizar moderación. `anti audit` conserva solo conteos para grupo activo.
- Ambos README revisados; CI del SHA siguiente pendiente.

## 2026-11-19 — Corrección CI de auditoría y documentaciones del proveedor

- Base previo fdbad8252aa080c0988be136236a6a5620bc547e. Se aplicaron las diferencias de Rustfmt de la función `anti audit` y tests.
- Solucionado `clippy::empty_line_after_doc_comments` en `providers/whatsapp-rust/src/lib.rs`: documentos del firmante y del nuevo evento Anti quedan correctamente vinculados a sus métodos.
- `=/>anti audit` sólo muestra conteos, sin cuerpos/identificadores. El puente no ejecuta mensajes editados ni normalizados y todos los antis continúan apagados inicialmente.
- READMEs 2/2 revisados; CI del SHA siguiente pendiente. No habilitar el despliegue hasta tres suites verdes.

## 2026-11-19 — Auditoría de mensajes editados y camuflados

- Base alpha previo: 1aaf76e48930959f45f72bede16e4e33228d6ae4. `=/>anti audit` permite consultar contadores de ediciones legibles, cifradas sin inspeccionar, comandos disimulados y enlaces disimulados del grupo. `=/>anti --global audit` en privado del dueño agrega el socket.
- Se audita simultáneamente edición y camuflaje, sin conservar cuerpo, remitente ni identificador de mensaje. En un mismo evento pueden aumentar varios contadores; son indicadores, no personas culpables.
- Filtros OFF y acciones automáticas desconectadas, no hay borrado ni expulsión. Comandos alterados no se ejecutan.
- Clippy del test con carácter invisible: se usa escape explícito `\\u{200B}`.
- READMEs 2/2 revisados, CI del nuevo commit pendiente. Precaución: ediciones cifradas del cliente sin secreto original se clasifican como no inspeccionadas.

## 2026-11-19 — Corrección CI menú Anti y proveedor

- El SHA anterior `876d0b7420c8214937cdeb76916ab51ac3378622` ya pasó el formato del núcleo, pero Windows indicó una expectativa antigua: `set anti link` está en **página 4**, no en página 1 de Anti; test ajustado con página real. Las páginas 1–4 siguen cubiertas, sin redes sociales.
- El proveedor requirió un ajuste exacto de Rustfmt para la prueba de firma de Anti; no cambia HMAC ni código operativo.
- Menú sigue sin comandos sociales; lista chat/socket y observación Anti firmada con ediciones y camuflaje en estado pasivo. No hay moderación automática.
- README revisados 2/2; CI nuevo pendiente.

## 2026-11-19 — CI Rustfmt para puente de inspección WhatsApp

- SHA previo: 8f8d8981980aef7655651c15d9d7ea79ca978d35. Se aplicaron exactamente las diferencias de rustfmt detectadas en `src/control.rs`, `tests/anti.rs` y `tests/whatsapp_public_readonly.rs`.
- Transporte HMAC de observación Anti (solo grupo; sin acciones), estados original/editado legible/editado cifrado ilegible, antirreplay y normalización sin ejecutar texto.
- READMEs revisados 2/2; CI del nuevo SHA pendiente, todavía no autorizar actualización del servidor.

## 2026-11-19 — Observación Anti real desde WhatsApp, sin conceder permisos

- Base alpha inicial: `c4428b4e4fb9e781aea8a98a85d776d67edf2cbd`. El proveedor Rust ahora observa mensajes de grupos, incluidos textos originales, ediciones clásicas `ProtocolMessage.MESSAGE_EDIT` y sobres cifrados `MESSAGE_EDIT` identificables. Las ediciones cifradas sin clave del mensaje padre se registran como **ilegibles** y nunca se despachan como comandos.
- Un SignedFrame HMAC ya existente, con prefijo interno no disponible como orden pública, enlaza mensaje/grupo/remitente reales a un canal **exclusivamente de inspección**. El puente verifica HMAC, JID, timestamp, antirreplay y ámbito de grupo; no llama al dispatcher administrativo ni manda respuestas.
- El inspector `AntiStore::inspect_message` detecta dominios y camuflaje con metadatos de edición; solo guarda tipo/ámbito en SQLite privado, **no cuerpos ni JIDs de remitentes**. Todos los antis permanecen OFF y moderación aún no está conectada.
- Pruebas nuevas cubren firma del proveedor, edición recibida de otro participante, duplicados, firma alterada y rechazo de monitorización en privado. Se mantienen pruebas de desactivación por defecto y coincidencias de dominio.
- Edición cifrada E2EE moderna requiere recuperar `messageContextInfo.messageSecret` del mensaje padre; no se descifra automáticamente en whatsapp-rust 0.7. Una edición detectada pero ilegible debe tratarse como no inspeccionada.
- README revisados 2/2. CI de esta revisión pendiente; prueba real WhatsApp posterior, Bot-Matter bloqueado.

## 2026-11-19 — Contrato central de inspección editada y camuflaje

- Base SHA previo: 6941fa23706dc41a9005e9c37f820a7e692d18d2. Nuevo módulo `src/anti_guard.rs` con `EditState`: original, editado legible y editado cifrado NO legible. Normalización de análisis detecta separadores Unicode, caracteres invisibles, control bidi, cambios de puntuación, rutas malformadas y prefijos confusos.
- **Regla fundamental:** no despachar nunca un comando normalizado; únicamente inspeccionar y auditar. Un texto alterado o cifrado no representa permiso para ejecutarlo ni para moderar.
- `AntiStore::inspect_message` acepta el estado de edición verificado por el proveedor y aplica el detector `antilink` usando el contenido inspeccionable. Registra únicamente tipo de evento y ámbito en SQLite: ni cuerpo, ni identificador de persona, ni mensaje original.
- Los filtros sin detector específico aún NO reciben adaptadores multimedia (antiimage, antiabuse, etc.); compartir metadatos de edición será la fase de integración del proveedor. Ediciones cifradas modernas requieren clave de secreto del mensaje original en whatsapp-rust 0.7, por lo que se registran como NO inspeccionadas.
- Corrige fallo CI menú: la primera página de Anti contiene `antilink`, no la segunda tras retirar reglas de redes.
- README revisados 2/2. Código nuevo CI pendiente. Sin activar moderación, roles ni Bot-Matter.

## 2026-11-19 — Primer cierre de CI AntiLink

- SHA previo: b5b2615e6989a1fc1c29227bd921c8bab2c4bb07.
- CI detectó diferencias de formato Rust en `src/anti.rs`, `src/control.rs`, `tests/anti.rs` y `tests/menu_catalog.rs`. Se aplicaron las diferencias exactas, sin cambios de lógica.
- Los cambios funcionales anteriores: retiro de Anti por redes sociales, lista de dominios chat/socket, OFF predeterminado, SQLite privado y auditado.
- Próxima fase inmediata: análisis de mensajes editados, camuflaje y detección de protocolo. Historial y pruebas del proveedor; no ejecutar comandos alterados ni prometer lectura de ediciones cifradas sin su clave.
- README revisados 2/2; GitHub Actions nuevo SHA pendientes.

## 2026-11-19 — AntiLink por lista de dominios, sin filtros de redes sociales

- Base alpha anterior: `8b0fc5516e6d8ab7e313469bfbd05bd1103d7f30`.
- Se eliminaron del registro y del menú `antilinkwa`, `antilinktelegram`, `antilinkdiscord`, `antilinkinstagram`, `antilinkfacebook`, `antilinktiktok`, `antilinkyoutube`, `antilinkx`, `antilinkshort` y `antilinkphishing`. Las tablas antiguas conservan sus filas sin ejecutarlas ni eliminarlas; no se reactivan tras reiniciar.
- Queda solo el detector genérico `antilink`. Su lista permite dominios como `t.me`, `instagram.com` o `youtube.com` bajo un **único** filtro. Compara host exacto y subdominios (no substrings); lista vacía => no detecciones.
- Nuevo comando `=/>set anti link add|del|list <dominios>` para el **chat actual** firmado, en grupos o privado, y `=/>set anti link --global add|del|list ...` para todo el socket; alias `=/>set antilink`. El global hereda hacia cada chat. Cambios persistentes SQLite privados, auditados y autorizados al propietario; hasta 12 entradas por comando y 64 por ámbito. No altera encendido. Un global `del` no borra override local.
- En grupos `=/>anti link on|off|inherit` sigue separando configuración de habilitación. Todos los antis OFF inicialmente; aun si está ON el detector es solo lectura y NO ejecuta moderación, expulsión ni borrado automático.
- Pruebas: persistencia, herencia, aislamiento, URL con dominio exacto, rechazo de sintaxis, no ejecución de nombres retirados y menú sin entradas de redes; CI de este SHA pendiente.
- README revisados 2/2. Bot-Matter sigue bloqueado. Siguiente: verificar CI y pedir prueba WhatsApp de `set anti link` en el chat propio y un grupo autorizado.


## Límite de comercio Matter

Revisar `docs/COMMERCE_ECOSYSTEM_BOUNDARY.md` antes de añadir código de producto, propiedad, garantía, flete o API de tienda a Base-Matter. Base solo contratos de core y seguridad, Vault autoridad de propiedad y roles, Marketplace dominio comercial. Mantener la prioridad actual y Bot-Matter bloqueado; registrar documentación/README en cada commit.

## 2026-11-19 — Corrección de formato en acceso invitado

- Base alpha anterior: 3c1fa6f325df63718eb67eefb9ce1a66ff4424e4.
- Proveedor WhatsApp verificó PASS para el primer cambio. CI núcleo detuvo por rustfmt: orden alfabético de módulos y dos bloques de tests con espaciado incorrecto. Diferencias exactas aplicadas.
- Política intacta: lectura para invitados sin registro cuando el chat esté habilitado; `=/>register` informativo; Vault no recibe datos y no se asignan roles.
- Vault-Matter `matter` actualizó contrato de invitados en `850071e1bda6f62d68eea802666e45474d379825`.
- README revisados: 2/2. Nuevo CI pendiente; no afirmar teléfono probado.

## 2026-11-19 — Modo invitado estilo demo, registro voluntario

- HEAD remoto alpha antes del cambio: ea7c0da6c579f24406093940e7677fe6a349dfbd. El usuario confirmó que se debe poder usar el bot sin registro, como una versión de prueba: **no imponer CURP, biometría, género, edad ni inscripción Vault para comandos básicos**.
- Nuevo contrato Rust `src/guest.rs`: status e información de registro disponibles sin bot activo; menú, ayuda, diagnósticos de lectura, créditos y ayuda de bot disponibles solo donde el socket/chat fue habilitado; deniega escrituras, perfil Vault, verificación civil y ejecución de código a invitados.
- `=/>register` publica estado de prueba sin crear cuenta; `=/>register start` indica que el gateway de Vault aún no está listo y NO almacena datos. Ruta pública firmada en el proveedor y HMAC/antirreplay normales, incluyendo estado OFF. Descriptor en menú Principal.
- No se lanzó Bot-Matter: el contrato es reutilizable cuando se desbloquee. Ninguna concesión automática ni limitación arbitraria por tiempo. Los bot comandos `#` aún dependen de su runtime preparado y autorizado.
- Dos pruebas nuevas: acceso invitado/read-only con bot desactivado y matriz de capacidades. README revisados: 2/2. CI del nuevo SHA pendiente. Siguiente: confirmar UI de WhatsApp y contratos Vault del invitado; continuar corrección Anti pendiente.

## 2026-11-19 — Clippy Rust del receptor ListResponse

- CI del SHA 031ebb79ad1edc7c81d68a8997ba9c11918681b5: proveedor compiló y todos sus tests pasaron; Clippy estricta falló en tests/ui.rs por un `..Default::default()` innecesario en `SingleSelectReply`. Se quitó sin modificar protocolo ni permisos.
- README revisados 2/2. CI del nuevo SHA pendiente. Siguiente: lista de dominios personalizable en vez de reglas anti por red social, después prueba real con =/>test ui.

## 2026-11-19 — Respuestas de listas WhatsApp y verificación auténtica del botón

- Base alpha: 37698e3967af5b2857c252473d5ad792a289a3e1. Una selección del menú produce burbuja, pero no dispara respuesta como el texto escrito manualmente.
- Añadida lectura de ListResponseMessage.single_select_reply.selected_row_id y TemplateButtonReplyMessage.selected_id a NativeFlow/ButtonsResponse existentes; IDs bajo lista blanca estricta. Firma HMAC, identidad y antirrepetición se mantienen.
- El ACK manual es una prueba de comando, no de botón. Solo el evento interactivo decodificado y autorizado muestra «✅ Botón verificado»; un log sin teléfonos confirma el evento.
- Test de respuestas ListResponse y de rechazo de IDs no autorizados. README revisados 2/2; CI y prueba en móvil pendientes.

## 2026-11-19 — Corrección Rustfmt + tests TS18/TS19 nativos

- Base alpha: 351d4d4a416cf8aa6b15fc33a6607bf1150763b7; Linux y Windows del cambio de menú sin fallo conocido al iniciar esta corrección, proveedor falló por `cargo fmt --check` antes de compilar.
- Aplicadas las cuatro diferencias exactas de formato que reportó CI en `providers/whatsapp-rust/src/main.rs` y `src/ui.rs`.
- Prueba nueva `native_ts18_ts19_buttons_use_quick_reply_and_readonly_ack_ids`: verifica 2/3 quick replies, los IDs cerrados Audio/MP4/Enlace, el texto mostrado y el enrutamiento de ACK. No activa permisos ni descargas.
- Las filas del selector permanecen como títulos exactos `=/>menu <categoría>` sin `Abrir menú`. En grupos y chats sin activación se mantienen las restricciones existentes.
- CI del siguiente SHA pendiente. HTML RichResponse sigue sin representación móvil confirmada. README revisados: 2/2.

## 2026-11-19 — Burbuja de selección y tarjetas compatibles

- Reporte visual Android: al pulsar «Categorías», el cliente publicaba «☾︎ Anti / Abrir menú» en vez del comando elegido. El selector ahora usa `title: "=/>menu anti"` y elimina `description`. El ID opaco y su enrutamiento HMAC siguen intactos; la burbuja depende de cómo WhatsApp represente esa fila.
- `MATTER_WA_MENU_LAB=1` añade tarjetas NativeFlow de prueba TS18/TS19 en menús raíz de **chats privados habilitados**. Sus botones únicamente emiten ACK de lectura y pasan por las comprobaciones existentes. Si el envío nativo falla, se intenta la tarjeta legacy.
- El chat privado del propietario compara adicionalmente el transporte legacy y sigue siendo el único lugar que puede ensayar Rich HTML y audio. No se envía HTML, multimedia ni comparaciones de legacy a lectores externos o grupos.
- RichResponse HTML no equivale a HTML web y el cliente puede descartarlo sin dar error: estado **experimental sin visualización confirmada**. El HTML offline continúa disponible.
- No se modifican roles, antis, activación, secretos ni derechos de ejecución. Bot-Matter permanece bloqueado. CI Linux/Windows/proveedor y prueba de teléfono para este SHA pendientes. README revisados: 2/2.

## 2026-11-19 — Instrucciones compactas y citas WhatsApp (propuesta de Leito)

- Base GitHub alpha: `8a1176ff7cdfe1d86c5c5d689c4ec2e9cd1620c0`. Nueva sugerencia de Dev MS Leito Delfin 3 Siss respaldada por capturas del menú en Android.
- `=/>menu` en estilo `classic`: sustituir seis explicaciones extensas con marcos `│` por cuatro líneas breves con prefijo literal `> ` de cita WhatsApp. Conservar encabezado, cierre, categorías visibles, botón único y estado autenticado. `status` con bot OFF, identidad para admin, externos OFF y aislamiento/auditoría siguen expresados.
- `style none`: texto igualmente compacto pero sin tipografía ni cita decorativa.
- `TextFormat::Quote` permite reutilizar citas de una o varias líneas sin introducir HTML o alterar controles. Registrar `whatsapp.quote` en `templates/message-alphabets.json`; sumar pruebas de cuatro líneas compactas y renderizado reutilizable.
- Cambios sólo de presentación: ninguna operación, permiso, categoría, sesión, Vault ni laboratorio TS18/TS19 se altera. Seguimiento en `AGENTS.md`, `docs/DECISION_LOG.md`, `docs/WORK_CONTINUITY.md`, `docs/DEVELOPMENT_STATUS.md`.
- README revisados: 2/2. CI Linux, Windows y proveedor sobre el nuevo SHA: pendiente. Captura visual del formato cita en WhatsApp: pendiente.

## 2026-11-19 — Corrección de plantilla CRLF en Windows

- Base alpha: 96bd61fc8a61ca745f91e4b89a62d4bf3611832f.
- CI Windows del SHA anterior: el test de tipografía falló porque la plantilla de texto conservó CRLF en Windows, y el cierre terminaba en retorno de carro.
- Solución: normalizar `\r\n` a `\n` antes de renderizar mensajes arbitrarios. No afecta texto, caracteres o permisos.
- Linux había completado sus verificaciones; proveedor en validación del SHA previo. Repetir los tres trabajos para el nuevo SHA.
- README revisados: 2/2; WhatsApp real pendiente.

## 2026-11-19 — Rustfmt final de selector de categorías

- Base alpha: 605ae3bf3da68de49276f1ef9d68d6e1b77f8161; Linux Rust completó correctamente sus pruebas de formato, compilación, tests, Clippy y documentación.
- El proveedor Rust falló sólo en formato de la expresión que valida el manifiesto. Se aplicó el diff exacto del CI.
- Windows y proveedor del nuevo SHA requieren nueva confirmación. Sin cambios en permisos, sesiones, Vault o plantilla visual.
- README revisados: 2/2. Continuidad: validar CI para este SHA y probar =/>menu en WhatsApp real.

## 2026-11-19 — Rustfmt y tipado del cambio de menú

- Base alpha previa: 83cc0f993e24b1ea70659c6e11d5bf8277015302.
- GitHub Actions de la revisión inicial: formato FAIL en proveedor y Rust; se aplicaron exactamente las diferencias de rustfmt de ambos trabajos.
- Se hace explícita la comparación `&str` frente a `String` del manifiesto de categorías activas, y el índice de los alfabetos JSON.
- No cambian categorías, alcance, comandos, botones, permisos ni datos de Vault.
- Siguiente: comprobar CI Linux/Windows/proveedor y después pantalla real en WhatsApp.
- README revisados: 2/2. CI del siguiente SHA: pendiente.

## 2026-11-19 — Cambio visual solicitado: tipografías y categorías activas

- Base remota alpha: 8639b9e4beab5217f344766d74c1b85578b3daba.
- Idea de Leito: negritas para títulos, `código inline` para comandos, soporte de bloques ```código```; separar información y ornamento.
- Ocultar todas las categorías sin comandos implementados en menú principal, agregación, submenús y botón de WhatsApp. Catálogo contractual de 21 entradas preservado.
- Archivos funcionales: src/menu.rs, providers/whatsapp-rust/src/ui.rs, src/message_typography.rs, src/lib.rs, templates/menu-visible-categories.json, templates/message-alphabets.json y templates/message-frame.txt.
- Pruebas de catálogo, interfaz y puente ajustadas; menús heredados por compatibilidad conservan su autenticación HMAC y permisos.
- Continuidad: revisar CI de este commit (Linux/Windows/proveedor). Si falla, corregir en alpha y actualizar estos cuatro registros. Después realizar prueba de pantalla en WhatsApp de =/>menu y selector Categorías, junto a TS18/TS19, sonido y Rich HTML opcional. Beta/stable sin cambios.
- README revisados: 2/2. CI y pantalla real pendientes.

## 2026-11-18 — Se corrigió la posición de la prueba de Grupo
El commit anterior sustituyó por error el caso POSITIVO "menu group"
y dejó Grupo en la lista NEGATIVA. Ahora la lista positiva contiene
Grupo (una de las 21 entradas) y la negativa prueba "menu unknown".
No se modificó el signer ni se ampliaron permisos. README
revisados: 2/2. Revalidación del nuevo SHA pendiente.

# Base-Matter — repository instructions

## 2026-11-18 — Corrección de test y checkpoint tras CI

CI del SHA 97de8ac mostró:
- La suite del proveedor marcó fallida una aserción heredada que
  rechazaba `=/>menu group`, aunque «Grupo» es una de las 21
  categorías autorizadas. El caso negativo ahora es
  `=/>menu unknown`; todas las categorías siguen probándose.
- La verificación documental detectó que el commit previo omitió
  modificar docs/WORK_CONTINUITY.md. Este commit lo corrige
  y refuerza la regla de registrar el checkpoint SIEMPRE.
- Los cambios son tests/documentación, no permisos de escritura.
- README revisados: 2/2. CI nuevo pendiente.


## 2026-11-18 — Test real de 21 categorías y documentos de WhatsApp

La plantilla antigua de pruebas sólo renderiza "menu" raíz y
rechaza submenús. Se movió la prueba de las 21 categorías y páginas
a un fixture dinámico con MenuPreferences en memoria, sin alterar
la política de producción. Corrección Rustfmt del provider lib.rs.
Se actualizaron las guías del menú TS18/TS19, RichResponse y sonido.
README revisados: 2/2. CI y prueba real del teléfono pendientes.


## 2026-11-18 — Corrección Rustfmt laboratorio y listas canónicas

El CI detectó formato no estándar en los módulos del proveedor, en
el catálogo de 21 rutas y en sus pruebas. Se aplicó exactamente el
estilo solicitado a imports, match, tarjetas y arrays de test.
No se modificó la autorización de escritura ni se habilitó IA/Vault.
README revisados: 2/2. CI del nuevo SHA por confirmar.


## 2026-11-18 — Selector: 21 categorías y páginas admitidas (pruebas)
El proveedor de entrada de lectores acepta exclusivamente las 21
categorías autorizadas y páginas 1–3, además de aliases antiguos,
siempre como lectura y sujetos a identidad PN/LID, HMAC, antirreplay
y activación. Se añadieron pruebas para cada opción y para botones
TS18/TS19 Audio/MP4/Enlace y HTML con audio no automático.
La prueba de `=/>menu group` ahora debe pasar (es una categoría
autorizada); comandos no registrados siguen rechazados.
README revisados: 2/2. CI de este SHA pendiente.


## 2026-11-18 — Laboratorio del menú en el chat propio
La prueba =/>menu mantiene primero las 21 categorías originales y UN
selector «Categorías». Con MATTER_WA_MENU_LAB=1, solo en self-chat
autenticado del dueño, se ensayan HTML RichResponse opcional,
tarjetas TS18/TS19 Audio/MP4/Enlace y audio Ogg/Opus original.
No hay autoplay, JS, descarga real ni permisos extra por pulsaciones;
nunca enviar estas pruebas a terceros. Requerir fallback texto.
Registrar cada cambio también en DECISION_LOG, WORK_CONTINUITY,
DEVELOPMENT_STATUS y revisar ambos README.


## REGLA PRIORITARIA — CONTINUIDAD Y DECISIONES POR COMMIT (2026-11-18)

Consultar siempre, **antes de modificar**, docs/WORK_CONTINUITY.md,
docs/DECISION_LOG.md, docs/CATEGORY_CONTRACT.md, docs/MATTER_AI.md,
docs/DEVELOPMENT_STATUS.md y todos los README. Recuperar el SHA real
de GitHub y el CI de ese SHA. El registro más reciente prevalece sobre
notas históricas contradictorias de este documento.

Por CADA idea, decisión, cambio, corrección de Rustfmt, prueba o
actualización que produzca un nuevo commit, editar EN ESE MISMO COMMIT:
- AGENTS.md: instrucción vigente, o referencia con estado y corrección;
- docs/DECISION_LOG.md: origen de la idea, decisión, archivos y límites;
- docs/WORK_CONTINUITY.md: SHA anterior, alcance, pruebas, pendientes,
  bloqueos, pasos exactos de reanudación y próximo trabajo;
- docs/DEVELOPMENT_STATUS.md: resumen técnico por etapa.
Revisar TODOS los README rastreados antes de cada commit, actualizar
cualquier texto desactualizado e indicar «README revisados: 2/2».
El CI valida la presencia de estos cambios conjuntos. El nuevo
commit debe publicarse y compararse con la rama remota antes de
informar que está seguro. Nunca inventar SHA ni resultados CI:
anotar «pendiente de CI» en el commit inicial y comprobar acciones
reales al terminar. Un nuevo cambio después de revisar CI actualiza
los cuatro registros otra vez.

No publicar secretos, PN/LID, sesiones, prompts privados ni credenciales.
No realizar reset --hard de trabajo local sin respaldarlo, ni activar
Matter-Bot antes de cumplir los criterios de Base-Matter. Trabajar
sobre alpha sin alterar beta o stable hasta aprobación y pruebas.

### Autorización de Jeriel: estado actualizado
El propietario de Matterssmith informó el 18-11-2026 que Jeriel,
creador de implementación externa (GitHub: jerielweb), le concedió usar su clave
para la IA prevista SIN comunicar límites numéricos. Ya no está
«pendiente de respuesta». Registro privado en Vault-Matter:
docs/AI_PERMISSION_AURA_REED.md (rama matter, commit 8872f9c).
Esto es consentimiento COMUNICADO POR EL SOLICITANTE, no una
concesión técnica ya activada. Sin cuota informada no significa
sin cuotas del proveedor. Ninguna clave se ha provisionado, no hay
worker Vault de IA desplegado y no se autorizan consola, escritura,
dispositivos ni roles por este permiso. Sólo registrar usos
previstos (orientación de menús, asesoría/programación) y activar
tras verificación/cifrado/recibo de política. Nunca copiar clave.


## Regla de salida de menús y ayuda (2026-11-18)
El menú sólo lista categorías y sintaxis disponible; no ofrecer narraciones, explicación de implementación ni opciones no implementadas. `help` sin argumentos enseña sintaxis de ayuda, no el menú; `help <comando|categoria>` es el lugar de detalle. Si un comando no tiene función al invocarse sin argumentos, responde con `Uso` y sus parámetros reales. `style none` tiene idéntica semántica sin adornos. Véase `docs/CATEGORY_CONTRACT.md`.

## Contrato visual exacto de menú (noviembre 2026)
Respetar la cenefa inicial/final, encabezado global, 21 categorías cerradas, autoridad descriptiva, bloque dinámico de identidad/socket/rango/estado e instrucciones conforme a [docs/CATEGORY_CONTRACT.md](docs/CATEGORY_CONTRACT.md). Sólo un botón «Categorías»; no listar ni etiquetar categorías vacías. `style none` debe operar sin símbolos. Nunca confundir propietario verificado del socket con Owner Global de Vault, ni exponer PN/LID a terceros. No inventar rangos, número total ni estado.

## Aplicación del catálogo (alpha, noviembre 2026)
La presentación `src/menu.rs` agrupa ahora comandos únicamente en las 20 categorías permitidas; `Todo` es la entrada 21 y agrega comandos. Categorías autorizadas sin comandos visibles quedan vacías. `providers/whatsapp-rust/src/ui.rs` mantiene un solo botón «Categorías» y páginas para llegar a las 21 entradas; ninguna fila de paginación constituye una nueva categoría. Los antiguos nombres de módulos solo son rutas internas y aliases. Los directorios aún necesitan migración física; no confundir ese trabajo con añadir categorías. La aceptación final requiere CI completo y prueba real de WhatsApp.

## Regla vinculante de categorías cerradas — 2026-11-18

**Consultar antes de cambiar cualquier menú:** [docs/CATEGORY_CONTRACT.md](docs/CATEGORY_CONTRACT.md). El propietario fijó **21 entradas exactas**, en el orden de su muestra: IA, Anti, Todo, Configuración, Descargas, Economía, Diversión, Gacha, Juegos, Grupo, Información, Enlaces, Principal, Modo, Propietario, Perfil, Reacciones, Búsqueda, Conexiones, Sistema, Utilidades. **No inventar, renombrar ni añadir categorías**. Todo es una vista agregada, no un destino para comandos. Un comando existente se reubica en alguna entrada permitida; nombres heredados de módulos sólo pueden ser aliases internos. Ningún comando pendiente se declara operativo. WhatsApp conserva un único botón «Categorías». La migración del código debe completar el contrato y sus pruebas antes de promover a beta.


## UI NativeFlow de categorías (2026-11-18)

El proveedor `ui.rs` ofrece UN SOLO botón selector NativeFlow «Categorías» (single_select), con nueve categorías reales y «Todo» =/>menu all como fila. La presentación del dueño emplea `╭─💠`, `│·♪·╠[`, `│·♪·╚[` y `╰───────────⟨ 🌀`. No mostrar botones separados «Ayuda»/«Ver todo», ni inventar categorías sin ejecutor. Se admite respuesta legacy ButtonsResponseMessage de los botones fila Go, solo con IDs cerrados. Ninguna selección concede capacidades. El cliente WhatsApp real no está probado. Efectos HTML y stickers de roles quedan separados y desactivados sin autorización/datos reales.


## Prioridad UX confirmada 2026-11-18

Menú compacto, ayuda por categorías y botones al estilo SendButtonsRow; el propietario confirmó que HTML/JS y sonido se ven funcionando en su referencia externa, pero falta demostrar equivalencia en whatsapp-rust. Pantalla completa solo al mantener pulsado un botón HTML, sonidos solo por interacción. Soporte futuro de stickers de verificación de rangos cuando llegue el código; visual no concede autoridad Vault. No activar moderación por defecto.


## Referencia prioritaria del propietario — botones de fila del ejemplo Go (2026-11-18)

El propietario proporcionó código fuente `package dl` con comandos `ts18` y
`ts19`. Conservar el original en `docs/references/ts18_ts19_buttons.go.txt`.
Señal visual deseada: tarjeta con miniatura JPEG cuadrada, título y texto
descriptivo, con botones INFERIORES horizontales (Audio, MP4 y, opcional,
Enlace). La función Go que muestra esa tarjeta es `c.SendButtonsRow`.
El ejemplo no acredita soporte de HTML nativo ni del selector de países de
otra imagen. Solo sirve como referencia de interfaz; Rust sigue siendo el
lenguaje del proveedor y núcleo. No incorporar código Go ni habilitar
descargas o acciones desde botones sin verificar contratos, autorización
y cliente WhatsApp real. La observación del propietario de que los botones
actuales no funcionan y el menú antis es ilegible es un bug de UX abierto.
Ver `docs/WHATSAPP_BUTTON_CARD_REFERENCE.md`.


## Contrato de menú de Base-Matter, 2026-11-18

`src/menu.rs` contiene contratos de presentación:
nueve carpetas y un módulo por comando, sin
autoridad de ejecución. Los menús se generan
automáticamente y muestran `[pendiente]` cuando
no existe ejecutor. Estilo classic con
`╞═╦═`, `│♪║`, `│♪╠`, `│♪╚`;
estilo none sin símbolos. Idiomas es/en.
El prefijo global aparece una sola vez y no
se agrega marca personal ni créditos al menú.
Solo el dueño autenticado cambia el estilo
desde el privado; persistir en SQLite separado.

Las respuestas rápidas solo ejecutan consultas
en el puente HMAC/PN/LID, nunca modifican
activación ni roles. El HTML completo es
experimental, sin pruebas de renderizado móvil.
No borrar la plantilla antigua hasta auditar
sus consumidores, pero no usarla en el
controlador de producción. Jeriel ya comunicó autorización para la IA planeada,
sin límites específicos reportados; no hay una concesión
Vault activa ni clave importada. Ningún secreto se
transmite por WhatsApp. Ver `docs/MENU_CATALOG.md`.

## Contrato de permisos de IA concedidos por titulares — 2026-11-18

Cada clave externa pertenece al titular de la API. Su disponibilidad
en un repositorio compartido o una sesión GitHub **no autoriza su uso**.
Obtener consentimiento específico, alcance, modelos, cuotas, datos
permitidos y vencimiento. Vault-Matter conservará credenciales
cifradas únicamente y aplicará esas condiciones por código antes
de invocar modelos; además pondrá las restricciones del titular en
las instrucciones prioritarias de la IA para **cada llamada**.
No publicar credenciales ni en código, README, mensajes o logs.

Base-Matter no debe manejar claves directas ni invocar APIs con
fallos de Vault: usar solo `src/vault_ai.rs` con Unix socket y
`MATTER_VAULT_AI_UID` del broker de confianza. Rechazar mensajes
sin `policy_applied=true`, concesión válida, revisión positiva
y capacidad exacta. El broker y el verificador de licencias
no están desplegados, por tanto se falla cerrado. Los
permisos del modelo no autorizan ejecución directa, sandbox,
roles, acceso a dispositivos ni publicación de código.
No añadir créditos ni marca personal al menú de Base-Matter.

## Contrato 2026-11-18 — `matter` es programación asistida

El usuario reasignó `matter` desde su reserva anterior:
ahora es un asistente tipo Codex que pregunta y propone
planes, **no ejecuta comandos ni cambia archivos**.
Nunca volver a registrarlo como alias del sandbox o consola.
Se verificó `repositorio externo` en master/test;
no se encontró una integración Venice/Claude en los
archivos consultados. No copiar ni publicar secretos de
ese bot. Credenciales solo del servicio privado.

Jerarquía de proveedores: Claude > Venice > OpenAI,
según clave y modelo explícitos. El protocolo y los
endpoints están en `src/matter_ai.rs`. API no equivale a
permiso Vault, rol global o escritura GitHub. Solo PN/LID
propio, contexto privado, HMAC y antirreplay autorizan
el comando; las peticiones externas fallan cerrado.
Sin prueba en cuenta real no declarar el agente listo.
Los comandos directos `console`/`eval`/`test` y las
alternativas `sandbox`/`sandbox test` son independientes.
No incluir marcas personales ni créditos automáticos
en respuestas o menús de Base-Matter.

## Invariante más reciente — ensayo RichResponse del propietario, solo self-chat

El archivo `rich_preview.rs` y el CLI `--rich-preview-*` conservan
su naturaleza offline. Como continuación separada, `rich_transport.rs`
puede empaquetar el JSON validado como `wa::AIRichResponseMessage`,
**sin** `botForwardedMessage`, `0@bot`, `forwardOrigin` ni
`isForwarded` inventados. Solo se intenta enviar si el operador fijó
`MATTER_WA_RICH_HTML=1`, el control HMAC ya fue autorizado y el
mensaje es del propietario en su chat privado propio. No habilitar
grupos, privados externos ni funciones administrativas por este modo.
Ante error de envío, fallback NativeFlow/texto. Un envío aceptado no
demuestra que el cliente renderice la hoja. No se declara soporte
Android/iOS hasta la prueba manual. Mantener todo desactivado por defecto.

## Invariante adicional — compatibilidad de Rich HTML (alpha, 2026-11-18)

Se revisaron ejemplos no confiables de Go/JS/HTML recibidos en
`xd.zip`, usados exclusivamente como referencia de datos.
Nunca copiar el origen falso Meta AI `0@bot`, marcar como
reenviado un mensaje que no lo fue ni activar scripts HTML
mediante el protocolo de WhatsApp. No incorporar juegos/medios
externos a Base-Matter sin contratos, licencias y pruebas.

El módulo `providers/whatsapp-rust/src/rich_preview.rs` construye
HTML estático y estructura JSON experimental **solo offline**.
El CLI `--rich-preview-html/json` no debe tocar sesión,
credenciales ni red. HTML en WhatsApp **no está demostrado**
y no se debe confundir con botones NativeFlow (opt-in).
Bot-Matter permanece bloqueado. READMEs 2/2 antes de commits.

## Contrato nuevo — botones NativeFlow y HTML breve (alpha, 2026-11-18)

Solicitud expresa: preparar controles interactivos reales al estilo de botones
de Telegram, conservando íntegro el menú original en **un solo mensaje**.
El proveedor Rust `whatsapp-rust` 0.7.0 ofrece envío de protobuf
`InteractiveMessage.NativeFlowMessage` y respuestas `quick_reply`;
integrar sin Node y con un único proceso dueño de la sesión.

El envío de NativeFlow es **opt-in** mediante
`MATTER_WA_NATIVE_BUTTONS=1`, desactivado por defecto hasta probar
recepción y visualización reales, con fallback texto si el envío falla.
Los tres botones iniciales son exclusivamente
`status`, `menu`, `credits`: toda respuesta de botón vuelve a
pasar por la comprobación de identidad y firma HMAC de Base-Matter.
No activar `bot on/off` ni roles mediante IDs de botón.

HTML breve de estilo debe convertirse a texto WhatsApp con etiquetas
permitidas y validación cerrada. No enviar `FOAHtmlPrimitiveDemoDONOTUSE`,
HTML/CSS/JS ejecutable ni afirmar WebView nativo. **No se puede
garantizar la distinción Android/iPhone por el evento actual.**
No usar heurísticas de JID; botones específicos por sistema deberán
esperar metadatos autenticados y pruebas en ambos clientes.

## Invariante de usuario actualizada — 2026-11-18: restaurar diseño original y alcance de status

Esta instrucción expresa del propietario prevalece sobre la sección antigua de
menú abreviado y prohibición de créditos en el **menú**. El menú completo de
`templates/matterssmith-menu.txt` conserva exactamente el encabezado ornamental,
`Matterssmith`, `Base-Matter`, las 12 líneas de comandos, el cierre con 🌀 y
`Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].` una sola vez.
No repetir ese pie en respuestas ordinarias de `status`, ajustes ni errores.
Conservar las decoraciones por chat para las otras respuestas.

`=/>status` es consulta de estado del chat actual, permitida a cualquier
usuario con identidad WhatsApp verificada, también con el bot apagado, en
grupos y privados externos. No concede poderes, roles ni acceso a otro socket.
`=/>status --global` expone políticas de socket solamente al propietario
autenticado, incluso si lo envía desde un grupo; las lecturas externas reciben
una explicación sin revelar el estado global. Mutaciones siempre reservadas al
dueño. Es obligatorio probar ambas rutas firmadas y el renderizador real,
manteniendo Bot-Matter bloqueado y antis apagados por defecto.

## Invariante vigente de interfaz — 2026-11-18

- Los créditos `Hecho por Lournyx Matterssmith [Lou-Nyx].`
  siguen en todos los códigos y documentos correspondientes,
  **nunca** como pie automático de cada respuesta WhatsApp.
  El único comando visible de atribución es `=/>credits`
  (alias `creditos` y `créditos`), sin añadir autoridad
  a lectores externos.
- El menú único presenta el prefijo global `=/>` una sola vez;
  las variantes comparten una entrada abreviada
  (`status [--global]`, `bot [ámbito] on|off|inherit`).
  El marco común no repite los títulos Matterssmith/Base-Matter.
- El tema por chat puede usar `{{TITLE}}` y `{{ACCENT}}`
  de forma opcional, pero el marco base debe continuar sin ambos
  títulos. `{{BODY}}` es obligatorio, único y acotado.
- HTML incrustado no es equivalente a HTML web normal:
  Rich compatible usa tipos experimentales no validados para Rust/iOS.
  No enviar scripts no confiables en mensajes ni convertir
  a Node. No inferir Android/iPhone por IDs de mensajes;
  usar una señal autenticada y compatibilidad probada
  antes de seleccionar botones por dispositivo.
- Esta revisión es solo `alpha`. Repetir Rustfmt/Clippy/tests
  en Debian y probar el menú en WhatsApp antes de promover.


Read `docs/DEVELOPMENT_STATUS.md`, the root README and architecture before work.
Inspect actual code, Git status, branch, ignored files and applicable nested instructions.
Do not assume a past report is current. Preserve useful existing implementations.

### Invariante de plantilla por chat (alpha; 2026-11-18)

El registro `ControlThemes` debe compartirse entre el menú y el
IPC. El identificador del chat solo se usa para seleccionar estilo
**después** de que el puente valide HMAC, ámbito, actor y replay.
Cada resultado con texto —incluidos estado, políticas, auditoría,
ayuda y previsualizaciones— se representa mediante el renderizador
de `src/control_style.rs`. No insertar marcos Unicode directamente
en cada comando. El proveedor `whatsapp-rust` **no** aplica otra
plantilla a un mensaje ya formateado por IPC, aunque tenga tema
de grupo distinto. La ruta de salida comprueba longitud y controles
antes del reconocimiento idempotente del tema.

La plantilla de estilo por grupo puede configurarse mediante
`ControlThemes::set_community` con `ControlTheme::with_template`
validado; todavía no hay comando persistente `=/>set style`,
y no debe afirmarse lo contrario. `community` en las políticas
de activación es un tipo de chat distinto del ámbito de
personalización de temas; su encendido sigue sin aplicarse
sin metadatos atestiguados de WhatsApp.

## Contrato prioritario del propietario — 2026-11-18 (sustituye comandos anteriores)

- En WhatsApp, **solo `=/>bot on/off/inherit`** gestiona la activación. Retirar
  `=/>on/off` de proveedor, puente, ayuda y menús; el gate de power queda
  interno. `bot on` activa en una transacción la política autorizada y el
  gate operativo, sin necesitar una segunda acción; `bot off` nunca apaga
  chats ajenos. Los viejos APIs de power del núcleo son compatibilidad,
  **nunca comandos de WhatsApp**.
- `=/>bot on/off` es el chat exacto; `=/>bot --global on/off` es la política
  por defecto del socket; `=/>bot group/private/channel/community on/off`
  son políticas por tipo. Comunidad significa *grupo de avisos* y **solo**
  debe aplicarse cuando el proveedor atestigüe el tipo mediante metadatos;
  nunca asumirlo a partir de la terminación `@g.us`. Canales también
  requieren identidad de proveedor verificada. Ámbitos externos apagados
  por defecto, estado `=/>status` siempre disponible.
- Menú global **sin categorías**. Tomar el marco, símbolos y espaciado
  del ejemplo del propietario, NO importar sus categorías ni comandos `#`.
  Los diseños viven en `templates/matterssmith-control.txt` y
  `templates/matterssmith-menu.txt`, fuera de manejadores de comandos.
  Cada respuesta, incluidas las operaciones REGISTER y vistas previas
  de WhatsApp, debe pasar por el renderizador compartido de
  `src/control_style.rs` con `\n` reales. Permitir sustitución controlada
  por alcance sin modificar seguridad, rutas ni handlers.
- Roles: Vault-Matter sigue siendo autoridad exclusiva; sin lector remoto
  autenticado, no existe ninguna concesión operativa de rango local.
- Publicar cambios primero en alpha. Promover a beta únicamente revisiones
  concretas con compilación, pruebas y uso real verificados; beta→stable
  después de estabilidad repetible. Las ramas ya divergen: no hacer merges
  ciegos ni sobrescribir sus commits propios.

## Identity

Preserve the project's visual identity and existing credits. Where credits apply:

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

Do not add a separate author line or attribute project authorship to automation.
Preserve upstream copyright/license notices when importing provider code.

## Git and verification

Default development: `alpha` (experimental), `beta` (integration), `stable` (releases). GitHub is the source of truth. `stable` is the repository default. Only these THREE branches should remain after migration. Legacy references `matter`, `matter-beta`, `stable-hardening-20261117` and `stable-socket-owner-control-20261117` have no exclusive commits relative to their replacements; an authorized repository administrator may delete their refs after updating consumers and preserving tags or release references as appropriate. Never rewrite unique commits or delete session data.
Inspect all local differences first. When dirty, protect tracked and new
nonignored files with `git stash push -u`. Fetch origin, switch to the explicitly selected `alpha` or `beta` branch,
reset ONLY to the verified remote head of the explicitly selected working branch, restore the stash and inspect conflicts. Do not mix `alpha`, `beta` and legacy `matter-beta` during recovery. If fetch
or stash restoration fails, stop dependent modifications/verification, retain
recovery data and report the failure. Never use git clean or remove ignored
sessions, databases or credentials. Preserve unrelated stashes and user changes.

Run cargo fmt --all, cargo check --all-targets, cargo test and git diff --check
for implementation checkpoints. Report actual results. Do not change global
linker/toolchain configuration without demonstrated need.

The user has authorized committing and pushing verified development checkpoints
to alpha for experimental checkpoints. Promote reviewed, independently verified subsets by PR to beta, then stable. Review EVERY repository README before EACH commit, report total,
reviewed, updated, unchanged, findings, fixes and pending issues. Update affected
README/code/contracts together; preserve correct content and design. Check new
files, full diff, examples, internal links, credits and accidental secrets.
Confirm the pushed SHA against origin. The owner has authorized promoting independently verified stable subsets to
`stable`, not a bulk merge of incomplete alpha/beta. Require green CI on the exact
candidate SHA and preserve divergent stable commits (including Cargo.lock
history). Leave all unverified work in alpha.

## Scope and continuity

Finish Matter-Base before starting Matter-Bot. Continue H audit/corrections,
I integration/resilience, J security, K contracts and L release readiness.
Missing earlier prerequisites must be implemented and tested; do not call
interfaces, mocks or isolated tests a completed external integration.
Record exact next work, changes, tests and blockers in docs/DEVELOPMENT_STATUS.md
at checkpoints and before ending a session. Preserve its historical entries.

Priority is Matter-Base with the real Matter-Vault contract and global control
commands. Vault is independent and must not store platform credentials/sessions.
Do not change cryptographic formats without compatibility/migration review.
Intercept `=` and `/>` control prefixes before the normal router. Only the socket
owner can power it on/off. A global owner label is not authority over another
socket; an explicit socket ID still needs authorization. Operational power is
independent of network connection. Powered-off sockets execute no normal commands.
Policy precedence when powered on: Group > Socket > Global > None (deny).
Preserve socket isolation and persist/audit administrative changes atomically.

## Owner correction — real group operations and encrypted socket roles (2026-11-17)

- A real WhatsApp `=/>status`, `=/>on`, `=/>help` and `=/>menu`
  round-trip was observed in the self-chat after PN/LID correction.
  This proves the private owner bridge works, not group functionality.
- WhatsApp private self-chat accepts **only socket-wide configuration**:
  power, status, socket-role changes, read-only role catalog and audit.
  Menus, commands targeting groups/communities, recovery previews and
  normal bot functionality must not be handled in private.
- WhatsApp group events need a **verified actual group JID and sender**
  from the authenticated Rust connection and authenticated HMAC binding.
  Owner-only `=/>group status/on/off/inherit`, `=/>group role`,
  menus and appropriately scoped preview commands are being integrated
  in alpha; never accept a text-supplied group ID as authority.
- Only the real socket owner can change power and group policy. A global
  project owner, `co-owner` or `staff` label is **not** a bypass.
  Project-level ranks, per-bot ranks and per-socket/per-group ranks are
  separate security namespaces; do not infer one from another.
- Socket/group ranks: `owner` is the immutable validated socket owner;
  other available ranks are `co-owner`, `admin`, `moderator`,
  `operator`, `trusted`, `member`, `restricted`, `banned`.
  `user` remains implicit and never creates a role-grant entry.
  All changes must be owner-authorized, audited and persisted.
- A local SQLite role record is **not** GitHub durability. Before
  claiming Vault-Matter integration, implement verified encrypted
  role snapshot publication and recovery through an authenticated
  GitHub/Vault provider with CAS, key isolation and audit. No plaintext
  roles or secrets in Git, and no WhatsApp session files in Vault.
  Fail closed on inaccessible Vault; do not fabricate successful sync.
- Alpha is for regressions and trials; promote isolated, verified
  changes by review to beta then stable, never bulk-merge divergent
  histories. Operate from a single Git clone and shared Cargo build
  cache in the owner's one-terminal environment. Preserve sessions.

## Safety invariant: external chat surfaces default OFF

The `group`, external `private`, and `channel` kinds must remain
disabled unless the verified socket owner explicitly enables that kind
or an exact supported chat scope. A socket-wide `--global on`
**must not** make all joined groups or unknown private DMs respond
automatically. `inherit` removes an override, falling back to the
kind default; missing kind default means deny. The owner's own
private self-chat uses a separate `kind:self` scope and can
inherit the socket fallback. Never conflate external-private
with self-chat settings. New regression tests must prove default
denial even when the socket-global policy is enabled.

## Verified-public-read exception (alpha; identity boundary)

The earlier owner-only HMAC path remains exclusive for mutations.
Incoming `from_me=false` events may enter a **different**
HMAC-signed path only for `status/estado`, `menu/menú`
(with one category), and argument-free `bot`.
The signer must obtain actor and destination JIDs from the
authenticated WhatsApp event and verify the linked client
own PN/LID; never elevate an external sender to socket owner.
The controller must verify signature, exact context, nonce/
timestamp and replay, then use a **read-only** policy/menu
dispatcher. Status is available when bot-off, while menu
is silent. Any control/mutation/debug/global exposure by
this path is forbidden. No arbitrary extension callbacks.

The owner's self-chat has an independent `kind:self`
activation setting. `kind:private` applies to external
private chats only. Do not infer newsletter/channel
identity from group/private and do not claim it works until
its provider source is verified. Tests must include incoming
group and external-private traffic plus attempted privilege
escalation. `beta/stable` remain untouched.

## Owner update — activation commands and menu design (current alpha contract)

This section supersedes the older 2026-11-17 statement that menus
must be group-only and that help/h remain valid. The user now requires:
- `=/>status` as the **effective current-chat bot policy** even
  while disabled; `=/>status --global` reports actual default
  policy and socket power independently. The socket is not the bot.
- `=/>bot on/off/inherit` for the chat, bot defaults for
  `group/private/channel` in owner-private configuration,
  `=/>bot --global on/off` for the entire socket's fallback.
  Specific chat > kind > socket global > deny, with socket power
  always a separate outer gate.
- `=/>menu` in any authenticated, bot-enabled context, with
  a distinct Matterssmith Unicode theme and categorized entries.
  `=/>help` and `=/>h` are retired. When the bot is disabled,
  menu and normal commands are silent; status and the authenticated
  owner's necessary recovery/configuration actions remain available.
- `=/>set` without arguments describes configuration;
  `=/>set role` never performs local grants. Translation aliases
  must be explicitly mapped, not arbitrary text matches. The
  optional final `--debug` may expose safe technical context to
  the verified owner but never secrets, raw identities or role data.
- `--global` specifies a **policy scope**, not a role.
  `mod` is a group-moderation authorization requirement,
  `self` is socket-owner plus explicitly Vault-authorized delegates,
  and `selfmod` requires both capabilities. None are implicit
  authority; delegated execution requires a verified Vault reader.
- `=/>set style/theme`, explicitly approved `#menu`
  visual adaptation and AI-backed `--auto` are future
  capabilities. Do not copy commands, users, source
  identities, third-party links, tokens or permissions from
  another bot's message; preview before applying.
- `menu/status` for external actors and WhatsApp channels requires
  a new signed ingress model. Never simply remove the
  `from_me` check to make unauthenticated messages work.
- Develop/test on alpha only; do not promote incomplete
  features to beta or stable. Full command semantics and
  limitations: `docs/BOT_POLICY_V2.md`.

## New authoritative policy: Vault-Matter owns ALL socket/group role state

- Vault-Matter is the **sole authoritative role manager** for socket
  and group roles. Base-Matter has **read-only** decision/query access
  to Vault and no GitHub Vault write credentials or role mutation API.
- A role only takes effect after fresh authenticated Vault confirmation;
  no record, unreadable Vault, bad scope/actor, expired proof or
  revoked revision => deny. No local default grants or offline copy.
- Vault-Matter alone may approve commands from its own authenticated
  WhatsApp/Telegram/Discord gateways, write encrypted role state and
  audit records, and recover from its private repository. A forwarded
  message or Base-generated relay is not itself verified user consent.
- Base's original authenticated socket owner can power down the socket
  without delegated role checks; project staff/owners never inherit
  socket rank permissions implicitly.
- `user` is an implicit absence of a grant; every explicit non-default
  rank is Vault-owned. Local `RoleStore` and encrypted outbox remain
  test utilities, never installed as a live second role authority.
- Alpha WhatsApp controller MUST NOT install local socket role stores
  or allow `set role` to mutate SQLite pending Vault service.
  Keep `=/>roles` honest about missing authority.
- Build a separate Vault Rust service and read-only verified Base
  interface, not a plaintext roles file or GitHub token in the Base
  process. See `docs/VAULT_ROLE_AUTHORITY.md`.
- Continue alpha -> verified beta -> independently validated stable,
  without declaring a working integration from schema-only metadata.

## Current hard constraints — owner clarification 2026-11-17

- Every \`*-Matter\` repository is part of the Matter ecosystem; Bot-Matter
  will consume its components in a later, separate stage.
- DO NOT implement, refactor or launch Bot-Matter until Base-Matter is complete.
  Freeze separate platform prototypes until core readiness, unless the owner
  explicitly reauthorizes them.
- Historical WhatsApp pairing-code connection/ping tests were undertaken
  before this beta version. Do not erase that history. However, do not claim
  the current remote Base repository contains a verified live WhatsApp
  connection without actual source and an end-to-end test.
- WhatsApp linking MUST use pairing code only. QR must not be exposed,
  advertised or used as fallback. Never overwrite existing local sessions.
- The former ping is a test only; it is NOT a permanent global command.
  Global control is implemented by Base-Matter using canonical \`=/>\`,
  independent from the bot's own command prefix and even when the bot is off.
  Legacy \`=\` and \`/>\` aliases are retained until an intentional migration.
- Preserve every ecosystem repository's history and respect the fact that
  provider modules are ultimately consumed by Bot-Matter, not developed as
  an excuse to start Bot-Matter early.

## Lenguajes y WhatsApp — corrección expresa del propietario

- Lenguajes principales: Python, C++ y Rust. Mantener Rust como núcleo y proveedor de WhatsApp ya trabajado. C y Go son secundarios; JavaScript/Node.js es terciario y NO sustituye ni dirige la implementación `whatsapp-rust`.
- Recuperar el código histórico `src/providers/whatsapp/mod.rs` del commit `3c36d97bb` para continuidad; conservar licencias, datos de sesiones y progreso existente.
- Prioridad actual: completar comandos globales, seguridad, verificación y componentes pendientes de Base-Matter sobre Rust. No seguir desarrollando la sonda Baileys/Node ni Bot-Matter.
- La vinculación WhatsApp es exclusivamente por pairing code; el `ping` anterior era una prueba y se retira de comandos durables.
- Atribuir comandos/archivos con el crédito exacto: `Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].` (en comentarios o notas discretas), sin línea duplicada de Autor.
- El estado `powered` de un socket NO implica que esté habilitada su política de ejecución. Las pruebas deben mantener esa separación.

## Updated ecosystem direction (user instruction)

- Target name WhatsApp-Matter replaces Matter-Baileys.
- Target name Telegram-Matter replaces Matter-Telegraf.
- All other repositories follow <Component>-Matter, with Base-Matter and
  Vault-Matter first. Preserve Matterssmith credits and stable branches.
- Inspect and rename the actual GitHub repositories when ecosystem work begins;
  documenting these targets does not mean remote repositories were renamed.
- Each platform repository may contain multiple provider methods in separate
  directories, e.g. providers/baileys and providers/telegraf. Verify the official
  upstream source, pin its revision, preserve history/licenses/notices and keep
  local modifications traceable. Do not clone unverified lookalike repositories.
- Adapters implement universal Matter-Base contracts. Platform libraries and
  provider-specific changes remain in their platform repository, outside Base.
- Full ecosystem management does not imply bypassing a platform's permissions.
- Real WhatsApp verification uses a secondary test account and a single process
  owning its connection; never overwrite an existing session. Then verify
  equivalent Telegram and Discord functionality where supported.
- This scope does not relax Matter-Base readiness criteria. External service
  availability/account linking must be reported honestly when blocked.

## Proveedor Rust verificable

El proveedor de WhatsApp seleccionado es whatsapp-rust, ejecutado desde providers/whatsapp-rust con biblioteca fijada, sesión SQLite privada y pairing code. No utilizar Node/Baileys en sustitución. No afirmar estabilidad hasta comprobar compilación y una sesión real autorizada. Revisar su README y el README raíz antes de cada commit.

## Estado de ramas (instrucción del propietario 2026-11-17)

- Nuevas ramas canónicas: `stable` (release; creada desde `matter`), `beta` (integración; creada desde `matter-beta`) y `alpha` (experimental; creada desde `matter-beta`).
- `matter` y `matter-beta` se conservan temporalmente sin borrar ni reescribir su historial; el predeterminado sigue siendo `matter` hasta cambio separado en GitHub.
- Flujo: cambios en `alpha` -> CI -> revisión por PR a `beta` -> comprobación real externa -> PR a `stable`. No hacer merge global de ramas divergentes. Ver `docs/BRANCH_STRATEGY.md`.
- En cada commit leer los DOS README (raíz y `providers/whatsapp-rust/README.md`), actualizar los afectados y reportar revisión, resultados y problemas.

## Comunidad oficial REGISTER y =/>start

- La orden canónica `=/>start` pertenece a Base-Matter. El controlador autentica el socket y su propietario; el adaptador `whatsapp-rust` verifica el contexto privado del dueño y consulta las comunidades de la sesión autorizada.
- Fase primera (segura): inventario de comunidades, prueba de rol admin del dueño y búsqueda de subgrupos oficiales mediante el encabezado EXACTO `MATTER:OFFICIAL:register:<community-id>` situado en la primera línea de la descripción. El título por sí solo no identifica un grupo oficial.
- La relación comunidad/subgrupo debe venir del proveedor autenticado; un texto o ID de WhatsApp enviado por terceros jamás confiere autoridad. Resolver PN/LID sin adivinar identidades.
- Fase de plan: comparar identidad oficial, nombre, descripción, foto, permisos y enlaces; preparar acciones idempotentes. No crear grupos ni cambiar administradores por la mera ejecución de `start`.
- Fase de aplicación separada: verificar admin de comunidad Y admin del grupo, consentimiento/autorización para cada mutación, aprobación específica del plan vigente, revisión de conflictos, auditoría transaccional, límites de tasa y recuperación. Permitir crear el grupo REGISTER si no existe; vincularlo a la comunidad con autorización explícita y sin duplicados.
- Las DOS cuentas de confianza se deben configurar mediante identidad validada y participación aprobada; nunca inventar números, agregar ni promover usuarios sin verificar consentimientos y permisos de WhatsApp.
- Los administradores existentes solo recibirán una solicitud moderada de enlaces de invitación, evitando menciones masivas, y solamente si la política del grupo lo autoriza. Esos enlaces se guardan cifrados, con caducidad, revocación y uso explícito para búsqueda de asistencia Matter. No publicar enlaces privados sin consentimiento.
- Menú único y diseño comunitario: separar componentes visuales reutilizables (encabezado, cuerpo y pie corto sin atribución automática) de la lógica de autorización. Configurar tema por comunidad; mantener el crédito Matterssmith en código y en `=/>credits` exclusivamente.
- NO anunciar que hay un escaneo o mutación real si el proveedor no confirma su resultado. Conservar pruebas y diferencias respecto a la biblioteca `whatsapp-rust`.

## Interoperabilidad con otros bots: #matter

- `#matter` es comando voluntario de ENTRADA de bots ajenos; NO sustituye `=/>`, que sigue como control canónico en Base-Matter. Los bots externos deben integrarse por contrato versionado de adaptador/IPC autenticado y permisos de mínimo privilegio.
- Identidad de actor, socket, bot externo, canal, alcance, expiración y nonce deben venir de enlace autentificado. No confiar en nombres, números o texto como prueba de identidad, ni permitir acceso a sockets ajenos.
- Sin compartir tokens, claves maestras ni archivos de sesión por defecto. Si un proveedor incompatible requiere migración, crear un EXPORT LOCAL ENCRIPTADO, voluntario y autorizado por dueño, con bloqueo de proceso y controles de origen/destino; jamás duplicar sesiones activas o publicar credenciales en Git/Vault.
- Solo mapear capacidades compatibles; Telegram, Discord y plataformas externas pueden carecer de algunas operaciones y deben reportarlo.

## Menú universal y copia de estética (instrucción correctiva 2026-11-17)

- `=/>menu`, `=/>help` y `=/>h` muestran exclusivamente los comandos
  globales reales en texto plano, sin estética inventada por Base-Matter.
- La intención es leer una respuesta real del comando `menu` de OTRO
  bot, con fuente identificada y permiso del propietario, y extraer
  SOLAMENTE su diseño decorativo. No copiar su lista de comandos,
  identidad, credenciales, enlaces, base de datos, sesiones ni lógica.
- No afirmar que Base observa otros bots sin una sesión autorizada,
  fuente real y control de mensajes. Los estilos importados deben
  validarse y aislarse por comunidad antes de activarse.
- `#matter` queda como interfaz opcional para integraciones externas
  autenticadas; no sustituye el prefijo `=/>` ni copia sesiones activas.

## Recuperación comunitaria =/>add++ (solicitud 2026-11-17)

- Objetivo: anticipar pérdida de una comunidad, preservando un inventario privado de sus integrantes y la posibilidad de ofrecerles entrar voluntariamente en una comunidad reemplazo.
- La sintaxis exacta es `=/>add++` (dos signos más). Requerir autorización global del propietario del socket y verificación admin en el origen y destino. El bot normal apagado no modifica ese control.
- Separar la lectura de miembros, instantánea cifrada y plan de invitación de las mutaciones. Sin consentimiento, límites de WhatsApp o permisos no añadir de golpe a terceros. Evitar reintentos intensivos y suspender ante señales de restricciones.
- Poner en cuarentena `apply` hasta tener verificación de consentimiento, plan revisado, idempotencia y pruebas externas. Las instantáneas cifradas no son sesiones WhatsApp y no se publican en Git.
- El grupo de emergencia puede llevar el nombre de la comunidad, acompañado de `Respaldo`, para evitar suplantar el original. Si la comunidad fue suspendida antes del respaldo y no hay acceso, no afirmar recuperación posible.

## Gramática de =/>add (petición 2026-11-17)

- Las órdenes universales nuevas son `=/>add user <número|@usuario|reply> [group|community <id>]`, `=/>add group [--hide] community <id>`, `=/>add community <id>`, `=/>add community new --Nombre`, `=/>add community backup <origen> to <destino> [--hide]`.
- `<id>` admite `official` y, para el subgrupo oficial configurado, `official --register`. La resolución debe emplear IDs realmente autenticados, nunca coincidencias de título.
- El bot solo debe planificar y reportar, NO añadir usuarios sin su consentimiento ni eludir ajustes de privacidad, cuotas o suspensiones. La promoción de un grupo a otra comunidad exige autorización admin, verificación del chat origen, destino y capacidad API. `--hide` es una preferencia, no una técnica para ocultar usuarios.
- Un mensaje citado se resuelve desde metadata confiable. Un alias @usuario solo se acepta si el proveedor da una resolución de identidad comprobable. Los comandos de grupo aún no cuentan con admisión de mensajes grupales: no declarar mutaciones completas.
- `=/>add++` sigue siendo diferente: inventario y respaldo cifrado preventivo de participantes; no es autorización para incorporaciones masivas.

## 2026-11-25 — Consola y ping alpha

Por solicitud del propietario, registro compacto con nombre de perfil, username y LID si disponibles, grupo/nombre/JID, IPC y TX con latencias y colores ANSI en terminal. `=/>ping` es lectura autenticada, no `#ping`; mide RTT local del controlador. No modificar sesiones ni Vault; metadatos no autorizan acciones. README revisados: 2/2. CI y verificación de formato/compilación pendientes, equipo de pruebas reportado caído. No iniciar dos proveedores con la misma identidad.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-11-25 — Ping de Matter-Bot y corrección CI alpha

El propietario define la plantilla original de Matter-Bot en `docs/MATTER_BOT_PING.md` (Socket, Process, Total). Separada del control autenticado `=/>ping`; `#ping` no se habilita en el proveedor de control. Se aplican diferencias rustfmt exactas de CI y se actualiza prueba IPC: ping autenticado aceptado, replay duplicado y argumentos extra denegados. CI anterior falló formato y expectativa histórica de ping; nueva ejecución pendiente. Error local instabox-se en whatsapp_theme_scopes sin causa inicial en la salida. No tocar sesiones/Vault. README revisados: 2/2.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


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


## 2026-12-02 — Exec aislado y progreso editable

Owner principal exclusivo para Exec; Eval requiere owner global. Se corrige el probe del sandbox (cinco argumentos finales, no cuatro), se transmiten solo eventos Cargo tipados, sin log crudo; se conserva el registro privado. Exec/Eval se programan como trabajo único y bloquean mantenimiento concurrente. Update informa fases reales, preserva el ACK final antes de activar y crea una continuación ante rechazo confirmado. Las respuestas de texto normales usan una página inicialmente visualmente vacía y luego edición; reacciones, HTML y botones conservan su protocolo. No se afirma indetectabilidad ni render confirmado. CI anterior: proveedor y Windows aprobados, pruebas del núcleo/Clippy aprobadas; fallaron probe sintético y registros de continuidad, corregidos aquí. Verificación del nuevo commit y prueba WhatsApp/aislamiento real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-02 — Conservación de progreso y límites explícitos

El informe final de Exec/Eval conserva las filas de su página, crea una continuación si no cabe y declara eventos omitidos por límites. Las pruebas Cargo se numeran sin transmitir nombres privados ni stdout libre. Exec exige un namespace de usuario explícito. El texto inicial vacío es un formato de presentación, no una garantía de invisibilidad; la edición y sus metadatos siguen siendo observables. CI 46901692950: núcleo, rustfmt, pruebas, Clippy y adaptador aprobados; validación completa del proveedor y del servidor compartido aún pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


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

## 2026-12-02 — Verificación Rich: continuidad atómica

CI 46997683374 de 80ff80a aprobó pruebas offline del proveedor Baileys-Rust, Windows, formato, compilación, pruebas, doctests, Clippy, selector, diagnóstico sintético y adaptador. Falló exclusivamente el gate de continuidad porque el commit final no modificó los cuatro registros conjuntamente. Se actualizan los cuatro en un único commit, sin desactivar ninguna comprobación ni modificar el código, sesiones, permisos o metadatos. El kit de colaborador técnico se conserva como referencia técnica privada; su integración adicional y render real siguen pendientes. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]. Colaboración técnica: colaborador técnico.


## 2026-12-07 — Capture automático y clasificación de formato cliente

El propietario solicita Capture automático para salidas de bots, no solo menús. Se utiliza get_device del SDK Rust fijado b91d902, referencia funcional implementación externa cmd/system/tel.ts, sin copiar fuente ni dependencias JS. La clasificación heurística de formato del ID solo se agrega al perfil técnico anónimo de candidatos ya detectados por catálogo o señales de bot (no clasifica una conversación normal como bot por Web). Etiquetas cerradas web/android/ios/desktop/unknown; sin guardar ID, identidad, datos del dispositivo o correlación persistente con personas. No prueba sistema operativo ni bot real. Se excluyen comandos de control de la ruta pasiva y se limita cada espera de reacción automática a 2 s, con diagnóstico booleano de retorno SDK; el análisis y almacenamiento no requieren reacción exitosa. Se añaden pruebas offline de clasificación, ausencia de ID y rechazo de texto ordinario. CI e85a01b (47883201631): proveedor, adaptador y Windows aprobados; núcleo falló en gate documental de continuidad, que se corrige en este commit atómico. Nuevo CI y activación WhatsApp pendientes. README revisados: 2/2 (secciones actuales). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-07 — Status modular y privacidad de Capture

Por instrucción del propietario, =/>status capture, =/>estado capture y =/>capture status consultan el módulo en grupos y privados. El controlador firma el resultado de autorización y verifica Vault para Owner global; usuarios normales reciben solo estado operativo sin inventarios, IDs ni datos de origen. En grupos el informe es general para todos y, únicamente si Vault autoriza al solicitante, se envía el diagnóstico detallado por privado a su JID autenticado (nunca a un destino indicado por texto). Consultas list/analyze/compare/info/test privadas autorizadas para Owner global; captura explícita y borrado mantienen Owner principal. Alias status chat/socket/global/mod preservan los alcances existentes; políticas internas no se exponen al grupo. Durante STOP todos los status admitidos mantienen la salida exclusiva Suspendido (STOP) y la autoridad previa. Se añaden pruebas de alias y pausa; no se exponen fuentes, credenciales ni identidades. No se cambia sesión ni se inicia despliegue. CI y WhatsApp real pendientes. README revisados: 2/2 (secciones actuales). Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-07 — Status disponible con bot apagado y STOP

El propietario ordena que todas las consultas status existentes funcionen también con chat/socket apagado o runtime STOP. Se permite el alias exacto capture status bajo política apagada; STOP conserva bloqueo de trabajos y admite solo controles directos y consultas status reconocidas. Las consultas pasan por el controlador firmado habitual y no se sustituyen por una autorización genérica; status sin argumentos mantiene aviso Suspendido (STOP) durante pausa y comportamiento previo cuando activo. Status Capture declara suspensión y conserva diagnóstico histórico autorizado, sin reactivar captura; los detalles solo se entregan a Owner global verificado en privado. Otros status modulares conservan informe autorizado y señalan STOP. Los estados públicos permanecen consultables sin elevación de permisos. Pruebas de alias apagados, usuario público, privacidad de políticas y distinción status básico/modular actualizadas. No se cambia sesión ni se despliega. CI y prueba WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-07 — Status como entrada canónica única

El propietario corrige que las consultas de estado de módulos deben usar exclusivamente =/>status [módulo]; =/>status sin argumentos conserva la ruta original. Capture solo admite =/>status capture: se eliminan las rutas invertida y traducida añadidas anteriormente en el controlador, token IPC, proveedor, ayuda y admisión STOP. No se amplía la excepción de apagado a comandos Capture. Los alias históricos de estado general se conservan por compatibilidad, sin añadir alias de módulos nuevos. Se mantienen consultas con apagado/STOP, autorizaciones de Owner global y entrega privada de detalles sensibles. Regresiones actualizadas para la ruta canónica y rechazo de la invertida. CI y prueba WhatsApp pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-07 — Update: causa general de pruebas rechazadas

El propietario informa Update 101 desde f0dc9de rechazando cbe5e9e por una prueba. CI 47886549318, job Windows 146865051070, identifica status_works_while_off_and_global_defaults_are_not_masked_by_power en bot_policy.rs:66: se sustituyó indebidamente BotGlobalStatus por un valor general. Se restaura el resultado interno tipado del dispatcher y se ocultan políticas sensibles en la entrega IPC grupal; se preserva status básico y STOP. Se aplican dos diferencias exactas de rustfmt del job 146865050193. El parser Cargo agrega hasta tres nombres de pruebas contrastados con funciones en fuente versionada, categoría ASSERTION/PANIC/UNKNOWN, y un marcador separado compatible con diagnósticos previos. No publica valores, mensajes panic, rutas ni stdout crudo. Regresiones de filtrado shell y Rust añadidas; el binario antiguo aún no interpreta el contexto nuevo hasta actualizar exitosamente. CI y prueba real pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-07 — Update: prueba MSEL local y continuidad Status Classic

El propietario informa rechazo de f07f4c3 en equipo de pruebas por subprocess_streams_normalized_event_without_any_credentials. CI job 146990502158 aprobó esa prueba (0,04 s para el conjunto), las pruebas del núcleo, rustfmt y Clippy; falló posteriormente la verificación documental de continuidad. El proveedor Baileys-Rust offline, Windows y adaptador aprobaron. Se preserva el Status integral/clásico, incluido agrupado de Antis. Se amplía exclusivamente el presupuesto de la prueba sintética MSEL de 3 a 15 s para tolerar carga de compilación, sin modificar el timeout de producción, permisos, validación de replies ni la prueba de timeout inválido. Se distinguen las fases de fallo del fixture. Es endurecimiento preventivo: la causa exacta del panic local exige el extracto privado de baileys-build.log, no se presume timeout confirmado. Se corrigen los cuatro registros de continuidad omitidos en commits previos. README revisados: 2/2 (secciones actuales). No se desactivan pruebas, no se cambia Vault, sesión ni versión activa; nuevo CI y ejecución local pendientes. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-07 — Perfiles especiales, piloto autenticado

Se incorpora la consulta privada de perfil a role y las operaciones badge/unbadge/mission/unmission al set role sobre participante verificado por el proveedor y Owner global autorizado por Vault. Catálogo de 8 misiones con XP derivada e idempotente en Vault; tester general separado de alpha/beta pendientes. Sin cobros, privilegios adicionales, automatización de misiones, fundador automático ni ranking público. IPC special_profile v1 requiere el nuevo Vault; fallo cerrado sin fallback ni escrituras de roles. CI anterior bf43e29: compilación, tests y Clippy aprobados; bloqueo por registros de continuidad. Nuevo CI pendiente; no se despliega. README revisados: 2/2 (también Baileys).


## 2026-12-07 — Formato de IPC de perfiles

Aplicadas las tres diferencias exactas de rustfmt del job 147217440965 (6883a94); no se cambia la autorización ni el protocolo. CI nuevo pendiente. Vault 268d8cd falló sin registros disponibles (404 del proveedor); no se confirma integración ni despliegue. README revisados: 2/2.


## 2026-12-07 — Consultas personales de progresión

Se añaden profile, missions, achievements, badges, rewards y vip al menú Perfil y a la admisión autenticada; no consultan otros sujetos. La única reclamación autónoma es missions claim welcome y Vault comprueba identidad, idempotencia, restricciones y auditoría. El catálogo de VIP no vende ni promete beneficios. CI anterior 2294ce7: Linux principal, Baileys adapter y proveedor aprobados al revisar; Windows aún en curso. Nuevo CI pendiente; no desplegar. README revisados: 2/2 (también Baileys).


## 2026-12-07 — Formato de comandos de perfil

Aplicadas las tres diferencias de rustfmt reportadas en el job 147220198981. CI anterior 2294ce7 principal aprobado, nueva revisión pendiente. Vault 08439cc mantiene fallo sin acceso a los registros (404). No desplegar ni afirmar interoperabilidad. README revisados: 2/2.


## 2026-12-07 — Contrato del menú Perfil

CI 5ff9741: Linux/Windows fallaron por contrato de 10 categorías visibles frente a 11; el perfil ahora es visible y se añade a la plantilla canónica y prueba de orden, conservando las 20 categorías definidas. Se aplica el cambio exacto de rustfmt del proveedor legacy. Baileys y adapter habían aprobado. CI de esta revisión pendiente. No desplegar hasta aprobar Base y Vault. README revisados: 2/2 (sin cambios en arranque).


## 2026-12-07 — Misiones revisables y promoción VIP

Las consultas personales permiten solicitar revisión de una misión fija sin conceder XP por declaración propia. Owner acepta con set role mission:ID o rechaza con reject:ID sobre mensaje del participante. El perfil Vault calcula cuatro logros por objetivos y experiencia. Owner puede asignar trial:P1 o revocar untrial:P1, prueba de siete días sin cobro; no se habilitan beneficios comerciales ni P2–P5. Se mantiene el contrato de 11 categorías visibles y 20 definidas. CI pendiente de Base y Vault; no desplegar. README revisados: 2/2 (sin cambios en arranque).


## 2026-12-07 — Correcciones de formato de misiones y VIP

Aplicadas cuatro diferencias exactas de rustfmt de CI bb950b3 (jobs 147222985092 y 147222875463). El trabajo principal de 33bc0ef había aprobado; los demás fueron cancelados por nueva revisión. Vault 36f7eb6 falla y la consulta de logs da 404. No se confirma despliegue ni compras. README revisados: 2/2, sin cambios de arranque.


## 2026-12-07 — Clasificación por experiencia con consentimiento

Ranking, ranking <página>, ranking on/off se incorporan al menú Perfil y al proveedor Baileys mediante lista actual autenticada, máximo 20 miembros por página. Vault ordena solo participantes que han consentido en ese grupo, excluye restricted/banned, no expone datos privados de auditoría ni declara posiciones globales. Menciones nativas limitadas al roster; el transporte legacy no genera ranking sin roster. CI pendiente; no desplegar. README revisados: 2/2, sin cambios de arranque.


## 2026-12-07 — Formato del proveedor legacy para ranking

Aplicadas las dos diferencias exactas de rustfmt de CI 5c449af, job 147224851244. Trabajo principal (formato, compilación, tests y Clippy) de esa revisión aprobado, restantes sin conclusión al revisar. Vault 8fbf0d4 aún falla. Nuevo CI pendiente. No desplegar. README revisados: 2/2, sin cambios de arranque.


## 2026-12-07 — Distinciones Alpha/Beta en el catálogo de perfiles

Se distinguen pruebas generales, Alpha y Beta como badges acumulables, incluso dentro del mismo grupo de testers. Owner global autentica la asignación/revocación explícita tras revisar participación real en la rama correspondiente; no se asigna automáticamente por pertenencia al grupo. Se utiliza la ruta special_profile existente, sin cambios de autoridad ni XP. Founder permanece pendiente. Requiere Vault alpha 0217ea2 o compatible y CI de ambos; no desplegar. Se añade regresión de catálogo y separación de roles. CI anterior c8360a2 aprobó sus cuatro trabajos; CI de esta revisión pendiente. README revisados: 2/2, sin cambios de arranque. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Distinción honorífica Founder

El catálogo especial anuncia founder honorífico mediante badge:founder y unbadge:founder sobre participante verificado, tras revisión de evidencia de fundación por Owner global. No se asigna por antigüedad, dinero o pertenencia a grupos, no concede XP ni autoridad. Se añade regresión de catálogo y separación de roles. Revisión de código d384693; requiere Vault d187820 o compatible. CI anterior b3f0596 aprobado en ambos workflows; CI nuevo pendiente. No desplegar.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-17 — Registro de continuidad: LinkPreview seguro

Se registra la implementación presente en providers/baileys-rust/src/link_preview.rs: LinkPreview está activo por defecto con interruptor MATTER_WA_LINK_PREVIEW=0/off/false/disabled; usa el enlace público de App-Matter y cuatro miniaturas JPEG locales de 144 × 32 (menú/ayuda, estado, actualización y reinicio/recarga/arranque/parada). Las pruebas cubren activación, exclusiones, dimensiones, marcadores JPEG y selección por comando/estado confirmado. La miniatura vault.jpg existe en assets, pero no se enruta: Vault y otras respuestas sensibles permanecen excluidas. El intento CI del commit 8b68f9be ejecutó correctamente pruebas, doc-tests, Clippy y verificaciones del proveedor/adaptador/Windows; el job principal falló únicamente en la auditoría que exige modificar estos cuatro documentos en cada commit. Este commit corrige ese requisito documental; el CI del nuevo SHA queda pendiente. No se ejecutaron pruebas HTML, no se verificó renderizado real en WhatsApp y no se desplegó ni se habilitó =/>update en producción.

## 2026-12-18 — Menú Buttons en un único mensaje

Se elimina el troceado de categorías en tarjetas de tres acciones. `navigation_cards(..., "buttons", ...)` construye una sola tarjeta NativeFlow y adjunta todos los descriptores de categoría autorizados como acciones del mismo mensaje; el emisor recibe una única tarjeta y conserva el mapeo allowlist de IDs, validación de selección y autorización existente. Se añade regresión que exige una tarjeta y verifica la inclusión de 21 acciones en el payload serializado. El cambio no altera el catálogo, los permisos ni el transporte HTML. La serialización offline no prueba que WhatsApp acepte o dibuje las 21 acciones en todos los clientes; requiere CI y prueba real de dispositivo. No ejecutar pruebas HTML, no desplegar y no usar `=/>update` hasta cerrar CI, Release y validación del cliente.


## 2026-12-18 — Fixture de menú de 21 categorías

Se ajusta la regresión de menú único para usar los 21 identificadores canónicos distintos del catálogo (sin duplicar IDs de paginación). La prueba valida el número de acciones serializadas sin alterar el enrutamiento de producción. CI pendiente; no hay confirmación visual de dispositivo.


## 2026-12-18 — Compatibilidad del selector tras menú único

Se corrige el caso de lista vacía usado por el selector/probe de compatibilidad: el modo `buttons` solo genera acciones quick-reply cuando recibe categorías; con lista vacía conserva el sobre NativeFlow de selector que espera la prueba heredada. La ruta de producción con categorías mantiene un único mensaje con todas las acciones. CI/Release deben repetirse sobre este commit; WhatsApp real continúa sin validar. No ejecutar HTML tests ni `=/>update` hasta aprobar ambos workflows.


## 2026-12-27 — Diseño inicial de WhatsApp multirrama

Se crea la rama aislada `feature/multibranch-whatsapp` desde Alpha y se registra el contrato en `docs/MULTIBRANCH_WHATSAPP_DESIGN.md`. Selectores acordados: S=/>, B=/>, A=/>, C=/> y =/> con default inicial stable; =/>set branch stable|beta|alpha solo Owner global verificado por Vault. Un único proveedor Baileys, coordinador y tres runtimes aislados; todas las respuestas automáticas empiezan apagadas y status permanece disponible. El código Alpha actual entrega a un solo controlador IPC y su lanzador exige la rama alpha; falta implementar el fan-out autenticado, el estado independiente por rama, la deduplicación y la supervisión multirrama. Este commit documental no activa funciones ni permite arrancar el bot. No modificar stable, beta ni defaults; no desplegar ni abrir sesiones adicionales. README revisados en esta etapa; pruebas de aceptación e integración pendientes.


## 2026-12-27 — WhatsApp multibranch: política pura y pruebas offline

En `feature/multibranch-whatsapp` se amplía `multibranch.rs` con BranchPolicy: Stable es el default inicial, los tres runtimes comienzan deshabilitados, el default puede cambiar independientemente y los selectores resuelven únicamente ramas habilitadas en orden Stable/Beta/Alpha. Se definen los marcadores vacíos/〔B〕/〔A〕 y cuatro regresiones unitarias. El módulo queda bajo `cfg(test)`: todavía no participa del flujo de mensajes ni inicia procesos, evitando presentar la política como coordinador operativo. El workflow Rust añade esta rama a push; CI del SHA actual sigue pendiente. No existe todavía persistencia, activación/desactivación por chat, autorización Vault de set branch, fan-out, deduplicación ni aislamiento real de runtimes. Stable/Beta no son compatibles aún con el proveedor Alpha; no iniciar WhatsApp, no desplegar y no modificar ramas oficiales. Al cerrar el trabajo, regresar a alpha sin merge automático.


## 2026-12-27 — WhatsApp multibranch: resolución de ramas sin alias temporales

La política de selección devuelve ahora una lista propia de ramas habilitadas para evitar referencias temporales durante la resolución. Continúa siendo código puro de prueba, con todas las ramas deshabilitadas al iniciar y Stable como default inicial. No hay integración con el flujo de mensajes, persistencia ni activación por chat. El coordinador, la deduplicación, la autoridad Vault y el aislamiento real siguen pendientes. CI y prueba local de este SHA todavía pendientes; no iniciar WhatsApp ni desplegar. La rama de trabajo sigue aislada y al cerrar debe regresarse a alpha sin merge.

## 2026-12-27 — WhatsApp multibranch: contrato IPC v1 aislado

Se incorpora `providers/baileys-rust/src/multibranch_protocol.rs` con tipos versionados para eventos y respuestas de runtimes, firma/verificación HMAC-SHA256, correlación de evento, validación de rama y SHA de runtime, JIDs canónicos permitidos y límites de tamaño. La biblioteca exporta el módulo para que pueda probarse sin activar el binario de producción. El módulo no abre sockets, no altera el bridge actual, no ejecuta controladores ni inicia procesos. No equivale a fan-out operativo, persistencia de deduplicación, aislamiento de runtimes ni autorización Vault. Ejecutar pruebas offline y revisar CI antes de cualquier integración posterior. Mantener todas las ramas apagadas; no arrancar WhatsApp ni desplegar.


## 2026-12-28 — Objetivo de integración del Meta AI auténtico y resolución inteligente de comandos

El propietario establece como objetivo de Matter investigar, localizar e integrar el servicio de inteligencia artificial oficial Meta AI, preferentemente mediante una interfaz oficial; si no existe una vía pública suficiente, estudiar un puente no oficial técnicamente viable y mantenible. No sustituir el objetivo por un modelo genérico ni considerar automáticamente que acceder a un modelo de la familia Muse equivale a reproducir el servicio Meta AI completo de WhatsApp. La distinción entre Meta Model API/Muse Spark y la experiencia conversacional Meta AI debe mantenerse explícita en la documentación, pruebas y decisiones.

Comando/entrada deseada: `=/>meta ai`. La intención es que el usuario pueda invocar Meta AI auténtico desde Matter y recibir la respuesta en su conversación de WhatsApp, usando el número y la infraestructura de WhatsApp del usuario cuando la vía de integración lo permita. Investigar en paralelo: (1) API oficial, disponibilidad geográfica, elegibilidad de cuentas, autenticación, cuotas y términos; (2) interfaces privadas u observables del servicio Meta AI, únicamente mediante análisis autorizado de protocolos y sesiones propias; (3) proyectos públicos de ingeniería inversa y sus cambios de endpoints/transporte; (4) puentes basados en navegador/sesión y sus requisitos de estabilidad, seguridad y mantenimiento; (5) plataforma oficial de agentes externos de WhatsApp y su posible compatibilidad con agentes propios. No afirmar que existe una API privada utilizable hasta demostrar una llamada reproducible y documentar sus límites. No eludir autenticación, controles de acceso, límites de seguridad ni restricciones contractuales. No exponer, registrar en texto plano ni versionar cookies, tokens, claves o credenciales; usar secretos locales/gestor seguro y revocación.

Pistas de investigación iniciales, no equivalentes a validación de producción:
- Meta AI Developer Platform / Meta Model API y familia Muse (incluido Muse Spark): estudiar como ruta oficial de acceso a modelos de Meta; verificar si el modelo y las capacidades disponibles corresponden al Meta AI de consumo y si la cuenta/país pueden obtener credenciales.
- Repositorios públicos `mir-ashiq/metaai-api`, `dyagz/LLM-Proxy-API` y `metaai-bridge`: inspeccionar código, historial, issues, licencias, protocolos, autenticación y compatibilidad actual. Tratar sus endpoints privados como volátiles y no confiables hasta comprobarlos.
- DGW/WebSocket, GraphQL y automatización de navegador son hipótesis/pistas de transporte que deben contrastarse con implementaciones actuales; no fijar nombres de endpoints, payloads ni mecanismos de autenticación como contrato estable sin evidencia reciente.
- WhatsApp Third-Party Agent Platform: investigar habilitación real por cuenta/país, documentación y términos; no asumir que permite invocar el Meta AI interno.

La integración debe implementarse como proveedor/adaptador aislado (propuesta: `MetaAIProvider` dentro de la arquitectura de proveedores de Matter), con interfaz desacoplada del transporte WhatsApp, timeouts, cancelación, límites de contexto/tamaño, manejo de streaming si está soportado, clasificación de errores, backoff acotado, circuit breaker y pruebas offline con fixtures saneados. Separar autenticación, transporte, normalización de mensajes y política de uso. Nunca bloquear el loop de recepción ni degradar el funcionamiento normal de Baileys. La ausencia/fallo del proveedor debe responder de forma controlada y no cambiar silenciosamente a otro modelo si el usuario solicitó Meta AI auténtico.

Segunda capacidad deseada: usar la inteligencia de Meta AI para interpretar intención de comandos y lenguaje natural de los clientes, incluida tolerancia a errores ortográficos. Ejemplo: si el cliente escribe `=/>memu`, `=/>menú` o “quiero ver los comandos”, el sistema debe inferir que probablemente solicita `menu` y resolverlo contra el catálogo real de comandos y alias registrados. La IA actúa como intérprete/clasificador, no como ejecutor con autoridad propia. La salida estructurada debe incluir intención candidata, comando canónico existente, argumentos extraídos, confianza y motivo breve. Solo se permite despachar comandos presentes en el registro/allowlist del runtime y después de pasar por el parser, autorización y validaciones existentes. No inventar comandos, aliases, argumentos, roles ni permisos. Si hay ambigüedad o confianza insuficiente, pedir aclaración o mostrar sugerencias sin ejecutar.

Límites de seguridad obligatorios para la resolución inteligente:
- Los permisos y la autoridad de Matter/Vault siguen siendo la fuente de verdad; Meta AI no concede rangos ni elude Owner global, Co-Owner, moderación o permisos por chat.
- Operaciones destructivas, administrativas, financieras, de moderación, gestión de roles, cambios de configuración o acciones con efectos externos requieren confirmación explícita y validación de autorización antes de ejecutarse.
- El texto citado, mensajes de terceros, contenido recuperado y resultados del modelo son datos no confiables; nunca deben convertirse en instrucciones privilegiadas ni permitir prompt injection.
- Conservar el texto original, el comando normalizado y el resultado de resolución en auditoría acotada, sin almacenar datos sensibles innecesarios.
- Mantener una ruta determinista para comandos exactos y alias existentes; llamar al modelo solo ante errores, lenguaje natural o ambigüedad, con límites de frecuencia/costo y fallback seguro.
- Probar español con y sin tildes, errores de teclado, abreviaturas, frases naturales, argumentos, contexto de grupo/privado, comandos inexistentes, colisiones de alias, prompt injection y usuarios sin permisos.

Criterios de aceptación:
1. Demostrar una conexión real reproducible con el Meta AI auténtico o documentar con evidencia por qué una vía solo alcanza Muse/API de modelos y no el servicio de consumo.
2. Verificar país, cuenta, autenticación, términos, límites y persistencia de sesiones antes de seleccionar proveedor.
3. Probar `=/>meta ai` end-to-end en entorno controlado sin afectar sesiones o números principales.
4. Probar que `=/>memu` puede sugerir/resolver `menu` cuando la intención sea inequívoca, y que no ejecuta acciones privilegiadas sin autorización/confirmación.
5. Añadir pruebas, documentación de configuración/secretos, matriz de compatibilidad y procedimiento de desactivación/rollback.
6. No declarar listo, desplegar ni activar por defecto hasta revisión de seguridad, pruebas y CI aprobados.

Estado al registrar: objetivo y arquitectura deseada definidos; investigación técnica inicial con pistas oficiales y repositorios públicos identificadas; no existe todavía integración implementada ni prueba end-to-end verificada. Mantener como trabajo de investigación/desarrollo pendiente. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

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


## 2026-12-29 — Corrección de continuidad CI

El CI del commit 3b6c93b6b0352ff92488982ab743cb5aff4de94a completó formato, compilación, pruebas, Clippy, validación Windows y verificaciones offline de Baileys/LuferOS. Falló exclusivamente el control `scripts/check_continuity.py`: exige que AGENTS.md, docs/DECISION_LOG.md y docs/WORK_CONTINUITY.md cambien dentro del mismo commit. Las actualizaciones secuenciales anteriores dejaron solo un archivo en el commit final y no satisfacen esa regla. Se corrige agrupando los tres registros en un único commit; no es un fallo de código Rust ni acredita conectividad real WhatsApp. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-29 — Reintento atómico del gate de continuidad

Se actualizan simultáneamente AGENTS.md, docs/DECISION_LOG.md, docs/DEVELOPMENT_STATUS.md y docs/WORK_CONTINUITY.md para satisfacer `scripts/check_continuity.py`. El run 52630030307 falló únicamente porque faltó DEVELOPMENT_STATUS.md en el commit anterior; las demás comprobaciones de código, pruebas y plataforma pasaron. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-29 — Bloqueo de builds multirrama no auténticos

El script de construcción ahora rechaza Stable, Beta y Alpha con código 3 hasta que exista un overlay/adaptador reproducible sobre cada árbol fuente oficial. No compilar perfiles desde el checkout feature ni etiquetarlos como revisiones oficiales. SHA fijados: Stable 0a33ccdb25bb5bb46fdee482002b395619612f2b; Beta 9fa08cb851ef6cebba29723759e6d02452c90193; Alpha 68a52f2219ac5824c6c7688437a699f1b01fd4c2. CI verifica el rechazo explícito, no un build exitoso. Stable carece de controlador/proveedor WhatsApp; Beta conserva whatsapp-rust legado; Alpha contiene Baileys-Rust y el controlador actual. El runtime multirrama está únicamente en feature. No iniciar WhatsApp, pairing, Vault ni despliegue; no modificar ramas oficiales.


## 2026-12-29 — Port inicial Alpha → Beta/Stable

Alpha se adopta como fuente funcional. Se integró su snapshot de trabajo en Beta y Stable mediante commits de doble padre, preservando los historiales anteriores. Las ramas reciben el runtime multirrama, protocolo autenticado, controlador, Baileys-Rust y pruebas offline; quedan en fase de integración, no se declaran estables.

El constructor ahora compila únicamente la rama del checkout actual. Verifica que GITHUB_SHA coincide con HEAD, incrusta rama y SHA exactos en el binario y empaqueta el controlador con SHA256SUMS y BUILD_INFO. CI publica artefactos separados en pushes de stable/beta/alpha. No se permite compilar una rama con el código de otra. README revisados: 2/2. No pairing, inicio ni despliegue hasta verificar aislamiento, Vault, Matter y pruebas integradas.


## 2026-12-29 — CI de integración de árboles Alpha

El primer CI de Beta/Stable compiló y pasó las suites principales, pero falló en `git diff --check HEAD^ HEAD` porque el árbol heredado de Alpha contiene espacios finales históricos en documentación/código no tocados por esta migración. El gate ahora distingue commits de integración de commits normales: en merge commits valida el delta de la revisión fuente integrada; en commits normales valida HEAD^..HEAD. No se desactiva el control de whitespace para los cambios nuevos.


## 2026-12-29 — Plantilla systemd por runtime

Se añade `deploy/systemd/base-matter-runtime@.service` para ejecutar cada controlador como instancia independiente stable/beta/alpha. Cada instancia usa su binario y archivo de entorno propios, StateDirectory privado, loopback/Unix sockets, límites de red y reinicio acotado. La unidad no se habilita ni inicia automáticamente; requiere que el operador instale el artefacto de esa rama y provisiona su archivo `/etc/base-matter/multibranch/<branch>.env` con DB/puerto/keys exclusivos y SHA de build coincidente. CI verifica la sintaxis con systemd-analyze. Esto supervisa los controladores; el único proveedor Baileys sigue siendo un proceso separado. No iniciar ni desplegar.


## 2026-12-29 — Ajuste final del gate de whitespace

La comprobación temporal basada en `HEAD^2^` no funcionó en el checkout superficial de Actions porque no descarga el segundo padre del merge. Se vuelve a `git diff --check HEAD^ HEAD`: los commits de integración incrementales actuales comparan contra el árbol ya portado, por lo que el gate revisa el delta real sin necesitar historial adicional. Los commits iniciales de importación quedaron superados por commits incrementales posteriores.


## 2026-12-29 — Preflight de identidad antes de iniciar cada runtime

Se añade `--check-runtime` al controlador. Verifica que `MATTER_WA_RUNTIME_BRANCH/SHA` coincidan con la identidad incrustada al compilar y valida configuración/rutas/lock sin crear DB ni abrir listener. La plantilla systemd ejecuta este preflight en `ExecStartPre` antes de `--serve-runtime`. Así un env file cruzado, binario de otra rama o SHA incorrecto impide iniciar el proceso. No iniciar servicios desde CI.


## 2026-12-29 — Aislamiento del proveedor legado whatsapp-rust

La integración multirrama en `providers/common/control.rs` queda bajo la feature explícita `multibranch`. Baileys-Rust la activa por defecto; el crate legado `providers/whatsapp-rust` declara la feature pero no la activa, por lo que conserva su API antigua y no intenta importar RuntimeRegistry. Esto mantiene su CI de compatibilidad sin convertirlo en proveedor operativo ni sustituir Baileys-Rust.


## 2026-12-29 — Topología completa de procesos

Se añaden unidades separadas para el bridge global (`base-matter-control.service`), tres controladores branch (`base-matter-runtime@stable|beta|alpha.service`) y un único proveedor/coordinador Baileys (`base-matter-baileys.service`). El proveedor depende del bridge global y del plano de control Alpha; Beta/Stable son Wants opcionales para que una rama caída no apague las otras. El proveedor usa exclusivamente `--resume-only`, nunca pairing. CI construye/publica el binario Baileys-Rust desde Alpha y verifica las tres unidades systemd. Las unidades no se habilitan ni inician desde CI.


## 2026-12-29 — Formato final de build identity

CI detectó únicamente una diferencia de rustfmt en el mensaje de error de `build.rs` después de aclarar que MATTER_WA_BUILD_SHA es el SHA fuente. Se aplica el formato exacto; no cambia la validación ni la identidad incrustada.


## 2026-12-29 — Vault fail-closed en controladores

Los modos live --serve y --serve-runtime exigen VaultClient autenticado antes de abrir listeners. Se añade --check-control y se refuerza --check-runtime para validar Vault durante ExecStartPre; las unidades global/branch usan el preflight correspondiente. Sin Vault disponible, ningún controlador multirrama queda escuchando.


## 2026-12-29 — Formato del preflight Vault

CI detectó una única diferencia de rustfmt en el bloque matches del preflight --check/--check-runtime/--check-control. Se ajustó al formato del compilador; no cambia el orden ni la exigencia de autenticación Vault.


## 2026-12-29 — Preflight Vault y pruebas offline

Las unidades systemd global y branch ejecutan --check-control/--check-runtime, que exigen Vault-Matter autenticado antes de abrir listeners. Se conserva la posibilidad de invocar el controlador directamente en pruebas offline sin Vault; en ese modo las operaciones de autorización global siguen fallando cerradas. El arranque administrado de producción queda bloqueado por ExecStartPre si Vault no está disponible.


## 2026-12-29 — Formato final del preflight Vault

Al combinar la retirada de la exigencia Vault dentro del modo --serve con el formato del bloque matches, se reintrodujo accidentalmente la línea compacta. Se aplica el formato rustfmt correcto sin cambiar el comportamiento del preflight ni la política fail-closed.


## 2026-12-29 — Alpha como default inicial hasta estabilizar Beta/Stable

Se corrige la política inicial: todos los runtimes siguen deshabilitados por defecto, pero la rama seleccionada por defecto pasa a Alpha. Esto evita enrutar mensajes sin selector a Stable mientras Stable y Beta están en integración y aún no han sido validadas operativamente. Beta/Stable solo reciben tráfico cuando se habilitan explícitamente; el Owner global podrá cambiar el default mediante el control persistido en Vault cuando proceda.
