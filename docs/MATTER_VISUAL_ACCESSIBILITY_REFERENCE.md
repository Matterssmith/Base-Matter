# Matter — Referencia de diseño, aprendizaje y accesibilidad multiplataforma

Fecha de investigación: 2026-12-08. Estado: referencia de diseño, no implementación ni declaración de conformidad. La prioridad operativa sigue siendo terminar la migración WhatsApp a LuferOS/Baileys-Rust 0.2.0 y verificar Base–Vault. Telegram es una fase futura; no se añade proveedor, token, conexión ni dependencia Telegram.

## Decisiones del propietario

- Inspiración visual y funcional: Windows XP (Luna y su panel de control), la colección Aprende con Pipo de alrededor de 2000, y un programa antiguo de Microsoft que enseñaba a usar la PC de forma interactiva. El propietario recuerda que este último ocupaba más que el propio sistema; esa dimensión no está verificada.
- Combinar esas referencias con identidad Matter propia: paneles, marcos, títulos, categorías, asistentes, ayudas por contexto, navegación y estados comprensibles. Aplicar a bots, sistemas, web y apps futuras, no solo a una tarjeta.
- Diseñar para usuarios daltónicos y otras necesidades de acceso. La accesibilidad debe ser una propiedad transversal y no un tema decorativo.
- No copiar logotipos, fuentes propietarias, personajes, sonidos, imágenes o archivos originales de terceros. Tomar ideas de interacción y producir recursos propios.

## Referencias históricas y elementos adaptables

Windows XP: interfaz Luna (barras con volumen moderado, esquinas suaves, iconos con texto, fondos de panel claros y separadores), menú Inicio con acciones frecuentes y categorías, Explorador con navegación por tareas, Panel de control con vista por categorías y clásica, barra de estado, diálogos con Aplicar/Aceptar/Cancelar, asistente con Anterior/Siguiente/Finalizar, ayuda y búsqueda. Mantener nombres consistentes y ubicación estable de comandos. No recuperar restricciones técnicas de XP ni recomendar su uso conectado a internet.

Accesibilidad XP: Accessibility Wizard permitía adaptar configuración de visión, audición y movilidad paso a paso. Magnifier: ampliar contenido; Narrator y Microsoft Active Accessibility: lectura y exposición semántica; On-Screen Keyboard: entrada alternativa; High Contrast: cambiar contraste; StickyKeys: modificadores secuenciales; FilterKeys: controlar pulsaciones breves/repetición; ToggleKeys: avisos de bloqueos; MouseKeys: mover cursor desde teclado; SoundSentry/ShowSounds: señales visuales y equivalentes textuales de sonidos. Para Matter, implementar equivalentes en las superficies que controlamos y respetar ajustes del sistema/cliente en otras. No afirmar que una app de chat permita cambiar su teclado, zoom o tema.

Pipo: colección educativa CIBAL Multimedia de principios de los 2000. Fuentes documentan aprendizaje por escenarios/juegos, niveles progresivos, ayuda con botón de interrogación y seguimiento de avances; el catálogo histórico describe dificultad adaptada a progreso en algunos títulos. Trasladar orientación inicial, demostración visual opcional, explicación de cada acción, ejemplos seguros, práctica repetible, feedback no punitivo, objetivos visibles, reanudación donde se quedó y ayuda contextual. El color de dificultad no basta: acompañar de número, palabra y símbolo. El nombre exacto de la edición recordada por el propietario no está confirmado.

Programa antiguo de Microsoft: candidato más cercano Microsoft Interactive Training / Windows XP Step by Step Interactive (Windows XP paso a paso de forma interactiva). Manuales de equipos Medion documentan el curso y existe registro de CD OEM de 2004. Alternativa a investigar: Paseo por Windows XP incluido en el SO. No confundir con el libro Step by Step ni afirmar que ocupaba más que Windows: falta identificación exacta y evidencia del tamaño. Tomar el patrón de tutorial guiado: objetivos, demostración, práctica en entorno simulado, navegación reversible, índice, búsqueda, glosario, ayuda en cada paso, comprobar resultados y continuar.

## Arquitectura de presentación propuesta

Separar lógica de comandos, permisos y Vault de un modelo semántico común de interfaz (título, descripción, estado, secciones, acción, ayuda, tabla, progreso, aviso, confirmación, referencias). Adaptadores: texto Classic universal; WhatsApp Rich HTML/NativeFlow condicionado por capacidades; futuro Telegram HTML básico, Rich Messages y Mini Apps; futuras aplicaciones/web HTML semántico. El mismo mensaje debe poder expresarse en texto sin perder datos, estados o acciones esenciales. No confundir aceptación del SDK, ACK, recibo y render real del cliente. Fallback legible cuando el cliente no soporte el formato; no duplicar acciones ni envíos por incertidumbre.

Concepto visual: identidad Matter con azul profundo de títulos, superficies claras/oscuras, bordes plateados, acentos de marca y categorías compactas. Modo clásico, alto contraste y lectura simple; tema oscuro/claro y automático conforme a cliente, densidad normal o cómoda, texto ampliable, movimiento reducido y sonido opcional. Paletas prototipo (no aprobadas ni medidas en todos los contextos): fondo claro #F4F7FB, texto #172033, título azul #17467E sobre blanco, borde #64748B; fondo oscuro #101827, texto #F1F5F9. Estados: nunca codificar exclusivamente por color; usar icono/forma y palabra visible, ejemplo OK / AVISO / ERROR / EN CURSO / PENDIENTE. No reemplazar palabras con símbolos decorativos ni depender de caracteres Unicode estilizados; etiqueta accesible con tipografía normal.

## Requisitos modernos: WCAG 2.2 AA como objetivo, no certificación

- 1.1.1 alternativas textuales para imágenes e iconos informativos; decoración oculta a lectores de pantalla cuando la API lo permita.
- 1.3.1 y 1.3.2 relaciones semánticas, títulos reales, listas y orden de lectura; 1.3.3 no instrucciones exclusivamente por forma/posición/color/sonido.
- 1.4.1 no utilizar solo color; distinguir estados, rangos, enlaces, selección, gráficos, barras y niveles con texto, forma, subrayado, patrones y/o etiquetas.
- 1.4.3 contraste de texto 4.5:1 normal, 3:1 grande; objetivo opcional 7:1 para texto normal en alto contraste. 1.4.11 contraste 3:1 para componentes y gráficos necesarios contra colores adyacentes.
- 1.4.4 redimensionar texto al 200%; 1.4.10 reflow sin pérdida ni doble desplazamiento a 320 CSS px para contenido vertical normal; 1.4.12 no recortar al aumentar espaciado. 1.4.13 contenido en hover/foco descartable, accesible y persistente según criterio.
- 2.1.1 operar por teclado; 2.1.2 evitar trampas de foco; 2.4.3 orden lógico de foco, 2.4.7 foco visible y 2.4.11 no oculto. Escape/cancelar y retorno a elemento activador en diálogos propios.
- 2.2.1 tiempo ajustable cuando corresponda; 2.2.2 pausar movimiento/autoactualización no esencial; 2.3.1 evitar destellos peligrosos; respetar prefers-reduced-motion.
- 2.5.1 alternativas de puntero a gestos complejos, 2.5.7 alternativa a arrastrar, 2.5.8 objetivos de al menos 24x24 CSS px salvo excepciones normativas; preferir 44x44 como objetivo Matter cómodo.
- 2.4.6 títulos/etiquetas descriptivos; 3.1 idioma correcto; 3.2 navegación y ayuda consistentes; 3.3.1 error identificado, 3.3.2 instrucciones, 3.3.3 sugerencias; confirmar acciones irreversibles y permitir revisar/corregir donde corresponda.
- 4.1.2 nombre, rol y valor semánticos; 4.1.3 estados anunciables sin desplazar foco. En web propia usar HTML semántico, etiquetas, role/status/aria-live apropiados sin anunciar cada tick; no duplicar lector con voz obligatoria.
- Audio con transcripción/subtítulos cuando corresponde, controles de volumen y silencio; texto equivalente a cualquier aviso sonoro. Sin autoplay ni animaciones obligatorias. Mantener ayudas visibles y no solamente en hover.
- Protanopia, deuteranopia y tritanopia: probar colores y gráficos con simulación y revisión real; también escala de grises, baja visión, contraste y zoom. No asumir que una paleta universal resuelve todas las deficiencias cromáticas. No exigir divulgar discapacidad para habilitar preferencias.
- Guardar preferencias accesibles por usuario/socket según autoridad y alcance definido; no inferir discapacidad ni divulgar elecciones; respetar preferencias del sistema en clientes propios.

## Guía Matter y pruebas futuras

Inicio con categorías y acciones frecuentes; modo por pasos para primera configuración; ayuda contextual sobre un comando o su respuesta, ejemplos con datos sintéticos y explicación de permisos; práctica sin red/operaciones reales para comandos sensibles; progreso por hitos medidos y tiempo separado; no inventar porcentaje; mensajes de error con motivo seguro y siguiente acción; acciones de alto impacto con confirmación y autorización intactas. Tabla y etiquetas sin color obligatorio, mensajes concisos y versión detallada bajo solicitud. Los comandos existentes no se renombran por esta referencia. No imponer sonidos ni emoji.

Pruebas de aceptación: identidad visual coherente entre menú/status/update/roles/help; navegación por teclado/lector, texto 200%, reflow, contraste automático y revisión manual de pares reales, no depender del color, simuladores de daltonismo, modo sin imágenes/sonido/movimiento, pantalla pequeña, modo offline y clientes WhatsApp Android normal y Business, iOS si disponible. Medir render por cliente por separado; no afirmar WCAG completa por validar solo colores. Las limitaciones de WhatsApp/Telegram deben documentarse y ofrecer ruta de texto equivalente.

## Telegram: investigación de viabilidad (no iniciar implementación)

La Bot API documenta sendMessage con parse_mode HTML (etiquetas de formato limitadas); no ejecuta páginas HTML, CSS arbitrario ni JS dentro del mensaje. La documentación actual también contiene sendRichMessage con Rich HTML/Markdown o bloques explícitos (encabezados, tablas, listas, imágenes/media, citas, detalles plegables, referencias y fórmulas); disponibilidad de render depende de cliente compatible. sendRichMessageDraft ofrece borradores transitorios en chat privado. Mini Apps abren una vista web con HTML5/CSS/JS, tema de usuario y API de Telegram, no son una burbuja HTML arbitraria. Usar HTTPS, validar initData en servidor, no confiar en initDataUnsafe, verificar autorización contextual, no introducir tokens en frontend, CSP y escape de contenido. Considerar Instant View como lector de páginas mediante plantillas, no sustituto de panel interactivo. Futuras pruebas: chat privado/grupo/canal según permisos y API, versión Android/iOS/Desktop/Web, Rich HTML vs texto, tablas, botones, accesibilidad y navegación, Mini App y fallback. No se ha probado ningún cliente real ni se ha implementado Telegram.

## Fuentes consultadas

- Telegram Bot API: https://core.telegram.org/bots/api#rich-message-formatting-options ; https://core.telegram.org/bots/api#sendrichmessage ; https://core.telegram.org/bots/api#formatting-options
- Telegram Bot Features: https://core.telegram.org/bots/features
- Mini Apps: https://core.telegram.org/bots/webapps
- Instant View: https://instantview.telegram.org/docs
- Microsoft, accesibilidad XP, 2001: https://news.microsoft.com/source/2001/11/07/windows-xp-most-accessible-version-of-windows-operating-system-ever-released/
- Microsoft, pruebas de tecnologías asistivas XP: https://learn.microsoft.com/en-us/previous-versions/windows/desktop/dnacc/testing-assistive-technology-for-compatibility-with-microsoft-windows-xp
- Microsoft, funciones de accesibilidad Win32: https://learn.microsoft.com/windows/win32/winauto/built-in-accessibility-features
- GCFGlobal, menú Inicio XP: https://edu.gcfglobal.org/es/windows-xp/menu-de-inicio/1/
- Pipo, descripción oficial de juegos y ayuda: https://www.pipoclub.com/colegios/index.php?info=juegos
- Catálogo histórico de Pipo (archivo, CIBAL): https://cdn.archivodelsoftware.ar/media/d9867749-4cae-400a-a40d-b759d420eeb5/content/060d77f72c40e6f9.htm
- Microsoft Interactive Training, manual Medion: https://www.manualslib.es/manual/8272/Medion-Mim2030.html?page=67
- Registro del CD OEM Microsoft Windows XP Step by Step Interactive Training (2004): https://www.betaarchive.com/database/view_release.php?uuid=4c7dfc9b-961a-4acc-a086-05f9f74be49f
- WCAG 2.2: https://www.w3.org/TR/WCAG22/
- Baileys-Rust 0.2.0: https://github.com/LuferOS/Baileys-Rust/blob/b536b0a64073018a2c0c633f5ddb7c585157ee4b/README.md

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
