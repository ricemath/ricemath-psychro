# Sources of the functions

Each work below is listed with the functions that use it and with what we know of it.
A work with the state "not read" is a gap: its functions stay in the open list.

## ASHRAE Handbook - Fundamentals, chapter 1 (2009)

- Key: `ashrae-handbook-2009` (book, 2009)
- Authors: ASHRAE
- Checked: no (a paid book; nobody here has read it; named by the doc comment of degree_of_saturation)
- Used by `degree_of_saturation`: see-also; missing; not read

## ASHRAE Handbook - Fundamentals, chapter 1 (2017)

- Key: `ashrae-handbook-2017` (book, 2017)
- Authors: ASHRAE
- Checked: no (a paid book; nobody here has read it; named by the doc comments of the functions)
- Used by `dry_air_density`: see-also; missing; not read
- Used by `dry_air_enthalpy`: see-also; missing; not read
- Used by `dry_air_volume`: see-also; missing; not read
- Used by `hum_ratio_from_enthalpy_and_t_dry_bulb`: see-also; missing; not read
- Used by `hum_ratio_from_rel_hum`: see-also; missing; not read
- Used by `hum_ratio_from_specific_hum`: see-also; missing; not read
- Used by `hum_ratio_from_t_dew_point`: see-also; missing; not read
- Used by `hum_ratio_from_t_wet_bulb`: see-also; missing; not read
- Used by `hum_ratio_from_vap_pres`: see-also; missing; not read
- Used by `moist_air_density`: see-also; missing; not read
- Used by `moist_air_enthalpy`: see-also; missing; not read
- Used by `moist_air_volume`: see-also; missing; not read
- Used by `rel_hum_from_hum_ratio`: see-also; missing; not read
- Used by `rel_hum_from_t_dew_point`: see-also; missing; not read
- Used by `rel_hum_from_t_wet_bulb`: see-also; missing; not read
- Used by `rel_hum_from_vap_pres`: see-also; missing; not read
- Used by `sat_air_enthalpy`: see-also; missing; not read
- Used by `sat_hum_ratio`: see-also; missing; not read
- Used by `sat_vap_pres`: see-also; missing; not read
- Used by `specific_hum_from_hum_ratio`: see-also; missing; not read
- Used by `standard_atm_pressure`: see-also; missing; not read
- Used by `standard_atm_temperature`: see-also; missing; not read
- Used by `t_celsius_from_t_kelvin`: see-also; missing; not read
- Used by `t_dew_point_from_hum_ratio`: see-also; missing; not read
- Used by `t_dew_point_from_rel_hum`: see-also; missing; not read
- Used by `t_dew_point_from_t_wet_bulb`: see-also; missing; not read
- Used by `t_dew_point_from_vap_pres`: see-also; missing; not read
- Used by `t_dry_bulb_from_enthalpy_and_hum_ratio`: see-also; missing; not read
- Used by `t_dry_bulb_from_moist_air_volume_and_hum_ratio`: see-also; missing; not read
- Used by `t_fahrenheit_from_t_rankine`: see-also; missing; not read
- Used by `t_kelvin_from_t_celsius`: see-also; missing; not read
- Used by `t_rankine_from_t_fahrenheit`: see-also; missing; not read
- Used by `t_wet_bulb_from_hum_ratio`: see-also; missing; not read
- Used by `t_wet_bulb_from_rel_hum`: see-also; missing; not read
- Used by `t_wet_bulb_from_t_dew_point`: see-also; missing; not read
- Used by `vap_pres_from_hum_ratio`: see-also; missing; not read
- Used by `vap_pres_from_rel_hum`: see-also; missing; not read
- Used by `vap_pres_from_t_dew_point`: see-also; missing; not read

## Introduction to Theoretical Meteorology

- Key: `hess1959` (book, 1959)
- Authors: Hess
- Checked: no (named by the doc comments of sea_level_pressure and station_pressure; not read)
- Used by `sea_level_pressure`: see-also; missing; not read
- Used by `station_pressure`: see-also; missing; not read

## Title not recorded here; the work is named only by the Wikipedia article Humidex

- Key: `masterton1979` (report, 1979)
- Authors: Masterton, Richardson
- Checked: no
- Used by `humidex`: see-also; missing; not read

## PsychroLib: a library of psychrometric functions to calculate thermodynamic properties of air

- Key: `meyer2019` (paper, 2019)
- Authors: Meyer, D., Thevenard, D.
- Container: Journal of Open Source Software
- Volume: 4
- Issue: 33
- Pages: 1137
- Doi: 10.21105/joss.01137
- Checked: Crossref register, 2026-12-25 (publication data only; the Summary was read as paper/paper.md of the PsychroLib repository)
- Used by `calc_from_rel_hum`: see-also; Summary (paper/paper.md of the PsychroLib repository at the same commit); read directly
- Used by `calc_from_t_dew_point`: see-also; Summary (paper/paper.md of the PsychroLib repository at the same commit); read directly
- Used by `calc_from_t_wet_bulb`: see-also; Summary (paper/paper.md of the PsychroLib repository at the same commit); read directly
- Used by `sat_vap_pres`: see-also; Summary (paper/paper.md of the PsychroLib repository at the same commit); read directly

## NWS heat index page

- Key: `nws-heat-index` (web, n.d.)
- Authors: US National Weather Service
- Url: https://www.weather.gov/ama/heatindex
- Checked: no (src/comfort.rs says it was read via another copy on 2026-12-24)
- Used by `heat_index_f`: formula; heat-index equation in degF and the fit error of 1.3 degF; known through an unnamed copy of the page (src/comfort.rs does not name it)

## NWS wind chill chart page

- Key: `nws-wind-chill` (web, n.d.)
- Authors: US National Weather Service
- Url: https://www.weather.gov/safety/cold-wind-chill-chart
- Checked: no (src/comfort.rs says it was read via another copy on 2026-12-24)
- Used by `wind_chill_c`: see-also; wind chill equation; known through an unnamed copy of the page (src/comfort.rs does not name it)
- Used by `wind_chill_f`: formula; wind chill equation; known through an unnamed copy of the page (src/comfort.rs does not name it)

## Boundary Layer Climates

- Key: `oke1987` (book, 1987)
- Authors: Oke, T. R.
- Checked: no (named by the doc comment of vapor_pressure_deficit; not read)
- Used by `vapor_pressure_deficit`: see-also; missing; not read

## PsychroLib 2.5.0, src/python/psychrolib/__init__.py (MIT licence)

- Key: `psychrolib` (code, 2023)
- Authors: The PsychroLib Contributors
- Url: https://github.com/psychrometrics/psychrolib
- Checked: no (read as source code at commit 3066345dc8cf91bf59134147cf917f982c1fce13, dated 2023-01-06; see PROVENANCE.md)
- Used by `calc_from_rel_hum`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function CalcPsychrometricsFromRelHum and its docstring; read directly
- Used by `calc_from_t_dew_point`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function CalcPsychrometricsFromTDewPoint and its docstring; read directly
- Used by `calc_from_t_wet_bulb`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function CalcPsychrometricsFromTWetBulb and its docstring; read directly
- Used by `degree_of_saturation`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetDegreeOfSaturation and its docstring; read directly
- Used by `dry_air_density`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirDensity and its docstring; read directly
- Used by `dry_air_enthalpy`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirEnthalpy and its docstring; read directly
- Used by `dry_air_volume`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetDryAirVolume and its docstring; read directly
- Used by `hum_ratio_from_enthalpy_and_t_dry_bulb`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromEnthalpyAndTDryBulb and its docstring; read directly
- Used by `hum_ratio_from_rel_hum`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromRelHum and its docstring; read directly
- Used by `hum_ratio_from_specific_hum`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromSpecificHum and its docstring; read directly
- Used by `hum_ratio_from_t_dew_point`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromTDewPoint and its docstring; read directly
- Used by `hum_ratio_from_t_wet_bulb`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromTWetBulb and its docstring; read directly
- Used by `hum_ratio_from_vap_pres`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetHumRatioFromVapPres and its docstring; read directly
- Used by `moist_air_density`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirDensity and its docstring; read directly
- Used by `moist_air_enthalpy`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirEnthalpy and its docstring; read directly
- Used by `moist_air_volume`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetMoistAirVolume and its docstring; read directly
- Used by `rel_hum_from_hum_ratio`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromHumRatio and its docstring; read directly
- Used by `rel_hum_from_t_dew_point`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromTDewPoint and its docstring; read directly
- Used by `rel_hum_from_t_wet_bulb`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromTWetBulb and its docstring; read directly
- Used by `rel_hum_from_vap_pres`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetRelHumFromVapPres and its docstring; read directly
- Used by `sat_air_enthalpy`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatAirEnthalpy and its docstring; read directly
- Used by `sat_hum_ratio`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatHumRatio and its docstring; read directly
- Used by `sat_vap_pres`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSatVapPres and its docstring; read directly
- Used by `sea_level_pressure`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSeaLevelPressure and its docstring; read directly
- Used by `specific_hum_from_hum_ratio`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetSpecificHumFromHumRatio and its docstring; read directly
- Used by `standard_atm_pressure`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetStandardAtmPressure and its docstring; read directly
- Used by `standard_atm_temperature`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetStandardAtmTemperature and its docstring; read directly
- Used by `station_pressure`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetStationPressure and its docstring; read directly
- Used by `t_celsius_from_t_kelvin`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTCelsiusFromTKelvin and its docstring; read directly
- Used by `t_dew_point_from_hum_ratio`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromHumRatio and its docstring; read directly
- Used by `t_dew_point_from_rel_hum`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromRelHum and its docstring; read directly
- Used by `t_dew_point_from_t_wet_bulb`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromTWetBulb and its docstring; read directly
- Used by `t_dew_point_from_vap_pres`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDewPointFromVapPres and its docstring; read directly
- Used by `t_dry_bulb_from_enthalpy_and_hum_ratio`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDryBulbFromEnthalpyAndHumRatio and its docstring; read directly
- Used by `t_dry_bulb_from_moist_air_volume_and_hum_ratio`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTDryBulbFromMoistAirVolumeAndHumRatio and its docstring; read directly
- Used by `t_fahrenheit_from_t_rankine`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTFahrenheitFromTRankine and its docstring; read directly
- Used by `t_kelvin_from_t_celsius`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTKelvinFromTCelsius and its docstring; read directly
- Used by `t_rankine_from_t_fahrenheit`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTRankineFromTFahrenheit and its docstring; read directly
- Used by `t_wet_bulb_from_hum_ratio`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromHumRatio and its docstring; read directly
- Used by `t_wet_bulb_from_rel_hum`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromRelHum and its docstring; read directly
- Used by `t_wet_bulb_from_t_dew_point`: algorithm; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetTWetBulbFromTDewPoint and its docstring; read directly
- Used by `vap_pres_from_hum_ratio`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromHumRatio and its docstring; read directly
- Used by `vap_pres_from_rel_hum`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromRelHum and its docstring; read directly
- Used by `vap_pres_from_t_dew_point`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetVapPresFromTDewPoint and its docstring; read directly
- Used by `vapor_pressure_deficit`: formula; src/python/psychrolib/__init__.py at commit 3066345dc8cf91bf59134147cf917f982c1fce13, function GetVaporPressureDeficit and its docstring; read directly

## Meteorology for Scientists and Engineers

- Key: `stull2000` (book, 2000)
- Authors: Stull
- Edition: 2nd
- Checked: no (named by the doc comments of sea_level_pressure and station_pressure; not read)
- Used by `sea_level_pressure`: see-also; missing; not read
- Used by `station_pressure`: see-also; missing; not read

## an unnamed copy of the page (src/comfort.rs does not name it)

- Key: `unnamed-copy` (web, n.d.)
- Authors: none named
- Checked: no

## Heat index

- Key: `wikipedia-heat-index` (web, n.d.)
- Authors: Wikipedia contributors
- Container: Wikipedia, the free encyclopedia
- Checked: no (src/comfort.rs says it was read via another copy on 2026-12-24)
- Used by `heat_index_c`: constants; fitted range and the coefficients for degrees Celsius; known through an unnamed copy of the page (src/comfort.rs does not name it)

## Humidex

- Key: `wikipedia-humidex` (web, n.d.)
- Authors: Wikipedia contributors
- Container: Wikipedia, the free encyclopedia
- Checked: no (src/comfort.rs says it was read via another copy on 2026-12-24)
- Used by `humidex`: formula; humidex equation; known through an unnamed copy of the page (src/comfort.rs does not name it)
- Used by `humidex_band`: range; humidex bands; known through an unnamed copy of the page (src/comfort.rs does not name it)
