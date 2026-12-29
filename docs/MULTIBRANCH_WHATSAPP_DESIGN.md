# WhatsApp multirrama — diseño y criterios de aceptación

Estado: parser, protocolo HMAC, RuntimeRegistry y fan-out están conectados al callback normal de Baileys; los controladores se compilan por rama y SHA fuente. Pendientes: CI final de Beta/Stable, supervisor de procesos, aislamiento operativo y validación Vault/Matter.
Rama de trabajo: `feature/multibranch-whatsapp`, creada desde `alpha`.
La implementación se porta desde Alpha a Beta y Stable en una fase inicial no estable; la estabilización y validación se realizan después.

## Objetivo

Usar un solo número y una sola sesión de WhatsApp para ejecutar tres versiones aisladas de Base-Matter (stable, beta y alpha), comparar sus respuestas y conservar una única conexión Baileys.

## Sintaxis acordada

Los selectores no distinguen mayúsculas/minúsculas y solo se reconocen al inicio del mensaje:

| Selector | Destino |
| --- | --- |
| `S=/>` | stable |
| `B=/>` | beta |
| `A=/>` | alpha |
| `C=/>` | stable + beta + alpha |
| `=/>` | rama predeterminada configurable; inicial `stable` |

El selector se elimina antes de entregar el texto al runtime. El texto restante conserva su contenido y orden.

- Stable responde sin marca de rama.
- Beta antepone `〔B〕`.
- Alpha antepone `〔A〕`.
- `C=/>` produce tres respuestas independientes; no concatena ni mezcla las salidas.
- `=/>` siempre consulta el valor predeterminado persistido, no una constante de compilación.
- `=/>set branch stable|beta|alpha` cambia el valor predeterminado desde cualquier rama.
- El cambio del valor predeterminado requiere autorización de Owner global verificada por Vault; un rol local, nombre de contacto o texto del mensaje no basta.
- `status` permanece disponible aunque las respuestas automáticas de las tres ramas estén apagadas.
- Al iniciar, las tres ramas están apagadas. No se define ni activa aquí una sintaxis de encendido: debe implementarse como control explícito y verificable antes de habilitar respuestas automáticas.

## Arquitectura requerida

1. Un único proveedor Baileys mantiene la conexión, credenciales, Signal ratchets y recepción de eventos.
2. Un coordinador valida el evento entrante una sola vez, identifica el selector y distribuye el mismo mensaje autenticado a los destinos habilitados.
3. Cada rama se ejecuta con binarios compilados desde su propio commit y con configuración, bases de datos, replay store, cachés, logs y directorio de estado separados.
4. Las tres ramas no comparten SQLite mutable ni archivos de sesión. El proveedor es el único dueño de la sesión WhatsApp.
5. Cada entrega usa identidad de evento y destino de rama para deduplicación. Un reintento nunca debe duplicar la respuesta de una rama ya procesada.
6. El coordinador recoge resultados independientes y los envía por la misma sesión. Fallar una rama no cancela las respuestas de las otras.
7. Vault-Matter continúa siendo la autoridad de roles globales. No se copian secretos de Vault a los runtimes ni se exponen al coordinador más allá de las operaciones autenticadas necesarias.
8. Los puertos IPC, claves HMAC, replay stores y credenciales de Vault se provisionan por runtime y no se guardan en Git.
9. El coordinador y los tres runtimes deben poder informar su commit SHA, rama declarada y estado real. No se debe inferir una rama desde el nombre de carpeta.
10. El arranque debe rechazar mezclas de binarios/configuración, ramas inesperadas, permisos inseguros, puertos duplicados, credenciales faltantes o versiones no verificadas.

## Requisitos de seguridad y operación

- No abrir tres sockets Baileys ni reutilizar la misma carpeta de autenticación desde varios procesos.
- No permitir que un runtime ejecute comandos destinados a otra rama.
- El selector y el prefijo visual no son mecanismos de autorización.
- La configuración del valor predeterminado es global al coordinador, persistente, privada y actualizada atómicamente.
- Los comandos de configuración se procesan en el coordinador antes de la distribución.
- Los selectores de rama apagados no reciben mensajes ordinarios ni ejecutan comandos; `status` y el control de Owner global son excepciones explícitas.
- No activar Release, desplegar ni cambiar el arranque habitual hasta completar CI, pruebas offline, verificación de aislamiento y una prueba controlada con el único socket.
- Portar la base funcional de Alpha a `stable` y `beta` mediante commits de integración, preservando los historiales. No cambiar defaults ni políticas de protección.

## Pruebas de aceptación obligatorias

1. Parser: cinco selectores, alias de mayúsculas/minúsculas, espacios, prefijos malformados y texto sin selector.
2. Default inicial: Alpha; Beta y Stable permanecen deshabilitadas hasta habilitación explícita. Cambiar el default requiere Owner global verificado por Vault.
3. Estado inicial: respuestas automáticas apagadas para las tres ramas; `status` sigue respondiendo.
4. Enrutamiento: S/B/A envían a un solo destino; C envía exactamente una vez a cada destino; `=/>` envía solo al default.
5. Presentación: sin marca en stable, `〔B〕` en beta y `〔A〕` en alpha.
6. Aislamiento: bases de datos, sesiones, directorios y claves distintos; ninguna rama puede leer el estado privado de otra.
7. Deduplicación: evento repetido no duplica respuestas; fallo parcial no bloquea ramas sanas.
8. Conexión: una sola sesión Baileys, una sola carpeta auth y una sola conexión activa.
9. Fallos: rama ausente, IPC caído, respuesta tardía, configuración corrupta y reinicio seguro.
10. Integración: CI en la rama feature y prueba real controlada antes de preparar comandos de actualización/arranque.

## Estado de implementación

- El parser de selectores conserva el contrato acordado y sus nueve pruebas unitarias previas.
- Se añadieron primitives offline en `providers/baileys-rust/src/multibranch.rs`: evento de entrada, plan de distribución determinista, ledger de deduplicación por rama y resultados independientes por runtime.
- Se añadieron cinco pruebas unitarias offline para distribución ordenada, deduplicación por rama, aislamiento de resultados ante fallos parciales, copia de datos de evento y exclusión de ramas apagadas.
- Estas primitives NO abren IPC, no ejecutan controladores, no llaman Vault y no envían WhatsApp. No representan todavía runtimes conectados ni una prueba de integración completa.
- La llamada live a `handle()` permanece sin modificar: todavía debe separarse el ingreso autenticado de los efectos secundarios antes de activar el fan-out.
- El estado CI del commit nuevo no muestra checks reportados; las pruebas deben ejecutarse en el entorno local y luego verificarse en CI.

No se considera implementado por el mero hecho de portar el código. No iniciar el bot ni entregar comandos de arranque hasta que las pruebas de aceptación relevantes estén verificadas.

Créditos:
Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-27 — Contrato IPC v1 (primitives offline)

Se añade `providers/baileys-rust/src/multibranch_protocol.rs` como contrato serializable y autenticado para el límite de coordinación: envelopes de evento y respuesta con versión de protocolo, ID correlacionable, rama, SHA esperado, JIDs, texto y marca temporal. HMAC-SHA256 firma el payload serializado; la verificación comprueba firma, tamaño, versión, identidad de rama/commit, JIDs permitidos, ID y límites de contenido. Las respuestas quedan ligadas al evento, rama y SHA solicitados y distinguen éxito de error mediante campos mutuamente excluyentes.

El módulo se exporta desde la biblioteca para pruebas offline. No abre sockets, no cambia `ipc::deliver()`, no recibe eventos live, no inicia runtimes, no persiste deduplicación y no llama Vault. El contrato tampoco reemplaza el SignedFrame/HMAC del bridge actual: la integración deberá definir un adaptador autenticado y conservar la validación existente. Las pruebas de este módulo y la compilación local aún deben ejecutarse; CI será la primera verificación remota de este commit. Todas las ramas siguen apagadas; no iniciar WhatsApp ni desplegar.


## 2026-12-29 — Exportación de primitives para integración

`providers/baileys-rust/src/multibranch.rs` queda exportado como módulo público de la biblioteca del proveedor. El parser, BranchPolicy, plan_dispatch y DedupLedger son ahora compilables y reutilizables por el siguiente límite de coordinación. Esto no los conecta al callback de WhatsApp ni a IPC: el planificador sigue siendo offline, la deduplicación es volátil, los runtimes Stable/Beta no existen todavía y Alpha sigue siendo el único runtime/proveedor operativo. Todas las ramas permanecen deshabilitadas por defecto. No iniciar ni desplegar hasta completar el transporte autenticado, la autorización Vault, el aislamiento y las pruebas integradas.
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

Se añade `multibranch_runtime::RuntimeRegistry`: lee endpoints IPv4 loopback, SHA y claves HMAC por rama; exige activación explícita por variable `MATTER_WA_MULTIBRANCH_<BRANCH>_ENABLED=1`; por defecto no configura ni habilita ningún runtime y conserva Alpha como default inicial. Rechaza direcciones públicas, SHA/keys inválidos y reutilización de endpoint o clave. Resuelve el selector contra BranchPolicy, firma un evento independiente por rama, ejecuta entregas concurrentes, valida respuestas correlacionadas y conserva resultados/errores independientes en orden Stable/Beta/Alpha. El controlador hace replay persistente por su propio store; la primitiva `DedupLedger` permanece de planificación offline, no se usa como deduplicación durable.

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


## 2026-12-29 — Migración inicial de ramas

Se cambió el plan: Alpha es la fuente funcional y su snapshot se integra en Beta y Stable antes de estabilizar. Los commits de integración conservan el historial previo de cada rama. El build de cada push compila solo el controlador de la rama actual, incorpora el SHA exacto del checkout y publica un artefacto independiente. Beta/Stable pueden quedar temporalmente no estables mientras se corrigen incompatibilidades. La operación WhatsApp permanece deshabilitada hasta superar pruebas de aislamiento, supervisión, Vault y Matter.


## Supervisión de runtimes

La plantilla `deploy/systemd/base-matter-runtime@.service` define una instancia de controlador por rama. Cada instancia carga un binario compilado desde el SHA de su propia rama y un archivo de entorno privado; el controlador comprueba que `MATTER_WA_RUNTIME_BRANCH/SHA` coincidan con la identidad incrustada en el binario. Las DB, locks, puertos y claves HMAC deben ser exclusivos por rama. El servicio limita el tráfico IP a localhost y conserva Unix sockets para Vault. La unidad se valida en CI, pero no se instala, habilita ni inicia desde este repositorio. El proveedor Baileys sigue siendo único y separado.


## Preflight de identidad y estado privado

Cada unidad systemd ejecuta primero `whatsapp-matter-control --check-runtime`. El controlador compara `MATTER_WA_RUNTIME_BRANCH/SHA` del entorno con los valores incrustados en el binario, valida identidad del socket/owner, DB privadas y lock, y termina sin crear DB ni abrir listener. Solo si el preflight pasa, systemd inicia `--serve-runtime`. Esto detecta archivos env cruzados y binarios equivocados antes de escuchar.


## Topología de procesos prevista

- `base-matter-control.service`: bridge global del protocolo de control del proveedor; puerto, DB y claves propios.
- `base-matter-runtime@stable.service`, `@beta.service`, `@alpha.service`: listeners de runtime con protocolo firmado y estado aislado. Alpha conserva el plano de control Vault para default global.
- `base-matter-baileys.service`: único proveedor y única sesión WhatsApp; depende del bridge global y del listener Alpha, mientras Beta/Stable son dependencias opcionales para que una caída parcial no apague las demás ramas. Solo usa `--resume-only`; pairing no forma parte del arranque.

Los archivos `vault.env`, `control.env`, `multibranch/<branch>.env` y `baileys.env` son provisionados en el host, nunca en Git. El provider env apunta al bridge global y declara los tres endpoints, SHA y claves HMAC de runtimes; cada runtime env usa su puerto, DB, replay key y HMAC key propios. Las unidades se verifican en CI, pero no se habilitan ni inician automáticamente.


## Requisito Vault en arranque

El bridge global usa --check-control y los listeners branch usan --check-runtime en ExecStartPre. Ambos requieren que Vault-Matter responda autenticado por IPC. Los modos live --serve y --serve-runtime vuelven a exigir un VaultClient autenticado antes de abrir sockets. El chequeo offline --check sigue disponible para inspección sin Vault, pero no habilita procesos live.


## Requisito Vault en systemd

El bridge global usa --check-control y los listeners branch usan --check-runtime en ExecStartPre; ambos requieren Vault-Matter autenticado por IPC. El chequeo offline --check sigue disponible. Las pruebas de proceso pueden invocar el servicio directamente sin Vault, pero los roles y acciones globales fallan cerrados; el despliegue administrado no arranca sin preflight exitoso.


## 2026-12-29 — Default inicial Alpha

Mientras Beta y Stable continúan en integración no estable, los mensajes sin selector se dirigen a Alpha. Todos los runtimes siguen deshabilitados por defecto y Beta/Stable no reciben tráfico hasta habilitación explícita. El default global se podrá cambiar con autorización Owner global y persistencia Vault.
