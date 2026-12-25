import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { functionMap } from "../src/register.ts";

const tool = join(import.meta.dirname, "../tools/addin.mjs");
const excel = join(import.meta.dirname, "..");

// A scratch copy of the files the tool reads; the tool is pointed at it with ADDIN_ROOT.
// Run the tool on a scratch copy of the files it reads (ADDIN_ROOT); `edit` is [file, from, to].
function scratch(
  command: string[],
  edit?: [string, string, string],
): { status: number; text: string } {
  const root = mkdtempSync(join(tmpdir(), "addin-"));
  try {
    for (const name of ["src", "generated", "manifest.xml", "package.json"])
      cpSync(join(excel, name), join(root, "excel", name), { recursive: true });
    if (edit) {
      const path = join(root, "excel", edit[0]);
      const text = readFileSync(path, "utf8");
      assert.ok(text.includes(edit[1]), `${edit[0]} holds ${edit[1]}`);
      writeFileSync(path, text.replace(edit[1], edit[2]));
    }
    const run = spawnSync("node", [tool, ...command], {
      env: { ...process.env, ADDIN_ROOT: root },
      encoding: "utf8",
    });
    return { status: run.status ?? -1, text: run.stdout + run.stderr };
  } finally {
    rmSync(root, { recursive: true });
  }
}

const check = ["functions-json", "--check"];
const fns = join(excel, "generated/functions.json");

void test("functions.json matches the JSDoc and holds 376 functions", () => {
  const run = scratch(check);
  assert.equal(run.status, 0, run.text);
  assert.equal(
    (JSON.parse(readFileSync(fns, "utf8")) as { functions: unknown[] }).functions.length,
    376,
  );
});

void test("a changed @param makes --check fail and name the function", () => {
  const run = scratch(check, [
    "src/functions.ts",
    "Relative humidity fraction, 0 to 1.",
    "Changed.",
  ]);
  assert.notEqual(run.status, 0);
  assert.match(run.text, /CALC_FROM_REL_HUM/);
});

void test("a @param without text fails and names the function", () => {
  const run = scratch(check, [
    "src/functions.ts",
    "@param rel_hum Relative humidity fraction, 0 to 1.",
    "@param rel_hum",
  ]);
  assert.notEqual(run.status, 0);
  assert.match(run.text, /calc_from_rel_hum/);
});

void test("the manifest passes check-manifest", () => {
  assert.equal(scratch(["check-manifest"]).status, 0);
});

const bad: [string, string, string, RegExp][] = [
  ["a wrong namespace", 'DefaultValue="PSYCHRO"', 'DefaultValue="OTHER"', /namespace/],
  [
    "a resource the build does not write",
    "excel/src/register.js",
    "excel/src/missing.js",
    /missing\.js/,
  ],
  ["a version that differs from package.json", "<Version>0.1.0.0", "<Version>0.2.0.0", /Version/],
];
for (const [name, from, to, re] of bad)
  void test(`${name} fails check-manifest`, () => {
    const run = scratch(["check-manifest"], ["manifest.xml", from, to]);
    assert.notEqual(run.status, 0);
    assert.match(run.text, re);
  });

void test("the register map holds every id of functions.json and no other", () => {
  const json = JSON.parse(readFileSync(fns, "utf8")) as { functions: { id: string }[] };
  assert.deepEqual(Object.keys(functionMap).sort(), json.functions.map((f) => f.id).sort());
});
