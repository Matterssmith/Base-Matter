// Matter local compatibility adapter, not the upstream Baileys JS SDK.
// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
"use strict";
const sock = Object.freeze(Object.create(null));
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
