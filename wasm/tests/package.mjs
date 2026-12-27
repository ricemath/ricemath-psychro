/* Test of the npm package @ricemath/psychro from an `npm pack` tarball.
 * Run wasm/build-npm.sh first, then: node --test wasm/tests/package.mjs
 * Node standard library and the npm command only; no network (npm install --offline).
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const pkgDir = path.join(root, "wasm", "js");
const pkg = JSON.parse(readFileSync(path.join(pkgDir, "package.json"), "utf8"));
const temp = mkdtempSync(path.join(tmpdir(), "psychro-npm-"));
const npmEnv = { ...process.env, npm_config_cache: path.join(temp, "npm-cache"), npm_config_update_notifier: "false" };
let packed;
let installed;

function npm(args, cwd) {
  return execFileSync("npm", args, { cwd, env: npmEnv, encoding: "utf8", timeout: 50000 });
}

// First good SI row of the oracle fixture of t_kelvin_from_t_celsius with input 0.0:
// 0 + 273.15 is exact in binary64, so the recorded f64 value is compared bit for bit.
function fixtureRow() {
  const file = path.join(root, "tests", "fixtures", "oracle", "t_kelvin_from_t_celsius.jsonl");
  for (const line of readFileSync(file, "utf8").split("\n")) {
    if (!line.trim()) continue;
    const row = JSON.parse(line);
    if (row.header || row.variant !== "si" || Object.hasOwn(row, "error")) continue;
    if (Number(row.inputs.t_celsius) === 0) return row;
  }
  throw new Error("no si row with t_celsius 0.0 in the oracle fixture");
}

before(() => {
  for (const f of ["psychro.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(existsSync(path.join(pkgDir, f)), "wasm/js/" + f + " is missing: run wasm/build-npm.sh first");
  }
  for (const f of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.equal(
      readFileSync(path.join(pkgDir, f), "utf8"),
      readFileSync(path.join(root, f), "utf8"),
      "wasm/js/" + f + " must match the repository root",
    );
  }
  const packDir = path.join(temp, "pack");
  mkdirSync(packDir);
  const out = npm(["pack", "--json", "--pack-destination", packDir], pkgDir);
  packed = JSON.parse(out)[0];
  const app = path.join(temp, "app");
  mkdirSync(app, { recursive: true });
  writeFileSync(path.join(app, "package.json"), JSON.stringify({ name: "psychro-npm-test", private: true, type: "module" }));
  npm(["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", path.join(packDir, packed.filename)], app);
  installed = path.join(app, "node_modules", "@ricemath", "psychro");
});

after(() => rmSync(temp, { recursive: true, force: true }));

test("package.json: no private key, version of the root Cargo.toml, files list", () => {
  assert.equal(Object.hasOwn(pkg, "private"), false);
  const cargo = readFileSync(path.join(root, "Cargo.toml"), "utf8").match(/^version\s*=\s*"([^"]+)"/m);
  assert.ok(cargo, "root Cargo.toml has a version line");
  assert.equal(pkg.version, cargo[1]);
  for (const f of ["psychro.js", "psychro.d.ts", "psychro.wasm", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(pkg.files.includes(f), "files lists " + f);
  }
  assert.equal(pkg.name, "@ricemath/psychro");
  assert.deepEqual(pkg.publishConfig, { access: "public" });
});

function rootCargoField(field) {
  const cargo = readFileSync(path.join(root, "Cargo.toml"), "utf8");
  const m = cargo.match(new RegExp("^" + field + '\\s*=\\s*"([^"]+)"', "m"));
  assert.ok(m, "root Cargo.toml has a " + field + " line");
  return m[1];
}

test("package.json repository.url is git+ and the root Cargo.toml repository with .git", () => {
  const repo = rootCargoField("repository");
  assert.equal(pkg.repository?.url, "git+" + repo + ".git", "field repository.url must be git+" + repo + ".git");
  assert.equal(pkg.repository?.directory, "wasm/js", "field repository.directory must be wasm/js");
});

test("package.json homepage starts with the ricemath.com site and bugs.url with the root Cargo.toml repository", () => {
  const repo = rootCargoField("repository");
  const site = "https://ricemath.com/psychro/";
  assert.ok(typeof pkg.homepage === "string" && pkg.homepage.startsWith(site), "field homepage must start with " + site);
  assert.ok(typeof pkg.bugs?.url === "string" && pkg.bugs.url.startsWith(repo), "field bugs.url must start with " + repo);
});

test("package.json version equals the root Cargo.toml version and keywords are present", () => {
  assert.equal(pkg.version, rootCargoField("version"), "field version must equal the root Cargo.toml version");
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, "field keywords must be a non-empty list");
});

test("no file of the installed package names ricemath-psychro-rust", () => {
  for (const name of packed.files.map((f) => f.path)) {
    const text = readFileSync(path.join(installed, name), "utf8");
    assert.ok(!text.includes("ricemath-psychro-rust"), "file " + name + " must not name ricemath-psychro-rust");
  }
});

test("tarball holds the .wasm file and nothing outside the files list", () => {
  const names = packed.files.map((f) => f.path).sort();
  assert.ok(names.includes("psychro.wasm"), "tarball lists psychro.wasm");
  // npm always adds package.json.
  const allowed = new Set([...pkg.files, "package.json"]);
  for (const name of names) assert.ok(allowed.has(name), "file outside the files list: " + name);
  assert.deepEqual(names, [...allowed].sort());
});

test("packed npm package licence files match the repository root", () => {
  for (const name of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.deepEqual(
      readFileSync(path.join(installed, name)),
      readFileSync(path.join(root, name)),
      name + " in the installed package matches the repository root",
    );
  }
});

test("load() with no argument and load(bytes) from the installed package", async () => {
  const mod = await import(pathToFileURL(path.join(installed, "psychro.js")).href);
  const row = fixtureRow();
  const inputs = { t_celsius: Number(row.inputs.t_celsius) };
  const fromFile = await mod.load();
  const got = fromFile.call("t_kelvin_from_t_celsius", "si", inputs);
  assert.ok(Object.is(got.t_kelvin, row.expected_f64.t_kelvin), "load() value equals the fixture");
  const fromBytes = await mod.load(readFileSync(path.join(installed, "psychro.wasm")));
  const again = fromBytes.call("t_kelvin_from_t_celsius", "si", inputs);
  assert.ok(Object.is(again.t_kelvin, row.expected_f64.t_kelvin), "load(bytes) value equals the fixture");
  assert.deepEqual([...fromFile.names], [...fromBytes.names]);
});

test("the package is importable by its name", async () => {
  const probe = path.join(installed, "..", "..", "..", "probe.mjs");
  writeFileSync(probe, 'import { load } from "@ricemath/psychro";\nconst p = await load();\nconsole.log(p.names.length);\n');
  const out = execFileSync(process.execPath, [probe], { encoding: "utf8", timeout: 20000 });
  assert.equal(out.trim(), "45");
});
