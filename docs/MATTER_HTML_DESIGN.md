# Matter · MSEL Design — HTML v1

Rust es la implementación provisional; la segunda versión se implementará en MSEL cuando sea estable. La hoja visual común vive en `providers/common/matter-rich.css`.

- Panel por categorías, barra de título, estado textual, ayuda contextual. El menú conserva el catálogo autorizado del controlador; los comandos se ejecutan solo mediante admisión existente.
- Reflujo para reloj, móvil, tableta, PC y TV; no se identifica un dispositivo por ancho. Objetivo WCAG 2.2 AA, contraste 4.5:1, zoom 200%, foco visible, objetivos táctiles de 48 px, movimiento reducido y alternativa textual.
- Menú y pruebas de transporte son HTML/CSS estáticos. La hoja de ejemplo ejecuta JavaScript local de contador en navegador, sin APIs externas. Eval conserva el HTML autorizado sin alterarlo.
- Construcción, SDK aceptado, ACK servidor y render son estados distintos. Requiere evidencia en WhatsApp normal y Business, Android prioritario; iOS y Web después. Telegram, Discord y Social Mati requerirán adaptadores propios.
- El contrato de diseño no afirma que MSEL esté integrado.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
