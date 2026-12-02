I will add the isolated, unpublished pyo3 binding package and its own lockfile.
I will reuse the shared function table and match ctypes calls, metadata, and errors.
I will add the specified gate step and validate the focused package and full gate.
The launcher owns commits; fixtures, core implementation, and root lockfile stay unchanged.
- 2026-12-02T12:34:57Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-d26c8d9d4b504d1c88d70bcdade57fc9.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/call.rs, python/pyo3/src/errors.rs, python/pyo3/src/lib.rs, tools/lint/check_lints.py.
Added package, calls, exception metadata, fixture comparisons, and gate integration; checking compiler and lint diagnostics next.
Clippy passes; focused wheel build is running. Corrected strict Python lint handling and proceeding to runtime parity tests.
First runtime check exposed exception base layout incompatibility; constructing subclasses from PsychroError before adding builtin bases and rerunning parity checks.
Exception inheritance now imports correctly. Fixed generic mapping key iteration; running sampled calls and lint checker before the full gate.
Sampled results and errors agree; adjusted coverage for conversion functions with fewer than 20 rows. Full gate started; simplifying repeated exception registration.
Full gate is passing through core Rust tests; focused pyo3 step is being timed after compacting repeated registration and dispatch.
Verified missing python3, Python.h, and maturin paths: one specific SKIPPED line each, ending GATE GREEN.
Focused pyo3 step passed in 48.04 seconds (five tests in 0.41 seconds). All three missing-tool/header skip paths also passed.
All core Rust and no_std checks passed so far; gate continues through cross-platform checks. Package API and lock allowance checks pass.
Confirmed root Cargo.lock is byte-for-byte unchanged and root Cargo.toml adds only the exclusion. Added explicit NaN and domain-error parity cases.
Full gate passed specs, packaging, wasm fixture replay, and C replay. Tightened exception context plumbing without changing public metadata.
Full gate stopped at Go staticcheck because its default cache is read-only in this sandbox; rerunning with XDG_CACHE_HOME under target/cache.
Rerun uses only writable cache locations; all requested package files are present, isolated lockfile remains offline, and no protected files changed.
Additional checks passed for MappingProxyType input, unrounded Python float to binary32, frozen FunctionInfo, and wheel stub/py.typed contents.
Writable-cache gate rerun continues through aarch64 replay; final review found the package code and stubs consistent with requested API, with root dependency isolation preserved.
Final lint checker and its self-test pass; cached gate rerun has repeated successful Rust, specs, wasm, and C validation and is approaching Go checks.
- 2026-12-02T12:45:34Z launcher: no commit for 60 s; 787 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-d26c8d9d4b504d1c88d70bcdade57fc9.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/ricemath_psychro_pyo3.pyi, python/pyo3/src/call.rs, python/pyo3/src/errors.rs, python/pyo3/src/lib.rs, python/pyo3/tests/test_call.py, python/pyo3/tests/test_package.py, tools/gate.sh, tools/lint/check_lints.py.
Go staticcheck and golangci-lint now pass (0 issues) with writable caches; Go race-detector tests also passed. Waiting for cross builds and final Python steps.
- 2026-12-02T12:47:05Z launcher: no commit for 61 s; 879 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-d26c8d9d4b504d1c88d70bcdade57fc9.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/ricemath_psychro_pyo3.pyi, python/pyo3/src/call.rs, python/pyo3/src/errors.rs, python/pyo3/src/lib.rs, python/pyo3/tests/test_call.py, python/pyo3/tests/test_package.py, tools/gate.sh, tools/lint/check_lints.py.
Go lint, race tests, benchmarks, and cross builds passed. Added an explicit frozen FunctionInfo constructor and stub signature during final public API review.
COMPLETE: full tools/gate.sh exited 0 with final line GATE GREEN using writable Go cache overrides; 210 ctypes tests and five pyo3 tests passed. Focused pyo3 step measured 48.04 seconds. Root Cargo.lock and fixtures are unchanged; launcher owns commits.
