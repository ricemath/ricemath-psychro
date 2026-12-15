import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

export function numberFromBits(hex: string): number {
  assert.match(hex, /^[\da-f]{16}$/i);
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}

// The gate's fixture_bits producer uses whitespace; tabular producers use tabs.
export function fields(text: string): string[][] {
  return text
    .split(/\r?\n/)
    .filter((line) => line.trim() && !line.startsWith("#"))
    .map((line) => (line.includes("\t") ? line.split("\t") : line.split(/\s+/)));
}

export function results(path: string): string[][] {
  const rows = fields(readFileSync(path, "utf8"));
  const end = rows.pop();
  assert.equal(end?.[0], "END", "native results must end with END");
  assert.equal(Number(end[1]), rows.length, "native result count");
  assert.ok(rows.length > 0, "native results must not be empty");
  for (const row of rows) {
    assert.ok(row[0] === "F64" || row[0] === "F32", "unknown native result format");
    assert.equal(row.length, 8);
  }
  return rows.filter((row) => row[0] === "F64");
}
