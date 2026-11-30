# Matter — proveedor Baileys-Rust

Etapa inicial offline: esta crate no conecta ni sustituye aún el ejecutable operativo. Dependencia LuferOS/Baileys-Rust fijada al commit d8e1d41d1b2bb2301385aaa28e196c0fb6855367 (Apache-2.0).

Prueba local: `cargo test --manifest-path providers/baileys-rust/Cargo.toml`. Requiere Rust, Git y protoc. Prueba el constructor nativo HTML con contenido estático escapado y la serialización Protobuf; no prueba envío ni renderizado. No usar credenciales reales.

El objetivo es retirar completamente whatsapp-rust después de paridad y activación segura. Ver docs/WHATSAPP_PROVIDER_SELECTION.md.

Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
