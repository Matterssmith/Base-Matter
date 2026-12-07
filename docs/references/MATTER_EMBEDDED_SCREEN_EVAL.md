# Prueba directa de Embedded Screen

Referencia: plugin hora.js compartido por el propietario el 7 de diciembre de 2026; utiliza botForwardedMessage, richResponseMessage, unifiedResponse, markdown y una hoja embebida. La plantilla html/hora.html no fue compartida. No se redistribuyen firmas, certificados ni JID de terceros.

## Eval Rust

```rust
=/>eval rust
api::sheet("Matter Ecosystem", "Rich Test", "<style>body{background:#120918;color:white}h2{color:#ff69b4}</style><h2>Matter Ecosystem</h2><p>Embedded Screen Test</p>")
```

## Eval JavaScript

```javascript
=/>eval js
const id = "matter-rich-" + Date.now();
const html = "<style>body{background:#120918;color:white}h2{color:#ff69b4}</style><h2>Matter Ecosystem</h2><p>Embedded Screen Test</p>";
const payload = {response_id:id,sections:[{view_model:{__typename:"GenAISingleLayoutViewModel",primitive:{__typename:"GenAIMarkdownTextUXPrimitive",text:"> Matter Ecosystem"}}}],embedded_screens:[{title:"Matter Ecosystem",content:[{__typename:"FOAIDNixelButtonSheets",tabs:[{id:"tab_0",tab_header:"Rich Test",sections:[{__typename:"GenAIUnifiedResponseSection",view_model:{__typename:"GenAISingleLayoutViewModel",primitive:{__typename:"GenAIaeacdsnwHtmlPrimitive",payload:html,url:"https://example.com",trusted_sources:[]}}}],step_entries:[]}]}]}]};
await sock.relayMessage(from,{messageContextInfo:{deviceListMetadata:{},deviceListMetadataVersion:2,botMetadata:{messageDisclaimerText:"",botResponseId:id}},botForwardedMessage:{message:{richResponseMessage:{messageType:1,submessages:[{messageType:2,messageText:"> Matter Rich Test"}],unifiedResponse:{data:Buffer.from(JSON.stringify(payload)).toString("base64")}}}}},{});
return "Solicitud de hoja Matter preparada";
```

El adaptador no tiene acceso a la sesión. La identidad y los datos de transporte se reconstruyen en Rust. El SDK aceptando el envío no garantiza que WhatsApp renderice la hoja. Probar en chat propio antes de un grupo. No se cambia sesión, permisos ni proveedor.
