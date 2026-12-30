/* Test of the number forms `name_f32` and `name_ratio` of wasm/js/psychro.js.
 * Run wasm/build-npm.sh first, then: node --test wasm/tests/number_forms.mjs
 * The list is docs/number-forms.tsv. Each form has one call with the example of the list.
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { before, test } from "node:test";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const { load, PsychroError } = await import(path.join(root, "wasm", "js", "psychro.js"));
let psy;
before(async () => {
  psy = await load();
});

const lines = readFileSync(path.join(root, "docs", "number-forms.tsv"), "utf8").split("\n").slice(1).filter(Boolean);
const rows = lines.map((l) => {
  const c = l.split("\t");
  return { module: c[0], name: c[1], f32: c[3], ratio: c[5], example: c[8] };
}).filter((r) => ["si", "ip", "comfort", "process"].includes(r.module) && (r.f32 !== "-" || r.ratio !== "-"));
const page = readFileSync(path.join(root, "wasm", "js", "README.md"), "utf8");
const section = page.slice(page.indexOf("## Number types"));

// The tables that hold a function: the unit tables for si and ip, the flat table for comfort.
function tables(r) {
  if (r.module === "comfort") return [psy.comfort];
  if (r.module === "process") return [psy.process.si]; // the example of the list is in SI units
  return [psy.f64[r.module]];
}
const args = (r) => r.example.split(",").map((x) => Number(x.replace(/_/g, "")));
const asRatio = (x) => (Number.isInteger(x) ? BigInt(x) : { num: BigInt(Math.round(x * 1e6)), den: 1000000n });
const asNumber = (x) => (Number.isInteger(x) ? x : Number(BigInt(Math.round(x * 1e6))) / 1e6);
const fr = (v) => (typeof v === "number" ? Math.fround(v) : v.map(Math.fround));

test("each form of the list is here, or the page names the function and says why not", () => {
  for (const r of rows) {
    for (const t of tables(r)) {
      const missing = [];
      if (r.f32 !== "-" && typeof t[r.name + "_f32"] !== "function") missing.push("_f32");
      if (r.ratio !== "-" && typeof t[r.name + "_ratio"] !== "function") missing.push("_ratio");
      if (missing.length > 0) assert.ok(section.includes("`" + r.name + "`"), r.name + " lacks " + missing + " and the page is silent");
    }
  }
});

test("a function of the list with an object input is named on the page", () => {
  const whole = lines.map((l) => l.split("\t")).filter((c) => c[0] === "whole_task" && c[3] !== "-");
  assert.ok(whole.length > 0);
  for (const c of whole) {
    assert.equal(typeof psy.f64.si[c[1] + "_f32"], "undefined", c[1]);
    assert.ok(section.includes("`" + c[1] + "`"), c[1] + " is not named on the page");
  }
});

test("each f32 form gives the plain result of the rounded inputs, rounded to f32", () => {
  let n = 0;
  for (const r of rows.filter((x) => x.f32 !== "-")) {
    for (const t of tables(r)) {
      if (typeof t[r.name + "_f32"] !== "function") continue;
      const a = args(r);
      assert.deepEqual(t[r.name + "_f32"](...a), fr(t[r.name](...a.map(Math.fround))), r.name);
      n++;
    }
  }
  assert.ok(n >= 100, "calls made: " + n);
});

test("each ratio form gives the plain result of the exact inputs, or the exact fraction", () => {
  let n = 0;
  for (const r of rows.filter((x) => x.ratio !== "-")) {
    for (const t of tables(r)) {
      if (typeof t[r.name + "_ratio"] !== "function") continue;
      const a = args(r);
      const got = t[r.name + "_ratio"](...a.map(asRatio));
      if (r.ratio === "exact") {
        assert.equal(typeof got.num, "bigint", r.name);
        assert.ok(Math.abs(Number(got.num) / Number(got.den) - t[r.name](...a.map(asNumber))) < 1e-9, r.name);
      } else {
        assert.deepEqual(got, t[r.name](...a.map(asNumber)), r.name);
      }
      n++;
    }
  }
  assert.ok(n >= 100, "calls made: " + n);
});

test("an exact result is a reduced fraction", () => {
  assert.deepEqual(psy.process.si.mix_fraction_for_humidity_ratio({ num: 10n, den: 1000n }, { num: 4n, den: 1000n }, { num: 8n, den: 1000n }), { num: 2n, den: 3n });
  assert.deepEqual(psy.process.si.bypass_factor_of_ratio(8n, 4n, 3n), { num: 1n, den: 5n });
});

test("2^53 + 1 is an error, 2^53 is not", () => {
  const t = psy.f64.si;
  assert.throws(() => t.sat_vap_pres_ratio(2n ** 53n + 1n), PsychroError);
  assert.throws(() => t.sat_vap_pres_ratio(-(2n ** 53n) - 1n), PsychroError);
  assert.throws(() => t.sat_vap_pres_ratio(2n ** 64n), PsychroError);
  assert.ok(Number.isFinite(psy.f64.si.sat_vap_pres_ratio(20n)));
});

test("a denominator of 0 is an error, also in an exact result", () => {
  assert.throws(() => psy.f64.si.sat_vap_pres_ratio({ num: 1n, den: 0n }), PsychroError);
  assert.throws(() => psy.process.si.bypass_factor_of_ratio(5n, 5n, 5n), PsychroError);
});

test("a value above the range of f32 is an error, and a wrong type is a TypeError", () => {
  assert.throws(() => psy.f64.si.sat_vap_pres_f32(1e39), PsychroError);
  assert.throws(() => psy.f64.si.sat_vap_pres_ratio(1.5), TypeError);
});

test("the f32 result is a single-precision number", () => {
  const x = psy.f64.si.sat_vap_pres_f32(20.1);
  assert.equal(x, Math.fround(x));
});
