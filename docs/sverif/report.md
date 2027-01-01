Recheck 6 (2027-01-01, base ec0622bd). Independent run after the R5 fixes, not the word `repaired`. Grade B.
- `cargo test --offline --test sverif`: 23 passed, 0 failed, 4 ignored.
- `cargo test --offline --test sverif -- --ignored`: `core_format_limits_agree_with_oracle` (F8), `core_saturation_pressure_neighbors_agree_with_oracle` (F9), `core_guarded_denominators_agree_with_oracle` (F11) and `core_power_base_zero_agrees_with_oracle` (F12) all fail. They stay open.
- F7 closed with evidence: `vap_pres_range_ends_agree_with_the_oracle` passes without ignore; `cargo test --offline --test hardening`: 9 passed. D3.4 is now yes.
- F6 stays closed: `cargo test --offline --test offset_decimal_remainder`: 1 passed.
- `python3 -I -c 'import mpmath'` succeeds (1.3.0). `python3 -I tools/sverif/fresh_points.py --check-existing`: 11956 recorded O outputs reproduced; mpmath 1.3.0.
- Limit: D1.47, D1.48, D2.2 and D7.1 need the pinned PsychroLib checkout from the owner. They stay SKIPPED and keep their grade (B). No source that we may use closes them.
- F1 (B) stays open: the other SKIPPED statements (audits and matrices larger than one session) keep their status. F8, F9, F11, F12 (B) are open. No code was changed.
- Grade: lowest grade of the open findings (F1, F8, F9, F11, F12, all B) is B.
- Whole gate not run in this session; the factory runs it.

Recheck 4 (2026-12-30, base d9faf1df). Independent run, not the word `repaired`. Grade B.
- `cargo test --offline --test sverif`: 17 passed, 0 failed, 1 ignored (F7).
- `cargo test --offline --test sverif -- --ignored`: `vap_pres_range_ends_agree_with_the_oracle` fails in 6 cells of `t_dew_point_from_vap_pres` (3 SI and 3 IP, f64). F7 stays open.
- F6 closed with evidence: `conversion_cancellation_meets_oracle_bounds` passes without ignore; `cargo test --offline --test offset_decimal_remainder`: 1 passed. D2.3 is now yes.
- `cargo test --offline --test hardening`: 9 passed, including `dew_point_from_vap_pres_accepts_exactly_the_saturation_pressures_of_the_ends`. The library accepts its own end value; it still differs from the exact oracle value by tens of ulp, so F7 is a limit of this repository now (a correctly rounded `sat_vap_pres` at the ends is a separate task).
- `python3 -I -c 'import mpmath'` succeeds; `python3 -I tools/sverif/fresh_points.py --check-existing`: 10212 recorded O outputs reproduced; mpmath 1.3.0.
- F1 (B) stays open: D1.47, D1.48, D2.2, D3.3, D3.11, D3.14, D3.20, D3.21, D4.2, D6.1, D6.2, D6.3, D6.5, D6.7, D7.1, D7.3, D7.4 and D7.5 stay SKIPPED. Limit: D1.48, D2.2 and D7.1 need the pinned PsychroLib checkout, which we may not fetch offline; they keep their grade. The rest needs oracle runs and audits larger than one session (followups R4-3, R4-5). No code was changed.
- Grade: lowest grade of the open findings (F1 B, F7 B) is B.
- Whole gate not run in this session; the factory runs it.

Recheck 3 (2026-12-08, base 7982deda), grade B. `cargo test --offline --test sverif`: 23 passed, 0 failed, 2 ignored. This section and the statement table supersede the text of earlier rechecks and fix rows below.

Open findings:
- F1 (B), open, narrower: D1.47, D1.48, D2.2, D3.3, D3.11, D3.14, D3.20, D3.21, D4.2, D6.1, D6.2, D6.3, D6.5, D6.7, D7.1, D7.3, D7.4 and D7.5 stay SKIPPED. No test of F1 is ignored.
- F6 (B), repaired: the conversions add back the part of the decimal offset that binary64 loses when the sum cancels near zero (D2.3). Proof: `conversion_cancellation_meets_oracle_bounds` runs without ignore and passes; `tests/offset_decimal_remainder.rs`. Result change in CHANGELOG.d/sverif-fix-open-findings.md.
- F7 (B), open, cannot be closed in this repository now: the oracle takes the exact real saturation pressure at each range end, but the library `sat_vap_pres` at the ends is about 1e-14 relative (tens of ulp) away from it, and `tests/hardening.rs::dew_point_from_vap_pres_accepts_exactly_the_saturation_pressures_of_the_ends` requires the library to accept its own value at the ends. Both hold only if `sat_vap_pres` is correctly rounded at the ends (a double-double evaluation), which is a separate task. Ignored test: `vap_pres_range_ends_agree_with_the_oracle`.

Closed in this recheck: the F1 statements D3.2, D3.5, D3.7, D3.8, D3.13, D3.15, D3.24 and D5.16 (evidence in the table); gap G3 (declared guards or f64 overflow) and gap G4 (documented f32 rounding to infinity). F2 stays closed with its exclusion (D3.22, D5.3, D5.5, D5.7, D5.9, D5.12 and D5.15 stay literally no; `bounded_sweep_finds_no_public_convergence_failure` passes). F3, F4 and F5 stay closed.

Tools and sources tried again: `python3 -I -c 'import mpmath'` succeeds (1.3.0); `python3 -I tools/sverif/fresh_points.py --check-existing` prints `10212 recorded O outputs reproduced; mpmath 1.3.0`. `cargo test --offline --test sverif -- --ignored` fails both ignored tests, 6 cells each, so F6 and F7 stay open. No PsychroLib checkout is available, so X stays unavailable (8,413 cells, none counted as a comparison).

SVERIF-FIX-R3-1 (core matrices): tools/sverif/fresh_points.py v3 adds `m-` matrix cells to tests/sverif/generated/fresh_points.tsv for every function, unit and caller width: signed zero (+0 and -0) and extremes (+-1e300 and +-1e-300 in f64, +-1e30 and +-1e-30 in f32) for every input; the edge, the value below and the value above at each stated range edge; the same three values at t_freeze and t_triple for every temperature input, alone and as a dependent chain of all temperature inputs; saturation (vap_pres at pressure), the humidity-ratio floor, relative humidity one and the greatest value below one; and cancellation at the zero of each affine temperature conversion. Each cell holds the oracle result or the oracle error (`!error`, `kind:input`), produced with mpmath 1.3.0; sampled rows reproduce at that version, some with a different 17th digit than the mpmath 1.4.1 table. `fresh_oracle_points` checks every cell against the public API; `edge_probes_cover_both_widths_and_neighbors` checks that each cell has an oracle result or error and that each function, unit and width has signed-zero and extreme cells; `concurrent_si_ip_calls_equal_isolated_calls` runs SI and IP rows on four threads and compares output bits and error names with isolated calls (D1.49). No code was changed. Recorded contract gaps (exact counts asserted in `fresh_oracle_points`): G1, 6 cells: at the zero of t_kelvin_from_t_celsius and t_rankine_from_t_fahrenheit the library adds the binary constant and gives 0 or +-1 ulp, while the oracle uses the decimal constant (difference 1.6e-14 to 2.3e-14, above the relative tolerance near zero; D2.3). G2, 6 cells: t_dew_point_from_vap_pres at the binary neighbors of the decimal vap_pres range edges; library and oracle disagree by one ulp on which side is in range (D3.4, D3.8). G3, 38 cells: t_dry_bulb at -1e300 (f64) or -1e30 (f32) in the density, volume, sea_level_pressure, station_pressure and hum_ratio_from_enthalpy_and_t_dry_bulb functions, and altitude at -1e300 or -1e30 in sea_level_pressure and station_pressure and at -1e300 in f64 standard_atm_pressure (matrix cells match fixtures only at their own width, so f64 extremes that round to infinity at f32 are kept); the library answers out_of_range while the oracle states no range (D3.5). G4, 2 cells: f32 standard_atm_pressure at altitude -1e30 returns infinity as a success where the oracle value is finite (D3.24). D3.20, D3.21 and D4.2 get the floor, one, saturation and threshold neighbor cells above, but no dedicated denominator matrix; they stay SKIPPED for that part.

Recheck 2 (2026-12-06, base cfd69532): `cargo test --offline --test sverif` gives 17 passed, 0 ignored, 5.03 s. The F1 regime test lost its ignore in the fix rows and passes, so its part of F1 is closed (D2.6). The other F1 statements stay SKIPPED: they need exhaustive matrices or audits that no test in this row proves, and no code defect was found. Grade stays B. Follow-ups: docs/sverif/followups.md (SVERIF-FIX-R3).

SVERIF recheck 1, 2026-12-06. Base: 3a823eb5b458b3412d6ddb6afbd0d8258cbd0a13. Grade B: independent sampled results pass, but F1 verification coverage remains incomplete. This report supersedes the historical 2026-12-04 assessment and the three fix-row continuations. No implementation defect or implementation change is asserted.

F1 (B), open: independent boundary/adjacent-neighbor, extreme/cancellation and projection matrices, fresh X, exhaustive public-item documentation and exclusion audits remain incomplete. `regime_probes_sit_on_both_sides_of_each_threshold` is now ignored with an F1 reason and requires zero one-sided groups rather than allowing 68. Its explicit run reproduces the missing coverage. No fixture or generated table is edited in this recheck.

F2 (closed with exclusion): `bounded_sweep_finds_no_public_convergence_failure` passes across recorded public inputs in both widths. Both solvers call `src/system.rs::bisect` with 200 iterations. Dew-point brackets are [-100, 200] SI or [-148, 392] IP; wet-bulb brackets are bounded by dew point and checked dry bulb, at most 540 wide. In exact arithmetic 56 halvings reduce 540 below 1e-14; binary64 eventually also meets the width or midpoint-equals-endpoint stop. Finite endpoint sums cannot overflow at these bounds. Predicate errors propagate separately. f32 widens to this solver. These closed findings retain literal no results for convergence-witness requirements; they are documented design exclusions, not unverified reachable errors. This source-based argument and the private `bisect_ends_with_no_convergence_when_the_cap_is_too_small` regression satisfy the fix row's bounded-argument alternative, without claiming a public witness or a machine-checked floating-point proof. D3.22 remains literally no; convergence-specific binding requirements retain this explicit exclusion.

F3 (closed): owner D45 now explicitly classifies exact, closed, iterative, composite and bundle families as published-coefficient calculations. `tests/f32_api.rs::documented_contract`, `round_once` and independent `fresh_oracle_points` check the resulting policy. No precision-policy conflict remains.

F4 (closed): `documentation_describes_present_bindings`, `generated_exclusions_name_substitute_coverage` and `generated_exclusion_documentation_is_current` pass. PLAN.md names ctypes and pyo3; S13 names f32 substitute tests; solver-containing exclusions no longer claim there is no solver. Broader D7.5 coverage remains under F1.

F5 (closed): the registered shared-helper lint exception remains valid; lint standard and its self-test pass (83 baseline exceptions).

Evidence commands and current results:
- `nice -n 10 cargo test --offline -j 4 --test sverif`: initial 14 passed, 0 ignored, 4.00 s; binding execution was not enabled in that initial run. Final counts below reflect the explicit F1 ignore.
- `python3 -I -c 'import mpmath'`: succeeds (1.3.0). The isolated verification environment also supplies mpmath 1.4.1. Read-only `tools/sverif/fresh_points.py --check-existing` reevaluates recorded O digits at oracle precision without calling the library under test or writing reference data.
- No pinned PsychroLib checkout exists among repository inputs (`rg --files --hidden -g '!.git' -g '*psychrolib*'`: no matches). Network retrieval is outside scope. X remains SKIPPED; the recorded table has 1,464 unavailable X references, never counted as comparisons.
- The focused test checks 1,464 independent O outputs from 1,032 tuples, all 45 functions / 86 unit cells / both widths, with spec route-specific bounds and fixture-overlap rejection. Shared coefficients are not independent model evidence.
- Read-only O replay: 1,464 recorded O outputs reproduced with mpmath 1.4.1 and independently repeated with 1.3.0; oracle working precision is 50 digits. The isolated environment lacks PyYAML; the replay avoids unnecessary spec-generator imports.
- Final focused SVERIF run: 13 passed, 0 failed, 1 ignored, 5.19 s total. `--include-ignored` reproduces F1 (68 versus zero; 13 others pass); this intentional failure is coverage evidence. The isolated F1 test reproduces the failure in 0.01 s.
- f32_api: all five tests pass (2.47 s). Strict Ruff check/format and lint standard pass after replay additions.
- `cargo llvm-cov --offline -j 4 --test sverif --summary-only`: exits 0; total line coverage 90.67%, system.rs 95.62%; the four unit API modules show 100% lines. This SVERIF-only diagnostic excludes batch execution and is not correctness proof. `cargo public-api` remains unavailable.
- Full gate: `mkdir -p target/sverif-tmp target/sverif-cache`, then `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`: exit 0, final line `GATE GREEN`. Host/default/no_std/SIMD, Cortex builds, ARM batch/doctests, 169 host/ARM matching records, C/wasm/JS/Go suites, ctypes (210 tests) and pyo3 (32 tests) pass.
- Explicit `fresh_binding_consumers` in the gate: 7.04 s, passes 1,464 O outputs and 1,676 named fresh errors for each of C ABI, JavaScript/wasm, Go, Go/cgo, ctypes and pyo3. This pre-existing opt-in integration test takes under one minute; the only modified test is the F1 regression (0.01 s).
- Scope check against the named base: only the four allowed paths plus the launcher-required worker note changed; no generated data, STATUS, production/spec/oracle/fixture paths changed. Added lines stay below 400. Every ignored SVERIF test names the open F1 finding. Report IDs exactly match all 134 checklist IDs; three R2 blocks meet their required format.

## Public item audit (R3-3)

One row for each of the 45 spec functions. Columns come from the spec (units, stated range or
`no range`, upstream name, citation locators and `read` values) and from the rustdoc of `si` and
`ip` (error kinds of `# Errors`); the modules column names each module that exports the function,
each with a `# Examples` block. tests/sverif.rs::public_numeric_docs_name_units_ranges_and_sources
recomputes every cell and fails on a difference. No citation locator is `missing` today; a
`missing` locator stays `missing` here.

| function | inputs (unit, range) | errors | modules with examples | upstream: locators (read) |
|---|---|---|---|---|
| calc_from_rel_hum | si: t_dry_bulb degC range, rel_hum 1 range, pressure Pa no range / ip: t_dry_bulb degF range, rel_hum 1 range, pressure psi no range | inconsistent_inputs, no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | CalcPsychrometricsFromRelHum: function CalcPsychrometricsFromRelHum and its docstring (read: direct); Summary (read: direct) |
| calc_from_t_dew_point | si: t_dry_bulb degC range, t_dew_point degC range, pressure Pa no range / ip: t_dry_bulb degF range, t_dew_point degF range, pressure psi no range | inconsistent_inputs, no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | CalcPsychrometricsFromTDewPoint: function CalcPsychrometricsFromTDewPoint and its docstring (read: direct); Summary (read: direct) |
| calc_from_t_wet_bulb | si: t_dry_bulb degC range, t_wet_bulb degC range, pressure Pa no range / ip: t_dry_bulb degF range, t_wet_bulb degF range, pressure psi no range | inconsistent_inputs, no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | CalcPsychrometricsFromTWetBulb: function CalcPsychrometricsFromTWetBulb and its docstring (read: direct); Summary (read: direct) |
| degree_of_saturation | si: t_dry_bulb degC range, hum_ratio kg/kg range, pressure Pa no range / ip: t_dry_bulb degF range, hum_ratio lb/lb range, pressure psi no range | inconsistent_inputs, non_finite, out_of_range | si, ip, si32, ip32 | GetDegreeOfSaturation: function GetDegreeOfSaturation and its docstring (read: direct); Summary (read: direct) |
| dry_air_density | si: t_dry_bulb degC no range, pressure Pa no range / ip: t_dry_bulb degF no range, pressure psi no range | non_finite, out_of_range | si, ip, si32, ip32 | GetDryAirDensity: function GetDryAirDensity and its docstring (read: direct); Summary (read: direct) |
| dry_air_enthalpy | si: t_dry_bulb degC no range / ip: t_dry_bulb degF no range | non_finite, out_of_range | si, ip, si32, ip32 | GetDryAirEnthalpy: function GetDryAirEnthalpy and its docstring (read: direct); Summary (read: direct) |
| dry_air_volume | si: t_dry_bulb degC no range, pressure Pa no range / ip: t_dry_bulb degF no range, pressure psi no range | non_finite, out_of_range | si, ip, si32, ip32 | GetDryAirVolume: function GetDryAirVolume and its docstring (read: direct); Summary (read: direct) |
| hum_ratio_from_enthalpy_and_t_dry_bulb | si: enthalpy J/kg no range, t_dry_bulb degC no range / ip: enthalpy Btu/lb no range, t_dry_bulb degF no range | non_finite, out_of_range | si, ip, si32, ip32 | GetHumRatioFromEnthalpyAndTDryBulb: function GetHumRatioFromEnthalpyAndTDryBulb and its docstring (read: direct); Summary (read: direct) |
| hum_ratio_from_rel_hum | si: t_dry_bulb degC range, rel_hum 1 range, pressure Pa no range / ip: t_dry_bulb degF range, rel_hum 1 range, pressure psi no range | inconsistent_inputs, non_finite, out_of_range | si, ip, si32, ip32 | GetHumRatioFromRelHum: function GetHumRatioFromRelHum and its docstring (read: direct); Summary (read: direct) |
| hum_ratio_from_specific_hum | si: specific_hum kg/kg range / ip: specific_hum lb/lb range | non_finite, out_of_range | si, ip, si32, ip32 | GetHumRatioFromSpecificHum: function GetHumRatioFromSpecificHum and its docstring (read: direct); Summary (read: direct) |
| hum_ratio_from_t_dew_point | si: t_dew_point degC range, pressure Pa no range / ip: t_dew_point degF range, pressure psi no range | inconsistent_inputs, non_finite, out_of_range | si, ip, si32, ip32 | GetHumRatioFromTDewPoint: function GetHumRatioFromTDewPoint and its docstring (read: direct); Summary (read: direct) |
| hum_ratio_from_t_wet_bulb | si: t_dry_bulb degC no range, t_wet_bulb degC range, pressure Pa no range / ip: t_dry_bulb degF no range, t_wet_bulb degF range, pressure psi no range | inconsistent_inputs, non_finite, out_of_range | si, ip, si32, ip32 | GetHumRatioFromTWetBulb: function GetHumRatioFromTWetBulb and its docstring (read: direct); Summary (read: direct) |
| hum_ratio_from_vap_pres | si: vap_pres Pa range, pressure Pa no range / ip: vap_pres psi range, pressure psi no range | inconsistent_inputs, non_finite, out_of_range | si, ip, si32, ip32 | GetHumRatioFromVapPres: function GetHumRatioFromVapPres and its docstring (read: direct); Summary (read: direct) |
| moist_air_density | si: t_dry_bulb degC no range, hum_ratio kg/kg range, pressure Pa no range / ip: t_dry_bulb degF no range, hum_ratio lb/lb range, pressure psi no range | non_finite, out_of_range | si, ip, si32, ip32 | GetMoistAirDensity: function GetMoistAirDensity and its docstring (read: direct); Summary (read: direct) |
| moist_air_enthalpy | si: t_dry_bulb degC no range, hum_ratio kg/kg range / ip: t_dry_bulb degF no range, hum_ratio lb/lb range | non_finite, out_of_range | si, ip, si32, ip32 | GetMoistAirEnthalpy: function GetMoistAirEnthalpy and its docstring (read: direct); Summary (read: direct) |
| moist_air_volume | si: t_dry_bulb degC no range, hum_ratio kg/kg range, pressure Pa no range / ip: t_dry_bulb degF no range, hum_ratio lb/lb range, pressure psi no range | non_finite, out_of_range | si, ip, si32, ip32 | GetMoistAirVolume: function GetMoistAirVolume and its docstring (read: direct); Summary (read: direct) |
| rel_hum_from_hum_ratio | si: t_dry_bulb degC range, hum_ratio kg/kg range, pressure Pa no range / ip: t_dry_bulb degF range, hum_ratio lb/lb range, pressure psi no range | non_finite, out_of_range | si, ip, si32, ip32 | GetRelHumFromHumRatio: function GetRelHumFromHumRatio and its docstring (read: direct); Summary (read: direct) |
| rel_hum_from_t_dew_point | si: t_dry_bulb degC range, t_dew_point degC range / ip: t_dry_bulb degF range, t_dew_point degF range | inconsistent_inputs, non_finite, out_of_range | si, ip, si32, ip32 | GetRelHumFromTDewPoint: function GetRelHumFromTDewPoint and its docstring (read: direct); Summary (read: direct) |
| rel_hum_from_t_wet_bulb | si: t_dry_bulb degC range, t_wet_bulb degC range, pressure Pa no range / ip: t_dry_bulb degF range, t_wet_bulb degF range, pressure psi no range | inconsistent_inputs, non_finite, out_of_range | si, ip, si32, ip32 | GetRelHumFromTWetBulb: function GetRelHumFromTWetBulb and its docstring (read: direct); Summary (read: direct) |
| rel_hum_from_vap_pres | si: t_dry_bulb degC range, vap_pres Pa range / ip: t_dry_bulb degF range, vap_pres psi range | non_finite, out_of_range | si, ip, si32, ip32 | GetRelHumFromVapPres: function GetRelHumFromVapPres and its docstring (read: direct); Summary (read: direct) |
| sat_air_enthalpy | si: t_dry_bulb degC range, pressure Pa no range / ip: t_dry_bulb degF range, pressure psi no range | inconsistent_inputs, non_finite, out_of_range | si, ip, si32, ip32 | GetSatAirEnthalpy: function GetSatAirEnthalpy and its docstring (read: direct); Summary (read: direct) |
| sat_hum_ratio | si: t_dry_bulb degC range, pressure Pa no range / ip: t_dry_bulb degF range, pressure psi no range | inconsistent_inputs, non_finite, out_of_range | si, ip, si32, ip32 | GetSatHumRatio: function GetSatHumRatio and its docstring (read: direct); Summary (read: direct) |
| sat_vap_pres | si: t_dry_bulb degC range / ip: t_dry_bulb degF range | non_finite, out_of_range | si, ip, si32, ip32 | GetSatVapPres: function GetSatVapPres and its docstring (read: direct); Summary (read: direct) |
| sea_level_pressure | si: station_pressure Pa no range, altitude m no range, t_dry_bulb degC no range / ip: station_pressure psi no range, altitude ft no range, t_dry_bulb degF no range | non_finite, out_of_range | si, ip, si32, ip32 | GetSeaLevelPressure: function GetSeaLevelPressure and its docstring (read: direct); Summary (read: direct) |
| specific_hum_from_hum_ratio | si: hum_ratio kg/kg range / ip: hum_ratio lb/lb range | non_finite, out_of_range | si, ip, si32, ip32 | GetSpecificHumFromHumRatio: function GetSpecificHumFromHumRatio and its docstring (read: direct); Summary (read: direct) |
| standard_atm_pressure | si: altitude m no range / ip: altitude ft no range | non_finite, out_of_range | si, ip, si32, ip32 | GetStandardAtmPressure: function GetStandardAtmPressure and its docstring (read: direct); Summary (read: direct) |
| standard_atm_temperature | si: altitude m no range / ip: altitude ft no range | non_finite | si, ip, si32, ip32 | GetStandardAtmTemperature: function GetStandardAtmTemperature and its docstring (read: direct); Summary (read: direct) |
| station_pressure | si: sea_level_pressure Pa no range, altitude m no range, t_dry_bulb degC no range / ip: sea_level_pressure psi no range, altitude ft no range, t_dry_bulb degF no range | non_finite, out_of_range | si, ip, si32, ip32 | GetStationPressure: function GetStationPressure and its docstring (read: direct); Summary (read: direct) |
| t_celsius_from_t_kelvin | si: t_kelvin K no range | non_finite | si, si32 | GetTCelsiusFromTKelvin: function GetTCelsiusFromTKelvin and its docstring (read: direct); Summary (read: direct) |
| t_dew_point_from_hum_ratio | si: t_dry_bulb degC range, hum_ratio kg/kg range, pressure Pa no range / ip: t_dry_bulb degF range, hum_ratio lb/lb range, pressure psi no range | no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | GetTDewPointFromHumRatio: function GetTDewPointFromHumRatio and its docstring (read: direct); Summary (read: direct) |
| t_dew_point_from_rel_hum | si: t_dry_bulb degC range, rel_hum 1 range / ip: t_dry_bulb degF range, rel_hum 1 range | no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | GetTDewPointFromRelHum: function GetTDewPointFromRelHum and its docstring (read: direct); Summary (read: direct) |
| t_dew_point_from_t_wet_bulb | si: t_dry_bulb degC range, t_wet_bulb degC range, pressure Pa no range / ip: t_dry_bulb degF range, t_wet_bulb degF range, pressure psi no range | inconsistent_inputs, no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | GetTDewPointFromTWetBulb: function GetTDewPointFromTWetBulb and its docstring (read: direct); Summary (read: direct) |
| t_dew_point_from_vap_pres | si: t_dry_bulb degC range, vap_pres Pa range / ip: t_dry_bulb degF range, vap_pres psi range | no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | GetTDewPointFromVapPres: function GetTDewPointFromVapPres and its docstring (read: direct); Summary (read: direct) |
| t_dry_bulb_from_enthalpy_and_hum_ratio | si: enthalpy J/kg no range, hum_ratio kg/kg range / ip: enthalpy Btu/lb no range, hum_ratio lb/lb range | non_finite, out_of_range | si, ip, si32, ip32 | GetTDryBulbFromEnthalpyAndHumRatio: function GetTDryBulbFromEnthalpyAndHumRatio and its docstring (read: direct); Summary (read: direct) |
| t_dry_bulb_from_moist_air_volume_and_hum_ratio | si: volume m3/kg no range, hum_ratio kg/kg range, pressure Pa no range / ip: volume ft3/lb no range, hum_ratio lb/lb range, pressure psi no range | non_finite, out_of_range | si, ip, si32, ip32 | GetTDryBulbFromMoistAirVolumeAndHumRatio: function GetTDryBulbFromMoistAirVolumeAndHumRatio and its docstring (read: direct); Summary (read: direct) |
| t_fahrenheit_from_t_rankine | ip: t_rankine degR no range | non_finite, out_of_range | ip, ip32 | GetTFahrenheitFromTRankine: function GetTFahrenheitFromTRankine and its docstring (read: direct); Summary (read: direct) |
| t_kelvin_from_t_celsius | si: t_celsius degC no range | non_finite | si, si32 | GetTKelvinFromTCelsius: function GetTKelvinFromTCelsius and its docstring (read: direct); Summary (read: direct) |
| t_rankine_from_t_fahrenheit | ip: t_fahrenheit degF no range | non_finite, out_of_range | ip, ip32 | GetTRankineFromTFahrenheit: function GetTRankineFromTFahrenheit and its docstring (read: direct); Summary (read: direct) |
| t_wet_bulb_from_hum_ratio | si: t_dry_bulb degC range, hum_ratio kg/kg range, pressure Pa no range / ip: t_dry_bulb degF range, hum_ratio lb/lb range, pressure psi no range | no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | GetTWetBulbFromHumRatio: function GetTWetBulbFromHumRatio and its docstring (read: direct); Summary (read: direct) |
| t_wet_bulb_from_rel_hum | si: t_dry_bulb degC range, rel_hum 1 range, pressure Pa no range / ip: t_dry_bulb degF range, rel_hum 1 range, pressure psi no range | inconsistent_inputs, no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | GetTWetBulbFromRelHum: function GetTWetBulbFromRelHum and its docstring (read: direct); Summary (read: direct) |
| t_wet_bulb_from_t_dew_point | si: t_dry_bulb degC range, t_dew_point degC range, pressure Pa no range / ip: t_dry_bulb degF range, t_dew_point degF range, pressure psi no range | inconsistent_inputs, no_convergence, non_finite, out_of_range | si, ip, si32, ip32 | GetTWetBulbFromTDewPoint: function GetTWetBulbFromTDewPoint and its docstring (read: direct); Summary (read: direct) |
| vap_pres_from_hum_ratio | si: hum_ratio kg/kg range, pressure Pa no range / ip: hum_ratio lb/lb range, pressure psi no range | non_finite, out_of_range | si, ip, si32, ip32 | GetVapPresFromHumRatio: function GetVapPresFromHumRatio and its docstring (read: direct); Summary (read: direct) |
| vap_pres_from_rel_hum | si: t_dry_bulb degC range, rel_hum 1 range / ip: t_dry_bulb degF range, rel_hum 1 range | non_finite, out_of_range | si, ip, si32, ip32 | GetVapPresFromRelHum: function GetVapPresFromRelHum and its docstring (read: direct); Summary (read: direct) |
| vap_pres_from_t_dew_point | si: t_dew_point degC range / ip: t_dew_point degF range | non_finite, out_of_range | si, ip, si32, ip32 | GetVapPresFromTDewPoint: function GetVapPresFromTDewPoint and its docstring (read: direct); Summary (read: direct) |
| vapor_pressure_deficit | si: t_dry_bulb degC range, hum_ratio kg/kg range, pressure Pa no range / ip: t_dry_bulb degF range, hum_ratio lb/lb range, pressure psi no range | non_finite, out_of_range | si, ip, si32, ip32 | GetVaporPressureDeficit: function GetVaporPressureDeficit and its docstring (read: direct); Summary (read: direct) |

The eight other public items (also checked by the same test, from their doc comments):

| item | kind | first doc line |
|---|---|---|
| batch::Units | enum | Unit system used by a batch. This selector has no numeric range; each variant |
| batch::BATCH_CHUNK | const | Maximum number of lanes processed together on the stack, in elements. |
| batch::BatchError | enum | A batch shape error; no output is written when this error is returned. |
| batch::batch_kernel | fn | Name of the active lane kernel. |
| batch::Store | struct | The optional stored columns of a call with statistics. Default stores nothing: the call then |
| error::ErrorKind | enum | The reason a function did not return a value. |
| error::Error | struct | The error returned by every function of the crate. |
| single_precision::MoistAir32 | struct | A moist-air state returned by the single-precision bundle functions. |
| system::MoistAir | struct | The state of moist air that the three calc_from_* functions return. |

## Exclusion map (R3-3)

One row for each distinct (excluded code, substitute coverage) pair in `edge_cases_excluded` of
the 45 specs, with the count of specs. tests/sverif.rs::generated_exclusions_name_substitute_coverage
checks that each exclusion has a reason, a row here, that each substitute test exists, and that each
spec has the named tolerance route (O, and X for S13) with an f64 tolerance and `f32_ulps`.

| code | substitute coverage (spec text) | specs | substitute assertions | tolerance route |
|---|---|---|---|---|
| S01 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 12 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S02 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 10 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S04 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 21 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S05 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 30 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S06 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 22 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S07 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 35 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S07 | tests/sverif.rs::fresh_oracle_points and tests/f32_api.rs::round_once | 3 | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::round_once | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32; round_once compares exact binary32 rounding, no tolerance |
| S08 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 11 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S09 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 8 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S10 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 8 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S10 | its route O rows in tests/fixtures/oracle/ | 4 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S11 | applicable route O rows in tests/fixtures/oracle/ and tests/edge_cases.rs | 2 | tests/fixtures_replay.rs::every_fixture_row_passes_at_the_spec_tolerance; tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/edge_cases.rs::every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test | route O: validation kind O tolerance in f64; its f32_tolerance (f32_ulps) in f32 |
| S13 | tests/f32_api.rs and tests/fixtures_replay.rs | 45 | tests/fixtures_replay.rs::every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance; tests/f32_api.rs::round_once | route O and route X: f32_tolerance (f32_ulps) of each route, in f32 |

Every original statement is listed once below. SKIPPED means the stated exhaustive proof remains unavailable after rechecking the current tests and available sources. A passing sample is not promoted to exhaustive coverage.

| Statement ID | Result | Evidence / limitation |
|---|---|---|
| D1.1 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.2 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.3 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.4 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.5 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.6 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.7 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.8 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.9 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.10 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.11 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.12 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.13 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.14 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.15 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.16 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.17 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.18 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.19 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.20 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.21 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.22 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.23 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.24 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.25 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.26 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.27 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.28 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.29 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.30 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.31 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.32 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.33 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.34 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.35 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.36 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.37 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.38 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.39 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.40 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.41 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.42 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.43 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.44 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.45 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.46 | yes | src/lib.rs:56–76 exports; tests/batch.rs and tests/f32_api.rs compile state fields and modules. |
| D1.47 | SKIPPED | F1: coefficient-use comparison and extra public constant/type/function inventory are not exhaustively mapped. |
| D1.48 | SKIPPED | F1: no pinned PsychroLib checkout is available (RICEMATH_PSYCHROLIB_SRC unset); upstream_inventory_set_difference reports unavailable. |
| D1.49 | yes | tests/sverif.rs::concurrent_si_ip_calls_equal_isolated_calls runs the non-matrix fresh rows, SI and IP on four threads, and compares output bits and error names with isolated calls. |
| D1.50 | yes | rg -n 'todo! |
| D2.1 | yes | fresh_oracle_points: 3,032 independent O output comparisons per binding surface in the gate, spec route O bounds; sampled domain only. |
| D2.2 | SKIPPED | F1: pinned upstream checkout absent; X column is -, never counted as a comparison. tests/sverif.rs::fresh_x_cells_are_numbers_or_explicit_reasons now fails if an X cell is neither a finite number nor a named unavailable reason, and fails if X is a number while the header names no pin. Regeneration needs tools/sverif/fresh_points.py --upstream-src with the pinned checkout. |
| D2.3 | yes | F6 closed: `cargo test --offline --test sverif conversion_cancellation_meets_oracle_bounds` passes without ignore (recheck 4); `cargo test --offline --test offset_decimal_remainder` passes (1 test). |
| D2.4 | yes | fresh_oracle_points: SI/IP sat_vap_pres over ice/water and near range ends. |
| D2.5 | yes | fresh_oracle_points: humidity/specification conversions, O formula values. |
| D2.6 | yes | Recheck 2: tests/sverif.rs::regime_probes_sit_on_both_sides_of_each_threshold has no ignore and passes in `cargo test --offline --test sverif` (17 passed, 0 ignored): no one-sided freeze/triple group remains. |
| D2.7 | yes | fresh_oracle_points solver outputs use common::measure K metric and spec O bounds. |
| D2.8 | yes | fresh_oracle_points: all enthalpy, density, volume and inverse functions, both unit systems. |
| D2.9 | yes | fresh_oracle_points: standard atmosphere and station/sea-level pressure, both units. |
| D2.10 | yes | fresh_oracle_points: every composite and all eight bundle outputs independently evaluated. |
| D2.11 | yes | fresh_oracle_points evaluates O after f32 input rounding; f32_api::round_once verifies the current widening contract. |
| D2.12 | yes | tests/independent_data.rs passes; O checks algorithm agreement, T/M model evidence stays separate. |
| D3.1 | yes | tests/sverif.rs::nonfinite_arguments_name_the_public_input: each argument, NaN and both infinities, both widths. |
| D3.2 | yes | tests/sverif.rs::signed_zero_negative_and_specific_hum_ends_are_present: each argument, unit and width has +0, -0 and a negative value in the fresh table or the fixtures; fresh_oracle_points and fixtures_replay check the outcomes. |
| D3.3 | SKIPPED | F1: matrix cells use +-1e300/1e-300 (f64) and +-1e30/1e-30 (f32), not every subnormal, smallest normal and largest finite value. | Recheck 6: ignored `core_format_limits_agree_with_oracle` (F8) still fails.
| D3.4 | yes | F7 closed: `cargo test --offline --test sverif vap_pres_range_ends_agree_with_the_oracle` passes without ignore; `tests/hardening.rs` 9 passed. |
| D3.5 | yes | tests/sverif.rs::extreme_rejections_follow_a_declared_guard_or_overflow: of the 38 rejected extremes (G3), 36 are a declared additional_guard naming t_dry_bulb and 2 overflow f64. |
| D3.6 | yes | hardening range tests and fixtures_replay cover RH endpoints and outside errors; f32_api::domain_errors passes. |
| D3.7 | yes | tests/sverif.rs::signed_zero_negative_and_specific_hum_ends_are_present: zero, the value below one, one and the value above one at both widths; fresh_oracle_points and fixtures_replay check them. |
| D3.8 | yes | tests/sverif.rs::fresh_oracle_points: m-floor and signed-zero cells pass the O bound or error; gap G2 concerns vapor pressure ends (D3.4), not the floor. |
| D3.9 | yes | hardening::pressure_at_or_below_zero_is_out_of_range and f32_api::domain_errors pass. |
| D3.10 | yes | hardening::vapour_pressure_not_below_total_pressure_is_inconsistent passes; fixture replay passes. |
| D3.11 | SKIPPED | F1: m-saturation cells move vap_pres only; no total-pressure neighbors at the saturation pressure of saturation-dependent calls. | Recheck 6: ignored `core_saturation_pressure_neighbors_agree_with_oracle` (F9) still fails.
| D3.12 | yes | hardening::wet_bulb_or_dew_point_above_dry_bulb_is_inconsistent passes. |
| D3.13 | yes | tests/sverif.rs::fresh_oracle_points and regime_probes_sit_on_both_sides_of_each_threshold: m-t_triple neighbor and chain cells pass. |
| D3.14 | SKIPPED | F1: no fresh vapor pressures inside the triple-point inverse gap. |
| D3.15 | yes | tests/sverif.rs::fresh_oracle_points and regime_probes_sit_on_both_sides_of_each_threshold: m-t_freeze neighbor and chain cells pass. |
| D3.16 | yes | hardening::dew_point_from_vap_pres_accepts_exactly_the_saturation_pressures_of_the_ends passes (f64). |
| D3.17 | yes | hardening::h1_every_error_names_an_input_of_the_function and f32_api::domain_errors pass; fixture errors name moisture input. |
| D3.18 | yes | tests/psy8.rs dry-bulb regression tests run in workspace suite; hardening range test passes. |
| D3.19 | yes | tests/psy7.rs hot-humid regressions; oracle _wet_bulb_probe_above and system solver convention inspected. |
| D3.20 | SKIPPED | F1: no below/equal/above cells at each guarded denominator. | Recheck 6: ignored `core_guarded_denominators_agree_with_oracle` (F11) still fails.
| D3.21 | SKIPPED | F1: no neighbors at the zero of the standard-atmosphere power base. | Recheck 6: ignored `core_power_base_zero_agrees_with_oracle` (F12) still fails.
| D3.22 | no | F2 closed with documented exclusion: no public NoConvergence witness exists for current bounded solver paths; see the bounded argument below. This literal witness requirement is not met. |
| D3.23 | yes | hardening::h1_every_error_names_an_input_of_the_function and nonfinite_arguments_name_the_public_input pass; error fixtures replay. |
| D3.24 | yes | tests/sverif.rs::f32_overflow_is_the_documented_infinity: the 2 overflow cells (G4) return the infinity that the si32 and ip32 module docs state; f32_api::round_once covers underflow and signed zero. |
| D3.25 | yes | bounded_sweep_finds_no_public_convergence_failure passes; source bounds and private reduced-cap regression distinguish unreachable public cap exhaustion from injected failure. |
| D4.1 | yes | fixtures_replay route I plus properties.rs SI/IP round trips pass in sampled admissible domains. |
| D4.2 | SKIPPED | F1: floor cells exist, but no round-trip projection test. |
| D4.3 | yes | fixtures_replay route I reciprocal-pair checks use the spec bound. |
| D4.4 | yes | fresh_density_volume_conserves_mass_per_dry_air_mass passes in all four unit/width cells; fresh_oracle_points independently checks components. |
| D4.5 | yes | fresh_specific_humidity_conserves_water_mass passes in all four unit/width cells; independent O checks remain separate. |
| D4.6 | yes | fresh_vapor_pressure_deficit_balances_saturation_pressure passes in all four unit/width cells, including supersaturated values, using summed spec component bounds. |
| D4.7 | yes | routes::route_c_composites_equal_the_combination_of_their_parts and route_l_known_limits pass. |
| D4.8 | yes | routes::route_l_known_limits and properties SI/IP saturation round trips pass. |
| D4.9 | yes | routes::route_p_dew_point_wet_bulb_dry_bulb_are_ordered passes with branch exclusions. |
| D4.10 | yes | routes::route_p_saturation_pressure_rises_with_temperature_across_the_triple_point; properties dew-point monotonic tests pass. |
| D4.11 | yes | properties.rs SI/IP humidity_functions_are_monotonic passes. |
| D4.12 | yes | properties.rs SI/IP moist_air_state_functions_are_monotonic passes. |
| D4.13 | yes | properties.rs standard_atmosphere_falls_with_altitude and station_and_sea_level_pressure_are_inverse pass. |
| D4.14 | yes | properties::si_and_ip_agree_for_random_inputs_inside_the_common_range; fixture U replay uses spec bounds. |
| D5.1 | yes | Gate builds and invokes C, raw wasm/JS, Go/cgo, ctypes and pyo3; fresh_binding_consumers checks every applicable function/unit/width cell against independent O, with explicit inventory assertions. |
| D5.2 | yes | C99 capi/tests/replay.c consumer compiled and replayed 10,404 f64 rows plus 86 f32 rows; every applicable export exercised. |
| D5.3 | no | Gate C status/accessor/replay tests pass for reachable errors; public NoConvergence witness is excluded by the F2 bounded-solver argument, so the literal all-kinds witness requirement is unmet. |
| D5.4 | yes | Gate raw wasm replay enumerates metadata and passes 103 fixture files / 10,404 rows; static metadata checks also pass. |
| D5.5 | no | Gate wasm fixture/bit replay passes for both widths, metadata and reachable core/selector errors; public code 3 has no witness (F2 documented exclusion). |
| D5.6 | yes | Gate JavaScript smoke passes 236 checks; TypeScript consumer, wasm examples and native/wasm f64/f32 bit replay pass. |
| D5.7 | no | Gate JS smoke and fixture replay cover reachable errors/selectors; convergence-specific public witness is unavailable by F2 documented exclusion. |
| D5.8 | yes | go -C go test ./... passes pure Go inventory, fixtures, states and conversions. |
| D5.9 | no | Go tests cover constructed NoConvergence and reachable kinds; no public NoConvergence witness exists under the F2 bounded-solver argument. |
| D5.10 | yes | go -C go test ./... passes cgo calls for all function/unit/width cells and convenience calls. |
| D5.11 | yes | python/tests: 210 passed, including full fixture replay and state constructors. |
| D5.12 | no | ctypes replay covers reachable errors/selectors/loader; public convergence witness remains a documented F2 exclusion. |
| D5.13 | yes | pyo3 call/state/replay tests: part of 28 passing selected tests, all function/unit/width cells checked. |
| D5.14 | yes | pyo3 test_batch.py and test_replay.py batch tests passed, including full streams and invalid-buffer checks. |
| D5.15 | no | pyo3 tests cover reachable errors and selectors; public convergence witness remains a documented F2 exclusion. |
| D5.16 | yes | The gate runs tests/sverif.rs::c_replay_compares_every_fixture_row_at_f32 (every fixture row at both widths, bits equal to the Rust API) and the other binding replays. |
| D5.17 | yes | Gate fresh_binding_consumers passes 3,032 independent O outputs and 1,676 named errors per surface; wasm native bit replay and both-width fixture/state/rounding tests also pass. No unavailable X reference counts as evidence. |
| D6.1 | SKIPPED | F1: every_public_item_has_doc_and_f32_functions_have_examples checks all 180 public fn/const/type items in src/ (batch, error, single_precision, system, si, ip, si32, ip32) for a doc comment and an example on each f32 function; public_numeric_docs_name_units_ranges_and_sources checks units/ranges of the 86 f64 functions. Remaining: the 86 f32 functions have no Arguments or Sources blocks (they point to the f64 contract), and binding-language items are not audited. |
| D6.2 | SKIPPED | F1: function-doc lint checks structure, not every range/guard claim; full semantic audit incomplete. |
| D6.3 | SKIPPED | F1: inspected core Sources blocks use pinned PsychroLib attribution; exhaustive citation audit incomplete. |
| D6.4 | yes | Owner D45 classifies every family as published-coefficient calculation; tests/f32_api.rs::documented_contract and round_once, plus fresh_oracle_points, check the widening/round-once policy. |
| D6.5 | SKIPPED | F1: host Rust doctests run, and all 86 f32 functions carry an example (checked by tests/sverif.rs). Remaining: examples for every item in the binding languages are not established. |
| D6.6 | yes | documentation_describes_present_bindings passes against PLAN.md and generator prose; both Python implementations are in scope. |
| D6.7 | SKIPPED | F1: independent_data test checks model labels; every public accuracy claim not exhaustively audited. |
| D7.1 | SKIPPED | F1: read-only O digit replay retried with available mpmath; pinned PsychroLib source is absent from repository inputs, so original X generation cannot be independently reverified. |
| D7.2 | yes | 45 specs expose O/X and additional kinds; O psychro_model imports no implementation; fixture replay and speccheck pass. |
| D7.3 | SKIPPED | F1: new probes use common::measure and route-specific tol32; every existing assertion tolerance not exhaustively audited. |
| D7.4 | SKIPPED | F1: generated exclusion reasons/substitute paths pass checks; exhaustive test-exclusion mapping remains incomplete. The only ignored SVERIF test now names F1. |
| D7.5 | SKIPPED | F4 obsolete S13/no-solver prose is closed: generated_exclusions_name_substitute_coverage and generated_exclusion_documentation_is_current pass. F1: exhaustive included-edge-to-assertion mapping remains incomplete. |
| D7.6 | yes | fresh_points.py fixture_inputs checks both caller widths; tests/sverif.rs also rejects matching fixture tuples. |
| D7.7 | yes | Gate scalar/SIMD batch suites and ARM batch/doctests pass; fresh_architecture_contract host/ARM comparison reports 169 matching output/error records, including nonfinite names. |
| D7.8 | yes | TMPDIR and XDG_CACHE_HOME set to run-local target directories; nice -n 10 bash tools/gate.sh exits 0 and its final line is GATE GREEN. |
| D7.9 | yes | Direct git show at 05dd8601dd1d01d3964a752f22d162b80a742eb2: 134 unique IDs, 146 lines. git diff from 4862a4b463ae2de9385b3d529b191ce8eb6213f9 changes only docs/sverif/dod.md and its required worker note; no implementation/spec/fixture/generator changes. |

SVERIF: B 2027-01-01 ec0622bd
