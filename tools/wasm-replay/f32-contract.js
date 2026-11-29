// ABI acceptance check: compare actual wasm calls with Rust si32/ip32 results on stdin.
"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { fromBytes } = require("../docsgen/assets/psychro.js");

async function main() {
  const bytes = fs.readFileSync(process.argv[2]);
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const ex = instance.exports;
  const f64 = await fromBytes(bytes);
  const names = Object.keys(f64.functions);
  assert.equal(names.length, 45);
  const named = Object.keys(ex).filter(n => n.endsWith("_f32") && !n.startsWith("psy_"));
  assert.deepEqual(named.sort(), names.map(n => n + "_f32").sort());
  const samples = fs.readFileSync(0, "utf8").trim().split("\n").map(JSON.parse);
  const seen = new Set();
  for (const sample of samples) {
    const { name, unit, args, out } = sample;
    const f = f64.functions[name];
    const variant = unit === "si" ? 0 : 1;
    new Float32Array(ex.memory.buffer, ex.psy_args_ptr_f32(), 8).set(args);
    assert.equal(ex[name + "_f32"](variant), 0, name + " " + unit);
    const read = () => Array.from(new Float32Array(ex.memory.buffer, ex.psy_out_ptr_f32(), out.length));
    assert.deepEqual(read(), out, name + " " + unit);
    const inputs = Object.fromEntries(f.inputs.map((n, i) => [n, args[i]]));
    assert.equal(f64.call(name, unit, inputs).ok, true, "f64 " + name);
    assert.deepEqual(read(), out, "f64 calls preserve the f32 output buffer");
    seen.add(name + ":" + unit);
  }
  for (const [name, f] of Object.entries(f64.functions)) {
    for (const unit of f.variants) assert.ok(seen.has(name + ":" + unit));
  }
  assert.equal(ex.sat_vap_pres_f32(2), 101);
  assert.equal(ex.t_kelvin_from_t_celsius_f32(1), 101);
  assert.equal(ex.t_rankine_from_t_fahrenheit_f32(0), 101);
  assert.equal(ex.psy_call_f32(45, 0), 100);
  const args = new Float32Array(ex.memory.buffer, ex.psy_args_ptr_f32(), 8);
  const dec = new TextDecoder();
  const kind = () => dec.decode(new Uint8Array(ex.memory.buffer, ex.psy_error_kind(), ex.psy_error_kind_len()));
  const input = () => dec.decode(new Uint8Array(ex.memory.buffer, ex.psy_error_input(), ex.psy_error_input_len()));
  for (const bad of [NaN, Infinity, -Infinity]) {
    args[0] = bad;
    assert.equal(ex.sat_vap_pres_f32(0), 4);
    assert.equal(kind(), "non_finite");
    assert.equal(input(), "t_dry_bulb");
  }
  args.set([25, -0.1, 101325]);
  assert.equal(ex.calc_from_rel_hum_f32(0), 1);
  assert.equal(kind(), "out_of_range");
  assert.equal(input(), "rel_hum");
  args.set([25, 0.5, 101325]);
  assert.equal(ex.calc_from_rel_hum_f32(0), 0);
  assert.equal(kind(), "");
  assert.equal(input(), "");
  console.log(`f32 wasm: 45 named exports, ${seen.size} SI/IP calls match Rust; f64 and errors preserved`);
}
main().catch(e => { console.error(e); process.exitCode = 1; });
