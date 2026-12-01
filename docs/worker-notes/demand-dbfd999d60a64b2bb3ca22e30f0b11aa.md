Investigate the reported C thread-test lint failures and preserve its concurrency coverage.
Read repository scope and gate configuration before making the smallest repair.
Run the C checks, then the complete project gate; leave generated STATUS.md unchanged.
Do not write Git metadata; the launcher snapshots the working tree.
CodeGraph has no C symbols indexed; inspected the named test directly. Replaced padding-sensitive struct comparison with field comparisons, removed an unnecessary feature macro, and passed stable thread IDs; next run focused C lint and execution.
Focused thread-test clang-tidy and strict GCC checks pass. The full gate exposes the same lint debt in replay.c, smoke.c, and example.c; repair those C callers without changing checks or tolerances.
The thread runtime passes 1,200,000 comparisons. Applied C lint repairs across all four callers; replay now checks integer conversion errors with strtol. Formatting tool unavailable, so normalize the touched blocks before rerunning the gate.
Split replay inverse and unit checks into helpers to satisfy cognitive-complexity lint without suppressions. All original validation formulas remain; the full gate is running again.
clang-tidy now passes all C files. Fixed cppcheck scope/precedence findings and retained the pthread-required callback signature; rerunning the complete gate.
A gate retry hit a transient self-test copy failure when the CodeGraph lock disappeared. No code failure at that step; retrying unchanged to complete validation.
The retry passed C lint (clang-tidy and cppcheck), JavaScript/Python/shell lint, and the first Rust suites. Full fixture, C runtime, and Go checks continue.
Rust default/no_std tests, embedded builds, spec checking (10,404 rows), docs, and initial WebAssembly checks pass. Waiting for final C runtime and Go checks; STATUS.md has no diff.
All C runtime checks pass: 10,404 f64 plus 86 f32 rows, 1,200,000 threaded calls, and documented examples. Gate reached Go but its default cache is read-only; rerun with writable temporary Go/linter caches.
The cache-adjusted gate again passes all Rust, WebAssembly, C replay, and C thread checks. Source changes are complete; final Go validation is next.
Go build/vet and formatting pass. Staticcheck also needs a writable cache; set XDG_CACHE_HOME alongside the Go and golangci caches and rerun without repository configuration changes.
With writable caches, focused staticcheck and golangci-lint pass (0 issues). The complete gate is at the final Go race tests, benchmarks, and cross builds.
- 2026-12-01T15:44:04Z launcher: no commit for 60 s; 421 s elapsed. Files changed so far: capi/examples/example.c, capi/tests/replay.c, capi/tests/smoke.c, capi/tests/threads.c, docs/worker-notes/demand-dbfd999d60a64b2bb3ca22e30f0b11aa.md, go/internal/libm/pow.go.
Go race tests and one-shot benchmarks pass. Final cross builds are still compiling against the fresh temporary cache; no source changes needed.
Complete: tools/gate.sh exits 0 with GATE GREEN using writable temporary caches; all C lint/runtime, Rust, WebAssembly, Go race/lint, and cross-build checks pass. STATUS.md unchanged; changes left on disk for launcher commits.
