# demand-b50c5dd0 notes
Gate fails: check_lints rejects "# noqa" in tools/check_examples.py.
Plan: remove noqa comments (refactor if lint then complains), rerun gate.
- replaced parse with Parser class, subprocess with posix_spawn helper (repo precedent in check_lints)
- checker PASS 10/10, self test PASS; running full gate next
