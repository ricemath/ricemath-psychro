import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/psychro.js";
import { setEngine } from "../src/engine.ts";
import * as cu from "../src/comfort_uncertain.ts";
const root = fileURLToPath(new URL("../../", import.meta.url));
const wasm = globalThis.process.env.RICEMATH_PSYCHRO_WASM;
assert.ok(wasm, "RICEMATH_PSYCHRO_WASM must name the wasm module");
setEngine(await load(readFileSync(wasm)));
type Fn = (...args: (number | null)[]) => number[][];
const fns = cu as unknown as Record<string, Fn>;
const table = readFileSync(`${root}tests/fixtures/comfort/comfort.tsv`, "utf8");
const close = (got: number, want: number, rel: number): boolean =>
  Math.abs(got - want) <= rel * Math.max(Math.abs(want), 1e-3);

void test("Given the reference table, when each comfort function runs, then the spread matches at 1e-8", () => {
  for (const name of ["heat_index_f_u", "wind_chill_f_u", "wind_chill_c_u", "humidex_u"]) {
    const rows = table.split("\n").filter((l) => l.startsWith(`${name}\t`));
    assert.ok(rows.length >= 20, name);
    for (const line of rows) {
      const r = line.split("\t").slice(1).map(Number) as [
        number,
        number,
        number,
        number,
        number,
        number,
      ];
      const got = fns[name]?.(r[0], r[1], r[2], r[3], r[4]);
      assert.ok(got?.[0] && close(got[0][1] ?? NaN, r[5], 1e-8), `${name} ${line}`);
    }
  }
});

void test("Given the other functions, when they run, then each gives rows of value and spread", () => {
  const hi = cu.heat_index_c_u(35, 0.6, 0.5, 0.03, null);
  assert.equal(hi.length, 1);
  assert.ok((hi[0]?.[1] ?? 0) > 0);
  const hx = cu.humidex_from_rh_u(30, 0.5, 0.5, 0.05, null);
  assert.ok((hx[0]?.[1] ?? 0) > 0);
  const mix = cu.mix_streams_u(
    1,
    5,
    0.004,
    2,
    25,
    0.01,
    101325,
    0.01,
    0.2,
    0.0002,
    0.01,
    0.2,
    0.0002,
  );
  assert.equal(mix.length, 6);
  assert.equal(mix[5]?.[1], 0);
  const exact = cu.mix_streams_u(1, 5, 0.004, 2, 25, 0.01, 101325);
  assert.equal(exact[1]?.[1], 0);
  const coil = cu.coil_loads_u(1, 30, 0.014, 12, 0.0085, 12, 0.01, 0.2, 0.0002, 0.2, 0.0002, 0.5);
  assert.equal(coil.length, 5);
  assert.ok((coil[1]?.[1] ?? 0) > 0);
});

void test("Given an invalid input, when a function runs, then the caller gets an Excel error", () => {
  assert.throws(
    () => cu.heat_index_f_u(90, 0.85, 1, 0.03, -1),
    (e: { code?: string }) => typeof e.code === "string" && e.code.startsWith("#"),
  );
  assert.throws(
    () => cu.humidex_u(20, 25, 1, 1, 0),
    (e: { code?: string }) => typeof e.code === "string" && e.code.startsWith("#"),
  );
  assert.throws(
    () => cu.coil_loads_u(0, 30, 0.014, 12, 0.0085, 12),
    (e: { code?: string }) => typeof e.code === "string" && e.code.startsWith("#"),
  );
});
