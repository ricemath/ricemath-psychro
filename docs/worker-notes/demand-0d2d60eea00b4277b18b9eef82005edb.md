Implement Python and R uncertainty dispatch using the existing C propagation ABI.
Keep plain calls and their public signatures unchanged; preserve caller correlations.
Inspect generators before editing generated bindings and add offline binding tests.
Validate focused tests and tools/gate.sh, without publishing or changing the plan.
- 2026-12-23T02:14:06Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-0d2d60eea00b4277b18b9eef82005edb.md.
Added optional Python propagation with caller arithmetic; numeric paths retain native dispatch. Next: R gateway and focused tests.
Added R propagation gateway and S3 arithmetic path; generated namespace registers printing of unavailable fields. Preparing shared-reference tests.
Python reference and correlation tests run; added R source-aware test class, reference replay, warnings and unavailable-field tests. Checking failures next.
Both focused binding suites pass (Python 11 tests, R reference replay and edge cases). Fixed compiled fallback cast; added overloads and user examples. Starting full gate.
Expanded tests to partial bundles/states, mixed exact inputs, correlated corners and numeric attribute isolation. Full gate running; R unavailable errors now name the output.
Added signed-zero preservation and tests, plus partial-result and correlated-corner coverage. Reviewing the full gate and rebuilding the installed R package.
Gate found forbidden noqa comments; removed them using lazy module lookup. Corrected the linked-input test: equal dry/dew temperatures are smooth for relative humidity, so no warning is expected.
R focused suite passes including signed zero. Replaced broad R conversion error handling with a private measured-input condition, preserving ordinary missing-argument errors without extra warnings.
Corrected an incomplete error-helper replacement exposed by the focused run; rerunning checks before the full gate. Browser smoke test is blocked because Python lacks Playwright; no HTML was changed.
Shared the binding error mapping from its defining module to satisfy strict lint rules. Focused Python tests now cover 25 cases; starting another full gate with lint corrections applied.
All 25 focused Python cases pass in under one second. Removed exception handling from the ordinary R path; only S3 objects need an uncertainty class check. One full gate remains running.
Full gate remains active in the wider build/test suite; focused Python and R uncertainty tests pass. No further feature edits planned.
Full gate remains active in the wider build/test suite; focused Python and R uncertainty tests pass. No further feature edits planned.
Full gate remains active in the wider build/test suite; focused Python and R uncertainty tests pass. No further feature edits planned.
Core tests and 554 doctests pass in the full gate. Exported measured result types to match their stubs; strengthened covariance coverage with distinct expressions of the same source.
Full gate continues through all platform checks; no new failures reported. Python focused tests and installed R tests pass.
Full gate continues through all platform checks; no new failures reported. Python focused tests and installed R tests pass.
Full gate continues through all platform checks; no new failures reported. Python focused tests and installed R tests pass.
Core and no_std test suites have passed their uncertainty checks; full gate is proceeding to cross-platform builds and bindings. Browser check remains unavailable without Playwright.
Waiting for the full offline gate; focused uncertainty tests remain green and no feature changes are pending.
Waiting for the full offline gate; focused uncertainty tests remain green and no feature changes are pending.
Waiting for the full offline gate; focused uncertainty tests remain green and no feature changes are pending.
Full gate continues with platform and binding validation; focused uncertainty suites pass. No additional code changes are needed.
Full gate continues with platform and binding validation; focused uncertainty suites pass. No additional code changes are needed.
Full gate continues with platform and binding validation; focused uncertainty suites pass. No additional code changes are needed.
Full gate continues with platform and binding validation; focused uncertainty suites pass. No additional code changes are needed.
Gate reached Go checks, then failed because staticcheck cannot write its default cache in this sandbox. Restarting with XDG_CACHE_HOME under target/. Added pre-conversion rejection of tiny negative f32 standard deviations in both bindings.
- 2026-12-23T02:33:04Z launcher: no commit for 60 s; 1228 s elapsed. Files changed so far: CHANGELOG.md, docs/python.md, docs/worker-notes/demand-0d2d60eea00b4277b18b9eef82005edb.md, python/README.md, python/pyo3/src/call.rs, python/pyo3/src/state.rs, python/pyrmathpsychro/__init__.py, python/pyrmathpsychro/__init__.pyi, python/pyrmathpsychro/_call.py, python/pyrmathpsychro/_errors.py, python/pyrmathpsychro/_native_pyo3.pyi, python/pyrmathpsychro/_state.py.
Retrying the full gate with its cache under target/; focused Python tests pass all 38 cases, including tiny negative f32 standard deviations.
Retrying the full gate with its cache under target/; focused Python tests pass all 38 cases, including tiny negative f32 standard deviations.
Retrying the full gate with its cache under target/; focused Python tests pass all 38 cases, including tiny negative f32 standard deviations.
Retrying the full gate with its cache under target/; focused Python tests pass all 38 cases, including tiny negative f32 standard deviations.
Retrying the full gate with its cache under target/; focused Python tests pass all 38 cases, including tiny negative f32 standard deviations.
Retrying the full gate with its cache under target/; focused Python tests pass all 38 cases, including tiny negative f32 standard deviations.
- 2026-12-23T02:38:38Z launcher: no commit for 60 s; 1562 s elapsed. Files changed so far: CHANGELOG.md, docs/python.md, docs/worker-notes/demand-0d2d60eea00b4277b18b9eef82005edb.md, python/README.md, python/pyo3/src/call.rs, python/pyo3/src/state.rs, python/pyrmathpsychro/__init__.py, python/pyrmathpsychro/__init__.pyi, python/pyrmathpsychro/_call.py, python/pyrmathpsychro/_errors.py, python/pyrmathpsychro/_native_pyo3.pyi, python/pyrmathpsychro/_state.py.
The gate reached Python strict lint and found assert statements disallowed by --select ALL. Converted new checks to the existing helper and fixed strict style findings; focused suite remains green.
Strict lint passes with an executable test script, named status constants and keyword check expectations. The final full gate is starting with the writable cache.
Strict Python lint is green. Full gate and direct binding-stage validation are running with writable caches; checking the installed wheel and R propagation paths next.
Direct binding checks caught a missing API index entry for the new exported result and warning classes (289 other Python tests passed). Added the guide entries and rerunning the binding stages ahead of the full gate.
Full gate and direct binding checks continue. The Python guide now indexes every exported type; the functional reference and edge-case tests pass.
Full gate and direct binding checks continue. The Python guide now indexes every exported type; the functional reference and edge-case tests pass.
Full gate and direct binding checks continue. The Python guide now indexes every exported type; the functional reference and edge-case tests pass.
Full gate and direct binding checks continue. The Python guide now indexes every exported type; the functional reference and edge-case tests pass.
Full gate and direct binding checks continue. The Python guide now indexes every exported type; the functional reference and edge-case tests pass.
Both complete Python runs and compiled wheel tests pass. The direct tail run stopped after SVERIF because its standalone shell lacked require_tool; the real full gate defines it and continues. Running the expanded R suite directly now.
All Python modes pass, including installed-wheel correlation and partial-result tests. Full gate is in the remaining language/example checks; expanded R fixture replay is also running directly.
About five minutes remain. Implementation, stubs and documentation are complete; final gate and R validation are being collected.
All Python modes pass, including installed-wheel correlation and partial-result tests. Full gate is in the remaining language/example checks; expanded R fixture replay is also running directly.
All Python modes pass, including installed-wheel correlation and partial-result tests. Full gate is in the remaining language/example checks; expanded R fixture replay is also running directly.
All Python modes pass, including installed-wheel correlation and partial-result tests. Full gate is in the remaining language/example checks; expanded R fixture replay is also running directly.
All Python modes pass, including installed-wheel correlation and partial-result tests. Full gate is in the remaining language/example checks; expanded R fixture replay is also running directly.
Completed: full tools/gate.sh exited 0 and ended GATE GREEN with XDG_CACHE_HOME under target/. Python: 290 tests in each mode plus 33 wheel tests; R: full fixture replay and uncertainty cases pass. Playwright browser smoke check could not run because the module is unavailable offline.
