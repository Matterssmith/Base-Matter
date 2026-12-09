# Mati — sistema de personajes, mascotas y asistentes

Fecha de decisión: 2026-12-09. Estado: requisito de diseño solicitado por el propietario; implementación y validación pendientes.

## Identidad y finalidad
Mati es la mascota representativa de Matter Ecosystem y Matter Bot. Reutilizar, tras localizar y verificar su manifiesto, los recursos existentes de la mascota desarrollada también para la experiencia de Work de ChatGPT del propietario. No implica afiliación oficial ni integración disponible con ChatGPT. Los personajes deben tener utilidad funcional y visual, no limitarse a colecciones.

## Tipos de personaje y selección
- Mascota oficial: Mati, acompañante predeterminado y fallback.
- Coleccionables: catálogo de personajes adquiribles mediante las mecánicas autorizadas del sistema de colección (por ejemplo, misiones y eventos). Cada personaje obtenido puede seleccionarse como asistente transversal en menús, comandos, notificaciones y misiones. Separar expresiones, animaciones, personalidad de presentación y capacidades reales.
- Personaje personal no coleccionable: identidad/avatar propio de cada usuario. El bot debe guiar de principio a fin su creación, personalización, edición, vista previa y registro, sin requerir alta manual del desarrollador. No se incorpora al catálogo ni puede ser reclamado por terceros.
- Mantener separados el personaje personal, el asistente seleccionado y la colección. Cambiar uno no debe sustituir silenciosamente los demás.

## Interacción
En acciones sociales como `/saludar` (ejemplo conceptual, no sintaxis publicada), animar el personaje personal del usuario que realiza la acción; si existe un destinatario autenticado, representar ambos cuando proceda y según su privacidad. En respuestas del sistema utilizar el asistente elegido o Mati como alternativa. No fingir acciones, capacidades, identidades ni resultados. Ofrecer representación estática o texto equivalente si el dispositivo o proveedor no soporta animación.

## Arquitectura y seguridad
Diseñar un contrato versionado de personajes, recursos, acciones y capacidades independiente del proveedor y compatible con MSEL Design. Rust es la implementación provisional de la primera versión; MSEL es el destino de la segunda cuando sea estable. Compartir el contrato con Bot-Matter, Social Mati, App-Matter y Web-Matter; adaptar presentación a cada plataforma/dispositivo. Reutilizar manifiestos y sprites existentes verificados, sin duplicar recursos innecesariamente. La ubicación histórica de recursos de App-Matter y Web-Matter debe reconciliarse con las ramas actuales antes de referenciarlos.
Separar permisos reales, autorización, identidad, inventario y configuración de los aspectos estéticos. Validar propiedad y consentimiento, privacidad del avatar personal, control de visibilidad, límites y formatos seguros de recursos; no otorgar rangos, privilegios ni beneficios comerciales por equipar un personaje. No ejecutar código arbitrario contenido en recursos. Ofrecer movimiento reducido, descripción textual y fallback accesible. No afirmar render en clientes reales sin evidencia.

## Criterios de aceptación pendientes
- Localizar y verificar recursos originales de Mati, versiones, licencias y manifiestos.
- Diseñar esquema de catálogo, propiedad, avatar, asistente seleccionado y recursos/acciones; persistencia autorizada y pruebas de aislamiento.
- Implementar flujo guiado de personaje personal y selección de asistente coleccionable, sin intervención manual.
- Implementar acción social de saludo y fallbacks, con validación de actores y consentimiento.
- Integrar de forma incremental interfaces y proveedores, verificar clientes reales y accesibilidad, y probar regresiones de permisos y privacidad.
- Mantener pruebas HTML dependientes del proveedor en pausa conforme a la decisión existente; no bloquear el diseño independiente ni declarar compatibilidad no probada.

Sin comandos nuevos publicados, sin cambios de runtime, permisos, sesiones, compras ni despliegue por esta decisión documental.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
