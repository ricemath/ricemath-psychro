import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/psychro.js";
import type { FunctionName } from "../../wasm/js/psychro.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
const wasm = process.env.RICEMATH_PSYCHRO_WASM;
assert.ok(wasm, "RICEMATH_PSYCHRO_WASM must name the wasm module");
const wrapper = await load(readFileSync(wasm));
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
const bound: Record<string, (...args: number[]) => number | number[][]> = functions;
for (const [unit, name, ...inputs] of cases) {
  const id = unit === "si" ? `si_${name}` : name;
  await test(`Given two ${unit} inputs, when ${id} runs, then wrapper bits match`, (): void => {
    const fn = bound[id];
    assert.ok(fn, id);
    for (const args of inputs) {
      const member =
        wrapper.f64[unit][name as keyof typeof wrapper.f64.si & keyof typeof wrapper.f64.ip];
      const expected = member(...args);
      assert.deepEqual(fn(...args), typeof expected === "number" ? expected : [expected]);
    }
  });
}
await test("Given invalid inputs in each module, when called, then Excel NUM names the input", (): void => {
  for (const [id, args, input] of [
    ["t_wet_bulb_from_rel_hum", [77, 2, 14.696], "rel_hum"],
    ["si_hum_ratio_from_vap_pres", [1500, 0], "pressure"],
    ["si_calc_from_t_dew_point", [25, 30, 101325], "t_dew_point"],
    ["t_rankine_from_t_fahrenheit", [Infinity], "t_fahrenheit"],
  ] as const) {
    const fn = bound[id];
    assert.ok(fn, id);
    assert.throws(() => fn(...args), { code: "#NUM!", message: new RegExp(input) });
  }
});
