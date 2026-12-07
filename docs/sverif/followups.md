KEY_TAIL: SVERIF-FIX-R3-1-CORE-MATRICES
TITLE: Add core boundary, extreme and projection matrices
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D1.49, D2.3, D3.2-D3.5, D3.7-D3.8, D3.11, D3.13-D3.15, D3.20-D3.21, D3.24 and D4.2. No ignored tests to turn on (the regime test passes). Add independent oracle probes for signed zero, extremes, adjacent neighbors, cancellation and projection, and a concurrent SI/IP regression. Record any contract gap instead of changing code.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each listed boundary and extreme requirement, when tests/sverif.rs::edge_probes_cover_both_widths_and_neighbors and fresh_oracle_points run, then each cell has an independent oracle result or error.
2. Given fresh SI and IP calls on threads, when a regression in tests/sverif.rs runs, then output bits and error names equal isolated calls.
3. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN and each new test takes under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-2-UPSTREAM-BINDINGS
TITLE: Complete upstream X evidence and C f32 replay
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D1.48, D2.2, D5.16 and D7.1. No ignored tests to turn on. Use only the PsychroLib commit in PROVENANCE.md; verify its bytes, then run X comparisons with spec X bounds. Replay the full C f32 fixture set instead of 86 smoke rows.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the pinned upstream source, when tools/sverif/fresh_points.py runs with --upstream-src and fresh_oracle_points runs, then X cells are finite numbers or named reasons.
2. Given the C consumer, when the f32 replay runs, then every f32 fixture row is compared.
3. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-3-DOC-AUDIT
TITLE: Finish public item and exclusion audits
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D1.47, D6.1-D6.3, D6.5, D6.7, D7.3-D7.5. No ignored tests to turn on. Audit each public item for units, ranges, errors, examples and source locators, and map each test exclusion to its substitute assertion and tolerance route. Keep missing locators as missing.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public item, when tests/sverif.rs::public_numeric_docs_name_units_ranges_and_sources runs, then each item has item-specific evidence in the report.
2. Given every exclusion, when tests/sverif.rs::generated_exclusions_name_substitute_coverage runs, then each has a reason, a substitute test and its tolerance route.
3. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN.
