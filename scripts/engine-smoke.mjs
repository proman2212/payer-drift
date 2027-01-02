// Smoke test for the browser engine: load the WebAssembly module the way the
// dashboard does, feed it files, and check the report it builds.
//
//   node scripts/engine-smoke.mjs ENGINE.wasm FILE... [--expect-drifts N] [--expect-underpaid N] [--expect-matching N] [--expect-rejected N]
//   node scripts/engine-smoke.mjs ENGINE.wasm --demo-claims CLAIMS.837
//
// With --demo-claims the engine loads the synthetic demo practice itself and
// checks the claims against it, as the live demo's Check page does.

import { readFileSync } from "node:fs";
import { basename } from "node:path";

const args = process.argv.slice(2);
const expectAt = args.indexOf("--expect-drifts");
const expected = expectAt >= 0 ? Number(args.splice(expectAt, 2)[1]) : null;
const underAt = args.indexOf("--expect-underpaid");
const expectedUnder = underAt >= 0 ? Number(args.splice(underAt, 2)[1]) : null;
const matchAt = args.indexOf("--expect-matching");
const expectedMatch = matchAt >= 0 ? Number(args.splice(matchAt, 2)[1]) : null;
const rejAt = args.indexOf("--expect-rejected");
const expectedRejected = rejAt >= 0 ? Number(args.splice(rejAt, 2)[1]) : null;
const claimsAt = args.indexOf("--demo-claims");
const demoClaims = claimsAt >= 0 ? args.splice(claimsAt, 2)[1] : null;
const [wasmPath, ...files] = args;
if (!wasmPath || (!files.length && !demoClaims)) {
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

if (demoClaims) {
  const t0 = performance.now();
  const n = x.pd_demo();
  const check = () => {
    const name = enc.encode(basename(demoClaims));
    const data = readFileSync(demoClaims);
    const np = put(name);
    const dp = put(data);
    x.pd_check_add(np, name.length, dp, data.length);
    x.pd_free(np, name.length);
    x.pd_free(dp, data.length);
    const len = x.pd_check(Date.now() / 1000, -new Date().getTimezoneOffset());
    return JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.pd_out_ptr(), len)));
  };
  const res = check();
  const s = res.summary;
  const ms = Math.round(performance.now() - t0);
  console.log(`demo practice: ${n} files; ${s.claims} claims checked in ${ms} ms: ${s.fix} likely denied, ${s.risk} at risk, ${s.review} to review, ${s.clear} clear`);
  for (const g of s.groups) console.log(`  ${g.severity.padEnd(5)} ${g.claims} × ${g.title}`);
  const got = [s.claims, s.fix, s.risk, s.review, s.clear].join("/");
  if (got !== "29/9/1/4/15") throw new Error(`expected 29/9/1/4/15 claims (all/fix/risk/review/clear), got ${got}`);
  // The page's filing limits: 120 days clears the two claims near or past 90.
  const setFiling = (json) => {
    const b = enc.encode(json);
    const p = put(b);
    try {
      return x.pd_check_filing(p, b.length);
    } finally {
      x.pd_free(p, b.length);
    }
  };
  if (setFiling('{"filing_days": 0}') !== 0) throw new Error("a filing limit of 0 days must be refused");
  if (setFiling('{"appeal_days": 90, "filing_days": 120, "payer_filing": {}}') !== 1) throw new Error("the filing limits were refused");
  const r2 = check();
  const got2 = [r2.summary.claims, r2.summary.fix, r2.summary.review, r2.filing.filing_days].join("/");
  console.log(`with a 120-day filing limit: ${r2.summary.fix} likely denied, ${r2.summary.review} to review`);
  if (got2 !== "29/8/3/120") throw new Error(`expected 29/8/3/120 with a 120-day filing limit, got ${got2}`);
  // The routine fixes, made in the file by pd_fix, and the batch checked
  // again: duplicates held back, frequency codes and a payer claim number.
  if (setFiling('{"filing_days": 90, "payer_filing": {}}') !== 1) throw new Error("the filing limits were refused");
  const edits = res.claims
    .map((c) => ({ claim: c.seq, id: c.id, ops: [...c.findings, ...c.lines.flatMap((l) => l.findings)].flatMap((f) => (f.fixes || []).find((o) => o.routine)?.ops || []) }))
    .filter((e) => e.ops.length);
  const req = enc.encode(JSON.stringify([{ name: basename(demoClaims), text: readFileSync(demoClaims, "utf8"), edits }]));
  const rp = put(req);
  const flen = x.pd_fix(rp, req.length);
  x.pd_free(rp, req.length);
  const [fixed] = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.pd_out_ptr(), flen)));
  if (!fixed || fixed.error) throw new Error(`pd_fix failed: ${fixed?.error}`);
  const fname = enc.encode(basename(demoClaims));
  const fdata = enc.encode(fixed.text);
  const fnp = put(fname);
  const fdp = put(fdata);
  x.pd_check_add(fnp, fname.length, fdp, fdata.length);
  x.pd_free(fnp, fname.length);
  x.pd_free(fdp, fdata.length);
  const alen = x.pd_check(Date.now() / 1000, -new Date().getTimezoneOffset());
  const a = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.pd_out_ptr(), alen))).summary;
  const got3 = [fixed.changes.length, fixed.held.length, a.claims, a.fix, a.risk, a.review, a.clear].join("/");
  console.log(`routine fixes: ${fixed.changes.length} changes, ${fixed.held.length} held back; checked again: ${a.fix} likely denied, ${a.risk} at risk, ${a.review} to review, ${a.clear} clear`);
  if (got3 !== "5/2/27/6/1/5/15") throw new Error(`expected 5/2/27/6/1/5/15 after the routine fixes, got ${got3}`);
  process.exit(0);
}

const kinds = { 0: "unreadable", 1: "835", 2: "csv", 3: "fee schedule", 4: "claims sent", 5: "acknowledgments" };
const t0 = performance.now();
for (const f of files) {
  const name = enc.encode(basename(f));
  const data = readFileSync(f);
  const np = put(name);
  const dp = put(data);
  const kind = x.pd_add(np, name.length, dp, data.length);
  x.pd_free(np, name.length);
  x.pd_free(dp, data.length);
  if (files.length <= 8) console.log(`${basename(f)}: ${kinds[kind]}`);
  if (!kind) throw new Error(`${f} was not read`);
}
const len = x.pd_build(Date.now() / 1000, -new Date().getTimezoneOffset());
const report = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.pd_out_ptr(), len)));
const ms = Math.round(performance.now() - t0);
console.log(`${report.meta.lines} lines, ${report.meta.payers} payers, ${report.drifts.length} drifts in ${ms} ms`);
for (const d of report.drifts) console.log(`  ${d.severity.padEnd(8)} ${d.headline}`);
if (!report.meta.lines) throw new Error("no service lines were learned");
if (expected !== null && report.drifts.length !== expected) throw new Error(`expected ${expected} drifts, got ${report.drifts.length}`);
const u = report.underpaid;
console.log(`underpaid: $${Math.round(u.summary.owed)} on ${u.summary.claims} claims, compared with ${u.basis === "usual" ? "usual rates" : `${u.coverage.rates} contract rates`}`);
for (const p of u.patterns) console.log(`  ${p.cause.padEnd(8)} ${p.title}`);
if (expectedUnder !== null && u.patterns.length !== expectedUnder) throw new Error(`expected ${expectedUnder} underpayment patterns, got ${u.patterns.length}`);
const m = report.matching;
if (m.ready) {
  const t = m.totals;
  console.log(`claims sent: ${t.sent} matched, ${t.answered} answered, ${t.waiting} waiting, ${t.overdue} overdue`);
  if (m.acks) console.log(`acknowledgments: ${m.acks.claims} claims, ${m.acks.accepted_first} accepted the first time, ${m.acks.rejected} rejected and not sent again, ${m.acks.resent} resent`);
  for (const p of m.patterns) console.log(`  ${p.kind.padEnd(14)} ${p.title}`);
}
if (expectedRejected !== null && m.acks?.rejected !== expectedRejected) throw new Error(`expected ${expectedRejected} rejected claims, got ${m.acks ? m.acks.rejected : "no acknowledgments"}`);
if (expectedMatch !== null && (!m.ready || m.patterns.length !== expectedMatch)) throw new Error(`expected ${expectedMatch} claim matching patterns, got ${m.ready ? m.patterns.length : "no claims sent"}`);
const a = report.analytics;
if (!a.ready || !a.months.length) throw new Error("no analytics");
const paid = a.cells.flat().reduce((s, m) => s + m[a.fields.indexOf("paid")], 0);
if (Math.abs(paid - report.meta.total_paid) > 1) throw new Error(`analytics paid ${paid} != ${report.meta.total_paid}`);
