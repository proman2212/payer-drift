// Smoke test for the browser engine: load the WebAssembly module the way the
// dashboard does, feed it files, and check the report it builds.
//
//   node scripts/engine-smoke.mjs ENGINE.wasm FILE... [--expect-drifts N]

import { readFileSync } from "node:fs";
import { basename } from "node:path";

const args = process.argv.slice(2);
const expectAt = args.indexOf("--expect-drifts");
const expected = expectAt >= 0 ? Number(args.splice(expectAt, 2)[1]) : null;
const [wasmPath, ...files] = args;
if (!wasmPath || !files.length) {
  console.error("usage: node scripts/engine-smoke.mjs ENGINE.wasm FILE... [--expect-drifts N]");
  process.exit(2);
}

const mod = await WebAssembly.compile(readFileSync(wasmPath));
const imports = WebAssembly.Module.imports(mod);
if (imports.length) throw new Error(`engine must not import anything, found: ${imports.map((i) => `${i.module}.${i.name}`).join(", ")}`);
const x = (await WebAssembly.instantiate(mod, {})).exports;

const put = (bytes) => {
  const p = x.pd_alloc(bytes.length);
  new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
  return p;
};
const enc = new TextEncoder();
const kinds = { 0: "unreadable", 1: "835", 2: "csv" };
const t0 = performance.now();
for (const f of files) {
  const name = enc.encode(basename(f));
  const data = readFileSync(f);
  const np = put(name);
  const dp = put(data);
  const kind = x.pd_add(np, name.length, dp, data.length);
  x.pd_free(np, name.length);
  x.pd_free(dp, data.length);
  if (files.length <= 5) console.log(`${basename(f)}: ${kinds[kind]}`);
  if (!kind) throw new Error(`${f} was not read`);
}
const len = x.pd_build(Date.now() / 1000, -new Date().getTimezoneOffset());
const report = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.pd_out_ptr(), len)));
const ms = Math.round(performance.now() - t0);
console.log(`${report.meta.lines} lines, ${report.meta.payers} payers, ${report.drifts.length} drifts in ${ms} ms`);
for (const d of report.drifts) console.log(`  ${d.severity.padEnd(8)} ${d.headline}`);
if (!report.meta.lines) throw new Error("no service lines were learned");
if (expected !== null && report.drifts.length !== expected) throw new Error(`expected ${expected} drifts, got ${report.drifts.length}`);
