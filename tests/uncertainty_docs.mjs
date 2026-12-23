// Given user pages, when read, then plain calls lead and scalar forms explain warnings.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
test('plain calls precede the separate uncertainty sections', () => {
  const guide = read('docs/guide/numbers-with-an-uncertainty.md');
  assert.equal([...guide.matchAll(/^## (.+)$/gm)][1][1], 'Without uncertainty nothing changes');
  for (const path of ['README.md', 'docs/guide/numbers-with-an-uncertainty.md']) {
    const text = read(path);
    assert.ok(text.indexOf('si::sat_vap_pres(25.0)') < text.indexOf('si::sat_vap_pres_u('));
    assert.match(text, /nothing more to install/);
    assert.match(text, /speed/);
  }
  assert.match(read('docs/guide/index.md'), /\]\(numbers-with-an-uncertainty.md\)/);
});
test('all scalar functions name measured forms, limits, corners and jumps', () => {
  const text = read('docs/pages/functions.md');
  const names = new Set(['si', 'ip'].flatMap(unit =>
    [...read(`src/${unit}.rs`).matchAll(/^pub fn (\w+)/gm)].map(m => m[1])));
  assert.equal(names.size, 45);
  for (const name of names) {
    const section = text.split(`### ${name}\n`)[1]?.split(/^### /m)[0];
    assert.ok(section, name);
    for (const marker of [`\`${name}_u\``, 'Limits:', 'Corners:', 'Jumps:']) {
      assert.ok(section.includes(marker), `${name}: ${marker}`);
    }
  }
  assert.match(text, /Batch functions take plain numbers only/);
});
test('guide gives usable warnings and first-order correlation rules', () => {
  const guide = read('docs/guide/numbers-with-an-uncertainty.md');
  for (const word of ['near_limit', 'unavailable', 'first order', 'positive', 'std_dev', 'larger +/-']) {
    assert.ok(guide.includes(word), word);
  }
});
