"""Run every example on the uncertainty guide with the existing example runners."""
from __future__ import annotations

import re
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> None:
    """Extract executable blocks, require output, and compare each actual result."""
    runner = runpy.run_path(str(ROOT / 'tools/check_examples.py'))
    path = ROOT / 'docs/guide/numbers-with-an-uncertainty.md'
    text = path.read_text()
    blocks = []
    pattern = re.compile(r'^```(\w+) run\n(.*?)^```\s*\n```text output\n(.*?)^```', re.M | re.S)
    for i, match in enumerate(pattern.finditer(text)):
        tag, code, expected = match.groups()
        if tag not in runner['NATIVE']:
            raise ValueError(f'no native runner for {tag}')
        blocks.append(runner['Block'](path, tag, tag, 'Guide',
                      text.count('\n', 0, match.start()) + 1, code, expected, i))
    if len(blocks) != len(re.findall(r'^```\w+ run$', text, re.M)):
        raise ValueError('every run block needs an immediately following text output block')
    if not blocks:
        raise ValueError('guide has no executable examples')
    runner['WORK'].mkdir(parents=True, exist_ok=True)
    runner['run_native'](blocks)
    for block in blocks:
        print(f'{block.tag}:{block.line}: {block.result} {block.detail}')
    if any(block.result != 'PASS' for block in blocks):
        raise SystemExit(1)


if __name__ == '__main__':
    main()
