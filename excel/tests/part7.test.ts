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
const siCases: readonly Case[] = [
  ["moist_air_volume", [25.5, 0.01, 101325], [10.5, 0.005, 90000]],
  ["rel_hum_from_hum_ratio", [25.5, 0.01, 101325], [10.5, 0.005, 90000]],
  ["rel_hum_from_t_dew_point", [25.5, 12.5], [10.5, 5.5]],
  ["rel_hum_from_t_wet_bulb", [25.5, 18.5, 101325], [10.5, 8.5, 90000]],
  ["rel_hum_from_vap_pres", [25.5, 1500.5], [10.5, 800.5]],
  ["sat_air_enthalpy", [25.5, 101325], [10.5, 90000]],
  ["sat_hum_ratio", [25.5, 101325], [10.5, 90000]],
  ["sat_vap_pres", [25.5], [10.5]],
  ["sea_level_pressure", [95000, 500.5, 15.5], [90000, 1000.5, 10.5]],
  ["specific_hum_from_hum_ratio", [0.01], [0.002]],
  ["standard_atm_pressure", [500.5], [1000.5]],
  ["standard_atm_temperature", [500.5], [1000.5]],
  ["station_pressure", [101325, 500.5, 15.5], [101000, 1000.5, 10.5]],
  ["t_celsius_from_t_kelvin", [298.65], [283.15]],
  ["t_dew_point_from_hum_ratio", [25.5, 0.01, 101325], [10.5, 0.005, 90000]],
  ["t_dew_point_from_rel_hum", [25.5, 0.5], [10.5, 0.8]],
  ["t_dew_point_from_t_wet_bulb", [25.5, 18.5, 101325], [10.5, 8.5, 90000]],
  ["t_dew_point_from_vap_pres", [25.5, 1500.5], [10.5, 800.5]],
  ["t_dry_bulb_from_enthalpy_and_hum_ratio", [50500, 0.01], [30500, 0.005]],
  ["t_dry_bulb_from_moist_air_volume_and_hum_ratio", [0.86, 0.01, 101325], [0.8, 0.005, 101325]],
  ["t_kelvin_from_t_celsius", [25.5], [10.5]],
  ["t_wet_bulb_from_hum_ratio", [25.5, 0.01, 101325], [10.5, 0.005, 90000]],
  ["t_wet_bulb_from_rel_hum", [25.5, 0.5, 101325], [10.5, 0.8, 90000]],
  ["t_wet_bulb_from_t_dew_point", [25.5, 12.5, 101325], [10.5, 5.5, 90000]],
  ["vap_pres_from_hum_ratio", [0.01, 101325], [0.005, 90000]],
  ["vap_pres_from_rel_hum", [25.5, 0.5], [10.5, 0.8]],
  ["vap_pres_from_t_dew_point", [12.5], [5.5]],
  ["vapor_pressure_deficit", [25.5, 0.01, 101325], [10.5, 0.005, 90000]],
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
for (const [name, ...inputs] of siCases) {
  const id = `si32_${name}`;
  await test(`Given two si32 inputs, when ${id} runs, then wrapper bits match`, (): void => {
    const fn = bound[id];
    assert.ok(fn, id);
    for (const args of inputs) {
      const out = Object.values(wrapper.call32(name, "si", named(name, args)));
      assert.equal(out.length, 1);
      assert.equal(bits(Number(fn(...args))), bits(Number(out[0])));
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
