## 2026-12-14 — Regla global Rich/ViewOnce (LuferOS)

Por instrucción del propietario y recomendación de LuferOS compartida por WhatsApp el 14/12, todos los nuevos envíos AI Rich del proveedor activo Baileys-Rust pasan por `rich_metadata::rich_send_options`, que fuerza la opción tipada `view_once` del SDK fijado b536b0a. Abarca menú web, full menus, Social Mati (ambas tarjetas), pruebas HTML inline/nativo y Rich sin HTML, Eval Rust/JS/AIRich y hojas embebidas. Los payloads HTML conservan CSS y JavaScript local integrado ya autorizado; no se incorpora un motor Node al runtime Rust ni se amplían sandbox, trusted_sources o permisos. La mención oral «tipo catorce» no identifica inequívocamente un campo del protocolo: no se fuerza el valor 14 ni se falsea identidad/metadata. Se preserva el payload SDK completo, su cita y secretos generados; no aplicar ViewOnce a texto normal ni a ediciones de protocolo, y no envolver dos veces. Los saludos, diagnósticos y continuaciones textuales mantienen vacío→edición. Regresión offline de generación y protobuf para inline, nativo, Rich sin HTML, hoja y texto normal; CI, comportamiento ViewOnce en cliente, render e interacción reales pendientes. No desplegar ni promover. Las rutas nuevas de Rich deben utilizar esta frontera de envío. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]. Referencia técnica: LuferOS.

## 2026-12-06 — Experimental Aura presentation profile

Active for live menu HTML, HTML probes and Rust/JS Eval HTML. Reference: Aura-Bot-2.0 master `02dbf272b27fc89fbf6055ec072658fe81aae740`, cmd/games/ajedrez.ts; Bail master `81d6760aa11cd19ec429fbf084003d450adaf393`, src/Builders/ai-rich.ts (MIT). Original Matter profile: `backup/rich-metadata-before-aura-20261206` (`6987aaf72afde548883dcf9aa6cb9572d598a3cc`).

The experimental serializer matches the observed inline HTML section and root key set, moves footer into a metadata-text section, maps title to disclaimer when no explicit disclaimer is provided, and generates independent fresh response IDs. The inline payload now preserves exact observed field order and UTF-16 escape behavior from the reference serializer. Menu HTML with an empty native URL uses the Aura inline presentation; explicit native HTML with a URL retains its own primitive. Authenticated transport, size budgets, genuine quoting and permissions are retained. This is not an exact wire clone: no fabricated verification proofs, certificates, Meta AI forwarding identity, or automatic download bypass is copied. The SDK's own secrets are kept. No unrelated message types are changed. Compilation and client rendering must be verified.

# Matter Rich: metadatos de presentación y compatibilidad

Referencia técnica: **IdkDev — colaborador técnico del proyecto Matterssmith**. Guía del 2 de diciembre de 2026, conservada íntegramente (salvo crédito solicitado por el propietario) en Vault-Matter privado. No se redistribuye el documento original públicamente sin licencia.

## Fuente única y límites

- `providers/baileys-rust/rich/metadata.json`: versión del esquema, revisión SDK, tipos de presentación observados, límites y política de envoltura single-select. Se incluye en el binario con `include_str!`, se analiza una vez; cambiarlo requiere una compilación verificada.
- `providers/baileys-rust/src/rich_metadata.rs`: constructor de secciones tipadas HTML y validación de tamaño JSON. El menú, pruebas HTML y Eval Rust/JS utilizan esta ruta. La configuración de envoltura de selectores normales también se centraliza. No altera IDs, permisos ni comandos de callbacks.
- El adaptador Eval JS antiguo omitía el tipo exterior de sección; el host ahora normaliza la sección permitida y la reconstruye con el esquema común. Se rechazan campos adicionales y trusted_sources no vacío.
- El SDK genera identificadores y secretos nuevos por mensaje; la identidad procede de la sesión autenticada. No se copian identidades, claves, firmas, verificaciones, flags de autorización ni metadatos privados de Meta. Las citas reales mantienen el comportamiento previo.
- 2.048 bytes HTML Eval, 12.000 bytes HTML menú, código Eval máximo 4.000 bytes. El presupuesto de 700.000 bytes se comprueba sobre JSON de presentación, no sobre el frame cifrado. No es autorización ni un límite oficial comprobado. Se conservan las barreras de sandbox, salida y comandos; no implica que los juegos grandes puedan transmitirse hoy.

## Evidencia y ruta de verificación

El SDK fijado incluye constructores para inline HTML, native HTML, Markdown y hojas integradas. Referencia: [ai_rich.rs, revisión fijada](https://github.com/LuferOS/Baileys-Rust/blob/b91d902fddd1eb8856dadc2d64911d700bab4dab/src/Utils/ai_rich.rs). La prueba offline contrasta ambos tipos HTML con el SDK y construye una hoja con un control local, sin transmitirla. La guía de IdkDev distingue aceptación, carga, apertura, render e interacción; la compatibilidad es experimental. El caso de hoja sin cita simulada es evidencia aportada, no confirmación para Matter.

1. Texto convencional y HTML estático en chat de prueba autorizado; verificar visualmente.
2. HTML autocontenido con botón que cambie el texto; después Canvas y audio iniciado por gesto.
3. Comparar variantes inline/hoja en un entorno autorizado; mantener hoja offline hasta confirmar transporte admitido. No suplantar servicios ni forzar descargas.
4. Medir HTML, JSON, protobuf y resultados por plataforma y versión; ACK del SDK, ACK servidor, recibo, carga, apertura, render y acción local son observaciones separadas.
5. Red, almacenamiento, WebGL, WASM, Workers y canal cliente-bot: no verificados. Usar comandos normales para persistencia y datos de servidor; no confiar en resultados de cliente para premios.
6. Si la integración no muestra Rich, usar menú convencional o sitio HTTPS autorizado. WhatsApp Flows es una alternativa oficial estructurada, no un motor HTML arbitrario: https://developers.facebook.com/documentation/business-messaging/whatsapp/flows/changelog/

Control local: `providers/baileys-rust/rich/assets/demo.html`. Abrir en navegador antes de cualquier prueba real. Es HTML original autocontenido; no replica el diseño ni código de terceros.

Estado: cambios publicados en alpha; compilación CI, visualización y ejecución real pendientes. No se modifica Vault runtime, sesión, pairing, roles, callbacks autorizados ni rutas legacy. No se garantiza la autodescarga ni el funcionamiento de HTML por un ACK.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx]. Referencia y colaboración técnica: IdkDev.
