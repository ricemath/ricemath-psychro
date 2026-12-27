// Given the BULK-4 rows, exercise real wasm exports against the native Rust reference.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, PsychroError } from "../js/psychro.js";

const psy = await load();
const reference = readFileSync(new URL("../../target/gate/bulk-reference.tsv", import.meta.url), "utf8")
  .trim().split("\n").map(line => line.split("\t"));
const fields = ["count", "failed", "mean", "std_dev", "min", "min_row", "max", "max_row"];
const names = ["moist_air_enthalpy", "t_dry_bulb_from_enthalpy_and_hum_ratio", "moist_air_volume",
  "moist_air_density", "dry_air_density", "hum_ratio_from_vap_pres"];
function inputs(row) {
  const [name, , size, failed] = row, n = Number(size), k = names.indexOf(name);
  const a = Array.from({ length: n }, (_, i) => failed === "true" || i % 7 === 3 ? NaN : i % 45);
  const b = Array.from({ length: n }, (_, i) => k >= 4 ? 101325 : 0.002 + 0.00001 * (i % 100));
  return Object.fromEntries(psy.functions[name].inputs.map((key, i) => [key, i === 0 ? a : i === 1 ? b : Array(n).fill(101325)]));
}
function options(n) {
  return { summary: true, limits: [50000], histogram: [0, 100000, 10],
    groups: Array.from({ length: n }, (_, i) => i % 3), nGroups: 3 };
}
function compare(snapshot, row) {
  const actual = [...fields.map(key => snapshot.summary[key]), snapshot.below[0], snapshot.at_or_above[0],
    ...snapshot.counts, snapshot.hist_below, snapshot.hist_above, ...snapshot.groups.flatMap(g => fields.map(key => g[key]))];
  assert.equal(actual.length, row.length - 4);
  actual.forEach((value, i) => {
    const expected = Number(row[i + 4]);
    assert.ok(Object.is(value, expected) || Math.abs(value - expected) <= 1e-9 * Math.max(1, Math.abs(expected)),
      `${row.slice(0, 4)} field ${i}: ${value} != ${expected}`);
  });
}

test("Statistics agree with Rust", () => {
  assert.equal(reference.length, 48);
  for (const row of reference) {
    const [name, unit, size] = row;
    const result = psy.bulk(name, unit, inputs(row), options(Number(size)));
    assert.equal(result.code, 0);
    compare(result.stats, row);
    const omitted = psy.bulk(name, unit, inputs(row), { ...options(Number(size)), values: false });
    assert.equal(omitted.values, null);
    assert.equal(omitted.status, null);
    compare(omitted.stats, row);
  }
});

test("Present bulk call is unchanged", () => {
  for (const row of reference) {
    const [name, unit, size] = row, columns = inputs(row);
    const result = psy.bulk(name, unit, columns);
    const withStats = psy.bulk(name, unit, columns, options(Number(size)));
    assert.deepEqual(result.values, withStats.values);
    assert.deepEqual(result.status, withStats.status);
    for (let i = 0; i < Number(size); i++) {
      const scalar = Object.fromEntries(Object.entries(columns).map(([key, values]) => [key, values[i]]));
      try {
        const value = Object.values(psy.call(name, unit, scalar))[0];
        assert.equal(result.status[i], 0);
        assert.equal(result.values[i], value);
      } catch (error) {
        if (!(error instanceof PsychroError)) throw error;
        assert.equal(result.status[i] & 255, error.code);
        assert.equal(result.status[i] >>> 8, psy.functions[name].inputs.indexOf(error.input) + 1);
        assert.ok(Number.isNaN(result.values[i]));
      }
    }
  }
});

test("Merge of two parts", () => {
  for (const row of reference) {
    const [name, unit, size] = row, n = Number(size), columns = inputs(row);
    for (const split of [0, Math.floor(n / 2), n]) {
      const left = psy.statistics(options(n)), right = psy.statistics(options(n));
      try {
        const part = (start, end) => Object.fromEntries(Object.entries(columns).map(([key, values]) => [key, values.slice(start, end)]));
        psy.bulk(name, unit, part(0, split), { stats: left, values: false });
        psy.bulk(name, unit, part(split, n), { stats: right, firstRow: split, values: false });
        left.merge(right);
        compare(left.result(), row);
      } finally { left.close(); right.close(); }
    }
    const chunks = psy.statistics(options(n));
    try {
      for (let start = 0; start < n; start += 70) {
        const part = Object.fromEntries(Object.entries(columns).map(([key, values]) => [key, values.slice(start, start + 70)]));
        psy.bulk(name, unit, part, { stats: chunks, firstRow: start, values: false });
      }
      compare(chunks.result(), row);
    } finally { chunks.close(); }
  }
});

test("Status codes of the C library", async () => {
  const bad = fn => assert.throws(fn, e => e instanceof PsychroError && e.code === 11);
  for (const opts of [{ limits: Array(9).fill(0) }, { histogram: [1, 0, 2] },
    { histogram: [0, 1, 0] }, { histogram: [0, 1, 257] }, { nGroups: 65 },
    { groups: [0.5], nGroups: 1 }, { histogram: [NaN, 1, 2] }]) bad(() => psy.statistics(opts));
  const row = reference.find(row => row[2] === "1000"), columns = inputs(row);
  const stats = psy.statistics(options(1000));
  const before = stats.result();
  bad(() => psy.bulk(row[0], row[1], columns, { stats, firstRow: 1 }));
  assert.deepEqual(stats.result(), before);
  bad(() => psy.bulk(row[0], row[1], { ...columns, [Object.keys(columns)[0]]: [] }, { stats }));
  const other = psy.statistics({ summary: true });
  bad(() => stats.merge(other));
  bad(() => stats.merge(stats));
  assert.deepEqual(stats.result(), before);
  other.close(); stats.close(); stats.close();
  bad(() => stats.result());
  const second = await load(), foreign = second.statistics({ summary: true });
  bad(() => psy.bulk(row[0], row[1], columns, { stats: foreign }));
  foreign.close();
  for (const opts of [{ limits: [50000] }, { histogram: [0, 100000, 10] }, { groups: [0], nGroups: 1 }]) {
    const result = psy.bulk("moist_air_enthalpy", "si", { t_dry_bulb: [0], hum_ratio: [0.002] }, opts);
    assert.equal(result.code, 0);
  }
});
