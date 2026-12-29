// Matter local compatibility adapter, not the upstream Baileys JS SDK.
// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
"use strict";
// This is a presentation-only compatibility shim, never a live socket.
const sock = Object.freeze(Object.assign(Object.create(null), { relayMessage }));
function keys(value, allowed) {
  return value && typeof value === "object" && !Array.isArray(value)
    && Object.keys(value).every(key => allowed.includes(key));
}
function only(value) { return Array.isArray(value) && value.length === 1 ? value[0] : undefined; }
async function relayMessage(target, envelope, options) {
  if (target !== from || action !== undefined || !keys(options, []) ||
      !keys(envelope, ["messageContextInfo", "botForwardedMessage"])) {
    throw new Error("Solo una hoja de prueba en el chat actual");
  }
  const metadata = envelope.messageContextInfo;
  if (!keys(metadata, ["deviceListMetadata", "deviceListMetadataVersion", "botMetadata"]) ||
      !keys(metadata.botMetadata, ["messageDisclaimerText", "botResponseId"]) ||
      !keys(metadata.deviceListMetadata, []) || metadata.deviceListMetadataVersion !== 2 ||
      metadata.botMetadata.messageDisclaimerText !== "") {
    throw new Error("Metadatos de identidad o verificación no permitidos");
  }
  const forwarded = envelope.botForwardedMessage;
  const rich = forwarded?.message?.richResponseMessage;
  const submessage = only(rich?.submessages);
  if (!keys(forwarded, ["message"]) || !keys(forwarded.message, ["richResponseMessage"]) ||
      !keys(rich, ["messageType", "submessages", "unifiedResponse"]) ||
      rich.messageType !== 1 || !keys(submessage, ["messageType", "messageText"]) ||
      submessage.messageType !== 2 || typeof submessage.messageText !== "string" ||
      !keys(rich.unifiedResponse, ["data"])) {
    throw new Error("RichResponse no permitido");
  }
  const data = rich.unifiedResponse.data;
  if (typeof data !== "string" || data.length > 16384 ||
      !/^[A-Za-z0-9+/]+={0,2}$/.test(data)) throw new Error("Base64 inválido");
  const bytes = Buffer.from(data, "base64");
  if (bytes.toString("base64") !== data) throw new Error("Base64 no canónico");
  const payload = JSON.parse(bytes.toString("utf8"));
  const markdown = only(payload.sections);
  const screen = only(payload.embedded_screens);
  const content = only(screen?.content);
  const tab = only(content?.tabs);
  const section = only(tab?.sections);
  const primitive = section?.view_model?.primitive;
  if (!keys(payload, ["response_id", "sections", "embedded_screens"]) ||
      typeof payload.response_id !== "string" ||
      payload.response_id !== metadata.botMetadata.botResponseId ||
      !keys(markdown, ["view_model"]) ||
      !keys(markdown.view_model, ["__typename", "primitive"]) ||
      markdown.view_model.__typename !== "GenAISingleLayoutViewModel" ||
      !keys(markdown.view_model.primitive, ["__typename", "text"]) ||
      markdown.view_model.primitive.__typename !== "GenAIMarkdownTextUXPrimitive" ||
      typeof markdown.view_model.primitive.text !== "string" ||
      !keys(screen, ["title", "content"]) || !keys(content, ["__typename", "tabs"]) ||
      content.__typename !== "FOAIDNixelButtonSheets" ||
      !keys(tab, ["id", "tab_header", "sections", "step_entries"]) || tab.id !== "tab_0" ||
      !Array.isArray(tab.step_entries) || tab.step_entries.length !== 0 ||
      !keys(section, ["__typename", "view_model"]) || section.__typename !== "GenAIUnifiedResponseSection" ||
      !keys(section.view_model, ["__typename", "primitive"]) ||
      section.view_model.__typename !== "GenAISingleLayoutViewModel" ||
      !keys(primitive, ["__typename", "payload", "url", "trusted_sources"]) ||
      primitive.__typename !== "GenAIaeacdsnwHtmlPrimitive" || primitive.url !== "https://example.com" ||
      !Array.isArray(primitive.trusted_sources) || primitive.trusted_sources.length !== 0 ||
      typeof screen.title !== "string" || typeof tab.tab_header !== "string" || typeof primitive.payload !== "string" ||
      Buffer.byteLength(screen.title) > 128 || Buffer.byteLength(tab.tab_header) > 128 ||
      Buffer.byteLength(primitive.payload) > 2048) {
    throw new Error("Solo una hoja HTML con origen de prueba y sin confianza externa");
  }
  // Never forward untrusted metadata or user-supplied protobuf.
  action = {kind:"sheet", title:screen.title, tab:tab.tab_header, html:primitive.payload};
}
const from = "matter:current-chat";
const msg = Object.freeze(Object.create(null));
let action;
class AIRich {
  #title; #footer; #section;
  constructor(socket) {
    if (socket !== sock) throw new Error("Solo el puente Matter está disponible");
  }
  setTitle(title) { this.#title = title; return this; }
  setFooter(footer) { this.#footer = footer; return this; }
  addSection(section) {
    if (this.#section !== undefined) throw new Error("Solo una sección HTML por prueba");
    this.#section = section;
    return this;
  }
  async send(target, options) {
    if (target !== from || !options || options.quoted !== msg ||
        Object.keys(options).length !== 1 || action !== undefined) {
      throw new Error("Solo un envío al chat actual con la cita original");
    }
    // This only stages a request; the Rust host validates and sends after exit.
    action = JSON.parse(JSON.stringify({
      kind: "airich", title: this.#title, footer: this.#footer, section: this.#section
    }));
    return undefined;
  }
}
module.exports.AIRich = AIRich;
module.exports.context = Object.freeze({sock, from, msg});
module.exports.takeAction = () => action;
