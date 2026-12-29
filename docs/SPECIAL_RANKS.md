# Special ranks — Matter Ecosystem v1

Status: catalog and integration contract only; no checkout, mission verifier or effective premium entitlements deployed.

Authority (existing SSS+–F) is independent from three special dimensions:
- Commercial membership P0 Free, P1 VIP, P2 VIP+, P3 VIP Premium, P4 VIP Elite, P5 VIP Supreme. One active tier per authenticated subject; default Free. Paid levels require independently verified Marketplace settlement and valid coverage; expiry, refund and chargeback revoke paid benefits. No prices or benefits are activated by this contract.
- Earned progression M0 Novice, M1 Rookie, M2 Explorer, M3 Adventurer, M4 Expert, M5 Master, M6 Legendary, M7 Mythic. One current level; earned only through server-verified mission events, never paid XP or purchase. Revocation/correction for fraud; no message flooding or forced personal data as missions.
- Distinctions: founder, pioneer, alpha-tester, beta-tester, contributor, developer, guardian, ambassador, event-exclusive, veteran. Accumulative, independently verified; may be revoked for invalid evidence. No staff or repository access follows from a badge.

Vault is authoritative for effective special-rank records, separate from administrative roles. Marketplace handles purchases and signed payment lifecycle events. Bot, App, Web, AI, API and Server consume narrowly scoped verified entitlements, not money or identity records. Automation may submit independently validated mission events; MSEL may describe mission rules without bypassing authorization.

No special rank can grant eval, exec, Codex, owner/admin, role writes, private repositories, credentials, Vault access, or bypass bans, chat activation, provider or resource policy. A tier is not a permission. Do not store special ranks in the existing role_config record. Missing/unverified state must be reported as unknown, not an earned or paid rank. No automatic renewal or real-money checkout before explicit commercial policy, user consent and verified payment integration.

Next: implement authenticated event issuers and idempotent Vault receipt handling; independent read-only special profile query; actual mission engine and benefits; then expose profile, missions, VIP and checkout commands after end-to-end tests.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].


## 2026-12-07 — Perfiles especiales, piloto autenticado

Se incorpora la consulta privada de perfil a role y las operaciones badge/unbadge/mission/unmission al set role sobre participante verificado por el proveedor y Owner global autorizado por Vault. Catálogo de 8 misiones con XP derivada e idempotente en Vault; tester general separado de alpha/beta pendientes. Sin cobros, privilegios adicionales, automatización de misiones, fundador automático ni ranking público. IPC special_profile v1 requiere el nuevo Vault; fallo cerrado sin fallback ni escrituras de roles. CI anterior bf43e29: compilación, tests y Clippy aprobados; bloqueo por registros de continuidad. Nuevo CI pendiente; no se despliega. README revisados: 2/2 (también Baileys).


## 2026-12-07 — Consultas personales de progresión

Se añaden profile, missions, achievements, badges, rewards y vip al menú Perfil y a la admisión autenticada; no consultan otros sujetos. La única reclamación autónoma es missions claim welcome y Vault comprueba identidad, idempotencia, restricciones y auditoría. El catálogo de VIP no vende ni promete beneficios. CI anterior 2294ce7: Linux principal, Baileys adapter y proveedor aprobados al revisar; Windows aún en curso. Nuevo CI pendiente; no desplegar. README revisados: 2/2 (también Baileys).


## 2026-12-07 — Misiones revisables y promoción VIP

Las consultas personales permiten solicitar revisión de una misión fija sin conceder XP por declaración propia. Owner acepta con set role mission:ID o rechaza con reject:ID sobre mensaje del participante. El perfil Vault calcula cuatro logros por objetivos y experiencia. Owner puede asignar trial:P1 o revocar untrial:P1, prueba de siete días sin cobro; no se habilitan beneficios comerciales ni P2–P5. Se mantiene el contrato de 11 categorías visibles y 20 definidas. CI pendiente de Base y Vault; no desplegar. README revisados: 2/2 (sin cambios en arranque).


## 2026-12-07 — Clasificación por experiencia con consentimiento

Ranking, ranking <página>, ranking on/off se incorporan al menú Perfil y al proveedor Baileys mediante lista actual autenticada, máximo 20 miembros por página. Vault ordena solo participantes que han consentido en ese grupo, excluye restricted/banned, no expone datos privados de auditoría ni declara posiciones globales. Menciones nativas limitadas al roster; el transporte legacy no genera ranking sin roster. CI pendiente; no desplegar. README revisados: 2/2, sin cambios de arranque.


## 2026-12-07 — Distinciones Alpha/Beta en el catálogo de perfiles

Se distinguen pruebas generales, Alpha y Beta como badges acumulables, incluso dentro del mismo grupo de testers. Owner global autentica la asignación/revocación explícita tras revisar participación real en la rama correspondiente; no se asigna automáticamente por pertenencia al grupo. Se utiliza la ruta special_profile existente, sin cambios de autoridad ni XP. Founder permanece pendiente. Requiere Vault alpha 0217ea2 o compatible y CI de ambos; no desplegar. Se añade regresión de catálogo y separación de roles. CI anterior c8360a2 aprobó sus cuatro trabajos; CI de esta revisión pendiente. README revisados: 2/2, sin cambios de arranque. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

## 2026-12-07 — Distinción honorífica Founder

El catálogo especial anuncia founder honorífico mediante badge:founder y unbadge:founder sobre participante verificado, tras revisión de evidencia de fundación por Owner global. No se asigna por antigüedad, dinero o pertenencia a grupos, no concede XP ni autoridad. Se añade regresión de catálogo y separación de roles. Revisión de código d384693; requiere Vault d187820 o compatible. CI anterior b3f0596 aprobado en ambos workflows; CI nuevo pendiente. No desplegar.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
