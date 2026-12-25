/* Test of the comfort indices and air processes with an uncertainty in wasm/js/psychro.js.
 * Run wasm/build-npm.sh first, then: node --test wasm/tests/comfort_uncertain.mjs
 * It replays tests/fixtures/comfort/comfort.tsv in place, at the tolerance of tests/comfort.rs (1e-8).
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

// The rows of one function: value, value, sd, sd, fit, expected standard deviation.
function rows(name) {
  const text = readFileSync(path.join(root, "tests", "fixtures", "comfort", "comfort.tsv"), "utf8");
  return text
    .split("\n")
    .filter((line) => line.startsWith(name + "\t"))
    .map((line) => line.split("\t").slice(1).map(Number));
}

const close = (got, want, rel) => Math.abs(got - want) <= rel * Math.max(Math.abs(want), 1e-3);

test("the comfort functions with an uncertainty replay the reference file", () => {
  for (const name of ["heat_index_f_u", "wind_chill_f_u", "wind_chill_c_u", "humidex_u"]) {
    const data = rows(name);
    assert.ok(data.length >= 20, name + " has rows");
    for (const r of data) {
      const got = psy.uncertain[name]({ value: r[0], stdDev: r[2] }, { value: r[1], stdDev: r[3] }, r[4]);
      assert.ok(close(got.stdDev, r[5], 1e-8), name + " " + r.join(" ") + ": " + got.stdDev);
    }
  }
});

test("the value of each function is the value of the plain function", () => {
  const hi = psy.uncertain.heat_index_c_u({ value: 35, stdDev: 0.5 }, { value: 0.6, stdDev: 0.03 }, 0.7);
  assert.equal(hi.value, psy.comfort.heat_index_c(35, 0.6));
  assert.ok(hi.stdDev >= 0.7);
  const hx = psy.uncertain.humidex_from_rh_u({ value: 30, stdDev: 0.5 }, { value: 0.5, stdDev: 0.05 }, 0);
  assert.equal(hx.value, psy.comfort.humidex_from_rh(30, 0.5));
  assert.ok(hx.stdDev > 0);
});

test("the process functions with an uncertainty", () => {
  const m = (value, stdDev) => ({ value, stdDev });
  const mix = psy.uncertain.mix_streams_u(m(1, 0.01), m(5, 0.2), m(0.004, 0.0002), m(2, 0.01), m(25, 0.2), m(0.01, 0.0002), 101325);
  const plain = psy.process.si.mix_streams(1, 5, 0.004, 2, 25, 0.01, 101325);
  assert.equal(mix.t_dry_bulb.value, plain[1]);
  assert.ok(mix.hum_ratio.stdDev > 0 && mix.enthalpy.stdDev > 0);
  assert.ok(close(mix.dry_air_flow.stdDev, Math.hypot(0.01, 0.01), 1e-6));
  assert.equal(mix.fog.stdDev, 0);
  const coil = psy.uncertain.coil_loads_u(m(1, 0.01), m(30, 0.2), m(0.014, 0.0002), m(12, 0.2), m(0.0085, 0.0002), m(12, 0.5));
  assert.ok(coil.total.stdDev > 0 && coil.condensate_flow.stdDev > 0);
  const exact = psy.uncertain.mix_streams_u(1, 5, 0.004, 2, 25, 0.01, 101325);
  assert.equal(exact.t_dry_bulb.stdDev, 0);
});

test("an invalid input throws the usual PsychroError", () => {
  assert.throws(() => psy.uncertain.heat_index_f_u({ value: 90, stdDev: 1 }, { value: 0.85, stdDev: 0.03 }, -1), { name: "PsychroError" });
  assert.throws(() => psy.uncertain.heat_index_f_u({ value: 70, stdDev: 1 }, { value: 0.5, stdDev: 0.03 }, 0), { name: "PsychroError" });
  assert.throws(() => psy.uncertain.humidex_u({ value: 20, stdDev: 1 }, { value: 25, stdDev: 1 }, 0), { name: "PsychroError" });
  assert.throws(() => psy.uncertain.coil_loads_u(0, 30, 0.014, 12, 0.0085, 12), { name: "PsychroError" });
  assert.throws(() => psy.uncertain.humidex_u(1, 2), TypeError);
});
