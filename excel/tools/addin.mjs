// Add-in tooling: functions.json from the JSDoc, manifest check, add-in build. Standard library only.
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// ADDIN_ROOT lets the tests point the tool at a scratch copy of the repository layout.
const root = process.env.ADDIN_ROOT ?? resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const at = (...parts) => join(root, ...parts);
const JSON_PATH = "excel/generated/functions.json";
const WASM = "ricemath_psychro_wasm.wasm";
// Files the build writes, relative to the output folder (the repository layout is kept).
export const BUILD_FILES = [
  "excel/src/functions.js",
  "excel/src/engine.js",
  "excel/src/uncertain.js",
  "excel/src/uncertain-engine.js",
  "excel/src/register.js",
  "excel/src/functions.html",
  "excel/generated/functions.json",
  "excel/manifest.xml",
  "wasm/js/psychro.js",
  "wasm/js/forms.js",
  "wasm/js/forms-table.js",
];

function die(message) {
  console.error(`addin: ${message}`);
  process.exit(1);
}

// Text of every @customfunction block of the source files, in file order.
export function parseFunctions(sources) {
  const found = [];
  const block =
    /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g;
  for (const source of sources) {
    for (const match of source.matchAll(block)) {
      const [, body, fn, signature, returnType] = match;
      if (!body.includes("@customfunction")) continue;
      const lines = body.split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const parts = [{ tag: "", text: [] }];
      for (const line of lines) {
        const tag = /^@(\w+)\s*(.*)$/.exec(line);
        if (tag) parts.push({ tag: tag[1], text: [tag[2]] });
        else parts.at(-1).text.push(line);
      }
      const text = (part) => part.text.join(" ").replace(/\s+/g, " ").trim();
      const id = text(parts.find((p) => p.tag === "customfunction") ?? { text: [] });
      const description = text(parts[0]);
      if (!description) die(`${fn}: the block has no description`);
      if (id !== fn.toUpperCase()) die(`${fn}: @customfunction ${id} does not match the name`);
      const names = signature
        .split(",")
        .map((p) => p.split(":")[0].trim().replace(/\?$/, ""))
        .filter(Boolean);
      const documented = parts.filter((p) => p.tag === "param").map(text);
      const parameters = names.map((name, index) => {
        const line = documented[index] ?? "";
        const words = line.split(" ");
        const note = words.slice(1).join(" ");
        if (words[0] !== name || !note) die(`${fn}: @param ${name} has no text`);
        return {
          name,
          description: note,
          type: "number",
          dimensionality: "scalar",
          ...(fn.endsWith("_u") && index >= names.length / 2 ? { optional: true } : {}),
        };
      });
      if (documented.length !== names.length) die(`${fn}: @param count differs from the signature`);
      const matrix = returnType.trim() === "number[][]" || returnType.trim() === "UncertainRows";
      found.push({
        id,
        name: id,
        description,
        parameters,
        result: {
          type: fn.endsWith("_u") ? "any" : "number",
          dimensionality: matrix ? "matrix" : "scalar",
        },
      });
    }
  }
  return found;
}

export function functionsJson() {
  const dir = at("excel/src");
  const files = readdirSync(dir)
    .filter((f) => f.endsWith(".ts"))
    .sort();
  const list = parseFunctions(files.map((f) => readFileSync(join(dir, f), "utf8")));
  const ids = new Set(list.map((f) => f.id));
  if (ids.size !== list.length) die("two functions share an id");
  return `${JSON.stringify({ functions: list }, null, 2)}\n`;
}

function commandFunctionsJson(check) {
  const text = functionsJson();
  if (!check) {
    mkdirSync(at("excel/generated"), { recursive: true });
    writeFileSync(at(JSON_PATH), text);
    return;
  }
  const old = existsSync(at(JSON_PATH)) ? readFileSync(at(JSON_PATH), "utf8") : "";
  const want = text.split("\n");
  const have = old.split("\n");
  for (let i = 0; i < Math.max(want.length, have.length); i++) {
    if (want[i] === have[i]) continue;
    const owner =
      want
        .slice(0, i + 1)
        .reverse()
        .find((l) => l.includes('"id"')) ?? "";
    die(`${JSON_PATH} line ${i + 1} differs (${owner.trim()}): want ${want[i]} have ${have[i]}`);
  }
}

// A light well-formedness check: tags nest and close, attributes are quoted.
function wellFormed(xml) {
  const stack = [];
  const token =
    /<(\/?)([A-Za-z][\w:.-]*)((?:\s+[\w:.-]+="[^"]*")*)\s*(\/?)>|<[?!][^>]*>|<!--[\s\S]*?-->/g;
  const stripped = xml.replace(/<!--[\s\S]*?-->/g, "");
  let last = 0;
  for (const m of stripped.matchAll(token)) {
    if (/</.test(stripped.slice(last, m.index))) return false;
    last = m.index + m[0].length;
    if (!m[2]) continue;
    if (m[4]) continue;
    if (m[1]) {
      if (stack.pop() !== m[2]) return false;
    } else stack.push(m[2]);
  }
  return stack.length === 0 && !/</.test(stripped.slice(last));
}

export function checkManifest(xml, version) {
  const errors = [];
  if (!wellFormed(xml)) errors.push("manifest.xml is not well formed");
  if (!/<Id>[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}<\/Id>/i.test(xml))
    errors.push("Id is not a GUID");
  if (!/<bt:String id="Functions\.Namespace" DefaultValue="PSYCHRO"\s*\/>/.test(xml))
    errors.push("namespace is not PSYCHRO");
  if (!xml.includes(`<Version>${version}.0</Version>`)) errors.push(`Version is not ${version}.0`);
  const urls = [...xml.matchAll(/(?:DefaultValue|resid)="(https:\/\/[^"]+)"/g)].map((m) => m[1]);
  for (const url of urls) {
    const path = new URL(url).pathname.slice(1);
    if (!BUILD_FILES.includes(path)) errors.push(`resource ${url} is not a file the build writes`);
  }
  return errors;
}

function commandCheckManifest() {
  const path = at("excel/manifest.xml");
  if (!existsSync(path)) die("excel/manifest.xml is missing");
  const version = JSON.parse(readFileSync(at("excel/package.json"), "utf8")).version;
  const errors = checkManifest(readFileSync(path, "utf8"), version);
  if (errors.length) die(errors.join("; "));
}

function commandBuild(out) {
  if (!out) die("build needs an output folder");
  const dest = resolve(out);
  const tsc = spawnSync(
    "tsc",
    ["-p", at("excel/tsconfig.json"), "--outDir", dest, "--rootDir", root],
    {
      stdio: "inherit",
    },
  );
  if (tsc.status !== 0) die("tsc failed (is tsc installed?)");
  commandFunctionsJson(true);
  const copy = (from, to) => {
    mkdirSync(dirname(join(dest, to)), { recursive: true });
    copyFileSync(at(from), join(dest, to));
  };
  copy("wasm/js/psychro.js", "wasm/js/psychro.js");
  copy("wasm/js/forms.js", "wasm/js/forms.js");
  copy("wasm/js/forms-table.js", "wasm/js/forms-table.js");
  copy("excel/src/functions.html", "excel/src/functions.html");
  copy(JSON_PATH, JSON_PATH);
  copy("excel/manifest.xml", "excel/manifest.xml");
  const wasm = at("target/wasm32-unknown-unknown/release", WASM);
  if (existsSync(wasm)) copyFileSync(wasm, join(dest, "excel/src", WASM));
  else console.log(`SKIPPED: ${WASM} is not built; the module is not copied`);
  for (const file of BUILD_FILES)
    if (!existsSync(join(dest, file))) die(`build is missing ${file}`);
}

const [command, ...args] = process.argv.slice(2);
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  if (command === "functions-json") commandFunctionsJson(args.includes("--check"));
  else if (command === "check-manifest") commandCheckManifest();
  else if (command === "build") commandBuild(args[0]);
  else die("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
}
