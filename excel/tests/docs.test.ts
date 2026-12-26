import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const wasm = process.env.RICEMATH_PSYCHRO_WASM;
assert.ok(wasm, "RICEMATH_PSYCHRO_WASM must name the wasm module");
const root = join(import.meta.dirname, "../..");
const doc = readFileSync(join(root, "docs/excel.md"), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

// The text of the first fenced block with the given language after `from`.
function block(language: string, from: number): string {
  const open = "```" + language + "\n";
  const start = doc.indexOf(open, from);
  assert.ok(start >= 0, `the document has a ${language} block`);
  const end = doc.indexOf("\n```", start + open.length);
  assert.ok(end > start, `the ${language} block is closed`);
  return doc.slice(start + open.length, end);
}

await test("Given the example, when run, then each output line equals the document", (): void => {
  const at = doc.indexOf(marker);
  assert.ok(at >= 0, "the document has the marker line");
  const expected = block("text", at).split("\n");
  const run = spawnSync(
    "node",
    ["--experimental-strip-types", "--no-warnings", join(root, "excel/examples/example.ts"), wasm],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  const actual = run.stdout.trimEnd().split("\n");
  for (const [index, line] of actual.entries()) {
    assert.equal(
      expected[index],
      line,
      `output line ${String(index + 1)} differs from docs/excel.md`,
    );
  }
  assert.equal(expected.length, actual.length, "the number of output lines");
});

await test("Given the document, when read, then the ts block equals the example source", (): void => {
  const source = readFileSync(join(root, "excel/examples/example.ts"), "utf8");
  assert.equal(block("ts", doc.indexOf(marker)).trimEnd(), source.trimEnd());
});

await test("Given functions.json, when compared, then the document names every id", (): void => {
  const json = JSON.parse(readFileSync(join(root, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  assert.ok(json.functions.length > 0);
  for (const { id } of json.functions) {
    assert.ok(doc.includes(`\`PSYCHRO.${id}\``), `docs/excel.md names ${id}`);
  }
});

await test("Given the document, when read, then it has its sections and no TODO", (): void => {
  for (const name of [
    "Install",
    "Functions",
    "Errors",
    "How it works",
    "Example",
    "Technical notes",
  ]) {
    assert.ok(doc.includes(`\n## ${name}\n`), `section ${name}`);
  }
  assert.ok(doc.includes("\n### Lint and tests\n"), "section Lint and tests");
  assert.ok(!doc.includes("owner step"), "no owner words in the page");
  assert.ok(!doc.includes("TODO"), "no TODO");
});
