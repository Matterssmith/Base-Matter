// Runs only in the mandatory Matter OS sandbox.
// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
"use strict";
const fs = require("node:fs");
const util = require("node:util");
const {context, takeAction} = require("baileys/lib/Builders/ai-rich.js");
const AsyncFunction = Object.getPrototypeOf(async function() {}).constructor;
const emit = process.stdout.write.bind(process.stdout);
const diagnostic = process.stderr.write.bind(process.stderr);
console.log = (...args) => diagnostic(util.format(...args) + "\n");
(async () => {
  const {code, group} = JSON.parse(fs.readFileSync(0, "utf8"));
  const names = ["sock", "from", "msg", "ctx"];
  let run;
  try {
    run = new AsyncFunction(...names, "return (\n" + code + "\n);");
  } catch (error) {
    if (!(error instanceof SyntaxError)) throw error;
    run = new AsyncFunction(...names, code);
  }
  const value = await run(context.sock, context.from, context.msg, Object.freeze({isGroup: group}));
  const result = typeof value === "string" ? value : util.inspect(value, {depth: 4, maxArrayLength: 50, maxStringLength: 1000, customInspect: false});
  const action = takeAction();
  if (action) emit(JSON.stringify({action, result}));
  else emit(JSON.stringify({result}));
})().catch(error => {
  diagnostic(String(error && error.message || error).slice(0, 1000) + "\n");
  process.exitCode = 1;
});
