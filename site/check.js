#!/usr/bin/env node
// Checks a Nyx file: finds every mistake, says why and how to fix it, opens every screen with sample
// records and presses every button. It is Nyx itself in WebAssembly, in this one file, with nothing to install.
//
//   node check.mjs app.nyx          for people and AIs
//   node check.mjs app.nyx --json   for programs
//   node check.mjs < app.nyx
//
// In a page or in another program:
//   import { check } from "https://gustavocoimbradev.github.io/nyx/check.mjs";
//   const { ok, text, problems } = await check(code);
let made;
const bytes = t => new TextEncoder().encode(t), read = b => new TextDecoder().decode(b);

export async function check(source) {
  made ??= WebAssembly.compile(Uint8Array.from(atob(ENGINE), c => c.charCodeAt(0)));
  let nyx;
  const view = () => new DataView(nyx.memory.buffer);
  const system = {
    random_get: (at, n) => (crypto.getRandomValues(new Uint8Array(nyx.memory.buffer, at, n)), 0),
    clock_time_get: (_, _b, at) => (view().setBigUint64(at, BigInt(Date.now() - new Date().getTimezoneOffset() * 60000) * 1000000n, true), 0),
    environ_sizes_get: (a, b) => (view().setUint32(a, 0, true), view().setUint32(b, 0, true), 0),
    environ_get: () => 0,
    proc_exit: code => { throw new Error(`exit ${code}`); },
    poll_oneoff: (_a, _b, _c, count) => (view().setUint32(count, 1, true), 0),
  };
  const engine = await made, imports = {};
  // Nothing here talks to the internet: a request is never sent.
  for (const { module, name } of WebAssembly.Module.imports(engine)) (imports[module] ??= {})[name] = module === "nyx" ? () => 0n : system[name] ?? (() => 8);
  nyx = (await WebAssembly.instantiate(engine, imports)).exports;
  nyx._initialize?.();
  const ask = bytes(JSON.stringify({ path: "/check" }) + "\n" + JSON.stringify({ source: String(source) }));
  const at = nyx.room(ask.length);
  new Uint8Array(nyx.memory.buffer, at, ask.length).set(ask);
  const got = BigInt.asUintN(64, nyx.ask(at, ask.length));
  const all = new Uint8Array(nyx.memory.buffer, Number(got >> 32n), Number(got & 0xffffffffn)).slice();
  const { error, ...said } = JSON.parse(read(all.subarray(all.indexOf(10) + 1)));
  if (error) throw new Error(error);
  return said;
}

// Nyx itself.
const ENGINE = "";

if (typeof process !== "undefined" && process.argv?.[1] && import.meta.url.startsWith("file:")) {
  const fs = await import("node:fs"), { pathToFileURL } = await import("node:url");
  if (import.meta.url === pathToFileURL(fs.realpathSync(process.argv[1])).href) {
    const [file] = process.argv.slice(2).filter(a => !a.startsWith("--"));
    const said = await check(fs.readFileSync(file ?? 0, "utf8"));
    console.log(process.argv.includes("--json") ? JSON.stringify(said, null, 2) : said.text);
    process.exitCode = said.ok ? 0 : 1;
  }
}
