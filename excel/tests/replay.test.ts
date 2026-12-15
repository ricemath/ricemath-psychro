import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/psychro.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fields, numberFromBits, results } from "./lib/fixtures.ts";
const path = process.env.RICEMATH_PSYCHRO_RESULTS;
assert.ok(path, "RICEMATH_PSYCHRO_RESULTS must name the native results file");
const wasm = process.env.RICEMATH_PSYCHRO_WASM;
assert.ok(wasm, "RICEMATH_PSYCHRO_WASM must name the wasm module");
setEngine(await load(readFileSync(wasm)));
await test("Given native fixture results, when bound functions run, then bits and Excel errors match", (): void => {
  const bound: Record<string, (...args: number[]) => number | number[][]> = functions;
  const seen = new Set<string>();
  let replayed = 0;
  let unbound = 0;
  for (const row of results(path)) {
    const [, name = "", variant, inputs = "", status, outputs = "", kind = "", input = "-"] = row;
    const id = variant === "si" ? `si_${name}` : name;
    assert.ok(variant === "ip" || variant === "si", "known unit system");
    const fn = bound[id];
    if (!fn) {
      unbound++;
      continue;
    }
    seen.add(id);
    const args = inputs.split(",").map(numberFromBits);
    if (status === "0") {
      const got = fn(...args);
      const expected = outputs.split(",").map(numberFromBits);
      assert.deepEqual(typeof got === "number" ? [got] : got.flat(), expected, name);
    } else {
      assert.ok(["1", "2", "3", "4"].includes(status ?? ""), "known C status");
      assert.equal(outputs, "-", "errors have no result bits");
      assert.throws(() => fn(...args), {
        code: "#NUM!",
        message: `${name} (${variant}): ${kind}${input === "-" ? "" : ` on input ${input}`}`,
      });
    }
    replayed++;
  }
  assert.equal(Object.keys(functions).length, 144, "116 existing and 28 new functions");
  const f64Names = Object.keys(functions).filter((name) => !/^(ip|si)32_/.test(name));
  assert.deepEqual([...seen].sort(), f64Names.sort());
  console.log("Excel replay rows:", { replayed, unbound });
});
await test("Given tab fixtures and bit sentinels, when decoded, then comments and absent values are safe", (): void => {
  assert.deepEqual(fields("# generator\na\tb\n"), [["a", "b"]]);
  assert.throws(() => numberFromBits("-"));
  assert.ok(Object.is(numberFromBits("8000000000000000"), -0));
});
