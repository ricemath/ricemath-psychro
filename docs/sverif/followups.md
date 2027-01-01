KEY_TAIL: SVERIF-FIX-R4-1-CONVERSION-ZERO
TITLE: Make the temperature conversions meet the O bound near zero
STATUS: repaired; rechecked 2026-12-30 independently. `cargo test --offline --test sverif conversion_cancellation_meets_oracle_bounds` passes without ignore; `cargo test --offline --test offset_decimal_remainder` and `go -C go test ./...` pass; the change of result is in CHANGELOG.d/sverif-fix-open-findings.md.
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6: D2.3. Turns on tests/sverif.rs::conversion_cancellation_meets_oracle_bounds. Fix the offset arithmetic in every implementation that the bindings use; do not widen a tolerance without an owner decision.
Files it may change: src/, go/, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each m-cancel cell, when conversion_cancellation_meets_oracle_bounds runs without ignore, then every cell is within the O bound.
2. Given the existing fixtures and binding replays, when the gate runs, then they still pass.
3. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-VAP-PRES-ENDS
TITLE: Agree on the vapor pressure range ends
STATUS: open, rechecked 2026-12-30 (ignored test still fails in 6 cells); cannot be closed in this repository now. The oracle uses the exact saturation pressure at each end; the library value there is tens of ulp away, and tests/hardening.rs::dew_point_from_vap_pres_accepts_exactly_the_saturation_pressures_of_the_ends needs the library to accept its own value. Both hold only when sat_vap_pres is correctly rounded at the ends. The test stays ignored; see F7 in report.md.
SIZE: m
DEPENDS_ON: none
TEXT: Finding F7: D3.4. Turns on tests/sverif.rs::vap_pres_range_ends_agree_with_the_oracle. The exact end is the saturation pressure of the temperature end; the library must include and exclude the same neighbors as the oracle.
Files it may change: src/, go/, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each m-edge-vap_pres cell, when vap_pres_range_ends_agree_with_the_oracle runs without ignore, then the result or error equals the oracle.
2. Given tests/hardening.rs::dew_point_from_vap_pres_accepts_exactly_the_saturation_pressures_of_the_ends, when it runs, then it passes.
3. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-3-CORE-BOUNDARIES
TITLE: Add the missing boundary and projection probes
STATUS: cannot be closed in this repository in this run: the new oracle cells need a run of tools/sverif/fresh_points.py with mpmath and a large review of the new cells; no test is ignored for this item.
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D3.3, D3.11, D3.14, D3.20, D3.21 and D4.2. No ignored tests to turn on. Add oracle cells for subnormals, smallest normals and largest finite values, total pressure at saturation, the triple-point inverse gap, guarded denominators, the zero of the power base, and round-trip projections. A disagreement becomes a new finding with an ignored test.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each listed requirement, when tests/sverif.rs runs, then every cell has an oracle result or error and is compared.
2. Given a disagreement, when the report is read, then it names a finding and its ignored test.
3. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-4-UPSTREAM-X
TITLE: Record upstream evidence from the pinned PsychroLib
STATUS: cannot be closed in this repository: it needs the pinned PsychroLib checkout from the owner (offline run); D1.48, D2.2 and D7.1 stay SKIPPED.
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D1.47, D1.48, D2.2 and D7.1. No ignored tests to turn on. Needs a checkout of the commit named in PROVENANCE.md, supplied by the owner; without it D1.48, D2.2 and D7.1 stay SKIPPED. Also compare the spec constants with the formula constants.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the pinned checkout, when fresh_points.py runs with --upstream-src, then X cells are numbers or named reasons and are compared.
2. Given the same checkout, when upstream_inventory_set_difference runs, then the report records the difference.
3. Given the spec constants, when a test in tests/sverif.rs compares them with the formulas, then each used coefficient matches.
4. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-5-DOC-AUDIT
TITLE: Complete the documentation and test audits
STATUS: partly repaired for D6.1, D6.2, D6.3, D6.5 and D6.7 (Rust and C headers): `cargo test --offline --test sverif_doc_audit_core` records, for each public function of Rust (f64 and f32) and of the six C headers, units, errors, sources and an example, and fails for a gap that is not named below. The gaps are open findings, not repaired; D7.3, D7.4 and D7.5 are not part of this audit and stay open.
FINDING-RUST-GAP: no unit in the document of `src/comfort.rs::heat_index_f_or_air`, `src/comfort.rs::heat_index_c_or_air`, `src/ip32.rs::standard_atm_temperature`, `src/ip32.rs::t_fahrenheit_from_t_rankine`, `src/process.rs::mix_streams_u`, `src/process.rs::coil_loads_u`, `src/whole_task.rs::air_state_u`.
FINDING-C-GAP: the functions of each C header below have no comment of their own or lack the kind of gap named; a C header has no example in its comments and the return codes are in the first header only.
C-GAP ricemath_psychro.h no document
C-GAP ricemath_psychro.h no example
C-GAP ricemath_psychro.h no source
C-GAP ricemath_psychro_comfort.h no document
C-GAP ricemath_psychro_comfort.h no errors
C-GAP ricemath_psychro_comfort.h no source
C-GAP ricemath_psychro_comfort_uncertain.h no document
C-GAP ricemath_psychro_comfort_uncertain.h no errors
C-GAP ricemath_psychro_comfort_uncertain.h no example
C-GAP ricemath_psychro_comfort_uncertain.h no source
C-GAP ricemath_psychro_forms.h no document
C-GAP ricemath_psychro_forms.h no errors
C-GAP ricemath_psychro_forms.h no example
C-GAP ricemath_psychro_forms.h no source
C-GAP ricemath_psychro_uncertain.h no document
C-GAP ricemath_psychro_uncertain.h no errors
C-GAP ricemath_psychro_uncertain.h no example
C-GAP ricemath_psychro_uncertain.h no source
C-GAP ricemath_psychro_uncertain.h no unit
C-GAP ricemath_psychro_whole_task.h no errors
C-GAP ricemath_psychro_whole_task.h no source
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D6.1, D6.2, D6.3, D6.5, D6.7, D7.3, D7.4 and D7.5. No ignored tests to turn on. Audit f32 and binding items, accuracy claims, every assertion tolerance, every conditional or skipped test, and each included spec edge case. A wrong document becomes a new finding.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public item of each language, when the audit in tests/sverif.rs runs, then units, errors, sources and an example are recorded or a finding names the gap.
2. Given every spec edge-case identifier, when the audit runs, then it maps to an assertion or a stated exclusion.
3. Given the change, when tools/gate.sh runs, then it exits 0 with GATE GREEN.
