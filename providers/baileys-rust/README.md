## 2026-11-29 — Baileys-Rust: contrato IPC compartido y verificación

Se extrae el contrato Rust independiente del SDK a providers/common/control.rs sin alterar su implementación; ambos proveedores usan la misma firma HMAC, admisión, controles, antirreplay del receptor, metadatos de estilo/ping y contrato de lease. Se añade adaptación estricta de eventos WaMessage a tramas firmadas y transporte local acotado en la nueva crate. Se añade CI offline con protoc, check y test de Baileys-Rust. El código nuevo no inicia sesión ni se activa aún: faltan integración del socket, almacén de credenciales verificado, recepción de eventos, envío, paridad de operaciones y prueba real. El destino único sigue siendo LuferOS/Baileys-Rust; whatsapp-rust se conserva transitoriamente como runtime funcional, no como proveedor final. No se modifica Vault, sesión ni permisos. Se corrige además la falta de AGENTS y DEVELOPMENT_STATUS en el commit anterior. README revisados: 2/2. CI y prueba real pendientes.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

# Matter — proveedor Baileys-Rust

Etapa inicial offline: esta crate no conecta ni sustituye aún el ejecutable operativo. Dependencia LuferOS/Baileys-Rust fijada al commit d8e1d41d1b2bb2301385aaa28e196c0fb6855367 (Apache-2.0).

Prueba local: `cargo test --manifest-path providers/baileys-rust/Cargo.toml`. Requiere Rust, Git y protoc. Prueba el constructor nativo HTML con contenido estático escapado y la serialización Protobuf; no prueba envío ni renderizado. No usar credenciales reales.

El objetivo es retirar completamente whatsapp-rust después de paridad y activación segura. Ver docs/WHATSAPP_PROVIDER_SELECTION.md.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
