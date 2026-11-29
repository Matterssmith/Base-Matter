# Adaptador WhatsApp Baileys-next (experimental offline)

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

Upstream: [LuferOS/Baileys-next](https://github.com/LuferOS/Baileys-next/tree/15b5391f95cdae75711f961a32224b6a9c4d8f33), 7.1.1, MIT, Node >=20. La dependencia git está fijada a ese commit; falta instalación auditada y lock de dependencias transitivas. No se copia código upstream.

El adaptador recibe un socket ya autenticado de Baileys y una configuración local con ownerJid, actorId, socketId, port y Buffer de clave HMAC de 32 bytes. Solo permite notify en chat propio PN inequívoco, status y menu classic; no modifica políticas ni concede roles. El controlador conserva autorización, replay y Vault. No se conectan servicios desde las pruebas; el test TCP usa loopback y un controlador simulado. La ruta no está habilitada para uso real. No exportar claves en logs ni copiar bases de sesión. No se implementan LID, grupos, botones, Rich HTML, ping, cambios remotos ni mantenimiento todavía.

`bash scripts/matter-provider.sh --provider baileys --check-only`

Equivalente directo: `node --test providers/whatsapp-baileys/tests/*.test.mjs`.

El siguiente gate es una instalación reproducible del upstream, almacenamiento de credenciales cifrado e independiente, configuración dedicada de Vault y controlador, bloqueo común entre proveedores y validación real con un socket de prueba. Hasta entonces `cargo run -- --provider baileys` se rechaza deliberadamente. El proveedor actual permanece intacto.
