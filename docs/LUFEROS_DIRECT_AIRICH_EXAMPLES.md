# Ejemplos directos de LuferOS — AIRich

## Procedencia

Autor de los dos ejemplos originales: Luis Fernando Guzmán Niño (LuferOS). Compartidos directamente por WhatsApp el 2 de diciembre de 2026, a las 10:50 y 11:01, respectivamente, según la transcripción facilitada por el propietario de Matterssmith.

Se conservan literalmente como referencias externas, no como código escrito por Matterssmith ni como archivos de un commit upstream. No se ha comprobado su ejecución ni el renderizado efectivo. La licencia específica de los fragmentos compartidos por chat no fue indicada en la transcripción.

Proyecto de referencia: https://github.com/LuferOS/Baileys-Rust

## 1. JavaScript — original de LuferOS (10:50)

```javascript
const { AIRich } = await import("baileys/lib/Builders/ai-rich.js");
const html = `<style>body{margin:0;padding:12px;background:#070312;color:#f5f3ff;font-family:system-ui,sans-serif}.c{border:1.5px solid #7c3aed;border-radius:16px;padding:14px;background:linear-gradient(180deg,#160830,#090315)}h2{margin:0 0 6px;font-size:15px;color:#c084fc}p{margin:0;font-size:12.5px;color:#e9d5ff}</style><div class="c"><h2>AURA RICH TEST</h2><p>HTML renderizado correctamente con AIRich.</p></div>`;
const rich = new AIRich(sock).setTitle("AURA RICH // TEST").setFooter("Prueba desde eval");
rich.addSection({
  view_model: {
    __typename: "GenAISingleLayoutViewModel",
    primitive: {
      __typename: "FOAHtmlPrimitiveDemoDONOTUSE",
      trusted_sources: [],
      payload: html
    }
  }
});
await rich.send(from, { quoted: msg });
return "AIRich enviado";
```

## 2. Rust — original de LuferOS (11:01)

```rust
use baileys_rs::utils::{AiRichBuilder, MessageGenerationOptions};

let html = r#"<style>body{margin:0;padding:12px;background:#070312;color:#f5f3ff;font-family:system-ui,sans-serif}.c{border:1.5px solid #7c3aed;border-radius:16px;padding:14px;background:linear-gradient(180deg,#160830,#090315)}h2{margin:0 0 6px;font-size:15px;color:#c084fc}p{margin:0;font-size:12.5px;color:#e9d5ff}</style><div class="c"><h2>AURA RICH TEST</h2><p>HTML renderizado desde Rust.</p></div>"#;

let builder = AiRichBuilder::new()
    .title("AURA RICH // TEST")
    .footer("Baileys-Rust")
    .disclaimer("Aura Reed Rust")
    .add_html_section(html, Vec::new());

let res = messages
    .send_ai_rich(&from, &builder, MessageGenerationOptions::default())
    .await;
format!("{:?}", res)
```

## 3. Adaptación para Eval de Matterbot (no es un original de LuferOS)

Enviar como un único mensaje a Matterbot, o responder al código sin prefijo con `=/>eval rust`.

```rust
=/>eval rust
let html = r#"<style>
body{margin:0;padding:12px;background:#070312;color:#f5f3ff;font-family:system-ui,sans-serif}
.c{border:1.5px solid #7c3aed;border-radius:16px;padding:14px;background:linear-gradient(180deg,#160830,#090315)}
h2{margin:0 0 6px;font-size:15px;color:#c084fc}
p{margin:0;font-size:12.5px;color:#e9d5ff}
</style>
<div class="c">
<h2>AURA RICH TEST</h2>
<p>HTML renderizado desde Rust.</p>
</div>"#;

api::html("AURA RICH // TEST", "Baileys-Rust", html)
```

El Eval Rust no entrega el socket activo al código evaluado. `api::html` solicita una acción validada por el proveedor. No incluye el disclaimer original; las dos muestras originales arriba no se modifican. El ejemplo JavaScript original presupone `sock`, `from`, `msg` y la biblioteca correspondiente; no equivale a un SDK completo dentro del Eval aislado de Matter.

Referencia de implementación: [`eval.rs`](../providers/baileys-rust/src/eval.rs).

Créditos de conservación e integración: Hecho por Lournyx Matterssmith [Lou-Nyx]. Autoría de los ejemplos originales: LuferOS.
