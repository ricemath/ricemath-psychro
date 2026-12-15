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
const cases: readonly [FunctionName, number[], number[]][] = [
  ["degree_of_saturation", [77.25, 0.0101, 14.696], [50.5, 0.002, 12.5]],
  ["dry_air_density", [77.25, 14.696], [50.5, 12.5]],
  ["dry_air_enthalpy", [77.25], [50.5]],
  ["dry_air_volume", [77.25, 14.696], [50.5, 12.5]],
  ["hum_ratio_from_enthalpy_and_t_dry_bulb", [30.5, 77.25], [15.25, 50.5]],
  ["hum_ratio_from_rel_hum", [77.25, 0.51, 14.696], [50.5, 0.8, 12.5]],
  ["hum_ratio_from_specific_hum", [0.0101], [0.002]],
  ["hum_ratio_from_t_dew_point", [55.5, 14.696], [35.5, 12.5]],
  ["hum_ratio_from_t_wet_bulb", [77.25, 65.5, 14.696], [50.5, 45.5, 12.5]],
  ["hum_ratio_from_vap_pres", [0.31, 14.696], [0.1, 12.5]],
  ["moist_air_density", [77.25, 0.0101, 14.696], [50.5, 0.002, 12.5]],
  ["moist_air_enthalpy", [77.25, 0.0101], [50.5, 0.002]],
  ["moist_air_volume", [77.25, 0.0101, 14.696], [50.5, 0.002, 12.5]],
  ["rel_hum_from_hum_ratio", [77.25, 0.0101, 14.696], [50.5, 0.002, 12.5]],
  ["rel_hum_from_t_dew_point", [77.25, 55.5], [50.5, 35.5]],
  ["rel_hum_from_t_wet_bulb", [77.25, 65.5, 14.696], [50.5, 45.5, 12.5]],
  ["rel_hum_from_vap_pres", [77.25, 0.31], [50.5, 0.1]],
  ["sat_air_enthalpy", [77.25, 14.696], [50.5, 12.5]],
  ["sat_hum_ratio", [77.25, 14.696], [50.5, 12.5]],
  ["sat_vap_pres", [77.25], [50.5]],
  ["sea_level_pressure", [14.1, 1000.5, 59.5], [12.2, 5000.5, 41.5]],
  ["specific_hum_from_hum_ratio", [0.0101], [0.002]],
  ["standard_atm_pressure", [1000.5], [5000.5]],
  ["standard_atm_temperature", [1000.5], [5000.5]],
  ["station_pressure", [14.7, 1000.5, 59.5], [14.4, 5000.5, 41.5]],
  ["t_dew_point_from_hum_ratio", [77.25, 0.0101, 14.696], [50.5, 0.002, 12.5]],
  ["t_dew_point_from_rel_hum", [77.25, 0.51], [50.5, 0.8]],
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
for (const [name, ...inputs] of cases) {
  const id = `ip32_${name}`;
  await test(`Given two IP32 inputs, when ${id} runs, then wrapper bits match`, (): void => {
    const fn = bound[id];
    assert.ok(fn, id);
    for (const args of inputs) {
      const out = Object.values(wrapper.call32(name, "ip", named(name, args)));
      assert.equal(out.length, 1);
      const actual = fn(...args);
      assert.equal(typeof actual, "number");
      assert.equal(bits(actual as number), bits(out[0] as number));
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
await test("Given two IP32 inputs, when ip32_calc_from_t_wet_bulb runs, then row bits match", (): void => {
  for (const [t_dry_bulb, t_wet_bulb, pressure] of [
    [77.25, 65.5, 14.696],
    [50.5, 45.5, 12.5],
  ] as const) {
    const expected = wrapper.call32("calc_from_t_wet_bulb", "ip", {
      t_dry_bulb,
      t_wet_bulb,
      pressure,
    });
    const fields = wrapper.functions.calc_from_t_wet_bulb.outputs;
    const actual = functions.ip32_calc_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
    assert.equal(actual.length, 1, "bundles spill into one row");
    assert.deepEqual(
      actual[0]?.map(bits),
      fields.map((field) => bits(expected[field] as number)),
    );
  }
});
await test("Given a nonfinite input, when ip32_calc_from_t_wet_bulb runs, then Excel returns NUM", (): void => {
  assert.throws(() => functions.ip32_calc_from_t_wet_bulb(NaN, 65, 14.696), { code: "#NUM!" });
});
