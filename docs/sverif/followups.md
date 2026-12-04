KEY_TAIL: SVERIF-FIX-1-CORE-COVERAGE
TITLE: Complete independent core edge and property verification
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1, F2 and F5. Resolve the shared-helper lint-baseline conflict through the authorized lint process before requiring a green gate. No ignored tests to enable. May change tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tools/lint/baseline.txt and docs/sverif/report.md. Complete the missing endpoint, regime, cancellation, projection and conservation checks recorded there; document public convergence reachability without inventing a witness. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each core SKIPPED edge/property statement, when tests/sverif.rs::fresh_oracle_points and new named edge/property tests run, then independent expected values cover both widths, every requested neighbor and each regime, with no fixture overlap.
2. Given F2, when a convergence-reachability test in tests/sverif.rs runs, then a public witness is reproduced or a bounded-solver argument and remaining exclusion are recorded in docs/sverif/report.md.
3. Given the changes, when tools/gate.sh runs, then it exits 0 with GATE GREEN, each new test takes under 5 seconds, no whole-board read occurs, and no Petri net changes.
KEY_TAIL: SVERIF-FIX-2-BINDING-EVIDENCE
TITLE: Complete fresh independent binding and architecture checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1. No ignored tests to enable. May change tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv and docs/sverif/report.md. Use the pinned upstream source for X and installed supported targets for binding consumers and architecture comparisons; preserve numerical versus wrapper evidence. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a provenance-pinned upstream checkout, when tools/sverif/fresh_points.py runs with --upstream-src, then tests/sverif.rs::fresh_oracle_points compares fresh X outputs at the spec X bounds and reports unavailable inputs explicitly.
2. Given all binding toolchains, when their full replay and new fresh consumer tests run, then every function/unit/width and reachable error is checked against independent fresh references, with counts recorded in docs/sverif/report.md.
3. Given supported host and ARM runs, when architecture comparisons and tools/gate.sh run, then statuses and bits meet their contracts, the gate ends GATE GREEN, tests take under one minute, no whole-board read occurs, and no Petri net changes.
KEY_TAIL: SVERIF-FIX-3-DOC-CONTRACTS
TITLE: Reconcile precision scope and validation documentation
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1, F3 and F4. No ignored tests to enable. May change function/binding documentation under src/, docs/, PLAN.md, tools/oracle/specgen.py and generated spec documentation through its generator. Preserve fixtures and numeric tolerances; resolve D45 classification with the owner before changing a precision contract. Finish public-item units, ranges, citations and examples audit.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given D45 and all f32 public items, when tests/f32_api.rs::documented_contract and tests/sverif.rs run, then each precision policy is explicit and consistent with the owner-approved algorithm classification.
2. Given present bindings and f32 APIs, when documentation and generated exclusion checks in tests/sverif.rs run, then obsolete Python-scope and S13 claims are absent and every remaining exclusion names substitute coverage.
3. Given all public docs, when tools/lint/check_fn_docs.py, examples and tools/gate.sh run, then units, ranges and honest source locators are verified, the gate ends GATE GREEN, tests take under one minute, no whole-board read occurs, and no Petri net changes.
