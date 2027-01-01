# SVERIF follow-ups after recheck 6 (2027-01-01, base ec0622bd)

Grade B. Open rows:

- F1 (B): statements D1.47, D1.48, D2.2, D3.3, D3.11, D3.14, D3.20, D3.21, D4.2, D6.1, D6.2, D6.3, D6.5, D6.7, D7.1, D7.3, D7.4 and D7.5 stay SKIPPED. Limit: D1.47, D1.48, D2.2 and D7.1 need the pinned PsychroLib checkout from the owner; we may not fetch it. The others need exhaustive audits.
- F8 (B), D3.3: format-limit cells; fails `tests/sverif.rs::core_format_limits_agree_with_oracle` (ignored).
- F9 (B), D3.11: saturation-threshold neighbors; fails `tests/sverif.rs::core_saturation_pressure_neighbors_agree_with_oracle` (ignored).
- F11 (B), D3.20: guarded denominators; fails `tests/sverif.rs::core_guarded_denominators_agree_with_oracle` (ignored).
- F12 (B), D3.21: atmosphere power base; fails `tests/sverif.rs::core_power_base_zero_agrees_with_oracle` (ignored).

Closed in recheck 6: F7 (D3.4 is yes), F6.

Open C header gaps found by `tests/sverif_doc_audit_core.rs::every_c_header_item_has_its_documents_or_a_finding` (grade B, each needs a header doc fix in a later row):

- F13 (B): C-GAP ricemath_psychro.h no document
- F13 (B): C-GAP ricemath_psychro.h no example
- F13 (B): C-GAP ricemath_psychro.h no source
- F13 (B): C-GAP ricemath_psychro_comfort.h no document
- F13 (B): C-GAP ricemath_psychro_comfort.h no errors
- F13 (B): C-GAP ricemath_psychro_comfort.h no source
- F13 (B): C-GAP ricemath_psychro_comfort_uncertain.h no document
- F13 (B): C-GAP ricemath_psychro_comfort_uncertain.h no errors
- F13 (B): C-GAP ricemath_psychro_comfort_uncertain.h no source
- F13 (B): C-GAP ricemath_psychro_forms.h no document
- F13 (B): C-GAP ricemath_psychro_forms.h no errors
- F13 (B): C-GAP ricemath_psychro_forms.h no example
- F13 (B): C-GAP ricemath_psychro_forms.h no source
- F13 (B): C-GAP ricemath_psychro_uncertain.h no document
- F13 (B): C-GAP ricemath_psychro_uncertain.h no errors
- F13 (B): C-GAP ricemath_psychro_uncertain.h no example
- F13 (B): C-GAP ricemath_psychro_uncertain.h no source
- F13 (B): C-GAP ricemath_psychro_uncertain.h no unit
- F13 (B): C-GAP ricemath_psychro_whole_task.h no errors
- F13 (B): C-GAP ricemath_psychro_whole_task.h no source

Open binding-document gaps found by `tests/sverif_doc_audit_languages_2.rs` (each needs a document fix in a later row):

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

Open unit gaps found by `tests/sverif_doc_audit_languages_1.rs` (`cargo test --offline --test sverif_doc_audit_languages_1`). Each gap below is a finding: the item has no unit in its comment or on its page.

AUDIT-GAP-ADA: 18 items without a unit: Apply, Bypass_Factor_Of, Dry_Air_Mass_Flow, Evaluate, Exp, Heat_Index_C_Or_Air, Heat_Index_F_Or_Air, Humidify_Steam, Kind_Text, Ln, Mix_Fraction_For_Temperature, Note_Text, Pow, Round, Sensible_Heat, Wind_Chill_C_Or_Air, Wind_Chill_F_Or_Air, Call_<n> (generated Call_3 to Call_174)

AUDIT-GAP-GO: 123 items without a unit: BulkWithStatistics, BypassFactorOf, CalcFromRelHumPropagate, CalcFromRelHumU, CalcFromTDewPointPropagate, CalcFromTDewPointU, CalcFromTWetBulbPropagate, CalcFromTWetBulbU, CoilBypass, CoilLoadsU, DegreeOfSaturationPropagate, DegreeOfSaturationU, DryAirDensityPropagate, DryAirDensityU, DryAirEnthalpyPropagate, DryAirEnthalpyU, DryAirMassFlow, DryAirVolumePropagate, DryAirVolumeU, Exact, Exp, Files, Gradient, HeatIndexC32, HeatIndexCOrAir32, HeatIndexF32, HeatIndexFOrAir32, HeatIndexInFittedRange32, HumRatioFromEnthalpyAndTDryBulbPropagate, HumRatioFromEnthalpyAndTDryBulbU, HumRatioFromRelHumPropagate, HumRatioFromRelHumU, HumRatioFromSpecificHumPropagate, HumRatioFromSpecificHumU, HumRatioFromTDewPointPropagate, HumRatioFromTDewPointU, HumRatioFromTWetBulbPropagate, HumRatioFromTWetBulbU, HumRatioFromVapPresPropagate, HumRatioFromVapPresU, Humidex32, HumidexBand32, HumidexBandOf, HumidexFromRH32, HumidifySteam, Log, Merge, MixFractionForTemperature, MixStreamsU, MoistAirDensityPropagate, MoistAirDensityU, MoistAirEnthalpyPropagate, MoistAirEnthalpyU, MoistAirVolumePropagate, MoistAirVolumeU, NewMeasured, NewStatistics, Num, Pow, ReadJSONL, RelHumFromHumRatioPropagate, RelHumFromHumRatioU, RelHumFromTDewPointPropagate, RelHumFromTDewPointU, RelHumFromTWetBulbPropagate, RelHumFromTWetBulbU, RelHumFromVapPresPropagate, RelHumFromVapPresU, SatAirEnthalpyPropagate, SatAirEnthalpyU, SatHumRatioPropagate, SatHumRatioU, SatVapPresPropagate, SatVapPresU, SeaLevelPressurePropagate, SeaLevelPressureU, SpecificHumFromHumRatioPropagate, SpecificHumFromHumRatioU, StandardAtmPressurePropagate, StandardAtmPressureU, StandardAtmTemperaturePropagate, StandardAtmTemperatureU, StationPressurePropagate, StationPressureU, String, TCelsiusFromTKelvinPropagate, TCelsiusFromTKelvinU, TDewPointFromHumRatioPropagate, TDewPointFromHumRatioU, TDewPointFromRelHumPropagate, TDewPointFromRelHumU, TDewPointFromTWetBulbPropagate, TDewPointFromTWetBulbU, TDewPointFromVapPresPropagate, TDewPointFromVapPresU, TDryBulbFromEnthalpyAndHumRatioPropagate, TDryBulbFromEnthalpyAndHumRatioU, TDryBulbFromMoistAirVolumeAndHumRatioPropagate, TDryBulbFromMoistAirVolumeAndHumRatioU, TFahrenheitFromTRankinePropagate, TFahrenheitFromTRankineU, TKelvinFromTCelsiusPropagate, TKelvinFromTCelsiusU, TRankineFromTFahrenheitPropagate, TRankineFromTFahrenheitU, TWetBulbFromHumRatioPropagate, TWetBulbFromHumRatioU, TWetBulbFromRelHumPropagate, TWetBulbFromRelHumU, TWetBulbFromTDewPointPropagate, TWetBulbFromTDewPointU, To32, VapPresFromHumRatioPropagate, VapPresFromHumRatioU, VapPresFromRelHumPropagate, VapPresFromTDewPointPropagate, VapPresFromTDewPointU, VaporPressureDeficitPropagate, VaporPressureDeficitU, WindChillC32, WindChillCOrAir32, WindChillF32, WindChillFOrAir32

AUDIT-GAP-JAVA: 42 items without a unit: BulkStatistics, CalcFromRelHumMeasured, CalcFromTDewPointMeasured, CalcFromTWetBulbMeasured, Snapshot, Summary, bypassFactorOfIp, bypassFactorOfSi, coilBypassIp, coilBypassSi, coilLoadsIp, coilLoadsSi, dryAirMassFlowIp, dryAirMassFlowSi, exact, heatIndexCOrAir, heatIndexCOrAirF32, heatIndexFOrAir, heatIndexFOrAirF32, humidexBand, humidexBandF32, humidifyAdiabaticIp, humidifyAdiabaticSi, humidifySteamIp, humidifySteamSi, inputIndex, inputName, isAvailable, kind, kindName, merge, mixStreamsIp, mixStreamsSi, sensibleHeatIp, sensibleHeatSi, toString, version, warnings, windChillCOrAir, windChillCOrAirF32, windChillFOrAir, windChillFOrAirF32

AUDIT-GAP-PYTHON: 3 items without a unit: batch_kernel, call32_array, call32_batch

AUDIT-GAP-R: 133 items without a unit: bypass_factor_of_ip, bypass_factor_of_si, calc_from_rel_hum_ip, calc_from_rel_hum_ip_f32, calc_from_rel_hum_si, calc_from_rel_hum_si_f32, calc_from_t_dew_point_ip, calc_from_t_dew_point_ip_f32, calc_from_t_dew_point_si, calc_from_t_dew_point_si_f32, calc_from_t_wet_bulb_ip, calc_from_t_wet_bulb_ip_f32, calc_from_t_wet_bulb_si, calc_from_t_wet_bulb_si_f32, coil_bypass_ip, coil_bypass_si, coil_loads_ip, coil_loads_si, dry_air_density_ip, dry_air_density_ip_f32, dry_air_density_si, dry_air_density_si_f32, dry_air_enthalpy_ip, dry_air_enthalpy_ip_f32, dry_air_enthalpy_si, dry_air_enthalpy_si_f32, dry_air_mass_flow_ip, dry_air_mass_flow_si, dry_air_volume_ip, dry_air_volume_ip_f32, dry_air_volume_si, dry_air_volume_si_f32, heat_index_c_or_air, heat_index_c_or_air_f32, heat_index_f_or_air, heat_index_f_or_air_f32, humidex_band, humidex_band_f32, humidify_adiabatic_ip, humidify_adiabatic_si, humidify_steam_ip, humidify_steam_si, mix_streams_ip, mix_streams_si, moist_air_density_ip, moist_air_density_ip_f32, moist_air_density_si, moist_air_density_si_f32, moist_air_enthalpy_ip, moist_air_enthalpy_ip_f32, moist_air_enthalpy_si, moist_air_enthalpy_si_f32, moist_air_volume_ip, moist_air_volume_ip_f32, moist_air_volume_si, moist_air_volume_si_f32, psychro_version, rel_hum_from_t_dew_point_ip, rel_hum_from_t_dew_point_ip_f32, rel_hum_from_t_dew_point_si, rel_hum_from_t_dew_point_si_f32, rel_hum_from_t_wet_bulb_ip, rel_hum_from_t_wet_bulb_ip_f32, rel_hum_from_t_wet_bulb_si, rel_hum_from_t_wet_bulb_si_f32, rel_hum_from_vap_pres_ip, rel_hum_from_vap_pres_ip_f32, rel_hum_from_vap_pres_si, rel_hum_from_vap_pres_si_f32, sat_air_enthalpy_ip, sat_air_enthalpy_ip_f32, sat_air_enthalpy_si, sat_air_enthalpy_si_f32, sat_vap_pres_ip_f32, sat_vap_pres_si_f32, sea_level_pressure_ip, sea_level_pressure_ip_f32, sea_level_pressure_si, sea_level_pressure_si_f32, sensible_heat_ip, sensible_heat_si, standard_atm_pressure_ip, standard_atm_pressure_ip_f32, standard_atm_pressure_si, standard_atm_pressure_si_f32, standard_atm_temperature_ip, standard_atm_temperature_ip_f32, standard_atm_temperature_si, standard_atm_temperature_si_f32, station_pressure_ip, station_pressure_ip_f32, station_pressure_si, station_pressure_si_f32, t_dew_point_from_rel_hum_ip, t_dew_point_from_rel_hum_ip_f32, t_dew_point_from_rel_hum_si, t_dew_point_from_rel_hum_si_f32, t_dew_point_from_t_wet_bulb_ip, t_dew_point_from_t_wet_bulb_ip_f32, t_dew_point_from_t_wet_bulb_si, t_dew_point_from_t_wet_bulb_si_f32, t_dew_point_from_vap_pres_ip, t_dew_point_from_vap_pres_ip_f32, t_dew_point_from_vap_pres_si, t_dew_point_from_vap_pres_si_f32, t_fahrenheit_from_t_rankine_ip, t_fahrenheit_from_t_rankine_ip_f32, t_rankine_from_t_fahrenheit_ip, t_rankine_from_t_fahrenheit_ip_f32, t_wet_bulb_from_rel_hum_ip, t_wet_bulb_from_rel_hum_ip_f32, t_wet_bulb_from_rel_hum_si, t_wet_bulb_from_rel_hum_si_f32, t_wet_bulb_from_t_dew_point_ip, t_wet_bulb_from_t_dew_point_ip_f32, t_wet_bulb_from_t_dew_point_si, t_wet_bulb_from_t_dew_point_si_f32, vap_pres_from_rel_hum_ip, vap_pres_from_rel_hum_ip_f32, vap_pres_from_rel_hum_si, vap_pres_from_rel_hum_si_f32, vap_pres_from_t_dew_point_ip, vap_pres_from_t_dew_point_ip_f32, vap_pres_from_t_dew_point_si, vap_pres_from_t_dew_point_si_f32, vapor_pressure_deficit_ip, vapor_pressure_deficit_ip_f32, vapor_pressure_deficit_si, vapor_pressure_deficit_si_f32, wind_chill_c_or_air, wind_chill_c_or_air_f32, wind_chill_f_or_air, wind_chill_f_or_air_f32

AUDIT-GAP-WASM: 4 items without a unit: air_state, close, merge, statistics

