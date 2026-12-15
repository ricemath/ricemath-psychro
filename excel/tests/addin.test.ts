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
function scratch(
  edit: (root: string) => void,
  command: string[],
): { status: number; text: string } {
  const root = mkdtempSync(join(tmpdir(), "addin-"));
  try {
    for (const name of ["src", "generated", "manifest.xml", "package.json"])
      cpSync(join(excel, name), join(root, "excel", name), { recursive: true });
    edit(root);
    const run = spawnSync("node", [tool, ...command], {
      env: { ...process.env, ADDIN_ROOT: root },
      encoding: "utf8",
    });
    return { status: run.status ?? -1, text: run.stdout + run.stderr };
  } finally {
    rmSync(root, { recursive: true });
  }
}

function replaceIn(root: string, file: string, from: string, to: string): void {
  const path = join(root, file);
  const text = readFileSync(path, "utf8");
  assert.ok(text.includes(from), `${file} holds ${from}`);
  writeFileSync(path, text.replace(from, to));
}

test("functions.json matches the JSDoc and holds 172 functions", () => {
  const run = scratch(() => undefined, ["functions-json", "--check"]);
  assert.equal(run.status, 0, run.text);
  const json = JSON.parse(readFileSync(join(excel, "generated/functions.json"), "utf8")) as {
    functions: unknown[];
  };
  assert.equal(json.functions.length, 172);
});

test("a changed @param makes --check fail and name the function", () => {
  const run = scratch(
    (root) => {
      replaceIn(root, "excel/src/functions.ts", "Relative humidity fraction, 0 to 1.", "Changed.");
    },
    ["functions-json", "--check"],
  );
  assert.notEqual(run.status, 0);
  assert.match(run.text, /CALC_FROM_REL_HUM/);
});

test("a @param without text fails and names the function", () => {
  const run = scratch(
    (root) => {
      replaceIn(
        root,
        "excel/src/functions.ts",
        "@param rel_hum Relative humidity fraction, 0 to 1.",
        "@param rel_hum",
      );
    },
    ["functions-json", "--check"],
  );
  assert.notEqual(run.status, 0);
  assert.match(run.text, /calc_from_rel_hum/);
});

test("the manifest passes check-manifest", () => {
  assert.equal(scratch(() => undefined, ["check-manifest"]).status, 0);
});

test("a wrong namespace fails check-manifest", () => {
  const run = scratch(
    (root) => {
      replaceIn(root, "excel/manifest.xml", 'DefaultValue="PSYCHRO"', 'DefaultValue="OTHER"');
    },
    ["check-manifest"],
  );
  assert.notEqual(run.status, 0);
  assert.match(run.text, /namespace/);
});

test("a resource the build does not write fails check-manifest", () => {
  const run = scratch(
    (root) => {
      replaceIn(root, "excel/manifest.xml", "excel/src/register.js", "excel/src/missing.js");
    },
    ["check-manifest"],
  );
  assert.notEqual(run.status, 0);
  assert.match(run.text, /missing\.js/);
});

test("a version that differs from package.json fails check-manifest", () => {
  const run = scratch(
    (root) => {
      replaceIn(root, "excel/manifest.xml", "<Version>0.1.0.0", "<Version>0.2.0.0");
    },
    ["check-manifest"],
  );
  assert.notEqual(run.status, 0);
  assert.match(run.text, /Version/);
});

test("the register map holds every id of functions.json and no other", () => {
  const json = JSON.parse(readFileSync(join(excel, "generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const ids = json.functions.map((f) => f.id).sort();
  assert.deepEqual(Object.keys(functionMap).sort(), ids);
});
