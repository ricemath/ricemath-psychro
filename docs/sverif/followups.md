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
STATUS: D6 documentation work stays separate. F1 test audit D7.3/D7.4/D7.5 now has executable evidence in tests/sverif_test_audit.rs; remaining gaps are listed below. No grade is assigned here.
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

<!-- F1 TEST AUDIT -->
F1 test audit (D7.3, D7.4, D7.5): `cargo test --offline --test sverif_test_audit`.

D7.3: shared replay policy repaired/checked by `replay_tolerances_and_normalization_match_each_spec`
and `replay_rejects_widened_route_bounds`: raw YAML route bounds, quantity floors,
SI/IP solver normalization, f32 spacing, NaN handling and negative controls for O/X/L/M.
The exception list must stay empty. This is an audit of test policy, not independent
validation of the physical model. Route T carries its own table bounds; I/U/C and
hard-coded property/helper assertions still need individual semantic comparisons.
BOUND records below conservatively name every comparison/tolerance-helper site in Rust
integration sources, including structural comparisons. They are findings awaiting that
semantic review, not certificates that a hard-coded bound is within a spec. No bound was widened.
The count is source lines with a candidate expression, not a count of numerical assertions.

D7.4: SKIP records below list reasons for control-flow exclusions in Rust integration
sources (return/continue/cfg/cfg_attr/ignore, including helper control flow).
`every_conditional_and_tolerance_site_is_listed` rejects missing or stale records.
The F7 ignore remains an open defect with failing oracle endpoint cells; it is not a pass.
The ignored plain-API writer is a manual data-writing utility, not a disabled validation.
Missing tools, package-only omissions and build opt-ins are availability exclusions;
passing an inventory does not count skipped execution as validation.

D7.5: repaired for included fixture-edge identifiers by
`every_spec_edge_has_an_assertion_or_a_stated_exclusion`: each selected row is replayed
at f64 and f32, each function accounts for all S01-S14, and inclusions cannot also be exclusions.
S12 maps to `edge_cases::s12_batch_input_has_one_result_per_element`;
S14 maps to `edge_cases::s14_results_are_deterministic_and_exact_functions_are_bit_exact`.
Those source assertions prove scalar mapping and local repeatability only. Full S12 batch API
coverage and S14 architecture/profile equality remain separate evidence in `tests/batch.rs`,
`tests/batch_kernels.rs`, `tests/determinism.rs` and the architecture steps of `tools/gate.sh`.
Stated spec exclusions retain their original reason and substitute coverage; S13 is checked
by `tests/f32_api.rs` and `tests/fixtures_replay.rs`, not removed from the API contract.

Remaining audit boundary: inline src/ unit tests, non-Rust binding tests, test build configuration
and implicit data filtering need separate semantic review; this root-integration-source scanner
cannot prove completeness for other languages or arbitrary Rust macro-generated control flow.
This finding cannot be fully closed by claiming that source labels alone prove coverage.
The new audit itself is covered by its scanner regression and focused execution, and is omitted
from its own source catalogue to avoid self-referential records. In the unpacked package,
repository-only evidence is unavailable with an explicit message; spec/fixture checks still run.

