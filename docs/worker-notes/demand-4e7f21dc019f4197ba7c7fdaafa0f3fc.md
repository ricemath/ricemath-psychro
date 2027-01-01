Implement the 14 comfort/process uncertainty functions in the Excel XLL through its generator.
First expose the coverage gap, then extend generated wrappers, replay checks, and documentation.
Use the existing C fixture inputs and expected outputs; do not alter fixture data.
Run focused generator, Rust coverage, and XLL tests; leave the full gate to the factory.
Removed the uncertainty coverage exemption. Existing propagation wrappers cover only core APIs; comfort APIs use measured structs and processes need up to 13 worksheet arguments.
The initial coverage run passed unexpectedly: its general uncertainty lookup accepted plain names. Tightened only the XLL comfort-uncertainty lookup so all 14 explicit exports are required.
Confirmed the red test lists exactly 14 missing functions. Added measured-ABI generator support and inventory entries, including all argument help and larger process registrations; building the Windows C library next.
- 2027-01-01T11:37:42Z launcher: no commit for 62 s; 244 s elapsed. Files changed so far: CHANGELOG.d/language-gate-tools.md, CHANGELOG.d/sverif-doc-audit-languages-2.md, docs/sverif/followups.md, docs/worker-notes/demand-4e7f21dc019f4197ba7c7fdaafa0f3fc.md, excel-xll/src/udf_list.h, excel-xll/src/uncertain.h, excel-xll/src/uncertain_generated.h, excel-xll/src/xll.c, kotlin/gate.sh, php/gate.sh, swift/gate.sh, tests/language_functions.rs.
Added scalar fixture replay at both precisions, process fixture parity, all-input error cases and blank-spread checks. Documented all 14 worksheet names and their argument/output order.
The language coverage suite is green after adding wrappers (5 tests). The Windows C static library built successfully; focused cross-compilation and strict lint checks are running.
Strict lint found a missing direct string header, test-parser sscanf usage, and overly complex test helpers. Replaced parsing with strtod and split helpers without adding lint exceptions. The first Wine attempt preceded harness link completion; rerun after compilation.
Wine replay reached all 14 exports. One process fixture has a valid plain call but a rejected measured perturbation; its XLL error already matches C, so the replay now checks that parity rather than requiring measured success. Also fixed a pointer-length test-helper bug caught by lint.
All six language-coverage tests pass, including removal detection for every measured export; generator --check also passes. Final strict XLL build/replay and lint checks are running with the refactored tests.
Strict Windows cross-build and Wine replay passed: all 14 measured functions, 18,915 harness checks, zero failures. Basics, bibliography, exact-number checks, generator freshness, Python lint, Rust formatting and focused Clippy are green.
