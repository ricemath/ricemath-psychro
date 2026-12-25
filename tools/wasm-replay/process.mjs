// Replay of tests/fixtures/process/si_process.jsonl through the process exports of the wasm module,
// and the coverage check of the C header against the module.
// Usage: node tools/wasm-replay/process.mjs <module.wasm>
// Given a fixture row, when the function runs, then it agrees to 1e-9 relative (1e-9 absolute near 0).
// Given the C header, when a process or comfort function is not in the module, then the check fails
// and names it.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]), {});
const x = instance.exports;
const mem = () => x.memory.buffer;
const str = (p, n) => new TextDecoder().decode(new Uint8Array(mem(), p, n));

const fns = new Map();
for (let i = 0; i < x.psy_process_count(); i++) {
  const name = str(x.psy_process_name(i), x.psy_process_name_len(i));
  const inputs = [];
  for (let k = 0; k < x.psy_process_input_count(i); k++) {
    inputs.push(str(x.psy_process_input_name(i, k), x.psy_process_input_name_len(i, k)));
  }
  const outputs = [];
  for (let k = 0; k < x.psy_process_output_count(i); k++) {
    outputs.push(str(x.psy_process_output_name(i, k), x.psy_process_output_name_len(i, k)));
  }
  fns.set(name, { i, inputs, outputs });
}

// Coverage: every function of the C header is in the module (the _f32 names are the f32 call of
// the comfort function with the same name).
const comfort = new Set();
for (let i = 0; i < x.psy_comfort_count(); i++) comfort.add(str(x.psy_comfort_name(i), x.psy_comfort_name_len(i)));
const header = readFileSync("capi/generated/ricemath_psychro_comfort.h", "utf8");
const missing = [];
for (const m of header.matchAll(/^int32_t rm_psychro_([a-z0-9_]+)\(/gm)) {
  const name = m[1];
  if (!fns.has(name) && !comfort.has(name) && !comfort.has(name.replace(/_f32$/, ""))) missing.push(name);
}
assert.deepEqual(missing, [], `functions of the C header that are not in the wasm module: ${missing.join(", ")}`);

function call(name, args) {
  const f = fns.get(name);
  assert.ok(f, `no function ${name}`);
  const A = new Float64Array(mem(), x.psy_args_ptr(), 8);
  args.forEach((v, k) => (A[k] = v));
  const code = x.psy_process_call(f.i);
  const O = new Float64Array(mem(), x.psy_out_ptr(), 8);
  return { code, out: Array.from(O.slice(0, f.outputs.length)), f };
}
const close = (got, want) => Math.abs(got - want) <= 1e-9 * Math.max(Math.abs(want), 1e-3);

const seen = new Set();
let rows = 0;
for (const line of readFileSync("tests/fixtures/process/si_process.jsonl", "utf8").split("\n")) {
  if (!line) continue;
  const d = JSON.parse(line);
  if (!d.function) continue;
  const name = `${d.function}_si`;
  const f = fns.get(name);
  assert.ok(f, `no wasm function ${name}`);
  const r = call(name, f.inputs.map((n) => d.inputs[n]));
  assert.equal(r.code, 0, line);
  const want = Object.values(d.expected);
  if (want.length === 1) {
    assert.ok(close(r.out[0], Number(want[0])), `${d.id}: ${r.out[0]}`);
  } else {
    f.outputs.forEach((n, k) => {
      assert.ok(close(r.out[k], Number(d.expected[n])), `${d.id} ${n}: ${r.out[k]}`);
    });
  }
  seen.add(d.function);
  rows++;
}
assert.equal(seen.size, 10, `functions replayed: ${[...seen]}`);
assert.ok(rows >= 60, `rows: ${rows}`);

// IP forms have no reference rows: check the balances that hold in any unit system.
{
  const r = call("mix_streams_ip", [1, 41, 0.004, 3, 77, 0.010, 14.696]);
  assert.equal(r.code, 0);
  assert.ok(close(r.out[0], 4) && close(r.out[2], (0.004 + 3 * 0.010) / 4) && r.out[5] === 0);
  const f = call("mix_fraction_for_humidity_ip", [0.010, 0.004, 0.008]);
  assert.ok(close(f.out[0], 2 / 3));
}
for (const name of fns.keys()) assert.ok(name.endsWith("_si") || name.endsWith("_ip"), name);
assert.equal(fns.size, 20);

// One invalid input for each function: a NaN first input is non_finite (code 4) and the error kind
// is readable; a call with an unknown index is code 100.
for (const [name, f] of fns) {
  const args = new Array(f.inputs.length).fill(1);
  args[0] = NaN;
  const r = call(name, args);
  assert.equal(r.code, 4, `${name} with NaN`);
  assert.equal(str(x.psy_error_kind(), x.psy_error_kind_len()), "non_finite");
}
assert.equal(call("mix_streams_si", [0, 5, 0.004, 1, 25, 0.010, 101325]).code, 1);
assert.equal(x.psy_process_call(999), 100);
console.log(`process wasm replay ok: ${rows} rows, ${seen.size} functions, ${fns.size} entries`);
