/* Test of `air_state` in wasm/js/psychro.js. Run wasm/build-npm.sh first, then:
 * node --test wasm/tests/air_state.mjs
 */
import assert from "node:assert/strict";
import path from "node:path";
import { before, test } from "node:test";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const { load, PsychroError } = await import(path.join(root, "wasm", "js", "psychro.js"));
let psy;
before(async () => {
  psy = await load();
});

const close = (got, want, rel) => Math.abs(got - want) <= rel * Math.abs(want);

test("the worked examples agree within the stated tolerance", () => {
  const a = psy.air_state({ t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 });
  assert.ok(close(a.hum_ratio, 0.00988104369, 1e-9));
  assert.ok(close(a.t_dew_point, 13.86397327, 1e-9));
  assert.ok(close(a.vapor_pressure_deficit, 1584.608235, 1e-8));
  const b = psy.air_state({ t_dry_bulb: 30, t_wet_bulb: 20, pressure: 95000 });
  assert.ok(close(b.rel_hum, 0.4066153704, 1e-9));
  assert.ok(close(b.density, 1.084242446, 1e-9));
});

test("the fields have the bits of the plain functions", () => {
  const a = psy.air_state({ t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 });
  const plain = psy.call("hum_ratio_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 });
  assert.equal(Object.is(a.hum_ratio, plain.hum_ratio), true);
  assert.equal(Object.keys(a).length, 13);
});

test("an invalid input gives the error of the package with the argument name", () => {
  assert.throws(
    () => psy.air_state({ t_dry_bulb: 25, rel_hum: 50, pressure: 101325 }),
    (e) => e instanceof PsychroError && e.input === "rel_hum",
  );
  assert.throws(
    () => psy.air_state({ t_dry_bulb: NaN, rel_hum: 0.5, pressure: 101325 }),
    (e) => e instanceof PsychroError && e.input === "t_dry_bulb",
  );
  assert.throws(() => psy.air_state({ t_dry_bulb: 25, pressure: 101325 }), TypeError);
  assert.throws(() => psy.air_state({ t_dry_bulb: 25, rel_hum: 0.5, t_wet_bulb: 20, pressure: 101325 }), TypeError);
});
