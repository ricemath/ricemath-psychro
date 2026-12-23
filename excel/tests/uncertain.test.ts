import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, type FunctionName, type Variant } from "../../wasm/js/psychro.js";
import { setEngine } from "../src/engine.ts";
import * as measured from "../src/uncertain.ts";
import * as plain from "../src/functions.ts";
import type { UncertainRows } from "../src/uncertain-engine.ts";

const wasm = process.env.RICEMATH_PSYCHRO_WASM;
assert.ok(wasm);
const psy = await load(readFileSync(wasm));
setEngine(psy);
const uncertain = measured as Partial<
  Record<string, (...args: (number | null)[]) => UncertainRows>
>;
const existing = plain as Partial<Record<string, (...args: number[]) => number | number[][]>>;

void test("Given the reference table, when every _U variant runs, then values and spreads agree", () => {
  const table = readFileSync(
    new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
    "utf8",
  );
  let rows = 0;
  for (const line of table.split("\n").filter((l) => l && !l.startsWith("#"))) {
    const [unit, fn, output, input, gradient] = line.split("\t") as [
      Variant,
      FunctionName,
      string,
      string,
      string,
    ];
    const values = input.split(",").map(Number);
    const sd = values.map((x) => (x === 0 ? 1e-4 : Math.abs(x) * 1e-4));
    const g = gradient.split(",").map(Number);
    const expected = Math.hypot(...g.map((v, i) => v * (sd[i] ?? 0)));
    for (const f32 of [false, true]) {
      const key = `${f32 ? `${unit}32_` : unit === "si" ? "si_" : ""}${fn}`;
      const call = uncertain[`${key}_u`];
      const nominal = existing[key];
      assert.ok(call && nominal, key);
      const result = call(...values, ...sd);
      const index = psy.functions[fn].outputs.indexOf(output);
      const row = result[index];
      assert.ok(row, key);
      assert.equal(typeof row[0], "number", `${key}: ${output}`);
      const value = nominal(...values);
      const wanted = typeof value === "number" ? value : value[0]?.[index];
      assert.ok(Object.is(row[0], wanted), `${key}: nominal bits`);
      assert.ok(typeof row[1] === "number");
      assert.ok(
        Math.abs(row[1] - expected) <= (f32 ? 1e-4 : 1e-9) * Math.max(expected, 1e-300),
        `${key}: ${String(row[1])} != ${String(expected)}`,
      );
      rows++;
    }
  }
  assert.ok(rows > 600);
});

void test("Given empty spread cells, when _U runs, then they are exact", () => {
  assert.deepEqual(measured.si_t_kelvin_from_t_celsius_u(20, null), [[293.15, 0, ""]]);
  assert.deepEqual(measured.si_t_kelvin_from_t_celsius_u(20), [[293.15, 0, ""]]);
});

void test("Given invalid spreads or nominal inputs, when called, then NUM names the cause", () => {
  for (const sd of [-1, NaN, Infinity])
    assert.throws(() => measured.si_sat_vap_pres_u(20, sd), {
      code: "#NUM!",
      message: /std_dev.*t_dry_bulb/,
    });
  assert.throws(() => measured.si_sat_vap_pres_u(201, 0), { code: "#NUM!", message: /t_dry_bulb/ });
});

void test("Given an input near a limit, when called, then rows carry a named warning", () => {
  const rows = measured.si_calc_from_rel_hum_u(25, 0.99, 101325, 0, 0.01, 0);
  assert.ok(rows.every((r) => typeof r[0] === "number" && String(r[2]).includes("rel_hum")));
});

void test("Given a seam jump, when a bundle runs, then only unavailable outputs are NA", () => {
  const rows = measured.si_calc_from_t_wet_bulb_u(5, 0, 101325, 0, 0.1, 0);
  assert.ok(
    rows.some((r) => r[0] instanceof Error && r[1] instanceof Error && String(r[2]).length > 0),
  );
  assert.ok(rows.some((r) => typeof r[0] === "number"));
});

void test("Given a corner, when _U runs, then a full result has a seam warning", () => {
  const rows = measured.si_sat_vap_pres_u(0.01, 0.01);
  assert.ok(typeof rows[0]?.[0] === "number" && Number(rows[0][1]) > 0);
  assert.match(String(rows[0]?.[2]), /near_limit/);
});

void test("Given a scalar jump, when _U runs, then NUM explains the refusal", () => {
  assert.throws(() => measured.si_hum_ratio_from_t_wet_bulb_u(2, 0.05, 101325, 0.1, 0.1, 0), {
    code: "#NUM!",
    message: /unavailable/,
  });
});
