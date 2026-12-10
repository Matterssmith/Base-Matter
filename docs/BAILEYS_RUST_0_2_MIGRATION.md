# Migración aislada Baileys-Rust 0.2.0 — 2026-12-08

Estado: CI aislado 4/4 aprobado en 5bd6d1d (48201176665) y CI combinado 4/4 aprobado en 761f579 (48217955702). Alpha c52b7a1 falla en el pin anterior b91d902 (Git 128, 48398599765). Reconciliación c0066ad con alpha y CI 48639429187 aprobado 4/4. Prueba aislada del supervisor 48643718068 aprobada. Integración real Vault bloqueada: CI privado 48644783905 falla incluso sin checkout. Se incorporan regresiones offline y ensayo de empaquetado; nuevo CI e integración/sesiones pendientes. No desplegar ni promover a alpha antes de esos gates.

- Base de trabajo: 5552ad1019ba52c680f9aef65d5dad2ef0c160d0 (CI Rust 48135019720 aprobado).
- SDK anterior: b91d902fddd1eb8856dadc2d64911d700bab4dab.
- SDK candidato: b536b0a64073018a2c0c633f5ddb7c585157ee4b; Cargo 0.2.0, prost 0.13.
- Fuente: https://github.com/LuferOS/Baileys-Rust/blob/b536b0a64073018a2c0c633f5ddb7c585157ee4b/README.md y CHANGELOG.md de esa revisión.
- GitHub compare devolvió 404 con mensaje explícito de falta de ancestro común. No asumir continuidad Git ni sustituir el pin activo.
- Overlay: blob socket.rs 5bc34ed48a41d95b8b5144151d73b22dd9dffc16. Las 12 sustituciones existentes coincidieron exactamente una vez, en orden, sobre la fuente candidata obtenida de GitHub. Tras sustituir, los tres marcadores de QR prohibidos no aparecen. Esto es comprobación textual, no ejecución del verificador Git ni compilación.
- Se sincronizan los pins del manifiesto, preparador y verificador; se mantiene persistencia síncrona de claves en el adaptador mientras se valida durabilidad. No se modifica el flujo de enrolamiento, política, autoridad Vault, sesión, supervisor ni mecanismo de rollback. No habilitar write-behind sin medir recuperación y cierres.
- El adaptador conserva procesamiento de nodos propio y reinicio controlado ante pérdida de eventos; no ejecutar dos despachadores para un mismo socket. Revisar nuevos eventos Processed/PresenceUpdate y pruebas de replay, autorización y orden antes de considerar el despachador SDK.
- AI Rich: comprobar tarjeta HTML, HTML nativo y pantalla incrustada, contenido de respaldo y metadatos propios; no activar atribución de terceros. Confirmar ACK, recibo y render de cliente como evidencias separadas. El README no garantiza render real.
- Rendimiento: medir IPC, ping IQ, TX, p50/p95, RAM, pérdida de eventos y durabilidad con la misma carga en idkbot. Las cifras upstream de operaciones del almacén de claves no equivalen a ping Matter.
- Revisar licencia Apache-2.0 y NOTICE antes de redistribuir. No mover claves, sesiones o secretos a Git.

## Gates pendientes

1. Revisar referencias restantes al SHA anterior, incluyendo workflows, snapshots y pruebas de scripts.
2. Preparación del overlay aprobada por CI 48217955702; repetir en el SHA integrado.
3. Proveedor directo y code-enrollment aprobados en CI 48217955702; repetir en el SHA integrado y verificar Cargo.lock, Clippy y artefacto alpha.
4. Ejecutar integración Base–Vault y regresiones de roles, sesiones, reconexión, HMAC, replay, callbacks, Update y rollback.
5. Probar exclusivamente funciones no HTML con sesión autorizada y aislada, sin abrir una segunda instancia sobre credenciales activas. Las pruebas visuales y envíos experimentales HTML quedan suspendidos hasta nueva autorización del propietario y cambios upstream.
6. Revisar diff, CI y resultados antes de integrar en alpha. No ejecutar actualización de producción hasta confirmar.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
