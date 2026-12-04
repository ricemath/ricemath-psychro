Continue the retained SVERIF implementation and preserve its acceptance criteria.
Read PLAN.md, STATUS.md and the verification documents before changing tests.
Resolve the reported lint exception in tests/sverif.rs without changing protected implementation paths.
Run focused SVERIF tests and the gate with run-local temporary and cache directories.
Removed the exception provisionally: lint count passes, but compilation confirms the private shared replay helper is unused; checking the authorized lint policy before finalizing. Gate prerequisites are available here.
Confirmed baseline.txt requires each new exception to add its line in the same change. Registered the existing SVERIF shared-helper exception; protected source and helpers remain unchanged. Focused tests passed (2 tests, 2.38 seconds).
Lint standard, its self-test, workspace Clippy and formatting now pass in the full gate. Updated the report and follow-up text to record F5 as resolved; gate is progressing through binding checks.
All lint stages passed; the full gate is compiling and running workspace tests. Confirmed all 134 checklist IDs remain in the report and the grade/footer is preserved.
Workspace compilation completed; numerical bounds, fixture replays, f32 contracts, domain errors and early property suites pass. Waiting for remaining workspace and cross-target checks.
Workspace tests and 199 core doctests pass, including both SVERIF tests in 2.73 seconds; gate is now validating no_std and architecture-specific builds.
The full gate continues through no_std and cross-target validation; no new failure has been reported. Keeping the existing implementation unchanged.
Cortex-M library/static-library builds, forced scalar batch tests and AArch64 Clippy/no_std builds pass. AArch64 batch tests and doctests under QEMU are next.
AArch64 QEMU tests and 199 doctests passed; spec checker validated 45 specs. Documentation builds passed and the gate is checking generated validation output before wasm/binding replays.
Wasm replay passed 10,404 rows and JS smoke passed 236 checks. C replay/thread/header checks passed; gate reached Go validation after release metadata checks.
Go build/vet and formatting checks passed; staticcheck and golangci-lint are running with the requested isolated temporary/cache directories. No new failures.
Go static analysis passed; race-detector tests and one-pass benchmarks are running. Waiting for completion before updating gate evidence in the report.
Go race tests and benchmark pass completed; cross builds are running for Linux/macOS ARM64, Windows, WebAssembly and s390x. Gate remains free of new failures.
- 2026-12-04T06:52:41Z launcher: no commit for 60 s; 676 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-86ecdce46caa48e997d6fb8b9bd302e2.md, tools/lint/baseline.txt.
