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
  "# @ricemath/psychro",
  "## Install",
  "## Example (Node)",
  "## Example (browser)",
  "## Functions",
  "## Errors",
  "## Numbers and accuracy",
  "## Documentation",
  "## Licence",
];

test("sections are in the order of the row", () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, order);
});

test("every link starts with https://", () => {
  const links = [...text.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1]);
  for (const l of links) assert.ok(l.startsWith("https://"), "link is not absolute: " + l);
  for (const m of text.matchAll(/https?:\/\/\S+/g)) assert.ok(m[0].startsWith("https://"), "link is not https: " + m[0]);
  assert.ok(text.includes("https://github.com/ricemath/ricemath-psychro/blob/HEAD/docs/wasm.md"));
});

test("no line names ricemath-psychro-rust", () => {
  lines.forEach((l, i) => assert.ok(!l.includes("ricemath-psychro-rust"), "line " + (i + 1) + " names ricemath-psychro-rust: " + l));
});

test("the first Node example runs on the built package and prints the expected output", () => {
  assert.ok(existsSync(path.join(pkgDir, "psychro.wasm")), "run wasm/build-npm.sh first");
  const start = lines.indexOf("## Example (Node)");
  const open = lines.indexOf("```js", start);
  const close = lines.indexOf("```", open + 1);
  assert.ok(open > start && close > open, "no js block in the Node example");
  const code = lines.slice(open + 1, close);
  const expected = code.filter((l) => l.includes("console.log(")).map((l) => l.split("// ")[1]?.trim());
  assert.ok(expected.length > 0 && expected.every((e) => e), "each console.log line needs its output in a comment");
  const target = pathToFileURL(path.join(pkgDir, "psychro.js")).href;
  const source = code.join("\n").replace('"@ricemath/psychro"', JSON.stringify(target));
  const dir = mkdtempSync(path.join(tmpdir(), "psychro-readme-"));
  try {
    const file = path.join(dir, "example.mjs");
    writeFileSync(file, source);
    const out = execFileSync(process.execPath, [file], { encoding: "utf8", timeout: 20000 });
    assert.deepEqual(out.trim().split("\n"), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
