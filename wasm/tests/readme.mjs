/* Test of wasm/js/README.md, the npm page of @ricemath/psychro.
 * Run wasm/build-npm.sh first, then: node --test wasm/tests/readme.mjs
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const pkgDir = path.join(root, "wasm", "js");
const text = readFileSync(path.join(pkgDir, "README.md"), "utf8");
const lines = text.split("\n");

const order = [
  "# @ricemath/psychro, for JavaScript and TypeScript",
  "## Install",
  "## Quick start",
  "## Functions",
  "## Errors",
  "## Number types",
  "## Accuracy",
  "## Release notes",
  "## Help",
  "## Technical notes",
];

test("sections are in the order of the row", () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, order);
});

test("every link starts with https://", () => {
  const links = [...text.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1]);
  for (const l of links) assert.ok(l.startsWith("https://") || l.startsWith("#"), "link is not absolute: " + l);
  for (const m of text.matchAll(/https?:\/\/\S+/g)) assert.ok(m[0].startsWith("https://"), "link is not https: " + m[0]);
  assert.ok(text.includes("https://github.com/ricemath/ricemath-psychro/blob/main/docs/wasm.md"));
});

test("no line names ricemath-psychro-rust", () => {
  lines.forEach((l, i) => assert.ok(!l.includes("ricemath-psychro-rust"), "line " + (i + 1) + " names ricemath-psychro-rust: " + l));
});

const names = JSON.parse(
  execFileSync(process.execPath, ["-e", `import(${JSON.stringify(pathToFileURL(path.join(pkgDir, "psychro.js")).href)}).then(async (m) => { const { readFileSync } = await import("node:fs"); const p = await m.load(readFileSync(${JSON.stringify(path.join(pkgDir, "psychro.wasm"))})); console.log(JSON.stringify(p.names)); })`], { encoding: "utf8" }),
);

test("each function has its own section with the parts of the row", () => {
  for (const n of names) {
    const start = lines.indexOf("### `" + n + "`");
    assert.ok(start > 0, "no section for " + n);
    let end = lines.findIndex((l, i) => i > start && /^#{1,3} /.test(l));
    if (end < 0) end = lines.length;
    const body = lines.slice(start, end).join("\n");
    for (const part of ["**In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"]) {
      assert.ok(body.includes(part), n + ": missing " + part);
    }
    assert.ok(body.includes("| Name | Type | Unit | Meaning | Limits |"), n + ": no inputs table");
  }
});

// An example is a js block that a text block follows. The text block is the output.
function examples() {
  const found = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== "```js") continue;
    const close = lines.indexOf("```", i + 1);
    let next = close + 1;
    while (lines[next] === "") next++;
    if (lines[next] !== "```text") continue;
    const end = lines.indexOf("```", next + 1);
    found.push({ code: lines.slice(i + 1, close).join("\n"), expected: lines.slice(next + 1, end).join("\n"), line: i + 1 });
  }
  return found;
}

test("every example runs on the built package and prints the text block after it", () => {
  assert.ok(existsSync(path.join(pkgDir, "psychro.wasm")), "run wasm/build-npm.sh first");
  const all = examples();
  assert.ok(all.length >= names.length + 2, "found " + all.length + " examples");
  const target = pathToFileURL(path.join(pkgDir, "psychro.js")).href;
  const dir = mkdtempSync(path.join(tmpdir(), "psychro-readme-"));
  try {
    for (const ex of all) {
      const file = path.join(dir, "example.mjs");
      writeFileSync(file, ex.code.replace('"@ricemath/psychro"', JSON.stringify(target)));
      const out = execFileSync(process.execPath, [file], { encoding: "utf8", timeout: 20000 });
      assert.equal(out.trimEnd(), ex.expected, "example at line " + ex.line);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
