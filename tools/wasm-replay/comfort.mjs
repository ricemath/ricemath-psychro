// Replay of tests/fixtures/comfort/comfort.tsv through the comfort exports of the wasm module.
// Usage: node tools/wasm-replay/comfort.mjs <module.wasm>
// Given a fixture row, when the function runs, then it agrees to 1e-9 (f64) and 1e-4 (f32) relative.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]), {});
const x = instance.exports;
const mem = () => x.memory.buffer;
const str = (p, n) => new TextDecoder().decode(new Uint8Array(mem(), p, n));
const names = new Map();
for (let i = 0; i < x.psy_comfort_count(); i++) names.set(str(x.psy_comfort_name(i), x.psy_comfort_name_len(i)), i);
assert.equal(names.size, 12);

function call(i, args, f32) {
  const A = f32 ? new Float32Array(mem(), x.psy_args_ptr_f32(), 8) : new Float64Array(mem(), x.psy_args_ptr(), 8);
  args.forEach((v, k) => (A[k] = v));
  const code = f32 ? x.psy_comfort_call_f32(i) : x.psy_comfort_call(i);
  const O = f32 ? new Float32Array(mem(), x.psy_out_ptr_f32(), 8) : new Float64Array(mem(), x.psy_out_ptr(), 8);
  return { code, value: O[0] };
}
const close = (got, want, rel) => Math.abs(got - want) <= rel * Math.max(Math.abs(want), 1e-3);

const seen = new Set();
let rows = 0;
for (const line of readFileSync("tests/fixtures/comfort/comfort.tsv", "utf8").split("\n")) {
  if (!line || line.startsWith("#")) continue;
  const p = line.split("\t");
  const i = names.get(p[0]);
  if (i === undefined || p.length !== 4) continue; // _u rows and others are not exported
  const [a, b, want] = p.slice(1).map(Number);
  const r = call(i, [a, b], false);
  assert.equal(r.code, 0, line);
  assert.ok(close(r.value, want, 1e-9), `${line}: ${r.value}`);
  const r32 = call(i, [a, b], true);
  assert.equal(r32.code, 0, line);
  assert.ok(close(r32.value, want, 1e-4) || Math.abs(r32.value - want) < 2e-3, `f32 ${line}: ${r32.value}`);
  seen.add(p[0]);
  rows++;
}
assert.ok(rows >= 800, `rows: ${rows}`);
assert.ok(seen.has("heat_index_f") && seen.has("wind_chill_c") && seen.has("humidex"));

// One invalid input: heat index below the fitted range is out_of_range (code 1), NaN is non_finite (4).
assert.equal(call(names.get("heat_index_f"), [70, 0.5], false).code, 1);
assert.equal(call(names.get("heat_index_f"), [NaN, 0.5], false).code, 4);
assert.equal(str(x.psy_error_kind(), x.psy_error_kind_len()), "non_finite");
assert.equal(call(999, [0, 0], false).code, 100);
// The band: humidex 46 is band 4.
assert.equal(call(names.get("humidex_band"), [46], false).value, 4);
console.log(`comfort wasm replay ok: ${rows} rows, ${seen.size} functions`);
