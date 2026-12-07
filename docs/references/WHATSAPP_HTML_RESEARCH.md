# Investigación: HTML dentro de WhatsApp

Fecha de inicio: 2026-12-07. Rama: alpha. Objetivo del propietario: render HTML/CSS dentro de WhatsApp oficial normal y Business en Android; iPhone deseable, no bloqueante si el cliente no lo soporta. No sustituir el objetivo por imagen, enlace externo, Flow o menú de texto. Mantener Rust y la identidad auténtica de Matter.

## Estado observado

- Base-Matter de referencia: 625a837c364cab698c3db455470eaf833c5409c1.
- Reporte del propietario: HTML_SHEET:SDK_RETURNED y tres PARTICIPANT_RECEIPT; RENDER_UNVERIFIED. No se visualizó HTML.
- SDK fijado en LuferOS/Baileys-Rust b91d902fddd1eb8856dadc2d64911d700bab4dab.
- Ningún ACK o resultado de SDK confirma render. No hay evidencia visual positiva de Matter.

## Fuentes públicas examinadas (fase 1)

| Repositorio y revisión consultada | Archivo o referencia | Hallazgo | Evidencia |
| --- | --- | --- | --- |
| [Yudzxml/Baileys](https://github.com/Yudzxml/Baileys/tree/68cd37932048a0b1ebf70d6f05fd84326b7d1d7e) | README; lib/Utils/html-app.js | HTML inline y sheet; auditoría de tamaño serializado, altura, recursos offline; declara Android, iOS no probado | Código y documentación de tercero, no prueba propia |
| [Casileys](https://github.com/kyleee-max/casileys/tree/093ee781cab2760380ddc463b79959aeea6472e4) | lib/Builders/AIRich.js | JSON en unifiedResponse y originalRecipientMetadata; admite reenviado y edición; no copiar procedencia ajena ni usar mecanismos de elusión | Código, no render independiente |
| [RennZSync/baileys](https://github.com/RennZSync/baileys/tree/7636abf08a1013185c00dc77a1777e7e520b74d2) | lib/Utils/rich-webui.js | Primitiva HTML inline nativa con submensaje de texto; origen Meta AI por defecto no aceptable en Matter | Código, no render independiente |
| [innovatorssoft/Baileys](https://github.com/innovatorssoft/Baileys/tree/76ad559e3085493b4035cabb182fba5377cbfd0d) | README / ejemplos anunciados | Rich HTML y aplicaciones interactivas; pendiente verificar implementación concreta | Documentación |
| [Zaileys](https://zaileys.kejaa.id/messaging/html-app) | Guía HTML apps | Declara Android; indica que iOS/Web/Desktop no renderizan su formato | Documentación de tercero |
| [LuferOS/Baileys-Rust](https://github.com/LuferOS/Baileys-Rust/tree/b91d902fddd1eb8856dadc2d64911d700bab4dab) | src/Utils/ai_rich.rs; src/Socket/messages_send.rs | El SDK construye protobuf y transmite raw; send_ai_rich delega al mismo send_message | Código fijado |

## Diferencias verificadas en Matter

- rich_metadata.rs reconstruye el JSON de la hoja, mantiene sections y embedded_screens, correlaciona response_id, fija URL de ejemplo. El perfil inline resuelve el ID de metadatos en una llamada separada al builder; revisar coherencia de identidad de respuesta sin fingir procedencia.
- El SDK ya incluye método de envío raw; cambiar solo el nombre de la llamada no altera el transporte.
- Base64 textual en JavaScript no implica doble Base64 en protobuf Rust: un campo bytes debe contener los bytes reales del JSON.
- Falta comparar campos de presentación no identitarios y conservar los valores generados por SDK cuando corresponda. No afirmar que un campo individual sea la causa hasta aislarlo.
- No utilizar credenciales externas, identificadores de Meta AI inventados, metadatos de procedencia falsa ni modificaciones del cliente.

## Matriz de aceptación

| Cliente oficial receptor | Privado | Grupo | HTML/CSS | JS local |
| --- | --- | --- | --- | --- |
| Android normal | Pendiente | Pendiente | Pendiente | Pendiente |
| Android Business | Pendiente | Pendiente | Pendiente | Pendiente |
| iPhone normal | Pendiente | Pendiente | Pendiente | Pendiente |
| iPhone Business | Pendiente | Pendiente | Pendiente | Pendiente |

Registrar versión del cliente, plataforma y tipo de cuenta emisora/receptora, fecha, revisión del proveedor, variante y confirmación visual del usuario; no guardar JID, secretos, sesión ni mensajes privados. Probar primero HTML mínimo estático y offline, luego CSS, después JS local inocuo. Cambiar una variable por prueba. Solo declarar éxito si aparece dentro del cliente oficial.

Este registro es incremental; no se ha modificado código ni desplegado nada en esta fase.

Hecho por Lournyx Matterssmith [Lou-Nyx].

## Fase 2 — comparación de implementación y corrección de correlación

Fecha: 2026-12-07.

- [Yudzxml: extras.js, líneas 291–398](https://github.com/Yudzxml/Baileys/blob/68cd37932048a0b1ebf70d6f05fd84326b7d1d7e/lib/MessageBuilder/extras.js#L291-L398). La primitiva nativa admite omitir URL para un documento local, y permite fijar altura mediante HTML. La hoja externa incluye step_entries tanto en la pestaña como en el contenedor; el builder Rust fijado solo lo añade a la pestaña. Es una diferencia estructural, no evidencia de causalidad. La implementación externa también permite variantes de envoltorio de sección.
- [Yudzxml: html-app.js](https://github.com/Yudzxml/Baileys/blob/68cd37932048a0b1ebf70d6f05fd84326b7d1d7e/lib/Utils/html-app.js). Sus límites y restricciones de recursos son observaciones declaradas por ese proyecto, no un contrato de Meta. Mantener límites conservadores existentes; no ampliar a contenido activo remoto.
- [Casileys: AIRich.js, líneas 1085–1252](https://github.com/kyleee-max/casileys/blob/093ee781cab2760380ddc463b79959aeea6472e4/lib/Builders/AIRich.js#L1085-L1252). Incluye originalRecipientMetadata además de unifiedResponse. Otros proyectos no incluyen ese campo; por tanto no se puede afirmar que sea obligatorio. No falsificar procedencia ni eludir controles del cliente.
- Corrección aplicada en [1f3cc806](https://github.com/Matterssmith/Base-Matter/commit/1f3cc806b0fd91a631548723ed8a135755ff6c6b): aura_presentation_message ahora reutiliza el response_id de la carga exacta generada por SDK. Antes una segunda llamada al builder generaba otro UUID y la prueba exigía desigualdad. Se invirtió la aserción para exigir correlación. No modifica secretos, identidad, sesión, permisos ni el esquema de la hoja.
- CI de la corrección: [ejecución 47874383317](https://github.com/Matterssmith/Base-Matter/actions/runs/47874383317), pendiente al consultar. La revisión de partida 625a837 tenía CI exitoso. No se ha desplegado ni probado en teléfono la nueva corrección.
- Prioridad de pruebas: repetir inline y native tras CI; si no renderizan, aislar documento HTML estático de altura fija, primitivas y envoltorios. Probar por separado hoja sin URL externa y diferencia de step_entries. Conservar identidad Matter, datos offline y sesiones. No combinar cambios antes de obtener evidencia comparable.

Estado final de esta fase: corrección de inconsistencia demostrable en código; render Android e iOS aún no confirmado.
