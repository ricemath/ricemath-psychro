/* Smoke test of wasm/js/psychro.js against the calculator loader and named f32 exports.
 * Usage: node tools/wasm-replay/smoke.mjs <path of the .wasm file>
 */
"use strict";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { load, PsychroError } from "../../wasm/js/psychro.js";

const require = createRequire(import.meta.url);
const calcApi = require("../docsgen/assets/psychro.js");
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const rowCache = new Map();
let passed = 0;

function mark() {
  passed += 1;
}

function rowsOf(name) {
  if (rowCache.has(name)) return rowCache.get(name);
  const file = path.join(root, "tests", "fixtures", "oracle", name + ".jsonl");
  const rows = [];
  for (const line of readFileSync(file, "utf8").split("\n")) {
    if (!line.trim()) continue;
    const row = JSON.parse(line);
    if (row.header) continue;
    rows.push(row);
  }
  rowCache.set(name, rows);
  return rows;
}

function firstGood(name, variant) {
  const row = rowsOf(name).find((item) => item.variant === variant && !Object.hasOwn(item, "error"));
  if (!row) throw new Error("no oracle row without error for " + name + " " + variant);
  return row;
}

function inputsOf(info, row) {
  const inputs = {};
  for (let k = 0; k < info.inputs.length; k++) {
    const key = info.inputs[k];
    if (!Object.hasOwn(row.inputs, key)) throw new Error("fixture " + info.name + " lacks input " + key);
    inputs[key] = Number(row.inputs[key]);
  }
  return inputs;
}

function sameBits(label, got, expected) {
  const keys = Object.keys(got);
  assert.deepEqual(keys, Object.keys(expected), label + " output names");
  for (let i = 0; i < keys.length; i++) {
    assert.ok(Object.is(got[keys[i]], expected[keys[i]]), label + " " + keys[i]);
  }
}

function directF32(ex, name, variant, info, inputs) {
  const args = new Float32Array(ex.memory.buffer, ex.psy_args_ptr_f32(), 8);
  for (let k = 0; k < info.inputs.length; k++) args[k] = inputs[info.inputs[k]];
  const code = ex[name + "_f32"](variant === "ip" ? 1 : 0);
  const view = new Float32Array(ex.memory.buffer, ex.psy_out_ptr_f32(), info.outputs.length);
  const outputs = {};
  for (let k = 0; k < info.outputs.length; k++) outputs[info.outputs[k]] = view[k];
  return { code, outputs };
}

function expectPsychro(fn, code, kind, input) {
  assert.throws(fn, (err) => {
    assert.ok(err instanceof PsychroError, "expected PsychroError, got " + err);
    assert.equal(err.code, code);
    assert.equal(err.kind, kind);
    assert.equal(err.input, input);
    return true;
  });
}

async function main() {
  const wasmPath = process.argv[2];
  if (!wasmPath) throw new Error("usage: node tools/wasm-replay/smoke.mjs <path of the .wasm file>");
  const bytes = readFileSync(wasmPath);
  assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(bytes)), []);
  mark();
  const psy = await load(bytes);
  const calc = await calcApi.fromBytes(bytes);
  assert.deepEqual([...psy.names], Object.keys(calc.functions));
  mark();
  for (const name of psy.names) {
    const info = psy.functions[name];
    const other = calc.functions[name];
    assert.ok(other, "calculator has no function " + name);
    assert.deepEqual(info.inputs, other.inputs, name + " inputs");
    assert.deepEqual(info.outputs, other.outputs, name + " outputs");
    assert.deepEqual(info.variants, other.variants, name + " variants");
    mark();
    for (const variant of info.variants) {
      const inputs = inputsOf(info, firstGood(name, variant));
      const got = psy.call(name, variant, inputs);
      const calcOut = calc.call(name, variant, inputs);
      assert.equal(calcOut.ok, true, name + " " + variant + " calculator");
      sameBits(name + " " + variant + " call", got, calcOut.outputs);
      mark();
      let thrown = null;
      let got32 = null;
      try {
        got32 = psy.call32(name, variant, inputs);
      } catch (err) {
        if (!(err instanceof PsychroError)) throw err;
        thrown = err;
      }
      const direct = directF32(psy.exports, name, variant, info, inputs);
      if (thrown) assert.equal(direct.code, thrown.code, name + " " + variant + " call32 code");
      else {
        assert.equal(direct.code, 0, name + " " + variant + " f32 export");
        sameBits(name + " " + variant + " call32", got32, direct.outputs);
      }
      mark();
    }
  }
  const hum = inputsOf(psy.functions.calc_from_rel_hum, firstGood("calc_from_rel_hum", "si"));
  expectPsychro(() => psy.call("calc_from_rel_hum", "si", { ...hum, rel_hum: -0.1 }), 1, "out_of_range", "rel_hum");
  mark();
  const sat = inputsOf(psy.functions.sat_vap_pres, firstGood("sat_vap_pres", "si"));
  const nanInputs = { ...sat, t_dry_bulb: NaN };
  expectPsychro(() => psy.call("sat_vap_pres", "si", nanInputs), 4, "non_finite", "t_dry_bulb");
  mark();
  expectPsychro(() => psy.call32("sat_vap_pres", "si", nanInputs), 4, "non_finite", "t_dry_bulb");
  mark();
  const kelvin = inputsOf(psy.functions.t_kelvin_from_t_celsius, firstGood("t_kelvin_from_t_celsius", "si"));
  expectPsychro(() => psy.call("t_kelvin_from_t_celsius", "ip", kelvin), 101, "unknown_variant", "");
  mark();
  const restored = psy.call("calc_from_rel_hum", "si", hum);
  const restoredCalc = calc.call("calc_from_rel_hum", "si", hum);
  assert.equal(restoredCalc.ok, true);
  sameBits("good call after errors", restored, restoredCalc.outputs);
  for (const key of psy.functions.calc_from_rel_hum.outputs) assert.equal(typeof restored[key], "number", key);
  mark();
  const typeCases = [
    ["not_a_function", "si", sat],
    ["sat_vap_pres", "xx", sat],
    ["sat_vap_pres", "si", {}],
    ["sat_vap_pres", "si", { ...sat, foo: sat.t_dry_bulb }],
    ["sat_vap_pres", "si", { t_dry_bulb: "25" }],
  ];
  for (const method of ["call", "call32"]) {
    for (const args of typeCases) {
      assert.throws(() => psy[method](...args), TypeError);
      mark();
    }
  }
  assert.ok(Object.isFrozen(restored), "result object is frozen");
  assert.ok(Object.isFrozen(psy), "psy is frozen");
  mark();
  const first = psy.call("sat_vap_pres", "si", sat);
  const first32 = psy.call32("sat_vap_pres", "si", sat);
  assert.ok(Object.isFrozen(first32), "call32 result is frozen");
  for (let i = 0; i < 10000; i++) {
    sameBits("call " + i, psy.call("sat_vap_pres", "si", sat), first);
    sameBits("call32 " + i, psy.call32("sat_vap_pres", "si", sat), first32);
  }
  mark();
  console.log("js smoke: " + passed + " checks passed");
}

main().catch((err) => {
  console.error("js smoke failed: " + (err && err.stack ? err.stack : err));
  process.exit(1);
});
