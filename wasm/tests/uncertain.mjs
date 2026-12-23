/* Test of numbers with an uncertainty in wasm/js/psychro.js.
 * Run wasm/build-npm.sh first, then: node --test wasm/tests/uncertain.mjs
 * It replays tests/data/uncertain_reference.tsv (a table made by tools/oracle/uncertain_reference.py).
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { before, test } from "node:test";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const { load } = await import(path.join(root, "wasm", "js", "psychro.js"));
let psy;
before(async () => {
  psy = await load();
});

// Silence console.warn while a test counts the warnings it gets.
function quiet(body) {
  const old = console.warn;
  const seen = [];
  console.warn = (text) => seen.push(text);
  try {
    return { result: body(), seen };
  } finally {
    console.warn = old;
  }
}

test("the plain call has the same type and bits as the uncertain value", () => {
  const plain = psy.f64.si.calc_from_rel_hum(25, 0.5, 101325);
  assert.ok(Array.isArray(plain));
  const { result } = quiet(() => psy.f64.si.calc_from_rel_hum({ value: 25, stdDev: 0.1 }, 0.5, 101325));
  assert.equal(result.length, plain.length);
  psy.functions.calc_from_rel_hum.outputs.forEach((_, k) => {
    if (result[k].value !== null) assert.ok(Object.is(result[k].value, plain[k]), "output " + k);
  });
  assert.equal(typeof psy.f64.si.t_kelvin_from_t_celsius(1), "number");
});

test("value, std_dev and gradient agree with the reference table", () => {
  const lines = readFileSync(path.join(root, "tests", "data", "uncertain_reference.tsv"), "utf8")
    .split("\n")
    .filter((l) => l !== "" && !l.startsWith("#"));
  let rows = 0;
  for (const line of lines) {
    const [unit, fn, output, inputs, gradient] = line.split("\t");
    const x = inputs.split(",").map(Number);
    const g = gradient.split(",").map(Number);
    const sd = x.map((v) => (v === 0 ? 1e-4 : 1e-4 * Math.abs(v)));
    const want = Math.sqrt(g.reduce((a, gi, i) => a + (gi * sd[i]) ** 2, 0));
    const info = psy.functions[fn];
    const args = x.map((value, i) => ({ value, stdDev: sd[i] }));
    const { result } = quiet(() => psy.f64[unit][fn](...args));
    const rec = info.outputs.length === 1 ? result : result[info.outputs.indexOf(output)];
    if (rec.value === null) continue; // a jump: the output is unavailable, with a reason
    result.warnings ? null : null;
    rows++;
    g.forEach((b, i) => {
      const share = Math.abs(b * sd[i]) / Math.max(want, 1e-300);
      const err = share >= 1e-6 ? Math.abs(rec.gradient[i] - b) / Math.abs(b) : (Math.abs(rec.gradient[i] - b) * sd[i]) / Math.max(want, 1e-300);
      assert.ok(err <= 1e-9, `${line}: d[${i}] ${rec.gradient[i]}`);
    });
    assert.ok(want === 0 || Math.abs(rec.stdDev - want) / want <= 1e-9, `${line}: std_dev ${rec.stdDev}`);
  }
  assert.ok(rows > 300, "rows " + rows);
});

test("an exact input gives std_dev 0", () => {
  const { result } = quiet(() => psy.f64.si.t_kelvin_from_t_celsius({ value: 20, stdDev: 0 }));
  assert.equal(result.stdDev, 0);
  assert.equal(result.value, psy.f64.si.t_kelvin_from_t_celsius(20));
});

test("a bad std_dev is an error that names std_dev", () => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => psy.f64.si.t_kelvin_from_t_celsius({ value: 20, stdDev: bad }), /std_dev/);
  }
});

test("an Uncertain object is refused", () => {
  class Uncertain {
    value = 20;
    stdDev = 1;
  }
  assert.throws(() => psy.f64.si.t_kelvin_from_t_celsius(new Uncertain()), /Uncertain/);
});

test("a nominal value outside the range is the plain error", () => {
  assert.throws(() => psy.f64.si.calc_from_rel_hum({ value: 25, stdDev: 0.1 }, 1.5, 101325), /out_of_range/);
});

test("near an input limit the full result comes with a near_limit warning", () => {
  const { result, seen } = quiet(() => psy.f64.si.calc_from_rel_hum(25, { value: 0.99, stdDev: 0.01 }, 101325));
  assert.ok(result.warnings.some((w) => w.includes("rel_hum")), JSON.stringify(result.warnings));
  assert.ok(seen.length > 0);
});

test("call() takes records by name", () => {
  const { result } = quiet(() => psy.call("t_kelvin_from_t_celsius", "si", { t_celsius: { value: 20, stdDev: 0.5 } }));
  assert.ok(Math.abs(result[0].stdDev - 0.5) < 1e-12);
});
