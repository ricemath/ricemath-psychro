import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, type FunctionName } from "../../wasm/js/psychro.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
const wasm = process.env.RICEMATH_PSYCHRO_WASM;
assert.ok(wasm, "RICEMATH_PSYCHRO_WASM must name the wasm module");
const wrapper = await load(readFileSync(wasm));
/** Name of a plain f64 function: no `_f32` or `_ratio` form. */
type PlainName = Exclude<keyof typeof wrapper.f64.si & keyof typeof wrapper.f64.ip, `${string}_f32` | `${string}_ratio`>;
setEngine(wrapper);
const cases: readonly ["ip" | "si", FunctionName, number[], number[]][] = [
  ["ip", "t_dry_bulb_from_enthalpy_and_hum_ratio", [30, 0.01], [0, 0]],
  ["ip", "t_dry_bulb_from_moist_air_volume_and_hum_ratio", [14, 0.01, 14.696], [12, 0, 13]],
  ["ip", "t_fahrenheit_from_t_rankine", [536.67], [0]],
  ["ip", "t_rankine_from_t_fahrenheit", [77], [-459.67]],
  ["ip", "t_wet_bulb_from_hum_ratio", [77, 0.01, 14.696], [32, 0, 13]],
  ["ip", "t_wet_bulb_from_rel_hum", [77, 0.5, 14.696], [32, 1, 13]],
  ["ip", "t_wet_bulb_from_t_dew_point", [77, 55, 14.696], [32, 32, 13]],
  ["ip", "vap_pres_from_hum_ratio", [0.01, 14.696], [0, 13]],
  ["ip", "vap_pres_from_rel_hum", [77, 0.5], [32, 0]],
  ["ip", "vap_pres_from_t_dew_point", [55], [-148]],
  ["ip", "vapor_pressure_deficit", [77, 0.01, 14.696], [32, 0, 13]],
  ["si", "calc_from_rel_hum", [25, 0.5, 101325], [-10, 1, 90000]],
  ["si", "calc_from_t_dew_point", [25, 15, 101325], [-10, -10, 90000]],
  ["si", "calc_from_t_wet_bulb", [25, 18, 101325], [-10, -10, 90000]],
  ["si", "degree_of_saturation", [25, 0.01, 101325], [-10, 0, 90000]],
  ["si", "dry_air_density", [25, 101325], [-10, 90000]],
  ["si", "dry_air_enthalpy", [25], [-0]],
  ["si", "dry_air_volume", [25, 101325], [-10, 90000]],
  ["si", "hum_ratio_from_enthalpy_and_t_dry_bulb", [50000, 25], [-10000, -10]],
  ["si", "hum_ratio_from_rel_hum", [25, 0.5, 101325], [-10, 0, 90000]],
  ["si", "hum_ratio_from_specific_hum", [0.01], [0]],
  ["si", "hum_ratio_from_t_dew_point", [15, 101325], [-10, 90000]],
  ["si", "hum_ratio_from_t_wet_bulb", [25, 18, 101325], [-10, -10, 90000]],
  ["si", "hum_ratio_from_vap_pres", [1500, 101325], [0, 90000]],
  ["si", "moist_air_density", [25, 0.01, 101325], [-10, 0, 90000]],
  ["si", "moist_air_enthalpy", [25, 0.01], [-10, 0]],
  ["si", "moist_air_volume", [25, 0.01, 101325], [-10, 0, 90000]],
  ["si", "rel_hum_from_hum_ratio", [25, 0.01, 101325], [-10, 0, 90000]],
];
function bits(value: number): bigint {
  const bytes = new DataView(new ArrayBuffer(8));
  bytes.setFloat64(0, value);
  return bytes.getBigUint64(0);
}
const bound: Record<string, (...args: number[]) => number | number[][]> = functions;
for (const [unit, name, ...inputs] of cases) {
  const id = unit === "si" ? `si_${name}` : name;
  await test(`Given two ${unit} inputs, when ${id} runs, then wrapper bits match`, (): void => {
    const fn = bound[id];
    assert.ok(fn, id);
    for (const args of inputs) {
      const expected = wrapper.f64[unit][
        name as PlainName
      ](...args);
      const actual = fn(...args);
      if (typeof expected === "number") {
        assert.equal(typeof actual, "number");
        assert.equal(bits(actual as number), bits(expected));
      } else {
        assert.ok(Array.isArray(actual));
        assert.equal(actual.length, 1, "bundles spill into one row");
        assert.deepEqual(actual[0]?.map(bits), expected.map(bits));
      }
    }
  });
}
await test("Given negative IP humidity, when vapour pressure runs, then NUM names hum_ratio", (): void => {
  assert.throws(() => functions.vap_pres_from_hum_ratio(-1, 14.696), {
    code: "#NUM!",
    message: /hum_ratio/,
  });
});
await test("Given zero SI pressure, when humidity ratio runs, then NUM names pressure", (): void => {
  assert.throws(() => functions.si_hum_ratio_from_vap_pres(1500, 0), {
    code: "#NUM!",
    message: /pressure/,
  });
});
