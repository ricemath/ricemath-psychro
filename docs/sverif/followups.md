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
STATUS: partly repaired for C#, Fortran, COBOL, Perl, MATLAB, Excel and XLL (D6.1, D6.2, D6.3, D6.5, D6.7): `cargo test --offline --test sverif_doc_audit_languages_2` reads every public item and fails when a gap has no AUDIT-GAP line below. The gaps are not repaired: a repair writes new document text, which this task may not do. Each AUDIT-GAP line names the items with a gap in one dimension (unit, error, source, example, accuracy); `all except` names the items that have it. Spec edge cases (D7.3 to D7.5) stay open.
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
AUDIT-GAP cobol source: all except hum_ratio_from_t_dew_point t_wet_bulb_from_t_dew_point vap_pres_from_t_dew_point
AUDIT-GAP csharp error: Psychro.f64 Version.f64
AUDIT-GAP csharp example: all except
AUDIT-GAP csharp source: all except
AUDIT-GAP csharp unit: Psychro.f64
AUDIT-GAP excel error: all except
AUDIT-GAP excel example: all except
AUDIT-GAP excel source: all except dry_air_density dry_air_enthalpy dry_air_volume hum_ratio_from_enthalpy_and_t_dry_bulb hum_ratio_from_t_wet_bulb moist_air_density moist_air_enthalpy moist_air_volume sea_level_pressure standard_atm_pressure standard_atm_temperature station_pressure t_dew_point_from_vap_pres si_sea_level_pressure si_standard_atm_pressure si_standard_atm_temperature si_station_pressure ip32_t_dew_point_from_vap_pres si32_sea_level_pressure si32_standard_atm_pressure si32_standard_atm_temperature si32_station_pressure
AUDIT-GAP excel unit: humidex_band
AUDIT-GAP fortran error: all except psychro_heat_index_c psychro_heat_index_c_or_air psychro_heat_index_f psychro_heat_index_f_or_air psychro_heat_index_in_fitted_range psychro_humidex psychro_humidex_band psychro_humidex_from_rh psychro_wind_chill_c psychro_wind_chill_c_or_air psychro_wind_chill_f psychro_wind_chill_f_or_air
AUDIT-GAP fortran example: all except
AUDIT-GAP fortran source: all except
AUDIT-GAP fortran unit: all except psychro_heat_index_c psychro_heat_index_c_or_air psychro_heat_index_f psychro_heat_index_f_or_air psychro_heat_index_in_fitted_range psychro_humidex psychro_humidex_from_rh psychro_wind_chill_c psychro_wind_chill_c_or_air psychro_wind_chill_f psychro_wind_chill_f_or_air
AUDIT-GAP matlab error: version
AUDIT-GAP matlab example: all except
AUDIT-GAP matlab source: all except
AUDIT-GAP perl source: all except hum_ratio_from_t_dew_point_ip t_wet_bulb_from_t_dew_point_ip vap_pres_from_t_dew_point_ip hum_ratio_from_t_dew_point_si t_wet_bulb_from_t_dew_point_si vap_pres_from_t_dew_point_si hum_ratio_from_t_dew_point_ip32 t_wet_bulb_from_t_dew_point_ip32 vap_pres_from_t_dew_point_ip32 hum_ratio_from_t_dew_point_si32 t_wet_bulb_from_t_dew_point_si32 vap_pres_from_t_dew_point_si32
AUDIT-GAP xll error: all except heat_index_in_fitted_range humidex_band
AUDIT-GAP xll example: all except
AUDIT-GAP xll source: all except
AUDIT-GAP xll unit: humidex_band
