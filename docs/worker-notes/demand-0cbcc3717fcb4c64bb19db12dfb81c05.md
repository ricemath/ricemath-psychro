Plan: clear the 77 ruff v1 findings in tests/test_bdd_f32_fixture_replay.py, behaviour unchanged, and drop its ruff-baseline pair.
tools/lint/baseline.txt has no entry for this Python file (it counts only non-Python markers), so it stays as is.
- ruff reproduces 77 findings; test_bdd_portable_math.py imports this module (context, ROOT, inventory, replay, f32_replayed, f64_and_inventory). Next: rewrite the file.
