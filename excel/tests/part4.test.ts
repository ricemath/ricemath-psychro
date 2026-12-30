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
type PlainName = Exclude<keyof typeof wrapper.f64.si, `${string}_f32` | `${string}_ratio`>;
setEngine(wrapper);
const cases: readonly [FunctionName, number[], number[]][] = [
  ["rel_hum_from_t_dew_point", [25, 15], [-10, -15]],
  ["rel_hum_from_t_wet_bulb", [25, 18, 101325], [-10, -12, 90000]],
  ["rel_hum_from_vap_pres", [25, 1500], [-10, 100]],
  ["sat_air_enthalpy", [25, 101325], [-10, 90000]],
  ["sat_hum_ratio", [25, 101325], [-10, 90000]],
  ["sat_vap_pres", [25], [-10]],
  ["sea_level_pressure", [95000, 500, 15], [80000, 2000, -5]],
  ["specific_hum_from_hum_ratio", [0.01], [0]],
  ["standard_atm_pressure", [0], [1500]],
  ["standard_atm_temperature", [0], [1500]],
  ["station_pressure", [101325, 500, 15], [101325, 2000, -5]],
  ["t_celsius_from_t_kelvin", [298.15], [263.15]],
  ["t_dew_point_from_hum_ratio", [25, 0.01, 101325], [-10, 0.001, 90000]],
  ["t_dew_point_from_rel_hum", [25, 0.5], [-10, 0.8]],
  ["t_dew_point_from_t_wet_bulb", [25, 18, 101325], [-10, -12, 90000]],
  ["t_dew_point_from_vap_pres", [25, 1500], [-10, 100]],
  ["t_dry_bulb_from_enthalpy_and_hum_ratio", [50000, 0.01], [10000, 0.001]],
  ["t_dry_bulb_from_moist_air_volume_and_hum_ratio", [0.86, 0.01, 101325], [0.75, 0.001, 90000]],
  ["t_kelvin_from_t_celsius", [25], [-10]],
  ["t_wet_bulb_from_hum_ratio", [25, 0.01, 101325], [-10, 0.001, 90000]],
  ["t_wet_bulb_from_rel_hum", [25, 0.5, 101325], [-10, 0.8, 90000]],
  ["t_wet_bulb_from_t_dew_point", [25, 15, 101325], [-10, -15, 90000]],
  ["vap_pres_from_hum_ratio", [0.01, 101325], [0.001, 90000]],
  ["vap_pres_from_rel_hum", [25, 0.5], [-10, 0.8]],
  ["vap_pres_from_t_dew_point", [15], [-15]],
  ["vapor_pressure_deficit", [25, 0.01, 101325], [-10, 0.001, 90000]],
];
function bits(value: number): bigint {
  const bytes = new DataView(new ArrayBuffer(8));
  bytes.setFloat64(0, value);
  return bytes.getBigUint64(0);
}
const bound: Record<string, (...args: number[]) => number | number[][]> = functions;
for (const [name, ...inputs] of cases) {
  const id = `si_${name}`;
  await test(`Given two SI inputs, when ${id} runs, then wrapper bits match`, (): void => {
    const fn = bound[id];
    assert.ok(fn, id);
    for (const args of inputs) {
      const expected = wrapper.f64.si[name as PlainName](...args);
      assert.equal(typeof expected, "number");
      const actual = fn(...args);
      assert.equal(typeof actual, "number");
      assert.equal(bits(actual as number), bits(expected as number));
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
for (const name of ["calc_from_rel_hum", "calc_from_t_dew_point"] as const) {
  const inputs = [
    [77.123456789, name === "calc_from_rel_hum" ? 0.5123456789 : 55.123456789, 14.696],
    [14, name === "calc_from_rel_hum" ? 1 : 14, 13],
  ] as const;
  const id = `ip32_${name}` as const;
  await test(`Given two IP32 inputs, when ${id} runs, then wrapper bits and row shape match`, (): void => {
    for (const [t_dry_bulb, second, pressure] of inputs) {
      const parameters: Record<string, number> =
        name === "calc_from_rel_hum"
          ? { t_dry_bulb, rel_hum: second, pressure }
          : { t_dry_bulb, t_dew_point: second, pressure };
      const expected = wrapper.call32(name, "ip", parameters);
      const actual = functions[id](t_dry_bulb, second, pressure);
      assert.equal(actual.length, 1, "bundles spill into one row");
      const fields = wrapper.functions[name].outputs;
      assert.equal(actual[0]?.length, fields.length);
      assert.deepEqual(
        actual[0].map(bits),
        fields.map((field) => {
          const value = expected[field];
          assert.ok(typeof value === "number");
          return bits(value);
        }),
      );
      const fullPrecision = wrapper.call(name, "ip", parameters);
      if (t_dry_bulb === inputs[0][0]) {
        assert.ok(
          fields.some((field) => {
            const rounded = expected[field];
            const full = fullPrecision[field];
            assert.ok(typeof rounded === "number" && typeof full === "number");
            return bits(rounded) !== bits(full);
          }),
          "fractional inputs distinguish the f32 path from the f64 path",
        );
      }
    }
  });
  await test(`Given nonfinite input, when ${id} runs, then Excel returns NUM`, (): void => {
    assert.throws(() => functions[id](Infinity, 0.5, 14.696), {
      code: "#NUM!",
      message: /t_dry_bulb/,
    });
  });
}
await test("Given invalid IP32 inputs, when bundles run, then NUM names the input", (): void => {
  assert.throws(() => functions.ip32_calc_from_rel_hum(77, -1, 14.696), {
    code: "#NUM!",
    message: /rel_hum/,
  });
  assert.throws(() => functions.ip32_calc_from_t_dew_point(77, 90, 14.696), {
    code: "#NUM!",
    message: /t_dew_point/,
  });
});
await test("Given zero SI pressure, when saturated humidity runs, then NUM names pressure", (): void => {
  assert.throws(() => functions.si_sat_hum_ratio(25, 0), { code: "#NUM!", message: /pressure/ });
});
