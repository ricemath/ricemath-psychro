// Tests of the Google Sheets pilot. Usage: node --test sheets/tests/sheets.mjs [WASM_FILE]
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, mkdtempSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import vm from "node:vm";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const wasmPath = process.argv[2] && process.argv[2].endsWith(".wasm")
  ? process.argv[2]
  : join(root, "target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm");
const dir = mkdtempSync(join(tmpdir(), "sheets-"));
const outA = join(dir, "a.js");
const outB = join(dir, "b.js");
const build = (out) => execFileSync("node", [join(root, "sheets/build.mjs"), wasmPath, out]);
build(outA);
build(outB);
const source = readFileSync(outA, "utf8");

const NAME = "RM_HUM_RATIO_FROM_REL_HUM";
const MSG_NO_ENGINE = `${NAME}: the ricemath engine did not load in this spreadsheet.`;

// A context with only WebAssembly and a stand-in Utilities.
function context(withWasm = true) {
  const slept = [];
  const box = { Utilities: { sleep: (ms) => slept.push(ms) } };
  if (withWasm) box.WebAssembly = WebAssembly;
  const ctx = vm.createContext(box);
  if (!withWasm) vm.runInContext("delete globalThis.WebAssembly", ctx);
  vm.runInContext(source, ctx);
  return { ctx, slept, run: (code) => vm.runInContext(code, ctx) };
}

const { load } = await import(pathToFileURL(join(root, "wasm/js/psychro.js")).href);
const psy = await load(readFileSync(wasmPath));
const bitsOf = (x) => { const f = new Float64Array([x]); return new BigUint64Array(f.buffer)[0]; };
const reference = (t, r, p) => psy.call("hum_ratio_from_rel_hum", "si", { t_dry_bulb: t, rel_hum: r, pressure: p }).hum_ratio;
const inputs = [];
for (let i = 0; i < 1000; i++) inputs.push([-95 + (i * 0.1657) % 165, (i * 7 % 101) / 100, 60000 + (i * 977) % 70000]);

test("same input gives the same bytes; small; no forbidden names", () => {
  assert.ok(readFileSync(outA).equals(readFileSync(outB)));
  assert.ok(statSync(outA).size < 1_000_000);
  for (const word of ["import", "export", "require", "Promise", "async", "fetch", "atob", "Buffer", "TextEncoder", "TextDecoder"]) {
    assert.ok(!new RegExp(`\\b${word}\\b`).test(source), `file has ${word}`);
  }
  assert.ok(!/\bawait\b/.test(source));
});

test("global names are the custom functions and RM_PSY_ helpers ending in an underscore", () => {
  const { ctx } = context();
  const names = Object.keys(ctx).filter((k) => k !== "WebAssembly" && k !== "Utilities");
  assert.ok(names.length > 0);
  for (const n of names) {
    assert.ok(["RM_HUM_RATIO_FROM_REL_HUM", "RM_PSYCHRO_TEST", "RM_PSYCHRO_TEST_DELAY"].includes(n) || /^RM_PSY_.*_$/.test(n), n);
  }
  assert.match(source, /@customfunction/);
});

test("example value, 1000 inputs one at a time and as a range, same bits as psychro.js", () => {
  const { run, ctx } = context();
  const example = run(`${NAME}(25, 0.5, 101325)`);
  assert.equal(bitsOf(example), bitsOf(reference(25, 0.5, 101325)));
  assert.ok(Math.abs(example - 0.00988104369074959) < 1e-17); // the number of the task text, rounded
  ctx.I = inputs;
  for (const [t, r, p] of inputs) {
    ctx.a = [t, r, p];
    assert.equal(bitsOf(run(`${NAME}(a[0], a[1], a[2])`)), bitsOf(reference(t, r, p)));
  }
  ctx.T = inputs.map((x) => [x[0]]);
  ctx.R = inputs.map((x) => [x[1]]);
  ctx.P = inputs.map((x) => [x[2]]);
  const res = run(`${NAME}(T, R, P)`);
  assert.equal(res.length, 1000);
  res.forEach((row, i) => {
    assert.equal(row.length, 1);
    assert.equal(bitsOf(row[0]), bitsOf(reference(...inputs[i])));
  });
  ctx.S = 25;
  const mix = run(`${NAME}(S, [[0.5, 0.6]], 101325)`);
  assert.equal(mix.length, 1);
  assert.equal(mix[0].length, 2);
});

function message(code, setup = {}) {
  const { run, ctx } = context();
  Object.assign(ctx, setup);
  try { run(code); } catch (e) { return e.message; }
  assert.fail(`no throw: ${code}`);
}

test("wrong, text, empty and bad range cells throw a plain sentence", () => {
  assert.equal(message(`${NAME}(25, 1.5, 101325)`), `${NAME}: rel_hum is 1.5; it must be from 0 to 1.`);
  assert.match(message(`${NAME}(300, 0.5, 101325)`), /^RM_HUM_RATIO_FROM_REL_HUM: t_dry_bulb is 300; it must be from -100 to 200 degC\.$/);
  assert.match(message(`${NAME}(25, 0.5, 0)`), /pressure is 0; it must be more than 0 Pa\./);
  assert.match(message(`${NAME}("abc", 0.5, 101325)`), /t_dry_bulb is "abc", which is not a number/);
  assert.match(message(`${NAME}(25, "", 101325)`), /rel_hum is empty; it must be from 0 to 1\./);
  assert.match(message(`${NAME}(25, 0.5, 101325, 7) && ${NAME}(25, 0.5, null)`), /pressure is empty/);
  assert.match(message(`${NAME}([[25],[26],[27]], [[0.5],[0.5],[""]], 101325)`), /rel_hum \(row 3, column 1\) is empty/);
  assert.match(message(`${NAME}([[25, 26]], [[0.5, 2]], 101325)`), /rel_hum \(row 1, column 2\) is 2; it must be from 0 to 1\./);
  assert.match(message(`${NAME}([[25],[26]], [[0.5, 0.5]], 101325)`), /different shapes/);
});

test("without WebAssembly the engine message is thrown, every time", () => {
  const { run } = context(false);
  for (let i = 0; i < 2; i++) {
    assert.throws(() => run(`${NAME}(25, 0.5, 101325)`), { message: MSG_NO_ENGINE });
  }
});

test("RM_PSYCHRO_TEST gives seven lines and 0 different cases", () => {
  const { run } = context();
  const table = run("RM_PSYCHRO_TEST()");
  assert.equal(table.length, 7);
  for (const row of table) assert.equal(row.length, 2);
  assert.equal(table[5][1], 0);
  assert.equal(table[0][1], "object");
  assert.equal(table[2][1], "undefined");
  assert.equal(table[6][1], statSync(outA).size);
});

test("RM_PSYCHRO_TEST_DELAY sleeps and returns the seconds", () => {
  const { run, slept } = context();
  assert.equal(run("RM_PSYCHRO_TEST_DELAY(5)"), 5);
  assert.deepEqual(slept, [5000]);
  assert.throws(() => run('RM_PSYCHRO_TEST_DELAY("x")'), /seconds is "x"/);
});
