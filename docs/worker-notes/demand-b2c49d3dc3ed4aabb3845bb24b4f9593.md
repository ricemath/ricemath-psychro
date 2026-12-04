Inspect the merged error-code regression tests and mutation report.
Verify the NoConvergence survivor through the permitted test scope.
Run focused tests, mutation checks when available, and the project gate.
Keep production code and generated files unchanged.
Merged boundary tests and equivalence report already exist; checking reachability and rerunning focused and mutation validation.
Focused boundary tests pass: 2 tests, 0.00 seconds. Source confirms only bounded 200-iteration production bisections can create NoConvergence; mutation sweep is running.
First mutation sweep completed in 53 seconds: 25 caught, 1 equivalent survivor, no timeouts. Project gate is running; no production fix is needed.
Gate passed formatting and Rust lint checks and reached C checks; second requested mutation sweep started.
- 2026-12-04T06:46:39Z launcher: no commit for 60 s; 214 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, benches/batch.rs, docs/benchmarks.md, docs/guide/wet-bulb-from-relative-humidity.md, docs/sverif/dod.md, docs/worker-notes/demand-b2c49d3dc3ed4aabb3845bb24b4f9593.md, src/batch.rs, src/lib.rs, tests/batch.rs.
Second mutation sweep completed in 67 seconds: 25 caught, the same equivalent survivor, no timeouts; updated the report with revalidation evidence. Gate reached workspace tests.
Gate continues through workspace tests with no failure observed; focused tests and both mutation sweeps are complete.
Workspace tests passed; gate continues through no-default-feature and cross-target validation. No failure observed.
No-default-feature and Cortex-M checks passed; SIMD and remaining cross-target gate checks continue. No code changes needed.
Cross-target, spec, documentation, Wasm and native C fixture checks passed; gate continues into final language checks.
Gate stopped at Go staticcheck because its default cache is read-only; rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under ignored target/.
Full gate rerun is active with writable tool caches; mutation report and tests remain unchanged apart from validation evidence.
Gate rerun has passed workspace and Cortex-M checks again; remaining validation continues with writable caches.
