import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, PsychroError } from "../../wasm/js/psychro.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
await test("Given no engine, when engine is read, then it throws", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine/i);
});
const wasm = process.env.RICEMATH_PSYCHRO_WASM;
assert.ok(wasm, "RICEMATH_PSYCHRO_WASM must name the wasm module");
const wrapper = await load(readFileSync(wasm));
setEngine(wrapper);
await test("Given IP inputs, when each custom function runs, then wrapper bits match", (): void => {
  for (const [name, second] of [
    ["calc_from_rel_hum", 0.5],
    ["calc_from_t_dew_point", 55],
    ["calc_from_t_wet_bulb", 65],
    ["degree_of_saturation", 0.01],
  ] as const) {
    const expected = wrapper.f64.ip[name](77, second, 14.696);
    assert.deepEqual(
      functions[name](77, second, 14.696),
      typeof expected === "number" ? expected : [expected],
    );
  }
});
await test("Given invalid inputs, when called, then NUM names the input", (): void => {
  for (const rel_hum of [-1, 2, NaN, Infinity]) {
    assert.throws(
      (): void => {
        functions.calc_from_rel_hum(77, rel_hum, 14.696);
      },
      { code: "#NUM!", message: /rel_hum/ },
    );
  }
  assert.throws(
    (): void => {
      functions.calc_from_t_wet_bulb(77, 90, 14.696);
    },
    { code: "#NUM!", message: /t_wet_bulb/ },
  );
});
await test("Given errors, when mapped, then only PsychroError uses the factory", (): void => {
  const original = new Error("original");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  for (const kind of [
    "out_of_range",
    "non_finite",
    "inconsistent_inputs",
    "no_convergence",
    "invalid_input",
    "no_value",
    "unknown_function",
  ]) {
    const expected = kind === "unknown_function" ? "#VALUE!" : "#NUM!";
    assert.throws(
      (): never =>
        call((): never => {
          throw new PsychroError(1, kind, "pressure", "test", "ip");
        }),
      { code: expected, message: /pressure/ },
    );
  }
  setErrorFactory((code, message): Error =>
    Object.assign(new Error(message), { code, custom: true }),
  );
  assert.throws(
    (): void => {
      functions.calc_from_rel_hum(77, -1, 14.696);
    },
    { code: "#NUM!", custom: true },
  );
});
await test("Given f64 members, when inspected, then metadata and arity are preserved", (): void => {
  assert.ok(Object.isFrozen(wrapper.f64) && Object.isFrozen(wrapper.f64.ip));
  for (const variant of ["si", "ip"] as const) {
    assert.deepEqual(
      Object.keys(wrapper.f64[variant]).filter((key) => wrapper.names.includes(key as never)),
      wrapper.names.filter((name) => wrapper.has(name, variant)),
    );
  }
  assert.throws((): void => {
    wrapper.f64.ip.calc_from_rel_hum(77);
  }, /input count/);
});
await test("Given lint exceptions, when the gate checks them, then rules and reasons are required", (): void => {
  const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const guard = gate
    .slice(gate.indexOf("# Reject broad suppressions"), gate.indexOf("\neslint --config excel/"))
    .replace(/grep -Rn [^\n]+/, "cat \\");
  const header = 'set -euo pipefail\nfail() { echo "$*" >&2; exit 1; }\n';
  const directive = "eslint-" + "disable";
  for (const comment of [
    `// ${directive}`,
    `// ${directive}-next-line no-alert`,
    `// ${directive}-next-line`,
  ]) {
    const result = spawnSync("bash", ["-c", header + guard], {
      encoding: "utf8",
      input: `excel/src/example.ts:7:${comment}\n`,
    });
    assert.equal(result.status, 1);
    assert.match(result.stdout, /excel\/src\/example.ts:7:/);
    assert.match(result.stderr, /named rules and a reason/);
  }
  const valid = spawnSync("bash", ["-c", header + guard], {
    encoding: "utf8",
    input: `excel/src/example.ts:7:// ${directive}-next-line no-alert -- host API requires this\n`,
  });
  assert.equal(valid.status, 0, valid.stderr);
});
