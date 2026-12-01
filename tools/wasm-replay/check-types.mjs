/* Names of wasm/js/psychro.js and wasm/js/psychro.d.ts. Node standard library only.
 * Usage: node tools/wasm-replay/check-types.mjs <path of the .wasm file>
 */
"use strict";

import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..", "..");
const jsPath = path.join(root, "wasm", "js", "psychro.js");
const dtsPath = path.join(root, "wasm", "js", "psychro.d.ts");
const pkgPath = path.join(root, "wasm", "js", "package.json");

const valueExportRe = /^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm;
const declarationRe = /^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm;
const valueKinds = new Set(["function", "const", "let", "class"]);

function fail(message) {
  console.error("types check failed: " + message);
  process.exit(1);
}

function sameList(label, left, right) {
  const problems = [];
  if (left.length !== right.length) problems.push("length " + left.length + " != " + right.length);
  const n = Math.max(left.length, right.length);
  for (let i = 0; i < n; i++) {
    if (left[i] !== right[i]) {
      problems.push("index " + i + ": " + JSON.stringify(left[i]) + " != " + JSON.stringify(right[i]));
    }
  }
  const onlyLeft = left.filter((item) => !right.includes(item));
  const onlyRight = right.filter((item) => !left.includes(item));
  if (onlyLeft.length) problems.push("only on the left: " + onlyLeft.join(", "));
  if (onlyRight.length) problems.push("only on the right: " + onlyRight.join(", "));
  if (problems.length) fail(label + ": " + problems.join("; "));
}

function braceBody(text, re, label) {
  const found = re.exec(text);
  if (!found) fail("missing " + label);
  const open = text.indexOf("{", found.index);
  if (open < 0) fail(label + " has no '{'");
  let depth = 0;
  for (let i = open; i < text.length; i++) {
    if (text[i] === "{") depth += 1;
    else if (text[i] === "}") {
      depth -= 1;
      if (depth === 0) return text.slice(open + 1, i);
    }
  }
  fail(label + " block is not closed");
}

function interfaceMembers(dts, name) {
  const body = braceBody(dts, new RegExp("export\\s+interface\\s+" + name + "\\b"), "interface " + name);
  const members = [];
  for (const line of body.split("\n")) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("//") || trimmed.startsWith("/*") || trimmed.startsWith("*")) continue;
    const cut = trimmed.search(/[(:?]/);
    if (cut < 0) fail("interface " + name + " line has no member marker: " + trimmed);
    const head = trimmed.slice(0, cut).replace(/\breadonly\b/g, "").trim();
    const id = head.match(/^([A-Za-z_$][\w$]*)$/);
    if (!id) fail("interface " + name + " member is not a name: " + trimmed);
    members.push(id[1]);
  }
  return members;
}

function functionNameLiterals(dts) {
  const found = /export\s+type\s+FunctionName\s*=/.exec(dts);
  if (!found) fail("missing export type FunctionName");
  const start = found.index + found[0].length;
  const end = dts.indexOf(";", start);
  if (end < 0) fail("FunctionName has no ';'");
  return [...dts.slice(start, end).matchAll(/"([^"\\]*)"/g)].map((m) => m[1]);
}

function codeEntries(dts) {
  const body = braceBody(dts, /export\s+declare\s+const\s+CODE\b/, "CODE");
  const entries = [];
  for (const line of body.split("\n")) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    const found = trimmed.match(/^(?:readonly\s+)?([A-Za-z_$][\w$]*)\s*:\s*(-?\d+)\s*;?$/);
    if (!found) fail("CODE line is not a number member: " + trimmed);
    entries.push([found[1], Number(found[2])]);
  }
  return entries;
}

async function main() {
  const wasmPath = process.argv[2];
  if (!wasmPath) fail("usage: node tools/wasm-replay/check-types.mjs <path of the .wasm file>");

  const jsText = readFileSync(jsPath, "utf8");
  const dtsText = readFileSync(dtsPath, "utf8");

  for (const line of jsText.split("\n")) {
    if (line.startsWith("export {") || line.startsWith("export default")) {
      fail("unsupported export form: " + line);
    }
  }

  const valueExports = [...jsText.matchAll(valueExportRe)].map((m) => m[1]);
  const ns = await import(pathToFileURL(jsPath).href);
  sameList("value exports of wasm/js/psychro.js and Object.keys(import)", valueExports, Object.keys(ns));

  const declarations = [...dtsText.matchAll(declarationRe)].map((m) => ({ kind: m[1], name: m[2] }));
  const valueDecls = declarations.filter((d) => valueKinds.has(d.kind));
  if (valueDecls.length !== valueExports.length) {
    fail("value declaration count " + valueDecls.length + " != value export count " + valueExports.length);
  }
  for (const name of valueExports) {
    if (!valueDecls.some((d) => d.name === name)) {
      fail("value export " + name + " has no function, const, let or class declaration");
    }
  }
  for (const decl of valueDecls) {
    if (!valueExports.includes(decl.name)) {
      fail("declaration " + decl.kind + " " + decl.name + " is not a value export");
    }
  }

  const bytes = readFileSync(wasmPath);
  const psy = await ns.load(bytes);
  const names = functionNameLiterals(dtsText);
  if (names.length !== 45) fail("FunctionName has " + names.length + " string literals, expected 45");
  sameList("FunctionName string literals and psy.names", names, [...psy.names]);

  sameList(
    "interface Psychro members and Object.keys(psy)",
    interfaceMembers(dtsText, "Psychro"),
    Object.keys(psy),
  );
  if (!psy.functions.sat_vap_pres) fail("loaded module has no function sat_vap_pres");
  sameList(
    "interface FunctionInfo members and Object.keys(psy.functions.sat_vap_pres)",
    interfaceMembers(dtsText, "FunctionInfo"),
    Object.keys(psy.functions.sat_vap_pres),
  );

  const declaredCode = codeEntries(dtsText);
  const runtimeCode = Object.entries(ns.CODE);
  if (declaredCode.length !== runtimeCode.length) {
    fail("CODE length " + declaredCode.length + " != " + runtimeCode.length);
  }
  for (let i = 0; i < declaredCode.length; i++) {
    const [declaredKey, declaredValue] = declaredCode[i];
    const [runtimeKey, runtimeValue] = runtimeCode[i];
    if (declaredKey !== runtimeKey || declaredValue !== runtimeValue) {
      fail("CODE " + declaredKey + "=" + declaredValue + " != module " + runtimeKey + "=" + runtimeValue);
    }
  }

  const pkg = JSON.parse(readFileSync(pkgPath, "utf8"));
  if (pkg.private !== true) fail("package.json private is not true");
  if (pkg.name !== "@ricemath/psychro") fail("package.json name is " + JSON.stringify(pkg.name));
  if (pkg.type !== "module") fail("package.json type is " + JSON.stringify(pkg.type));
  if (Object.hasOwn(pkg, "dependencies")) fail("package.json has a dependencies field");

  console.log(
    "types check: " + valueExports.length + " exports, " +
      declarations.length + " declarations, " + names.length + " names match",
  );
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
