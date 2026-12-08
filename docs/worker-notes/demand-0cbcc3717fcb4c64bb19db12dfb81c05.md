Plan: clear the 77 ruff v1 findings in tests/test_bdd_f32_fixture_replay.py, behaviour unchanged, and drop its ruff-baseline pair.
tools/lint/baseline.txt has no entry for this Python file (it counts only non-Python markers), so it stays as is.
- ruff reproduces 77 findings; test_bdd_portable_math.py imports this module (context, ROOT, inventory, replay, f32_replayed, f64_and_inventory). Next: rewrite the file.
- 2026-12-08T20:50:09Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- 2026-12-08T20:51:10Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- 2026-12-08T20:52:10Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- 2026-12-08T20:53:11Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- 2026-12-08T20:54:11Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- 2026-12-08T20:55:11Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- 2026-12-08T20:56:12Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- 2026-12-08T20:57:12Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- 2026-12-08T20:58:13Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- 2026-12-08T20:59:13Z launcher: no commit for 60 s; 694 s elapsed. Files changed so far: docs/worker-notes/demand-0cbcc3717fcb4c64bb19db12dfb81c05.md, tests/test_bdd_f32_fixture_replay.py, tools/lint/ruff-baseline.toml.
- steps ran with a pytest_bdd stand-in: all ok except two checks on files this change does not touch (specgen output vs spec/psychro; README lacks 'bit-identical'). Gate running in background.
- tools/gate.sh: GATE GREEN; check_lints.py ok. Done.
