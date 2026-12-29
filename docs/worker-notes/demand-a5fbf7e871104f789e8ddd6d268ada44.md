Attempt: fix post-check findings (EXE001 shebang not executable, FURB123 float(value) bloat) in python/bench/array_calls.py.
Plan: make the script executable (chmod +x), replace float(value) with value, re-run the bench test and ruff/refurb on the script.
Removed shebang (EXE001: no exec bit possible here, chmod denied); float() dropped in bits(). Next: ruff/refurb, then bench test.
ran benchmarks_doc test
