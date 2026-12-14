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

