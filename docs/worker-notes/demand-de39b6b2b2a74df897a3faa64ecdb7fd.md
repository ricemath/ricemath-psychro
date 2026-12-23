Implement the optional C uncertainty ABI using the existing Rust propagation API and repository generators.
Preserve the plain C header and existing ABI; add generated wrappers, focused C validation, and later documentation.
Run focused checks followed by tools/gate.sh; record results and any blockers here.
- 2026-12-23T00:03:43Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-de39b6b2b2a74df897a3faa64ecdb7fd.md.
The generator now defines the optional header, measured wrappers, propagation wrappers, and a C replay dispatch table; plain generation remains unchanged.
Added frozen measured layouts and error/note conversions, plus C reference replay for both precisions and both call forms, error preservation, jumps, limits, and thread checks.
Added the later C documentation section, release archive staging, both-header symbol checks, and focused gate commands. The plain header has no edits.
Focused replay passed through both precisions; the exact-input test caught nonzero core gradient entries, so the ABI now zeros those entries explicitly without changing the core. Addressing lint findings and running the full gate.
The focused C test passes, including four threads. Finishing strict Python/C lint and extending null-pointer coverage before the final gate rerun.
Split plain-result and fixture parsing helpers to keep test complexity within the C lint policy; Rust clippy now passes.
Expanded propagation checks to every required pointer, invalid correlations, error preservation across all output arrays, and an explicit corner. Both-header export check confirms 520 exported symbols.
The gate self-test hit a race copying the transient codegraph index; excluded that index beside existing build/VCS exclusions. Added compilation and execution of the new documentation example.
Focused C replay and strict GCC checks pass. Resolving cppcheck scope/nullability observations in the test harness; no runtime wrapper behavior changed.
Added f32 gradient-reference comparisons, required-pointer checks, and bad-standard-deviation preservation. Documentation examples compile and execute in the Node test.
Confirmed the plain header is byte-for-byte identical to dependency head db3831a. Initialized replay storage explicitly for GCC analyzer paths; the latest full gate is running.
Correction: the plain header matches the dependency blob after Git checkout line-ending conversion; git diff reports no change. Removed duplicated gradient-comparison logic to meet C cognitive-complexity limits.
The byte comparison used git-show output truncated by the workspace command wrapper (12,288 bytes); it is not reliable. The direct git diff --exit-code against the dependency is empty and succeeds, confirming no plain-header changes.
The latest gate is past Rust and lint checks. Running the requested real-browser checkout-page smoke check while the full gate continues.
The browser smoke attempt could not import Playwright in the default Python environment; no served page changed in this task. The full gate has passed language lint and is running workspace tests.
All new focused checks remain green; waiting for workspace compilation in the full gate. No core formulas, fixtures, specifications, or plain ABI declarations were changed.
The requested Playwright package is absent from both installed Python and Node environments, so browser smoke cannot run offline. No HTML or served-page behavior changed; C and Node documentation validation passed.
AddressSanitizer/UBSan replay and thread checks pass. Full gate is compiling workspace test targets; strict C lint, Python lint, generated-file checks and targeted documentation checks are green.
Waiting for the full gate workspace build; no further source changes are needed while checks run.
The full gate reached workspace tests and found older error-helper tests treating new kind 6 as unknown. Updating these inventories for new uncertainty kinds 6–8 while preserving every existing kind number.
Updated legacy error-kind tests for the new named kinds, including signed high-bit decoding. Running all C-ABI Rust tests before the final full-gate retry.
All C-ABI Rust tests passed. The full gate retry is running with the corrected legacy expectations.
Full-gate workspace tests are passing, including existing uncertainty seam and covariance tests; continuing through embedded and binding checks.
Workspace suite completed; no_std test suite is progressing without new failures. Keeping the implementation stable during the full validation run.
The Cortex-M no_std static library builds and its 520 exports match both headers. The focused C test also satisfies the under-one-minute runtime limit.
Full gate continues through SIMD build/test coverage; host and ARM C ABI symbol checks and focused runtime checks are green.
SIMD uncertainty tests are passing, including corner and jump cases. No additional edits made during validation.
Full gate reached aarch64 SIMD runtime checks; core, no_std, host SIMD and new C checks remain passing.
All 10,404 fixtures replayed successfully and generated docs/site checks passed. The gate is now validating WebAssembly and language bindings.
The full gate passed native C uncertainty replay/layout checks and both host/ARM symbol comparisons, then advanced to Go and the remaining language bindings.
Gate stopped at Go staticcheck because its default cache is outside writable roots. Retrying the full gate with XDG_CACHE_HOME under /tmp; no product-source change is needed.
Checking Go lint directly with the writable cache while the full gate retries, so any remaining environment issue is identified early.
The gate retry is progressing with caches redirected into writable temporary storage; implementation and generated outputs are unchanged.
Direct Go staticcheck and golangci-lint both pass with the writable cache (0 issues). Full-gate retry remains in progress.
Full gate continues through repeated Rust feature configurations; no additional failures or implementation changes.
Repeated uncertainty suite passed all 14 tests, including its Monte Carlo checks; the full gate continues.
Full gate is running Rust documentation tests after passing the repeated runtime suites; no new failures.
All 554 Rust documentation tests passed. Full gate advanced to host/ARM bit and nonfinite-error interoperability comparisons.
The full retry reached Go lint with the verified writable-cache environment; native C uncertainty checks passed again in this run.
Go lint, race tests, C interop tests and benchmarks passed. Gate is running Go cross-builds and then the remaining language checks.
Go cross-builds passed. Full gate is building and testing Python compiled/ctypes bindings and the wheel.
Python wheel build and compiled/ctypes tests passed so far; full gate is moving through the remaining binding checks.
Python tests completed (33 wheel checks and 252 package tests). MATLAB generation check and whitespace check pass; plain header still has no diff from the dependency head.
Full gate is validating runnable site examples after successful Python validation; no new source changes or failures.
Site example validation is taking longer than earlier checks; inspecting its active command while retaining the full gate run.
- 2026-12-23T00:33:23Z launcher: no commit for 60 s; 1900 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/generated/ricemath_psychro_uncertain.h, capi/generated/uncertain.rs, capi/generated/uncertain_table.h, capi/src/lib.rs, capi/src/uncertain.rs, capi/tests/doc_examples.mjs, capi/tests/mutants_11_error_code.rs, capi/tests/mutants_1_error_code.rs, capi/tests/mutants_20_error_code.rs, capi/tests/mutants_21_error_code.rs, capi/tests/mutants_6_error_code.rs.
All 540 runnable site-example blocks passed. Full gate is checking fresh independent reference values and reachable errors through the bindings.
Fresh cross-binding reference/error checks passed. Perl distribution tests are running successfully; waiting for the final binding stages.
Perl, Ada and Excel validation passed. MATLAB generation/style/lint checks passed; the gate is testing the Octave MEX binding and then XLL/R/Java.
About five minutes remain in the session budget. Implementation and focused tests are complete; the full gate passed MATLAB/Octave (21,516 rows, zero differences) and is now building the Windows XLL, followed by R and Java.
Final gate stages are running for Windows XLL, R and Java; earlier stages and all focused uncertainty checks are green.
Finished: full tools/gate.sh exited 0 and ended GATE GREEN with XDG_CACHE_HOME=/tmp/psychro-gate-cache and GOLANGCI_LINT_CACHE=/tmp/psychro-gate-cache/golangci-lint. Plain header diff and whitespace checks pass; focused C replay takes 0.03 seconds. Playwright smoke could not run because the package is absent; no served-page files changed. No push or publish performed.
