# Worker notes demand-b50c5dd0
Plan: fix review findings: remove noqa from tools/check_examples.py (lint fails), use os.environ.copy() (FURB123),
and cut function count from 15 to 12 or fewer by merging small helpers. Then run checker and gate.
- noqa already removed; now inlining wait, cargo_build, go_module, parse, sentences, numbers_match to reach 12 funcs.
- checker and self test pass after refactor; running full gate.
- fixed ruff E501 and C901 in checker; rerunning gate.
