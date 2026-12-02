Read repository guidance and the existing pyo3 implementation.
Fix reported static typing issues and reduce changed code to the 400-line budget.
Preserve the public binding API and validate focused tests, then tools/gate.sh.
Fixed AST type narrowing and optional lint-table handling; removed duplicate assertion helpers and checked stub exports with Vulture.
Static checks pass; simplified the binding dispatch to share f64/f32 logic and removed the unrequested metadata constructor to meet the line budget. Focused build/tests are running.
- 2026-12-02T12:51:55Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-12a78ef5b8cf4956a2ffd20b4a68ab03.md, docs/worker-notes/demand-ac1bef6173374869ae0bc427a7462963.md, docs/worker-notes/demand-c50108509fa7432b98f744dc0523103d.md, docs/worker-notes/demand-d26c8d9d4b504d1c88d70bcdade57fc9.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/ricemath_psychro_pyo3.pyi, python/pyo3/src/call.rs, python/pyo3/src/errors.rs, python/pyo3/src/lib.rs, python/pyo3/tests/test_call.py.
Focused checks passed (5 tests, 34 seconds). Full gate is running with writable Go cache paths; core and binding lint checks pass.
Full gate passed Rust fixtures, doctests, no_std and aarch64 checks so far; remaining stages include C, Go and the final Python package step.
Reduced redundant metadata AST checks and sample-count bookkeeping while keeping signature, fixture coverage and public error checks; static checks remain green.
Gate stopped at staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME inside target; no source failure was reported.
Verified all missing-tool skip branches. Final package source was reduced further by using one consistent exception declaration per class.
Focused pyo3 step passed in 41.11 seconds (5 tests in 0.51 seconds); skip branches for python3, Python.h and maturin all passed. Root lockfile, fixtures, specs and generated STATUS.md are unchanged.
Final package is 392 physical lines excluding Cargo.lock; Ruff, Pyright, Vulture and whitespace checks pass. Full gate has passed its repeated aarch64 and spec checks.
Repeated gate reached Go static analysis with the cache fix; all Rust, C, wasm, documentation and package checks completed successfully.
Go static analysis passed with zero issues using the writable cache; waiting for race tests, cross builds and final Python steps.
Go race tests passed; gate is finishing benchmarks, cross builds and Python checks.
Go race tests and benchmarks passed; cross builds are still running. No additional source changes are needed.
Full gate exposed --select ALL overriding S101 ignores. Restored one shared verify helper across both tests; reran the exact lint command before restarting the gate.
Exact gate Ruff command now passes, as do Pyright and Vulture. Restarted full gate with all cache overrides and the shared test helper.
Final package remains within 400 lines (397 excluding lock); exact gate lint passes. Gate rerun passed Rust and no_std and reached aarch64.
- 2026-12-02T13:02:29Z launcher: no commit for 60 s; 875 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-12a78ef5b8cf4956a2ffd20b4a68ab03.md, docs/worker-notes/demand-ac1bef6173374869ae0bc427a7462963.md, docs/worker-notes/demand-c50108509fa7432b98f744dc0523103d.md, docs/worker-notes/demand-d26c8d9d4b504d1c88d70bcdade57fc9.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/ricemath_psychro_pyo3.pyi, python/pyo3/src/call.rs, python/pyo3/src/errors.rs, python/pyo3/src/lib.rs, python/pyo3/tests/test_call.py.
Latest gate passed aarch64, spec, documentation, wasm and C checks; waiting for the remaining release, Go and Python steps.
Gate passed Go, exact Python lint and 210 ctypes tests; final pyo3 wheel build and binding tests are running.
Complete: full tools/gate.sh exited 0 with final line GATE GREEN; all five final pyo3 tests passed in 0.19 seconds. Pyright, Vulture, exact Ruff, skip branches and whitespace checks pass; focused step measured 41.11 seconds.
