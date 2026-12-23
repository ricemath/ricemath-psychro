// Check packaging metadata and reject invalid copies without changing repository inputs.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const pom = readFileSync('java/pom.xml', 'utf8');
const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
const directory = mkdtempSync(join(tmpdir(), 'psychro-packaging-'));
try {
  const cases = [
    ['valid inputs', pom, workflow, null],
    ['malformed XML', '<project>', workflow, 'pom-well-formed'],
    ['missing metadata', pom.replace(/<name>[^<]*<\/name>/, ''), workflow, 'pom-fields'],
    ['wrong version', pom.replace('<version>', '<version>invalid-'), workflow, 'pom-version'],
    ['manual publication', pom, workflow.replace("github.event_name == 'push'", 'true'),
      'maven-publish-tag'],
    ['unpinned action', pom, workflow.replace(/@[0-9a-f]{40}/, '@main'), 'maven-pin'],
    ['foreign workflow', pom, workflow.replace('actions/checkout@', 'ricemath/other@'),
      'maven-pin'],
  ];
  for (const [name, xml, yaml, rule] of cases) {
    // Given packaging inputs, when checked, then only valid metadata and workflows pass.
    writeFileSync(join(directory, 'pom.xml'), xml);
    writeFileSync(join(directory, 'maven.yml'), yaml);
    const result = spawnSync('python3', ['-I', 'java/check_pom.py',
      join(directory, 'pom.xml'), 'Cargo.toml', join(directory, 'maven.yml')],
    { encoding: 'utf8', timeout: 5000 });
    assert.ifError(result.error);
    assert.equal(result.status, rule === null ? 0 : 1, name);
    assert.ok(`${result.stdout}${result.stderr}`.includes(rule ?? 'check_java_pom: ok'), name);
    console.log(`ok ${name}`);
  }
} finally {
  rmSync(directory, { recursive: true, force: true });
}
