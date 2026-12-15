import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, type FunctionName } from "../../wasm/js/psychro.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
const wasm = process.env.RICEMATH_PSYCHRO_WASM;
assert.ok(wasm, "RICEMATH_PSYCHRO_WASM must name the wasm module");
const wrapper = await load(readFileSync(wasm));
setEngine(wrapper);
type Case = readonly [FunctionName, number[], number[]];
const ipCases: readonly Case[] = [
  ["t_dew_point_from_t_wet_bulb", [77.25, 65.5, 14.696], [50.5, 45.5, 12.5]],
  ["t_dew_point_from_vap_pres", [77.25, 0.31], [50.5, 0.1]],
  ["t_dry_bulb_from_enthalpy_and_hum_ratio", [30.5, 0.0101], [15.25, 0.002]],
  ["t_dry_bulb_from_moist_air_volume_and_hum_ratio", [13.7, 0.0101, 14.696], [13.1, 0.002, 14.696]],
  ["t_fahrenheit_from_t_rankine", [536.67], [500.5]],
  ["t_rankine_from_t_fahrenheit", [77.25], [50.5]],
  ["t_wet_bulb_from_hum_ratio", [77.25, 0.0101, 14.696], [50.5, 0.002, 12.5]],
  ["t_wet_bulb_from_rel_hum", [77.25, 0.51, 14.696], [50.5, 0.8, 12.5]],
  ["t_wet_bulb_from_t_dew_point", [77.25, 55.5, 14.696], [50.5, 35.5, 12.5]],
  ["vap_pres_from_hum_ratio", [0.0101, 14.696], [0.002, 12.5]],
  ["vap_pres_from_rel_hum", [77.25, 0.51], [50.5, 0.8]],
  ["vap_pres_from_t_dew_point", [55.5], [35.5]],
  ["vapor_pressure_deficit", [77.25, 0.0101, 14.696], [50.5, 0.002, 12.5]],
];
const siCases: readonly Case[] = [
  ["calc_from_rel_hum", [25.5, 0.5, 101325], [10.5, 0.8, 90000]],
  ["calc_from_t_dew_point", [25.5, 12.5, 101325], [10.5, 5.5, 90000]],
  ["calc_from_t_wet_bulb", [25.5, 18.5, 101325], [10.5, 8.5, 90000]],
  ["degree_of_saturation", [25.5, 0.01, 101325], [10.5, 0.005, 90000]],
  ["dry_air_density", [25.5, 101325], [10.5, 90000]],
  ["dry_air_enthalpy", [25.5], [10.5]],
  ["dry_air_volume", [25.5, 101325], [10.5, 90000]],
  ["hum_ratio_from_enthalpy_and_t_dry_bulb", [50500, 25.5], [30500, 10.5]],
  ["hum_ratio_from_rel_hum", [25.5, 0.5, 101325], [10.5, 0.8, 90000]],
  ["hum_ratio_from_specific_hum", [0.01], [0.002]],
  ["hum_ratio_from_t_dew_point", [12.5, 101325], [5.5, 90000]],
  ["hum_ratio_from_t_wet_bulb", [25.5, 18.5, 101325], [10.5, 8.5, 90000]],
  ["hum_ratio_from_vap_pres", [1500.5, 101325], [800.5, 90000]],
  ["moist_air_density", [25.5, 0.01, 101325], [10.5, 0.005, 90000]],
  ["moist_air_enthalpy", [25.5, 0.01], [10.5, 0.005]],
];
function bits(value: number): bigint {
  const bytes = new DataView(new ArrayBuffer(8));
  bytes.setFloat64(0, value);
  return bytes.getBigUint64(0);
}
function named(name: FunctionName, args: readonly number[]): Record<string, number> {
  return Object.fromEntries(wrapper.functions[name].inputs.map((key, i) => [key, args[i] ?? NaN]));
}
const bound: Record<string, (...args: number[]) => number | number[][]> = functions;
for (const [variant, cases] of [
  ["ip", ipCases],
  ["si", siCases],
] as const) {
  for (const [name, ...inputs] of cases) {
    const id = `${variant}32_${name}`;
    await test(`Given two ${variant}32 inputs, when ${id} runs, then wrapper bits match`, (): void => {
      const fn = bound[id];
      assert.ok(fn, id);
      for (const args of inputs) {
        const out = Object.values(wrapper.call32(name, variant, named(name, args)));
        const actual = fn(...args);
        if (name.startsWith("calc_from_")) {
          assert.deepEqual(
            (actual as number[][])[0]?.map(bits),
            out.map((v) => bits(Number(v))),
          );
        } else {
          assert.equal(out.length, 1);
          assert.equal(bits(Number(actual)), bits(Number(out[0])));
        }
      }
    });
    await test(`Given a nonfinite input, when ${id} runs, then Excel returns NUM`, (): void => {
      const fn = bound[id];
      assert.ok(fn, id);
      const args = [...inputs[0]];
      args[0] = NaN;
      assert.throws(() => fn(...args), { code: "#NUM!" });
    });
  }
}
