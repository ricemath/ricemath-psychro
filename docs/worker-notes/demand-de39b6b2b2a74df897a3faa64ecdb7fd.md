This attempt addresses the three reported FURB109 findings in the C uncertainty generator.
I will replace temporary list membership operands with tuples, preserving generated behavior.
I will check generator output and run the repository gate, then report concrete results.
Replaced all three reported list loop operands with tuples; Refurb, Ruff and generator --check pass with identical generated files. Focused C ABI replay/error/warning/four-thread test and C99/C++ shared-header compilation pass; full gate is running.
- 2026-12-23T00:39:42Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/generated/ricemath_psychro_uncertain.h, capi/generated/uncertain.rs, capi/generated/uncertain_table.h, capi/src/lib.rs, capi/src/uncertain.rs, capi/tests/doc_examples.mjs, capi/tests/mutants_11_error_code.rs, capi/tests/mutants_1_error_code.rs, capi/tests/mutants_20_error_code.rs, capi/tests/mutants_21_error_code.rs, capi/tests/mutants_6_error_code.rs.
The full gate has passed lint checks and continues through the existing Rust suite; no failure has appeared. No generated source or public declaration needed changes.
The gate passed the Rust uncertainty reference replay and all 14 uncertainty contract tests, including linked-input corners and partial-output jumps; it continues through platform checks.
Default, no_std and SIMD Rust suites and doctests passed; gate is exercising the AArch64 target under QEMU. Focused generator and C ABI checks remain green.
AArch64 tests and native C fixture replays passed (10,404 rows per precision, zero failures), as did native C threading. The gate continues through remaining language bindings.
The full gate stopped at Go staticcheck because its default cache is read-only in this sandbox. This is an environment failure; rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp.
The gate rerun with writable cache passed linting and continues through Rust tests. No additional source changes were made.
The rerun remains green through no_std uncertainty reference and contract checks; waiting for platform and binding validation to finish.
SIMD uncertainty contract tests passed on the rerun. The only change remains the three tuple substitutions; generated files and plain ABI are unchanged.
AArch64 tests and all 554 doctests passed on the rerun; gate now compares host/ARM output bits and error contracts.
Host/ARM matched all 173 records; specs, generated files and native C replays passed. The rerun is approaching Go lint with its writable cache.
Writable cache resolved the environment failure: Go lint reports zero issues; Go race tests and cross builds passed. Gate continues with Python bindings.
Python ctypes tests (252), compiled binding checks and installed wheel tests passed. The gate is checking documentation examples next.
Documentation example checks remain active without new output or failures; waiting for the gate to finish.
The example checker is still silent and running. Waiting for its completion; generator lint and focused C ABI validation already passed.
Gate remains in tools/check_examples.py with no new output. No code failure is reported; continuing to wait for the full gate result.
All 540 documentation example blocks passed with zero failures. Gate now runs independent fresh reference/error checks through each binding.
Fresh reference/error cases passed through all six checked bindings. Perl syntax and lint checks passed; Perl tests are progressing.
Perl tests and distribution checks passed, as did Excel's 276 tests and build. MATLAB lint passed; Octave validation is running.
MATLAB/Octave replay passed all 21,516 rows with zero differences and covered all 172 bound functions. Gate is checking the Windows XLL next.
Completed: the full gate with writable caches exited 0 and ended GATE GREEN. XLL (12,406 checks), R and Java passed. All three Refurb findings are fixed; generated output and the plain ABI remain unchanged.
