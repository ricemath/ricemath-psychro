// Build the Google Sheets pilot script file.
// Usage: node sheets/build.mjs WASM_FILE OUT_FILE
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const [wasmPath, outPath] = process.argv.slice(2);
if (!wasmPath || !outPath) {
  console.error("usage: node sheets/build.mjs WASM_FILE OUT_FILE");
  process.exit(2);
}
const wasm = readFileSync(wasmPath);
const template = readFileSync(resolve(here, "template.js"), "utf8");

// Same formula as RM_PSY_case_ in template.js.
const cases = [];
for (let n = 0; n < 200; n++) cases.push([-90 + n * 0.85, (n % 21) / 20, 60000 + n * 350]);

const { load } = await import(pathToFileURL(resolve(here, "../wasm/js/psychro.js")).href);
const psy = await load(wasm);
const view = new DataView(new ArrayBuffer(8));
let expected = "";
for (const [t_dry_bulb, rel_hum, pressure] of cases) {
  const r = psy.call("hum_ratio_from_rel_hum", "si", { t_dry_bulb, rel_hum, pressure });
  view.setFloat64(0, r.hum_ratio);
  expected += view.getUint32(0).toString(16).padStart(8, "0") + view.getUint32(4).toString(16).padStart(8, "0");
}

const fill = (text, key, value) => {
  if (!text.includes(key)) throw new Error("template has no " + key);
  return text.split(key).join(value);
};
let out = fill(template, "__WASM_BASE64__", wasm.toString("base64"));
out = fill(out, "__EXPECTED_HEX__", expected);
out = fill(out, "__WASM_BYTES__", String(wasm.length));
// The size field has a fixed width, so the size of the file does not change when it is filled in.
const withSize = (n) => out.split("__FILE_BYTES__").join(String(n).padStart(9, "0"));
out = withSize(withSize(0).length);
if (Buffer.byteLength(out) !== out.length) throw new Error("script file must be ASCII");
mkdirSync(dirname(resolve(outPath)), { recursive: true });
writeFileSync(outPath, out);
