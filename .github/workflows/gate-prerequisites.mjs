// Regression tests for the prerequisite check at the start of tools/gate.sh.
// Run: node --test .github/workflows/gate-prerequisites.mjs
// A missing required tool or Rust target must fail the gate with its name and must not be skipped.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, renameSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';

const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'aarch64-unknown-linux-gnu'];
// Stand-in tools: the list of tools that tools/gate.sh requires before it builds.
const tools = ('python3 cargo rustup gcc g++ cc c++ clang-tidy cppcheck node tsc ruff go gofumpt goimports ' +
  'staticcheck golangci-lint maturin nm Rscript R find sort grep awk diff javac java javadoc dotnet ' +
  'qemu-aarch64-static aarch64-linux-gnu-gcc dirname').split(' ');

const temp = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
const bin = join(temp, 'bin');
const inc = join(temp, 'include');
mkdirSync(bin);
mkdirSync(inc);
writeFileSync(join(inc, 'Python.h'), '');
for (const tool of tools.filter(t => t !== 'rustup')) {
  let command = 'exit 0';
  if (['dirname', 'grep'].includes(tool)) command = `exec /usr/bin/${tool} "$@"`;
  if (tool === 'python3') command = `printf '%s\\n' '${inc}'`;
  writeFileSync(join(bin, tool), `#!/bin/bash\n${command}\n`, { mode: 0o755 });
}
writeFileSync(join(bin, 'rustup'), '#!/bin/bash\nprintf "%s\\n" "$GATE_TEST_TARGETS"\nexit "${GATE_TEST_RUSTUP_STATUS:-0}"\n', { mode: 0o755 });

const run = (installed, extra = {}) => spawnSync('/bin/bash', ['tools/gate.sh', '--check-prerequisites'], {
  env: { ...process.env, HOME: temp, PATH: bin, GATE_TEST_TARGETS: installed.join('\n'), ...extra },
  encoding: 'utf8', timeout: 5000,
});
const failed = (result, message) => {
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.match(result.stdout + result.stderr, message);
  // A missing prerequisite must fail, never be skipped.
  assert.doesNotMatch(result.stdout + result.stderr, /SKIP/);
};

test.after(() => rmSync(temp, { recursive: true, force: true }));

// Given each required target is missing, when the gate starts, then it fails clearly (3 cases).
for (const target of targets) {
  test(`missing Rust target ${target}`, () => {
    failed(run(targets.filter(t => t !== target)), new RegExp(`required Rust target '${target}' is not installed`));
  });
}

// Given rustup fails, when the gate starts, then listing failure cannot pass.
test('rustup listing failure', () => {
  failed(run(targets, { GATE_TEST_RUSTUP_STATUS: '1' }), /cannot list installed Rust targets/);
});

// Given tsc is outside PATH, when shared tools are searched, then target checks run.
// Given tsc is absent from both locations, when the gate starts, then it fails clearly.
test('tsc in shared tools, then absent', () => {
  const sharedBin = join(temp, '.local/share/ricemath-js-tools/node_modules/.bin');
  mkdirSync(sharedBin, { recursive: true });
  renameSync(join(bin, 'tsc'), join(sharedBin, 'tsc'));
  failed(run(targets.slice(1)), /required Rust target 'thumbv7em-none-eabihf' is not installed/);
  rmSync(join(sharedBin, 'tsc'));
  failed(run(targets), /required tool 'tsc' is not installed/);
  writeFileSync(join(bin, 'tsc'), '#!/bin/bash\nexit 0\n', { mode: 0o755 });
});

// Given a required tool is missing, when the gate starts, then it fails clearly.
test('missing tool gcc', () => {
  rmSync(join(bin, 'gcc'));
  failed(run(targets), /required tool 'gcc' is not installed/);
});
