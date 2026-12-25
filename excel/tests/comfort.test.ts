import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/psychro.js";
import { setEngine } from "../src/engine.ts";
import * as comfort from "../src/comfort.ts";
import * as proc from "../src/process.ts";
const root = fileURLToPath(new URL("../../", import.meta.url));
const wasm = globalThis.process.env.RICEMATH_PSYCHRO_WASM;
assert.ok(wasm, "RICEMATH_PSYCHRO_WASM must name the wasm module");
setEngine(await load(readFileSync(wasm)));
type Fn = (...args: number[]) => number | number[][];
// Inputs of each process in the order of the C signature.
const order: Record<string, string[]> = {
  mix_streams: ["m1", "t1", "w1", "m2", "t2", "w2", "pressure"],
  mix_fraction_for_temperature: ["t1", "w1", "t2", "w2", "t_target", "pressure"],
  mix_fraction_for_humidity: ["w1", "w2", "w_target"],
  sensible_heat: ["m", "t_in", "t_out", "w", "pressure"],
  coil_loads: ["m", "t_in", "w_in", "t_out", "w_out", "t_condensate"],
  humidify_steam: ["m", "t_in", "w_in", "steam_flow", "steam_enthalpy", "pressure"],
  humidify_adiabatic: ["t_in", "w_in", "effectiveness", "pressure"],
  coil_bypass: ["t_in", "w_in", "t_apparatus_dew_point", "bypass_factor", "pressure"],
  bypass_factor_of: ["h_in", "h_out", "h_adp"],
  dry_air_mass_flow: ["volume_flow", "t", "w", "pressure"],
};
// Outputs of each process that gives a row, in the order of the row.
const outputs: Record<string, string[]> = {
  mix_streams: ["dry_air_flow", "t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum", "fog"],
  coil_loads: ["condensate_flow", "total", "sensible", "latent", "sensible_heat_ratio"],
  humidify_steam: ["t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum"],
  humidify_adiabatic: ["t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum"],
  coil_bypass: ["t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum"],
};
const read = (path: string): string => readFileSync(`${root}${path}`, "utf8");
const close = (got: number, want: number, rel: number): boolean =>
  Math.abs(got - want) <= rel * Math.max(Math.abs(want), 1e-3);
// Excel function id of a C name: IP is the plain name, SI has the prefix si_.
const excelId = (name: string): string =>
  name.endsWith("_si") ? `si_${name.slice(0, -3)}` : name.replace(/_ip$/, "");
// A C function that has no Excel function, with the reason. The 32-bit forms of the comfort indices:
// a worksheet number is a 64-bit double, so the f64 function is the one to call.
const except = (name: string): boolean => name.endsWith("_f32");
export function missing(header: string, ids: ReadonlySet<string>): string[] {
  return [...header.matchAll(/^int32_t rm_psychro_([a-z0-9_]+)\(/gm)]
    .map((m) => m[1] ?? "")
    .filter((name) => !except(name) && !ids.has(excelId(name)));
}
const ids = new Set([...Object.keys(comfort), ...Object.keys(proc)]);
const header = read("capi/generated/ricemath_psychro_comfort.h");
await test("Given the C header, when excel/ is read, then each function has an Excel function", (): void => {
  assert.deepEqual(missing(header, ids), []);
});
await test("Given a copy of excel/ without one function, when the check runs, then it names the function", (): void => {
  const copy = new Set(ids);
  copy.delete("si_coil_bypass");
  copy.delete("humidex_band");
  assert.deepEqual(missing(header, copy).sort(), ["coil_bypass_si", "humidex_band"]);
});
await test("Given comfort.tsv rows, when each Excel function runs, then it agrees to 1e-9", (): void => {
  const bound: Record<string, Fn> = comfort;
  const seen = new Set<string>();
  for (const line of read("tests/fixtures/comfort/comfort.tsv").split("\n")) {
    if (!line || line.startsWith("#")) continue;
    const p = line.split("\t");
    const fn = bound[p[0] ?? ""];
    if (!fn || p.length !== 4) continue;
    const [a = 0, b = 0, want = 0] = p.slice(1).map(Number);
    assert.ok(close(fn(a, b) as number, want, 1e-9), line);
    seen.add(p[0] ?? "");
    // A fixture point is inside the range of the base function, so its "or air" form gives the same value.
    const orAir = bound[`${p[0] ?? ""}_or_air`];
    if (orAir) assert.ok(close(orAir(a, b) as number, want, 1e-9), `or_air ${line}`);
  }
  for (const name of ["heat_index_f", "heat_index_c", "wind_chill_f", "wind_chill_c", "humidex"])
    assert.ok(seen.has(name), `no fixture row replayed for ${name}`);
  assert.ok(Number.isFinite(comfort.humidex_from_rh(30, 0.6)));
  assert.equal(comfort.humidex_band(46), 4);
  assert.equal(comfort.heat_index_in_fitted_range(90, 0.85), 1);
});
await test("Given process.jsonl rows, when each SI Excel function runs, then it agrees to 1e-9", (): void => {
  const bound: Record<string, Fn> = proc;
  const seen = new Set<string>();
  for (const line of read("tests/fixtures/process/si_process.jsonl").split("\n")) {
    if (!line) continue;
    const d = JSON.parse(line) as {
      function?: string;
      inputs?: Record<string, number>;
      expected?: Record<string, number | boolean>;
    };
    if (!d.function || !d.inputs || !d.expected) continue;
    const id = `si_${d.function}`;
    const fn = bound[id];
    const names = order[d.function];
    assert.ok(fn && names, id);
    const got = fn(...names.map((n) => d.inputs?.[n] ?? Number.NaN));
    const flat = typeof got === "number" ? [got] : got.flat();
    const want = (outputs[d.function] ?? Object.keys(d.expected)).map((n) =>
      Number(d.expected?.[n]),
    );
    assert.equal(flat.length, want.length, id);
    for (const [k, v] of flat.entries())
      assert.ok(close(v, want[k] ?? 0, 1e-9), `${id} ${String(k)}: ${String(v)}`);
    seen.add(id);
  }
  assert.equal(seen.size, 10);
});
await test("Given IP inputs, when an IP Excel function runs, then it gives a finite result", (): void => {
  const row = proc.mix_streams(1, 60, 0.005, 2, 80, 0.01, 14.696);
  assert.equal(row.length, 1);
  assert.equal(row[0]?.length, 6);
  assert.ok(row[0]?.every((v) => Number.isFinite(v)));
  assert.ok(Number.isFinite(proc.sensible_heat(1, 60, 80, 0.005, 14.696)));
  assert.ok(Number.isFinite(proc.bypass_factor_of(30, 25, 20)));
});
await test("Given an invalid input, when a new function runs, then the caller gets #NUM!", (): void => {
  assert.throws(() => comfort.heat_index_f(70, 0.5), { code: "#NUM!" });
  assert.throws(() => comfort.humidex(Number.NaN, 10), { code: "#NUM!" });
  assert.throws(() => proc.si_sensible_heat(1, 10, 20, Number.NaN, 101325), { code: "#NUM!" });
  assert.throws(() => proc.mix_fraction_for_humidity(0.01, 0.01, 0.02), { code: "#NUM!" });
});
