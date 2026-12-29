## 2026-12-14 — Port Rust del diseño final Social Mati

Por instrucción del propietario se traslada la referencia JS aprobada a plantillas y generador Rust, sin ejecutar Node ni descargar recursos en runtime. JPEG idénticos al App-Matter fijado, incluidos como bytes y Base64; CSS original, dos tarjetas con siete acciones locales. Menú web y test html / native envían saludo normal (vacío→edición), tarjeta principal citada y tarjeta complementaria con el mismo SDK autenticado; pruebas conservan diagnóstico adicional, ACK individual y control test html rich sin HTML. Full menus conserva su único slot Web combinado. Catálogo autorizado escapado y visible en primera tarjeta, sin inventar progreso real ni ejecutar comandos desde HTML. Límite específico Social Mati 48.000 bytes entre tarjetas fijas, catálogo previo 3.800 bytes, límite Eval arbitrario y JSON global intactos. No se modifica SDK, Signal, roles, admisión, credenciales ni identidad; rutas Rich nativas siguen experimentales y no se afirma que implementen vacío→edición. Pruebas offline añadidas; CI y render/interacción reales pendientes. No desplegar ni promover. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

# Matter · MSEL Design — HTML v1

Rust es la implementación provisional; la segunda versión se implementará en MSEL cuando sea estable. La hoja visual común vive en `providers/common/matter-rich.css`.

- Panel por categorías, barra de título, estado textual, ayuda contextual. El menú conserva el catálogo autorizado del controlador; los comandos se ejecutan solo mediante admisión existente.
- Reflujo para reloj, móvil, tableta, PC y TV; no se identifica un dispositivo por ancho. Objetivo WCAG 2.2 AA, contraste 4.5:1, zoom 200%, foco visible, objetivos táctiles de 48 px, movimiento reducido y alternativa textual.
- Menú y pruebas de transporte son HTML/CSS estáticos. La hoja de ejemplo ejecuta JavaScript local de contador en navegador, sin APIs externas. Eval conserva el HTML autorizado sin alterarlo.
- Construcción, SDK aceptado, ACK servidor y render son estados distintos. Requiere evidencia en WhatsApp normal y Business, Android prioritario; iOS y Web después. Telegram, Discord y Social Mati requerirán adaptadores propios.
- El contrato de diseño no afirma que MSEL esté integrado.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-14 — Referencia visual obligatoria: Social Mati

El propietario reafirma con una captura conceptual de Social Mati Bot que el menú y las pruebas de presentación deben seguir su diseño claro, azul brillante, blanco y lavanda, no el panel oscuro genérico. Cabecera/banner con mascota Mati (cabello blanco/lavanda, ojos violetas, capucha azul de orejas de gato y osito), cielo azul y mensaje de comunidad inclusiva. Tarjeta redondeada de Accesibilidad rápida, texto breve y cuadrícula de cuatro controles grandes: Abrir menú (azul con contorno amarillo), Ver progreso, Lectura fácil y Ayuda (lavanda claro). Acciones complementarias: Explorar la comunidad, Aprender con Mati y Ajustes de accesibilidad. Mantener adaptación al dispositivo, contraste, foco visible, texto alternativo y movimiento reducido; los datos de demostración no son servicios reales. No reproducir chrome de WhatsApp como parte del payload. Las pruebas mínimas de transporte pueden mantenerse separadas de las pruebas de presentación para aislar fallos. Esta decisión documental no altera código HTML ni Signal mientras Leo investiga AIRich; no desplegar. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-14 — Social Mati: referencia final de Eval elegida por el propietario

Se conserva íntegro `examples/social-mati/aura-reed.eval.txt`, idéntico a [App-Matter](https://github.com/Matterssmith/App-Matter/blob/f95dbafeb128d4abb414848c0414266fe2f26c3e/examples/social-mati/aura-reed.eval.txt) (blob f895aa1c06590c4ccf12f93ee97309daa7403689). Tres envíos explícitos: saludo normal con negritas, tarjeta Accesibilidad rápida (banner y 4 botones), tarjeta complementaria (avatar y 3 botones); retorno de Eval conservado, que el host podría mostrar aparte. JPEG fijados a b1012915787026feff61956b8f3d3e7e78a6e7c5, incorporados como Base64; CSS y acciones locales de demostración intactos. No sustituir por un solo mensaje ni cambiar el transporte del ejemplo sin instrucción del propietario. Es referencia manual y visual, no dependencia del runtime Rust ni excepción al contrato vacío→edición de Matter. Se observaron duplicación y desaparición posterior de Rich en Aura Reed; estabilidad, botones y compatibilidad Rust no confirmados. Leo investiga AI Rich; no modificar proveedor, CSS productivo, roles, credenciales ni despliegue. README revisados: 2/2. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

