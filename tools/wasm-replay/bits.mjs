#!/usr/bin/env node
/* Compares the bits of the native build with the wasm module, through the ES module and the
 * loader of the calculators.
 *
 *   cargo run ... --example fixture_bits | node tools/wasm-replay/bits.mjs <path of the .wasm file>
 *
 * Two NaN values count as equal (WebAssembly does not fix the sign of a NaN). Every other value
 * compares all bits, so -0 and 0 differ. Exits 1 on any difference. */
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { load, PsychroError } from "../../wasm/js/psychro.js";

const require = createRequire(import.meta.url);
const { fromBytes } = require("../docsgen/assets/psychro.js");
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error("usage: bits.mjs <path of the .wasm file>");
  process.exit(2);
}
const bytes = fs.readFileSync(wasmPath);
const esm = await load(bytes);
const loader = await fromBytes(bytes);
const expectedRows = JSON.parse(
  fs.readFileSync(path.join(ROOT, "tests", "fixtures", "measurements.json"), "utf8")
).totals.rows;

const dv = new DataView(new ArrayBuffer(8));
const toNum = (hex, wide) => {
  if (wide) {
    dv.setBigUint64(0, BigInt("0x" + hex));
    return dv.getFloat64(0);
  }
  dv.setUint32(0, parseInt(hex, 16));
  return dv.getFloat32(0);
};
const toHex = (x, wide) => {
  if (wide) {
    dv.setFloat64(0, x);
    return dv.getBigUint64(0).toString(16).padStart(16, "0");
  }
  dv.setFloat32(0, x);
  return dv.getUint32(0).toString(16).padStart(8, "0");
};
const same = (a, b, wide) => {
  const x = toNum(a, wide);
  const y = toNum(b, wide);
  return (Number.isNaN(x) && Number.isNaN(y)) || a === b;
};

const diffs = [];
let f64 = 0;
let f32 = 0;
let viaLoader = 0;
let viaMembers = 0;
let end = -1;
let lines = 0;

function compare(tag, f, wide, want, got) {
  const note = (what) => diffs.push(`${f.name} ${f.variant} ${tag} inputs ${f.inputs}: ${what}`);
  if (want.code !== got.code) return note(`code native ${want.code}, wasm ${got.code}`);
  if (want.code !== 0) {
    if (want.kind !== got.kind) note(`kind native ${want.kind}, wasm ${got.kind}`);
    if (want.input !== got.input) note(`input native ${want.input}, wasm ${got.input}`);
    return;
  }
  if (want.outputs.length !== got.outputs.length) {
    return note(`output count native ${want.outputs.length}, wasm ${got.outputs.length}`);
  }
  for (let k = 0; k < want.outputs.length; k++) {
    if (!same(want.outputs[k], got.outputs[k], wide)) {
      note(`output ${k} native ${want.outputs[k]}, wasm ${got.outputs[k]}`);
    }
  }
}

const text = fs.readFileSync(0, "utf8");
for (const line of text.split("\n")) {
  if (!line) continue;
  const p = line.split(" ");
  if (p[0] === "END") {
    end = Number(p[1]);
    continue;
  }
  if (p[0] !== "F64" && p[0] !== "F32") {
    diffs.push("unknown line: " + line);
    continue;
  }
  lines++;
  const wide = p[0] === "F64";
  const f = { name: p[1], variant: p[2], inputs: p[3] };
  const want = {
    code: Number(p[4]),
    outputs: p[5] === "-" ? [] : p[5].split(","),
    kind: p[6] === "-" ? "" : p[6],
    input: p[7] === "-" ? "" : p[7],
  };
  const info = esm.functions[f.name];
  if (!info) {
    diffs.push(`${f.name}: not in the module`);
    continue;
  }
  const args = {};
  f.inputs.split(",").forEach((h, k) => {
    args[info.inputs[k]] = toNum(h, wide);
  });
  const got = { code: 0, outputs: [], kind: "", input: "" };
  try {
    const r = wide ? esm.call(f.name, f.variant, args) : esm.call32(f.name, f.variant, args);
    got.outputs = info.outputs.map((o) => toHex(r[o], wide));
  } catch (e) {
    if (!(e instanceof PsychroError)) throw e;
    got.code = e.code;
    got.kind = e.kind;
    got.input = e.input;
  }
  compare(p[0], f, wide, want, got);
  if (wide) {
    f64++;
    const member = { code: 0, outputs: [], kind: "", input: "" };
    try {
      const value = esm.f64[f.variant][f.name](...Object.values(args));
      member.outputs = (Array.isArray(value) ? value : [value]).map((x) => toHex(x, true));
    } catch (e) {
      if (!(e instanceof PsychroError)) throw e;
      Object.assign(member, { code: e.code, kind: e.kind, input: e.input });
    }
    compare("F64 member", f, true, want, member);
    viaMembers++;
    const r = loader.call(f.name, f.variant, args);
    const l = r.ok
      ? { code: 0, outputs: info.outputs.map((o) => toHex(r.outputs[o], true)), kind: "", input: "" }
      : { code: r.code, outputs: [], kind: r.kind, input: r.input };
    compare("F64 loader", f, true, want, l);
    viaLoader++;
  } else f32++;
}
if (viaMembers !== f64) diffs.push("typed-member replay count differs");
if (end < 0) diffs.push("no END line");
else if (end !== lines) diffs.push(`END says ${end}, ${lines} lines read`);
if (f64 < expectedRows) diffs.push(`${f64} F64 lines, below totals.rows ${expectedRows}`);

if (diffs.length) {
  console.error(`wasm bits: ${diffs.length} difference(s)`);
  for (const d of diffs.slice(0, 20)) console.error("  " + d);
  process.exit(1);
}
console.log(
  `wasm bits: ${f64} f64 calls and ${f32} f32 calls equal the native build; ${viaLoader} calls through the calculator loader; ${viaMembers} through f64 members`
);
