/* Test of docs/c-api.md, the C page of ricemath-psychro.
 * First run: cargo build --release -p ricemath-psychro-capi
 * Then: node --test capi/tests/doc_examples.mjs
 * Each c block that a text block follows is a complete program. The test compiles it,
 * runs it and compares its output with the text block. Each declaration shown on the page
 * must be a line of the header.
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const lib = path.join(root, "target", "release", "libricemath_psychro_capi.a");
const header = readFileSync(path.join(root, "capi", "generated", "ricemath_psychro.h"), "utf8");
const text = readFileSync(path.join(root, "docs", "c-api.md"), "utf8");
const lines = text.split("\n");

const order = [
  "# ricemath-psychro, for C",
  "## Install",
  "## Quick start",
  "## Functions",
  "## Errors",
  "## Number types",
  "## Accuracy",
  "## Prebuilt archives",
  "## Release notes",
  "## Help",
  "## Technical notes",
  "## Numbers with an uncertainty",
  "## Comfort indices and air processes with an uncertainty",
  "## Whole-task functions",
];

test("sections are in the order of the row", () => {
  assert.deepEqual(lines.filter((l) => /^#{1,2} /.test(l)), order);
});

test("every link is absolute or a # link", () => {
  for (const m of text.matchAll(/\]\(([^)]*)\)/g)) {
    assert.ok(m[1].startsWith("https://") || m[1].startsWith("#"), "link: " + m[1]);
  }
});

const functions = [...header.matchAll(/^int32_t rm_psychro_(\w+?)_(?:si|ip)(?:_f32)?\(/gm)].map((m) => m[1]);
const base = [...new Set(functions)];

test("each function of the header has its own section with the parts of the row", () => {
  assert.equal(base.length, 45);
  for (const n of base) {
    const start = lines.indexOf("### `" + n + "`");
    assert.ok(start > 0, "no section for " + n);
    let end = lines.findIndex((l, i) => i > start && /^#{1,3} /.test(l));
    if (end < 0) end = lines.length;
    const body = lines.slice(start, end).join("\n");
    for (const part of ["**In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"]) {
      assert.ok(body.includes(part), n + ": missing " + part);
    }
  }
});

test("each declaration on the page is a line of the header", () => {
  const headerLines = new Set(header.split("\n"));
  let count = 0;
  for (const l of lines) {
    if (l.startsWith("int32_t rm_psychro_") && l.endsWith(");")) {
      assert.ok(headerLines.has(l), "not in the header: " + l);
      count++;
    }
  }
  assert.ok(count >= 2 * base.length);
});

test("every example compiles, runs and prints the text block after it", () => {
  assert.ok(existsSync(lib), "run cargo build --release -p ricemath-psychro-capi first");
  const dir = mkdtempSync(path.join(tmpdir(), "psychro-c-api-"));
  let runs = 0;
  try {
    for (let i = 0; i < lines.length; i++) {
      if (lines[i] !== "```c") continue;
      const close = lines.indexOf("```", i + 1);
      let next = close + 1;
      while (lines[next] === "") next++;
      if (lines[next] !== "```text") continue;
      const end = lines.indexOf("```", next + 1);
      const src = path.join(dir, "ex.c");
      const bin = path.join(dir, "ex");
      writeFileSync(src, lines.slice(i + 1, close).join("\n") + "\n");
      execFileSync("cc", ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", path.join(root, "capi", "generated"), src, lib, "-ldl", "-lpthread", "-lm", "-o", bin]);
      const out = execFileSync(bin, { encoding: "utf8", timeout: 20000 });
      assert.equal(out.trimEnd(), lines.slice(next + 1, end).join("\n"), "example at line " + (i + 1));
      runs++;
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  assert.ok(runs >= base.length + 2, "ran " + runs + " examples");
});

// The new example has platform-formatted output, so check its status and two numbers.
test("uncertainty example compiles and runs", () => {
  const later = text.split("## Numbers with an uncertainty")[1];
  const program = later.split("```c\n")[1].split("```")[0];
  const dir = mkdtempSync(path.join(tmpdir(), "psychro-uncertain-example-"));
  try {
    const src = path.join(dir, "example.c");
    const bin = path.join(dir, "example");
    writeFileSync(src, program);
    execFileSync("cc", ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", path.join(root, "capi", "generated"), src, lib, "-ldl", "-lpthread", "-lm", "-o", bin]);
    assert.match(execFileSync(bin, { encoding: "utf8" }), /^\d+(?:\.\d+)? \+\/- \d/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
