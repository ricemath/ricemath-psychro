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
STATUS: repaired (oracle-cell coverage). `python3 -I tools/sverif/fresh_points.py --check-existing` reproduces the generated cells; `tests/sverif.rs::fresh_oracle_points` compares every expanded cell and pins disagreement counts. Implementation repairs remain outside this tests-only task.
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1: D3.3, D3.11, D3.14, D3.20, D3.21 and D4.2. No ignored tests to turn on. Add oracle cells for subnormals, smallest normals and largest finite values, total pressure at saturation, the triple-point inverse gap, guarded denominators, the zero of the power base, and round-trip projections. A disagreement becomes a new finding with an ignored test.
Evidence: `core_format_limits_cover_every_input` checks both signs of the smallest subnormal, smallest normal and largest finite for every input, variant and width, including existing fixture coverage. `core_boundary_families_cover_both_widths` checks boundary neighbors and projections. `core_public_saturation_equality_rejects_conflicts` checks equality using the public saturation result. `core_triple_point_gap_agrees_with_oracle` and `core_round_trip_projections_agree_with_oracle` run without ignore; the projection calls execute both public operations. Gap probes include capped dry bulbs and the two gap ends; f32 can have no representable pressure strictly inside a narrow gap, so its rounded boundary neighbors are compared rather than claiming an exact interior witness.
New findings (the ignored tests were run and failed before being marked ignored; the active fresh-oracle test still compares every cell and pins their counts):
- F8, D3.3 (86 comparisons): format-limit cells expose both overflow-policy differences and finite-result disagreements. The oracle retains high-precision values outside binary64/binary32; these must not all be described as implementation defects. Ignored test: `tests/sverif.rs::core_format_limits_agree_with_oracle`.
- F9, D3.11 (65 comparisons): the independently calculated saturation threshold and its binary evaluation differ, changing range decisions and amplifying error in near-zero pressure differences. Ignored test: `tests/sverif.rs::core_saturation_pressure_neighbors_agree_with_oracle`.
- F11, D3.20 (23 comparisons): rounded absolute-temperature, enthalpy and mean-column denominators differ from exact decimal-formula guards near zero. Ignored test: `tests/sverif.rs::core_guarded_denominators_agree_with_oracle`.
- F12, D3.21 (5 comparisons): the rounded atmosphere power base differs near its exact root; one SI neighbor with a negative exact base returns zero. Ignored test: `tests/sverif.rs::core_power_base_zero_agrees_with_oracle`.
The generator applies the explicit additional guards of the dry/moist density and volume, enthalpy inversion and pressure-column specs independently; the historical formula oracle omits these guards. Opposite signs are aligned TSV vectors (`|`), and bundle fields use comma-separated names/values; both readers expand every scalar comparison. No tolerance or existing check was removed or widened. No implementation, grade or report change is made.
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
STATUS: cannot be closed in this repository in this run: the audit of every public item of each language is larger than the 40-minute session; it stays a separate task.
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

KEY_TAIL: SVERIF-FIX-R5-4-DOC-AUDIT-LANGUAGES-1
TITLE: Audit of the documents of each public item (python, wasm, go, ada, r, java)
STATUS: audited by tests/sverif_doc_audit_languages_1.rs (`cargo test --offline --test sverif_doc_audit_languages_1`). Each gap below is a finding: the item has no unit in its comment or on its page. The lines name the items; the text of a document is not written in this task.

AUDIT-GAP-ADA: 18 items without a unit: Apply, Bypass_Factor_Of, Dry_Air_Mass_Flow, Evaluate, Exp, Heat_Index_C_Or_Air, Heat_Index_F_Or_Air, Humidify_Steam, Kind_Text, Ln, Mix_Fraction_For_Temperature, Note_Text, Pow, Round, Sensible_Heat, Wind_Chill_C_Or_Air, Wind_Chill_F_Or_Air, Call_<n> (generated Call_3 to Call_174)

AUDIT-GAP-GO: 123 items without a unit: BulkWithStatistics, BypassFactorOf, CalcFromRelHumPropagate, CalcFromRelHumU, CalcFromTDewPointPropagate, CalcFromTDewPointU, CalcFromTWetBulbPropagate, CalcFromTWetBulbU, CoilBypass, CoilLoadsU, DegreeOfSaturationPropagate, DegreeOfSaturationU, DryAirDensityPropagate, DryAirDensityU, DryAirEnthalpyPropagate, DryAirEnthalpyU, DryAirMassFlow, DryAirVolumePropagate, DryAirVolumeU, Exact, Exp, Files, Gradient, HeatIndexC32, HeatIndexCOrAir32, HeatIndexF32, HeatIndexFOrAir32, HeatIndexInFittedRange32, HumRatioFromEnthalpyAndTDryBulbPropagate, HumRatioFromEnthalpyAndTDryBulbU, HumRatioFromRelHumPropagate, HumRatioFromRelHumU, HumRatioFromSpecificHumPropagate, HumRatioFromSpecificHumU, HumRatioFromTDewPointPropagate, HumRatioFromTDewPointU, HumRatioFromTWetBulbPropagate, HumRatioFromTWetBulbU, HumRatioFromVapPresPropagate, HumRatioFromVapPresU, Humidex32, HumidexBand32, HumidexBandOf, HumidexFromRH32, HumidifySteam, Log, Merge, MixFractionForTemperature, MixStreamsU, MoistAirDensityPropagate, MoistAirDensityU, MoistAirEnthalpyPropagate, MoistAirEnthalpyU, MoistAirVolumePropagate, MoistAirVolumeU, NewMeasured, NewStatistics, Num, Pow, ReadJSONL, RelHumFromHumRatioPropagate, RelHumFromHumRatioU, RelHumFromTDewPointPropagate, RelHumFromTDewPointU, RelHumFromTWetBulbPropagate, RelHumFromTWetBulbU, RelHumFromVapPresPropagate, RelHumFromVapPresU, SatAirEnthalpyPropagate, SatAirEnthalpyU, SatHumRatioPropagate, SatHumRatioU, SatVapPresPropagate, SatVapPresU, SeaLevelPressurePropagate, SeaLevelPressureU, SpecificHumFromHumRatioPropagate, SpecificHumFromHumRatioU, StandardAtmPressurePropagate, StandardAtmPressureU, StandardAtmTemperaturePropagate, StandardAtmTemperatureU, StationPressurePropagate, StationPressureU, String, TCelsiusFromTKelvinPropagate, TCelsiusFromTKelvinU, TDewPointFromHumRatioPropagate, TDewPointFromHumRatioU, TDewPointFromRelHumPropagate, TDewPointFromRelHumU, TDewPointFromTWetBulbPropagate, TDewPointFromTWetBulbU, TDewPointFromVapPresPropagate, TDewPointFromVapPresU, TDryBulbFromEnthalpyAndHumRatioPropagate, TDryBulbFromEnthalpyAndHumRatioU, TDryBulbFromMoistAirVolumeAndHumRatioPropagate, TDryBulbFromMoistAirVolumeAndHumRatioU, TFahrenheitFromTRankinePropagate, TFahrenheitFromTRankineU, TKelvinFromTCelsiusPropagate, TKelvinFromTCelsiusU, TRankineFromTFahrenheitPropagate, TRankineFromTFahrenheitU, TWetBulbFromHumRatioPropagate, TWetBulbFromHumRatioU, TWetBulbFromRelHumPropagate, TWetBulbFromRelHumU, TWetBulbFromTDewPointPropagate, TWetBulbFromTDewPointU, To32, VapPresFromHumRatioPropagate, VapPresFromHumRatioU, VapPresFromRelHumPropagate, VapPresFromTDewPointPropagate, VapPresFromTDewPointU, VaporPressureDeficitPropagate, VaporPressureDeficitU, WindChillC32, WindChillCOrAir32, WindChillF32, WindChillFOrAir32

AUDIT-GAP-JAVA: 42 items without a unit: BulkStatistics, CalcFromRelHumMeasured, CalcFromTDewPointMeasured, CalcFromTWetBulbMeasured, Snapshot, Summary, bypassFactorOfIp, bypassFactorOfSi, coilBypassIp, coilBypassSi, coilLoadsIp, coilLoadsSi, dryAirMassFlowIp, dryAirMassFlowSi, exact, heatIndexCOrAir, heatIndexCOrAirF32, heatIndexFOrAir, heatIndexFOrAirF32, humidexBand, humidexBandF32, humidifyAdiabaticIp, humidifyAdiabaticSi, humidifySteamIp, humidifySteamSi, inputIndex, inputName, isAvailable, kind, kindName, merge, mixStreamsIp, mixStreamsSi, sensibleHeatIp, sensibleHeatSi, toString, version, warnings, windChillCOrAir, windChillCOrAirF32, windChillFOrAir, windChillFOrAirF32

AUDIT-GAP-PYTHON: 3 items without a unit: batch_kernel, call32_array, call32_batch

AUDIT-GAP-R: 133 items without a unit: bypass_factor_of_ip, bypass_factor_of_si, calc_from_rel_hum_ip, calc_from_rel_hum_ip_f32, calc_from_rel_hum_si, calc_from_rel_hum_si_f32, calc_from_t_dew_point_ip, calc_from_t_dew_point_ip_f32, calc_from_t_dew_point_si, calc_from_t_dew_point_si_f32, calc_from_t_wet_bulb_ip, calc_from_t_wet_bulb_ip_f32, calc_from_t_wet_bulb_si, calc_from_t_wet_bulb_si_f32, coil_bypass_ip, coil_bypass_si, coil_loads_ip, coil_loads_si, dry_air_density_ip, dry_air_density_ip_f32, dry_air_density_si, dry_air_density_si_f32, dry_air_enthalpy_ip, dry_air_enthalpy_ip_f32, dry_air_enthalpy_si, dry_air_enthalpy_si_f32, dry_air_mass_flow_ip, dry_air_mass_flow_si, dry_air_volume_ip, dry_air_volume_ip_f32, dry_air_volume_si, dry_air_volume_si_f32, heat_index_c_or_air, heat_index_c_or_air_f32, heat_index_f_or_air, heat_index_f_or_air_f32, humidex_band, humidex_band_f32, humidify_adiabatic_ip, humidify_adiabatic_si, humidify_steam_ip, humidify_steam_si, mix_streams_ip, mix_streams_si, moist_air_density_ip, moist_air_density_ip_f32, moist_air_density_si, moist_air_density_si_f32, moist_air_enthalpy_ip, moist_air_enthalpy_ip_f32, moist_air_enthalpy_si, moist_air_enthalpy_si_f32, moist_air_volume_ip, moist_air_volume_ip_f32, moist_air_volume_si, moist_air_volume_si_f32, psychro_version, rel_hum_from_t_dew_point_ip, rel_hum_from_t_dew_point_ip_f32, rel_hum_from_t_dew_point_si, rel_hum_from_t_dew_point_si_f32, rel_hum_from_t_wet_bulb_ip, rel_hum_from_t_wet_bulb_ip_f32, rel_hum_from_t_wet_bulb_si, rel_hum_from_t_wet_bulb_si_f32, rel_hum_from_vap_pres_ip, rel_hum_from_vap_pres_ip_f32, rel_hum_from_vap_pres_si, rel_hum_from_vap_pres_si_f32, sat_air_enthalpy_ip, sat_air_enthalpy_ip_f32, sat_air_enthalpy_si, sat_air_enthalpy_si_f32, sat_vap_pres_ip_f32, sat_vap_pres_si_f32, sea_level_pressure_ip, sea_level_pressure_ip_f32, sea_level_pressure_si, sea_level_pressure_si_f32, sensible_heat_ip, sensible_heat_si, standard_atm_pressure_ip, standard_atm_pressure_ip_f32, standard_atm_pressure_si, standard_atm_pressure_si_f32, standard_atm_temperature_ip, standard_atm_temperature_ip_f32, standard_atm_temperature_si, standard_atm_temperature_si_f32, station_pressure_ip, station_pressure_ip_f32, station_pressure_si, station_pressure_si_f32, t_dew_point_from_rel_hum_ip, t_dew_point_from_rel_hum_ip_f32, t_dew_point_from_rel_hum_si, t_dew_point_from_rel_hum_si_f32, t_dew_point_from_t_wet_bulb_ip, t_dew_point_from_t_wet_bulb_ip_f32, t_dew_point_from_t_wet_bulb_si, t_dew_point_from_t_wet_bulb_si_f32, t_dew_point_from_vap_pres_ip, t_dew_point_from_vap_pres_ip_f32, t_dew_point_from_vap_pres_si, t_dew_point_from_vap_pres_si_f32, t_fahrenheit_from_t_rankine_ip, t_fahrenheit_from_t_rankine_ip_f32, t_rankine_from_t_fahrenheit_ip, t_rankine_from_t_fahrenheit_ip_f32, t_wet_bulb_from_rel_hum_ip, t_wet_bulb_from_rel_hum_ip_f32, t_wet_bulb_from_rel_hum_si, t_wet_bulb_from_rel_hum_si_f32, t_wet_bulb_from_t_dew_point_ip, t_wet_bulb_from_t_dew_point_ip_f32, t_wet_bulb_from_t_dew_point_si, t_wet_bulb_from_t_dew_point_si_f32, vap_pres_from_rel_hum_ip, vap_pres_from_rel_hum_ip_f32, vap_pres_from_rel_hum_si, vap_pres_from_rel_hum_si_f32, vap_pres_from_t_dew_point_ip, vap_pres_from_t_dew_point_ip_f32, vap_pres_from_t_dew_point_si, vap_pres_from_t_dew_point_si_f32, vapor_pressure_deficit_ip, vapor_pressure_deficit_ip_f32, vapor_pressure_deficit_si, vapor_pressure_deficit_si_f32, wind_chill_c_or_air, wind_chill_c_or_air_f32, wind_chill_f_or_air, wind_chill_f_or_air_f32

AUDIT-GAP-WASM: 4 items without a unit: air_state, close, merge, statistics

