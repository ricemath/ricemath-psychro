KEY_TAIL: SVERIF-FIX-R2-1-CORE-EDGES
TITLE: Finish independent core boundary and regime coverage
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D1.49, D2.3, D2.6, D3.2-D3.5, D3.7-D3.8, D3.11, D3.13-D3.15, D3.20-D3.21, D3.24 and D4.2. Turn on tests/sverif.rs::regime_probes_sit_on_both_sides_of_each_threshold after generated references supply every missing neighbor. Preserve F2's bounded-solver exclusion; do not invent a public NoConvergence witness. Use independent oracle evaluation and spec bounds, with input-overlap rejection at both widths.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each recorded freeze/triple regime, when tests/sverif.rs::regime_probes_sit_on_both_sides_of_each_threshold runs without ignore, then no one-sided group remains at either width or unit system.
2. Given the listed boundary, extreme, cancellation and projection requirements, when named tests in tests/sverif.rs and fresh_oracle_points run, then each matrix cell has an independent spec-derived result/error or an explicit contract gap recorded in docs/sverif/report.md.
3. Given fresh SI/IP calls, when a concurrent/interleaved regression in tests/sverif.rs runs, then output bits and error names equal isolated calls and supported binding surfaces have corresponding evidence.
4. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN, each new test takes under 5 seconds and all tests under one minute, no whole-board read occurs, and no Petri net changes.

KEY_TAIL: SVERIF-FIX-R2-2-UPSTREAM-AND-BINDINGS
TITLE: Complete pinned upstream and binding verification evidence
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D1.48, D2.2, D5.3, D5.7, D5.9, D5.12, D5.15-D5.17 and D7.1. No ignored tests to turn on in this group. Use only the PsychroLib commit in PROVENANCE.md; verify source bytes before running X. Distinguish the documented unreachable public NoConvergence case from missing reachable-error evidence. Complete any binding or architecture requirements still marked SKIPPED by the recheck without repeating completed evidence.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a provenance-pinned upstream checkout, when tools/sverif/fresh_points.py runs with --upstream-src and tests/sverif.rs::fresh_oracle_points runs, then fresh X comparisons use the spec X bounds and unavailable/rejected/nonfinite cases remain explicit.
2. Given that source, when an inventory check in tests/sverif.rs compares public upstream functions with spec mappings and exclusions, then the complete set difference and fixture generation provenance are recorded in docs/sverif/report.md.
3. Given each binding, when tests/sverif.rs::fresh_binding_consumers and existing binding error/replay tests run, then reachable errors and all function/unit/width cells have independent fresh evidence, declared bit comparisons and explicit convergence exclusions.
4. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN, each new test takes under 5 seconds and all tests under one minute, no whole-board read occurs, and no Petri net changes.

KEY_TAIL: SVERIF-FIX-R2-3-DOC-EVIDENCE
TITLE: Finish public contract and exclusion evidence audit
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D1.47, D6.1-D6.3, D6.5, D6.7, D7.3-D7.5 and D7.9. No ignored tests to turn on in this group. F3 and F4 are closed; preserve owner D45 classification and the corrected scope/S13 prose. Audit all public items and all test exclusions, retaining missing locators and honest indirect attribution. Record incomplete coverage instead of changing contracts or numerical tolerances.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public function/type/constant, when tests/sverif.rs::public_numeric_docs_name_units_ranges_and_sources and a complete item audit run, then coefficients, units, ranges, error contracts, examples and source locators have item-specific evidence in docs/sverif/report.md or a precise remaining finding.
2. Given every included/excluded edge and conditional test, when tests/sverif.rs::generated_exclusions_name_substitute_coverage and a complete coverage/tolerance audit run, then each case maps to observable assertions with the proper spec route bound and every exclusion has a reason and substitute coverage.
3. Given the historic SVERIF-1 base, when a path/structure check in tests/sverif.rs runs, then the checklist ID count and permitted historic diff are established or the exact unavailable historical input is recorded in docs/sverif/report.md.
4. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN, each new test takes under 5 seconds and all tests under one minute, no whole-board read occurs, and no Petri net changes.
