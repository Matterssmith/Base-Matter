# Referencia externa: HTML de ajedrez de implementación externa

- Fecha de evidencia aportada por el propietario: 2026-12-02, 16:23 (México).
- Fuente: implementación externa, `cmd/games/ajedrez.ts`, consultado mediante `.r cat cmd/games/ajedrez.ts`.
- Estado: visualización HTML funcional según el propietario; evidencia de código parcial, sin verificación independiente del transporte.
- Autoría del ejemplo: implementación externa. No se atribuye el código externo a Matterssmith ni se presupone una licencia de redistribución.

## Datos observados

La función TypeScript `buildChessRichPayload(playerName: string)` construye un fragmento HTML y prepara el nombre del jugador mediante serialización JSON. Importa el tipo `CommandContext` y el auxiliar `fytBold`. El fragmento comienza por una etiqueta style (no por un documento HTML completo en la parte visible), seguida de SVG inline con definiciones de gradientes y piezas de ajedrez.

Características observadas:
- CSS interno, flexbox y grid; tablero de ocho filas por ocho columnas.
- SVG inline con defs, linearGradient y grupos de piezas.
- Animaciones CSS, sombras, degradados, transformaciones, estilos de selección y temas.
- Estilos para relojes, registro de jugadas, botones, modal y promoción de peones.
- Diseño de ancho máximo 430 px, tablero de 348 px en el CSS mostrado.
- El ejemplo está recortado en medio de una definición SVG. No se conoce el HTML final, el JavaScript, el objeto devuelto ni la llamada de envío.

## Aplicación al diagnóstico de Matter

No asumir que HTML/CSS por sí solos habilitan el renderizador de WhatsApp. No confundir aceptación SDK con ACK de servidor ni con renderizado verificado en el cliente. No copiar estilos o assets del tercero al producto sin verificar licencia.

Prioridad: recuperar de la fuente autorizada el tramo de código posterior a la definición HTML, el return de buildChessRichPayload, su invocación, la llamada al socket y cualquier helper o import que construya el mensaje. Identificar el tipo protobuf real, los campos de contenido, wrappers y metadatos; contrastarlos con el proveedor LuferOS Baileys-Rust en alpha. No registrar secretos, sesiones ni identificadores privados.

Comandos de referencia para inspección por el propietario en implementación externa:
```sh
grep -nE 'buildChessRichPayload|sendMessage|relayMessage|richResponse|botForwarded|interactiveMessage|return' cmd/games/ajedrez.ts
tail -n 120 cmd/games/ajedrez.ts
```

Prueba Matter: un fragmento mínimo original con CSS y SVG inline; registrar por separado resultado SDK, ACK y confirmación visual manual, en privado y grupo. Solo ampliar a interfaces complejas si el transporte mínimo es confirmado.

Esta referencia es documentación, no una implementación, ni prueba de que Matter ya pueda renderizar HTML. Se conserva una descripción técnica en lugar de republicar el fragmento extenso de código de terceros en este repositorio público.

Créditos de la documentación: Hecho por Lournyx Matterssmith [Lou-Nyx].
