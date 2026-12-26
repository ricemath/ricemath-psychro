# Methods of the SI and IP functions (src/si.rs, src/ip.rs, src/system.rs)

The `si` and `ip` modules have the same functions. Both call the one core in `src/system.rs`; the two modules differ only in the constants of the unit system (SI: degC, Pa, kg/kg, J/kg, m3/kg; IP: degF, psi, lb/lb, Btu/lb, ft3/lb). Each function first checks that its inputs are finite (`NonFinite`, naming the first bad input in the order of the parameters), then the ranges, then the relations between the inputs. The humidity ratio W is floored at 1e-7 where it is used as a result or input. `MOLAR_MASS_RATIO` = 0.621945 and `VOLUME_FACTOR` = 1.607858. The solvers use bisection with a bracket width of 1e-14 and at most 200 halvings.

The formulas were read in the code of PsychroLib (see `PROVENANCE.md`). The ASHRAE Handbook is a paid book that nobody here has read; it appears only as a see-also source, as cited by PsychroLib. (See also: further reading only)

## sat_vap_pres

**Calculates:** the saturation vapour pressure p_ws of water, over liquid water at or above the triple point and over ice below it, from the dry-bulb temperature `t_dry_bulb` (SI: degC to Pa; IP: degF to psi).  
**Equation:** p_ws = exp( a/T + b + c T + d T^2 + e T^3 + f T^4 + g ln T ), with T the absolute temperature: T = t + 273.15 K (SI) or t + 459.67 degR (IP). The coefficients a to g are in the tables of `src/system.rs` (`SI`, `IP`; fields `water` and `ice`); the liquid set has f = 0.

**Steps in the code:**
1. Check that `t_dry_bulb` is finite.
2. Check that it lies in the range of the system (SI: -100 to 200 degC; IP: -148 to 392 degF); else `OutOfRange` on `t_dry_bulb`.
3. Choose the ice coefficients when `t_dry_bulb` is below the triple point (SI 0.01 degC, IP 32.018 degF), else the water coefficients. The decimal triple point is not a binary64 number: the float nearest to it lies just above it, so that float uses the water set.
4. Evaluate the polynomial by Horner's rule, add `a/T` and `g ln T`, and take the exponential (portable `math::exp`, `math::ln`). No iteration.

**Range and errors:** `NonFinite`; `OutOfRange` outside the range above.  
**Source:** PsychroLib function `GetSatVapPres` and its docstring (work `psychrolib`, read directly). The formula is read in the PsychroLib code. Its original source is the ASHRAE Handbook (see-also, not read). (See also: further reading only)

## vap_pres_from_rel_hum

**Calculates:** the partial pressure of water vapour p_w from `t_dry_bulb` and the relative humidity `rel_hum` (a fraction).  
**Equation:** p_w = rel_hum * p_ws(t_dry_bulb)  (definition of relative humidity as the ratio of p_w to p_ws).

**Steps in the code:**
1. Check that both inputs are finite.
2. Check `rel_hum` in 0 to 1; else `OutOfRange` on `rel_hum`.
3. Evaluate p_ws as in `sat_vap_pres` (a temperature out of range is `OutOfRange` on `t_dry_bulb`) and multiply.

**Range and errors:** `NonFinite`; `OutOfRange` for `rel_hum` or `t_dry_bulb`.  
**Source:** PsychroLib function `GetVapPresFromRelHum` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## rel_hum_from_vap_pres

**Calculates:** the relative humidity (fraction) from `t_dry_bulb` and the vapour pressure `vap_pres`.  
**Equation:** rel_hum = p_w / p_ws(t_dry_bulb).

**Steps in the code:**
1. Check that both inputs are finite.
2. Check `vap_pres` is not negative; else `OutOfRange` on `vap_pres`.
3. Divide by p_ws (as in `sat_vap_pres`). A non-finite quotient is `OutOfRange` on `vap_pres`. The result may exceed 1: it is not capped.

**Range and errors:** `NonFinite`; `OutOfRange` for a negative `vap_pres`, a temperature out of range or an overflow.  
**Source:** PsychroLib function `GetRelHumFromVapPres` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## vap_pres_from_t_dew_point

**Calculates:** the vapour pressure from the dew-point temperature.  
**Equation:** p_w = p_ws(t_dew_point): the dew point is by definition the temperature at which p_ws equals p_w.

**Steps in the code:**
1. Check that `t_dew_point` is finite.
2. Evaluate p_ws at `t_dew_point`; a value outside the temperature range is `OutOfRange` on `t_dew_point`.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetVapPresFromTDewPoint` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## t_dew_point_from_vap_pres

**Calculates:** the dew-point temperature from `t_dry_bulb` and the vapour pressure `vap_pres`, by solving p_ws(t_dew) = p_w.  
**Equation:** t_dew = the smallest t in the range with p_ws(t) >= p_w, and not above `t_dry_bulb`.

**Steps in the code:**
1. Check that both inputs are finite.
2. `dew_point_from_pw` (shared by the dew-point functions): p_w must lie between p_ws at the lowest and at the highest temperature of the range, else `OutOfRange` on the input that carried it (here `vap_pres`).
3. Check `t_dry_bulb` in the range; else `OutOfRange` on `t_dry_bulb` (the vapour pressure is checked first).
4. Bisection on the whole range with at most 200 halvings; stop when the bracket is 1e-14 wide or no float lies between its ends; the test is `p_ws(t) >= p_w`, which is monotone, so a step at the triple point is no problem. After the cap the error is `NoConvergence`.
5. Return min(t_dew, `t_dry_bulb`).

**Range and errors:** `NonFinite`; `OutOfRange`; `NoConvergence` (not reached in practice: bisection needs about 60 halvings).  
**Source:** PsychroLib function `GetTDewPointFromVapPres` and its docstring (work `psychrolib`, read directly). src/system.rs says that PsychroLib iterates from the dry bulb; this crate uses bisection, so the result is the root within the solver tolerance, not the same bits as an iteration.

## rel_hum_from_t_dew_point

**Calculates:** the relative humidity from the dry-bulb and the dew-point temperatures.  
**Equation:** rel_hum = p_ws(t_dew_point) / p_ws(t_dry_bulb).

**Steps in the code:**
1. Check both inputs are finite.
2. `t_dew_point > t_dry_bulb` is `InconsistentInputs` on `t_dew_point`.
3. Evaluate both saturation pressures (`OutOfRange` names the temperature that is out of range) and divide.

**Range and errors:** `NonFinite`; `InconsistentInputs`; `OutOfRange`.  
**Source:** PsychroLib function `GetRelHumFromTDewPoint` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## t_dew_point_from_rel_hum

**Calculates:** the dew point from `t_dry_bulb` and `rel_hum`.  
**Equation:** p_w = rel_hum p_ws(t_dry_bulb); then t_dew as in `t_dew_point_from_vap_pres`.

**Steps in the code:**
1. Check both inputs are finite and `rel_hum` in 0 to 1.
2. Compute p_w; solve for the dew point with `dew_point_from_pw`, reporting `rel_hum` when p_w is below the lowest saturation pressure of the range.

**Range and errors:** `NonFinite`; `OutOfRange` (`rel_hum`, `t_dry_bulb`); `NoConvergence`.  
**Source:** PsychroLib function `GetTDewPointFromRelHum` and its docstring (work `psychrolib`, read directly).

## hum_ratio_from_vap_pres

**Calculates:** the humidity ratio W (mass of water per mass of dry air) from the vapour pressure and the total pressure.  
**Equation:** W = 0.621945 p_w / (p - p_w); 0.621945 is the ratio of the molar masses of water and dry air (`MOLAR_MASS_RATIO`). The result is floored at 1e-7.

**Steps in the code:**
1. Check both inputs are finite; `vap_pres` not negative; `pressure` above 0.
2. `vap_pres >= pressure` is `InconsistentInputs` on `pressure`.
3. Compute W; a non-finite result is `OutOfRange` on `pressure`; then raise W to 1e-7 if it is lower (the floor of the crate).

**Range and errors:** `NonFinite`; `OutOfRange`; `InconsistentInputs`.  
**Source:** PsychroLib function `GetHumRatioFromVapPres` and its docstring (work `psychrolib`, read directly).

## vap_pres_from_hum_ratio

**Calculates:** the vapour pressure from the humidity ratio and the total pressure.  
**Equation:** p_w = p W / (0.621945 + W), with W floored at 1e-7.

**Steps in the code:**
1. Check both inputs are finite; `hum_ratio` not negative; `pressure` above 0.
2. Floor W at 1e-7; compute `p W / (0.621945 + W)`; if the product overflows, use `p (W / (0.621945 + W))` (same value when the first form fits).

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetVapPresFromHumRatio` and its docstring (work `psychrolib`, read directly).

## hum_ratio_from_rel_hum

**Calculates:** the humidity ratio from `t_dry_bulb`, `rel_hum` and `pressure`.  
**Equation:** p_w = rel_hum p_ws(t_dry_bulb); W = 0.621945 p_w / (p - p_w) (floored at 1e-7).

**Steps in the code:**
1. Check inputs finite, `rel_hum` in 0 to 1, `pressure` above 0.
2. Compute p_w and then W as in `hum_ratio_from_vap_pres` (`InconsistentInputs` on `pressure` when p_w >= p).

**Range and errors:** `NonFinite`; `OutOfRange`; `InconsistentInputs`.  
**Source:** PsychroLib function `GetHumRatioFromRelHum` and its docstring (work `psychrolib`, read directly).

## rel_hum_from_hum_ratio

**Calculates:** the relative humidity from `t_dry_bulb`, `hum_ratio` and `pressure`.  
**Equation:** p_w = p W / (0.621945 + W); rel_hum = p_w / p_ws(t_dry_bulb).

**Steps in the code:**
1. Check inputs finite, `hum_ratio` not negative, `pressure` above 0.
2. Compute p_w as in `vap_pres_from_hum_ratio`, divide by p_ws; a non-finite quotient is `OutOfRange` on `pressure`. The result is not capped at 1.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetRelHumFromHumRatio` and its docstring (work `psychrolib`, read directly).

## hum_ratio_from_t_dew_point

**Calculates:** the humidity ratio from the dew point and the pressure.  
**Equation:** p_w = p_ws(t_dew_point); W = 0.621945 p_w / (p - p_w).

**Steps in the code:**
1. Check inputs finite and `pressure` above 0.
2. Evaluate p_ws at the dew point (`OutOfRange` on `t_dew_point`) and convert as in `hum_ratio_from_vap_pres`.

**Range and errors:** `NonFinite`; `OutOfRange`; `InconsistentInputs`.  
**Source:** PsychroLib function `GetHumRatioFromTDewPoint` and its docstring (work `psychrolib`, read directly).

## t_dew_point_from_hum_ratio

**Calculates:** the dew point from `t_dry_bulb`, `hum_ratio` and `pressure`.  
**Equation:** p_w = p W / (0.621945 + W); then t_dew as in `t_dew_point_from_vap_pres`.

**Steps in the code:**
1. Check inputs finite, `hum_ratio` not negative, `pressure` above 0.
2. Compute p_w and solve with `dew_point_from_pw`, reporting `hum_ratio` when p_w is outside the saturation range.

**Range and errors:** `NonFinite`; `OutOfRange` (`hum_ratio`, `t_dry_bulb`); `NoConvergence`.  
**Source:** PsychroLib function `GetTDewPointFromHumRatio` and its docstring (work `psychrolib`, read directly).

## specific_hum_from_hum_ratio

**Calculates:** the specific humidity q (water per mass of moist air) from the humidity ratio W.  
**Equation:** q = W / (1 + W), with W floored at 1e-7.

**Steps in the code:**
1. Check that `hum_ratio` is finite and not negative.
2. Floor W at 1e-7 and divide.

**Range and errors:** `NonFinite`; `OutOfRange` for a negative `hum_ratio`.  
**Source:** PsychroLib function `GetSpecificHumFromHumRatio` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## hum_ratio_from_specific_hum

**Calculates:** the humidity ratio from the specific humidity.  
**Equation:** W = q / (1 - q), floored at 1e-7.

**Steps in the code:**
1. Check that `specific_hum` is finite.
2. Check 0 <= q < 1; else `OutOfRange`.
3. Divide and floor.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetHumRatioFromSpecificHum` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## hum_ratio_from_t_wet_bulb

**Calculates:** the humidity ratio from dry-bulb and wet-bulb temperatures and the pressure.  
**Equation:** W_s* = 0.621945 p_ws(t*) / (p - p_ws(t*)) (saturated air at the wet bulb t*); W = ((a - b t*) W_s* - c (t - t*)) / (a + d t - e t*). The constants (a, b, c, d, e) are a table in `src/system.rs`: for t* at or above freezing SI (2501, 2.326, 1.006, 1.86, 4.186) and IP (1093, 0.556, 0.240, 0.444, 1.0); below freezing SI (2830, 0.24, 1.006, 1.86, 2.1) and IP (1220, 0.04, 0.240, 0.444, 0.48). Freezing is 0 degC or 32 degF.

**Steps in the code:**
1. Check inputs finite and `pressure` above 0.
2. `t_wet_bulb > t_dry_bulb` is `InconsistentInputs` on `t_wet_bulb`.
3. Compute W_s* from p_ws at the wet bulb (`OutOfRange` on `t_wet_bulb`; `InconsistentInputs` on `pressure` when p_ws >= p).
4. Pick the constant set by the wet bulb; if the denominator is 0 or below, `OutOfRange` on `t_dry_bulb`; evaluate W; a non-finite value is `OutOfRange` on `t_dry_bulb`; floor at 1e-7.

**Range and errors:** `NonFinite`; `InconsistentInputs`; `OutOfRange`.  
**Source:** PsychroLib function `GetHumRatioFromTWetBulb` and its docstring (work `psychrolib`, read directly).

## t_wet_bulb_from_hum_ratio

**Calculates:** the wet-bulb temperature from `t_dry_bulb`, `hum_ratio` and `pressure`, by solving the wet-bulb equation of `hum_ratio_from_t_wet_bulb` for t*.  
**Equation:** Find t* in [t_dew, t_dry] with W(t_dry, t*, p) = W; W rises with t*.

**Steps in the code:**
1. Check inputs finite, `hum_ratio` not negative, `pressure` above 0; floor W at 1e-7.
2. Compute the dew point with `t_dew_point_from_hum_ratio` (its errors pass through).
3. Bisection between the dew point and `t_dry_bulb`, at most 200 halvings, stop at 1e-14 width: each probe asks whether the wet-bulb equation at the probe gives a humidity ratio above the target. A probe whose p_ws is above the pressure counts as the floor (not above) (the comment in src/system.rs says PsychroLib floors it); equal pressures count as above; `NoConvergence` after the cap.

**Range and errors:** `NonFinite`; `OutOfRange`; `NoConvergence`.  
**Source:** PsychroLib function `GetTWetBulbFromHumRatio` and its docstring (work `psychrolib`, read directly). This crate solves by bisection; the iteration of PsychroLib was not compared step by step here.

## t_wet_bulb_from_t_dew_point

**Calculates:** the wet bulb from dry bulb, dew point and pressure.  
**Equation:** W = W(t_dew) as in `hum_ratio_from_t_dew_point`; then `t_wet_bulb_from_hum_ratio`.

**Steps in the code:**
1. Check inputs finite; `t_dew_point > t_dry_bulb` is `InconsistentInputs` on `t_dew_point`.
2. Compute W from the dew point, then the wet bulb; an error that names `hum_ratio` is renamed `t_dew_point`.

**Range and errors:** `NonFinite`; `InconsistentInputs`; `OutOfRange`; `NoConvergence`.  
**Source:** PsychroLib function `GetTWetBulbFromTDewPoint` and its docstring (work `psychrolib`, read directly).

## t_wet_bulb_from_rel_hum

**Calculates:** the wet bulb from dry bulb, relative humidity and pressure.  
**Equation:** W = `hum_ratio_from_rel_hum`; then `t_wet_bulb_from_hum_ratio`.

**Steps in the code:**
1. Check inputs finite and `rel_hum` in 0 to 1.
2. Compute W, then the wet bulb; an error that names `hum_ratio` is renamed `rel_hum`.

**Range and errors:** `NonFinite`; `OutOfRange`; `InconsistentInputs`; `NoConvergence`.  
**Source:** PsychroLib function `GetTWetBulbFromRelHum` and its docstring (work `psychrolib`, read directly).

## rel_hum_from_t_wet_bulb

**Calculates:** the relative humidity from dry bulb, wet bulb and pressure.  
**Equation:** W = `hum_ratio_from_t_wet_bulb`; then `rel_hum_from_hum_ratio`.

**Steps in the code:**
1. `t_wet_bulb > t_dry_bulb` is `InconsistentInputs` on `t_wet_bulb`.
2. Compute W, then the relative humidity; an error that names `hum_ratio` is renamed `t_wet_bulb`.

**Range and errors:** `NonFinite`; `InconsistentInputs`; `OutOfRange`.  
**Source:** PsychroLib function `GetRelHumFromTWetBulb` and its docstring (work `psychrolib`, read directly).

## t_dew_point_from_t_wet_bulb

**Calculates:** the dew point from dry bulb, wet bulb and pressure.  
**Equation:** W = `hum_ratio_from_t_wet_bulb`; then `t_dew_point_from_hum_ratio`.

**Steps in the code:**
1. `t_wet_bulb > t_dry_bulb` is `InconsistentInputs` on `t_wet_bulb`.
2. Compute W, then the dew point; an error that names `hum_ratio` is renamed `t_wet_bulb`.

**Range and errors:** `NonFinite`; `InconsistentInputs`; `OutOfRange`; `NoConvergence`.  
**Source:** PsychroLib function `GetTDewPointFromTWetBulb` and its docstring (work `psychrolib`, read directly).

## sat_hum_ratio

**Calculates:** the humidity ratio of saturated air at `t_dry_bulb` and `pressure`.  
**Equation:** W_s = 0.621945 p_ws(t) / (p - p_ws(t)).

**Steps in the code:**
1. Check inputs finite and `pressure` above 0.
2. Evaluate p_ws (`OutOfRange` on `t_dry_bulb`) and convert as in `hum_ratio_from_vap_pres`; `InconsistentInputs` on `pressure` when p_ws >= p.

**Range and errors:** `NonFinite`; `OutOfRange`; `InconsistentInputs`.  
**Source:** PsychroLib function `GetSatHumRatio` and its docstring (work `psychrolib`, read directly).

## sat_air_enthalpy

**Calculates:** the enthalpy of saturated air.  
**Equation:** h = h_moist(t, W_s) with W_s from `sat_hum_ratio`; h_moist is given in `moist_air_enthalpy`.

**Steps in the code:**
1. Compute W_s with `sat_hum_ratio` (its checks and errors).
2. Call the moist-air enthalpy at `t_dry_bulb` and W_s.

**Range and errors:** As `sat_hum_ratio` and `moist_air_enthalpy`.  
**Source:** PsychroLib function `GetSatAirEnthalpy` and its docstring (work `psychrolib`, read directly).

## degree_of_saturation

**Calculates:** the degree of saturation: the ratio of the humidity ratio to that of saturated air at the same temperature and pressure.  
**Equation:** mu = W / W_s(t, p), with W floored at 1e-7.

**Steps in the code:**
1. Check `hum_ratio` finite and not negative; compute W_s with `sat_hum_ratio` (its checks).
2. Divide; a non-finite quotient is `OutOfRange` on `hum_ratio`.

**Range and errors:** `NonFinite`; `OutOfRange`; `InconsistentInputs`.  
**Source:** PsychroLib function `GetDegreeOfSaturation` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## vapor_pressure_deficit

**Calculates:** the vapour pressure deficit, the difference between the saturation and the actual vapour pressure.  
**Equation:** VPD = p_ws(t) (1 - rel_hum), with rel_hum from `rel_hum_from_hum_ratio`.

**Steps in the code:**
1. Check `hum_ratio` not negative.
2. Compute the relative humidity from W (its checks); compute p_ws; multiply. A non-finite result is `OutOfRange` on `pressure`. The relative humidity is not capped, so the result is negative above saturation.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetVaporPressureDeficit` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## dry_air_enthalpy

**Calculates:** the enthalpy of dry air from the temperature.  
**Equation:** h = s cp_a t, with cp_a = 1.006 kJ/(kg K) and s = 1000 (SI, result in J/kg) or cp_a = 0.240 Btu/(lb degF) and s = 1 (IP).

**Steps in the code:**
1. Multiply; a non-finite result is `OutOfRange` on `t_dry_bulb`. No range check.

**Range and errors:** `OutOfRange` on overflow.  
**Source:** PsychroLib function `GetDryAirEnthalpy` and its docstring (work `psychrolib`, read directly).

## dry_air_volume

**Calculates:** the specific volume of dry air (per mass of dry air).  
**Equation:** v = R_da T / (k p): R_da = 287.042 J/(kg K) and k = 1 (SI), or 53.350 ft lbf/(lb degR) and k = 144 (IP, psi to lbf/ft2); T absolute.

**Steps in the code:**
1. Check inputs finite; `pressure` above 0.
2. T = t + 273.15 (SI) or t + 459.67 (IP); T of 0 or below is `OutOfRange` on `t_dry_bulb`.
3. Evaluate; a non-finite result is `OutOfRange` on `pressure`.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetDryAirVolume` and its docstring (work `psychrolib`, read directly).

## dry_air_density

**Calculates:** the density of dry air.  
**Equation:** rho = k p / (R_da T), with the constants of `dry_air_volume`.

**Steps in the code:**
1. As `dry_air_volume`, with the quotient inverted.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetDryAirDensity` and its docstring (work `psychrolib`, read directly).

## moist_air_enthalpy

**Calculates:** the enthalpy of moist air per mass of dry air.  
**Equation:** h = s (cp_a t + W (L + cp_v t)); SI: cp_a 1.006, L 2501, cp_v 1.86 (kJ/kg, s = 1000); IP: cp_a 0.240, L 1061, cp_v 0.444 (Btu/lb, s = 1). W floored at 1e-7.

**Steps in the code:**
1. Check `hum_ratio` finite and not negative; floor it.
2. Evaluate; a non-finite result is `OutOfRange` on `t_dry_bulb`.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetMoistAirEnthalpy` and its docstring (work `psychrolib`, read directly).

## t_dry_bulb_from_enthalpy_and_hum_ratio

**Calculates:** the dry-bulb temperature from the enthalpy and the humidity ratio (the inverse of `moist_air_enthalpy` in t).  
**Equation:** t = (h / s - L W) / (cp_a + cp_v W), constants as in `moist_air_enthalpy`.

**Steps in the code:**
1. Check `hum_ratio` not negative; floor W at 1e-7.
2. Evaluate; a non-finite result is `OutOfRange` on `enthalpy`.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetTDryBulbFromEnthalpyAndHumRatio` and its docstring (work `psychrolib`, read directly).

## hum_ratio_from_enthalpy_and_t_dry_bulb

**Calculates:** the humidity ratio from the enthalpy and the dry bulb (the inverse of `moist_air_enthalpy` in W).  
**Equation:** W = (h / s - cp_a t) / (L + cp_v t).

**Steps in the code:**
1. Compute the denominator `L + cp_v t`; 0 or below is `OutOfRange` on `t_dry_bulb`.
2. Evaluate; a non-finite value is `OutOfRange` on `enthalpy`; floor at 1e-7.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetHumRatioFromEnthalpyAndTDryBulb` and its docstring (work `psychrolib`, read directly).

## moist_air_volume

**Calculates:** the specific volume of moist air per mass of dry air.  
**Equation:** v = R_da T (1 + 1.607858 W) / (k p), constants as in `dry_air_volume`; W floored at 1e-7.

**Steps in the code:**
1. Check `hum_ratio` not negative and `pressure` above 0; T as in `dry_air_volume`.
2. Evaluate; a non-finite result is `OutOfRange` on `pressure`.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetMoistAirVolume` and its docstring (work `psychrolib`, read directly).

## t_dry_bulb_from_moist_air_volume_and_hum_ratio

**Calculates:** the dry bulb from the moist-air volume, the humidity ratio and the pressure.  
**Equation:** T = v k p / (R_da (1 + 1.607858 W)); t = T - 273.15 (SI) or T - 459.67 (IP).

**Steps in the code:**
1. Check `hum_ratio` not negative and `pressure` above 0; floor W.
2. Evaluate and subtract the offset; a non-finite result is `OutOfRange` on `volume`.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetTDryBulbFromMoistAirVolumeAndHumRatio` and its docstring (work `psychrolib`, read directly).

## moist_air_density

**Calculates:** the density of moist air (mass of dry air plus water per volume).  
**Equation:** rho = (1 + W) / v, with v from `moist_air_volume`.

**Steps in the code:**
1. Check `hum_ratio` not negative and `pressure` above 0; floor W.
2. Compute v (its checks); divide; a non-finite result is `OutOfRange` on `pressure`.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetMoistAirDensity` and its docstring (work `psychrolib`, read directly).

## standard_atm_pressure

**Calculates:** the pressure of the standard atmosphere at an altitude.  
**Equation:** p = p0 (1 - k z)^5.2559; SI: p0 = 101325 Pa, k = 2.25577e-5 per m; IP: p0 = 14.696 psi, k = 6.8754e-6 per ft.

**Steps in the code:**
1. Compute the base `1 - k z`; below 0 is `OutOfRange` on `altitude`.
2. Raise it to the power 5.2559 (`math::pow`) and multiply; a non-finite result is `OutOfRange` on `altitude`.

**Range and errors:** `OutOfRange` on `altitude`.  
**Source:** PsychroLib function `GetStandardAtmPressure` and its docstring (work `psychrolib`, read directly).

## standard_atm_temperature

**Calculates:** the temperature of the standard atmosphere at an altitude.  
**Equation:** t = t0 - k z; SI: t0 = 15 degC, k = 0.0065 K/m; IP: t0 = 59 degF, k = 0.00356620 degF/ft.

**Steps in the code:**
1. Evaluate; a non-finite result is `OutOfRange` on `altitude`.

**Range and errors:** `OutOfRange`.  
**Source:** PsychroLib function `GetStandardAtmTemperature` and its docstring (work `psychrolib`, read directly).

## sea_level_pressure

**Calculates:** the pressure reduced to sea level from the station pressure, the altitude and the dry bulb.  
**Equation:** p_0 = p_s exp(z / H); H = R T_m / g with T_m = t + c z / 2 absolute (SI: c = 0.0065 K/m, R = 287.055, g = 9.807; IP: c = 0.0036, R = 53.351, g = 1).

**Steps in the code:**
1. Compute T_m; 0 or below is `OutOfRange` on `t_dry_bulb`.
2. Compute H, then `p_s exp(z / H)`; a non-finite result is `OutOfRange` on `altitude`.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetSeaLevelPressure` and its docstring (work `psychrolib`, read directly).

## station_pressure

**Calculates:** the pressure at the station from the sea-level pressure.  
**Equation:** p_s = p_0 / exp(z / H), with H as in `sea_level_pressure`.

**Steps in the code:**
1. As `sea_level_pressure`, with the division.

**Range and errors:** `NonFinite`; `OutOfRange`.  
**Source:** PsychroLib function `GetStationPressure` and its docstring (work `psychrolib`, read directly).

## t_celsius_from_t_kelvin

**Calculates:** a temperature in another scale: t_C = T_K - 273.15.  
**Equation:** t_C = T_K - 273.15.

**Steps in the code:**
1. Check that `t_kelvin` is finite (`NonFinite`).
2. Add the offset; a non-finite sum is `OutOfRange`.

**Range and errors:** `NonFinite`; `OutOfRange` on overflow. No physical range is checked (a value below absolute zero is converted).  
**Source:** PsychroLib function `GetTCelsiusFromTKelvin` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## t_kelvin_from_t_celsius

**Calculates:** a temperature in another scale: T_K = t_C + 273.15.  
**Equation:** T_K = t_C + 273.15.

**Steps in the code:**
1. Check that `t_celsius` is finite (`NonFinite`).
2. Add the offset; a non-finite sum is `OutOfRange`.

**Range and errors:** `NonFinite`; `OutOfRange` on overflow. No physical range is checked (a value below absolute zero is converted).  
**Source:** PsychroLib function `GetTKelvinFromTCelsius` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## t_fahrenheit_from_t_rankine

**Calculates:** a temperature in another scale: t_F = T_R - 459.67.  
**Equation:** t_F = T_R - 459.67.

**Steps in the code:**
1. Check that `t_rankine` is finite (`NonFinite`).
2. Add the offset; a non-finite sum is `OutOfRange`.

**Range and errors:** `NonFinite`; `OutOfRange` on overflow. No physical range is checked (a value below absolute zero is converted).  
**Source:** PsychroLib function `GetTFahrenheitFromTRankine` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## t_rankine_from_t_fahrenheit

**Calculates:** a temperature in another scale: T_R = t_F + 459.67.  
**Equation:** T_R = t_F + 459.67.

**Steps in the code:**
1. Check that `t_fahrenheit` is finite (`NonFinite`).
2. Add the offset; a non-finite sum is `OutOfRange`.

**Range and errors:** `NonFinite`; `OutOfRange` on overflow. No physical range is checked (a value below absolute zero is converted).  
**Source:** PsychroLib function `GetTRankineFromTFahrenheit` and its docstring (work `psychrolib`, read directly). The relation is a definition or a simple helper.

## calc_from_rel_hum

**Calculates:** all main properties of moist air from `t_dry_bulb`, `rel_hum` and `pressure`.  
**Equation:** No new equation: it calls the functions below in this order.

**Steps in the code:**
1. W = `hum_ratio_from_rel_hum`.
2. `t_wet_bulb = t_wet_bulb_from_hum_ratio(t_dry_bulb, W, p)` and `t_dew_point = t_dew_point_from_hum_ratio(...)`.
3. Then the tail shared by the three `calc_from_*` functions: `vap_pres_from_hum_ratio`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation`.
4. The field `rel_hum` holds the input. An error that names `hum_ratio` is renamed `rel_hum`.

**Range and errors:** The errors of the called functions: `NonFinite`, `OutOfRange`, `InconsistentInputs`, `NoConvergence`.  
**Source:** PsychroLib function `CalcPsychrometricsFromRelHum` and its docstring (work `psychrolib`, read directly).

## calc_from_t_dew_point

**Calculates:** all main properties of moist air from `t_dry_bulb`, `t_dew_point` and `pressure`.  
**Equation:** No new equation: it calls the functions below in this order.

**Steps in the code:**
1. `t_dew_point > t_dry_bulb` is `InconsistentInputs` on `t_dew_point`.
2. W = `hum_ratio_from_t_dew_point`; `t_wet_bulb = t_wet_bulb_from_hum_ratio`; `rel_hum = rel_hum_from_hum_ratio`.
3. The shared tail as in `calc_from_rel_hum`. The field `t_dew_point` holds the input. Errors that name `hum_ratio` are renamed `t_dew_point`.

**Range and errors:** The errors of the called functions.  
**Source:** PsychroLib function `CalcPsychrometricsFromTDewPoint` and its docstring (work `psychrolib`, read directly).

## calc_from_t_wet_bulb

**Calculates:** all main properties of moist air from `t_dry_bulb`, `t_wet_bulb` and `pressure`.  
**Equation:** No new equation: it calls the functions below in this order.

**Steps in the code:**
1. W = `hum_ratio_from_t_wet_bulb` (`InconsistentInputs` when the wet bulb is above the dry bulb).
2. `t_dew_point = t_dew_point_from_hum_ratio`; `rel_hum = rel_hum_from_hum_ratio`.
3. The shared tail as in `calc_from_rel_hum`. The field `t_wet_bulb` holds the input. Errors that name `hum_ratio` are renamed `t_wet_bulb`.

**Range and errors:** The errors of the called functions.  
**Source:** PsychroLib function `CalcPsychrometricsFromTWetBulb` and its docstring (work `psychrolib`, read directly).
