# Methods of the comfort functions (src/comfort.rs)

Relative humidity `rel_hum` is a fraction from 0 to 1. Each function first checks that its
inputs are finite (`NonFinite`, naming the first bad input). The six `_u` forms are the same
formulas with exact partial derivatives; they add `fit_uncertainty` in quadrature.

## heat_index_f

**Calculates:** the heat index HI in degF from air temperature `t_f` in degF and `rel_hum`.

**Equation:** with R = 100 * rel_hum (percent) and T = `t_f`:

HI = -42.379 + 2.04901523 T + 10.14333127 R - 0.22475541 T R - 0.00683783 T^2
     - 0.05481717 R^2 + 0.00122874 T^2 R + 0.00085282 T R^2 - 0.00000199 T^2 R^2

**Steps in the code:**
1. Check that `t_f` and `rel_hum` are finite, then that `rel_hum` is in 0 to 1.
2. Check the fitted range: `t_f >= 80` and `rel_hum >= 0.4`. If `t_f` is below 80 the error
   names `t_f`; otherwise the error names `rel_hum`.
3. Evaluate the polynomial once. There is no iteration and no series.

**Range and errors:** `NonFinite`; `OutOfRange` for `rel_hum` outside 0 to 1 or outside the
fitted range. The source states a fit error of about 1.3 degF.

**Source:** the equation is published by the US National Weather Service (work
`nws-heat-index`). The coefficients are fitted numbers; they cannot be derived here.
The low- and high-humidity adjustments of that page are not built.

## heat_index_c

**Calculates:** the heat index in degC from `t_c` in degC and `rel_hum`.

**Equation:** the same nine-term form, with R = 100 * rel_hum, T = `t_c` and the Celsius
coefficients c1 = -8.78469475556, c2 = 1.61139411, c3 = 2.33854883889, c4 = -0.14611605,
c5 = -0.012308094, c6 = -0.0164248277778, c7 = 2.211732e-3, c8 = 7.2546e-4, c9 = -3.582e-6:

HI = c1 + c2 T + c3 R + c4 T R + c5 T^2 + c6 R^2 + c7 T^2 R + c8 T R^2 + c9 T^2 R^2

**Steps in the code:** check finite, then `rel_hum` in 0 to 1; convert `t_c` to degF
(`t_c * 1.8 + 32`) only to test the fitted range (80 degF and `rel_hum >= 0.4`); evaluate the
polynomial in degC once.

**Range and errors:** as `heat_index_f`, with the temperature limit 26.67 degC (80 degF).
The result differs from the degF form by less than 1e-6 K because the coefficients are rounded.

**Source:** coefficients for degrees Celsius from the article "Heat index" (work
`wikipedia-heat-index`). They are fitted numbers; they cannot be derived here.

## heat_index_f_or_air

**Calculates:** `heat_index_f` where the fit applies, otherwise the air temperature `t_f`.

**Steps in the code:** check finite and `rel_hum` in 0 to 1; if `t_f >= 80` and
`rel_hum >= 0.4` evaluate the degF polynomial of `heat_index_f`, otherwise return `t_f`.
**Range and errors:** `NonFinite`; `OutOfRange` for `rel_hum` outside 0 to 1 only.
**Source:** this is a definition built on `heat_index_f`; it adds no formula.

## heat_index_c_or_air

**Calculates:** `heat_index_c` where the fit applies, otherwise `t_c`.

**Steps in the code:** check finite and `rel_hum` in 0 to 1; convert `t_c` to degF to test the
range (80 degF, `rel_hum >= 0.4`); inside it evaluate the degC polynomial, otherwise return `t_c`.
**Range and errors:** as `heat_index_f_or_air`. **Source:** a definition; no new formula.

## heat_index_in_fitted_range

**Calculates:** whether the heat-index fit applies: `t_f >= 80 and rel_hum >= 0.4`.

**Steps in the code:** two comparisons and an `and`. It does not check for NaN or for
`rel_hum` above 1; a NaN gives `false`.
**Source:** a definition of the range of `heat_index_f`.

## wind_chill_f

**Calculates:** the wind chill in degF from `t_f` in degF and wind speed `v_mph` in mph.

**Equation:** with P = v^0.16:

WC = 35.74 + 0.6215 T - 35.75 P + 0.4275 T P

**Steps in the code:** check finite; if `t_f > 50` the error names `t_f`; else if
`v_mph <= 3` the error names `v_mph`; otherwise evaluate once (the power uses the crate
function `math::pow`).

**Range and errors:** `NonFinite`; `OutOfRange` for `t_f` above 50 or `v_mph` of 3 or less.

**Source:** the wind chill equation of the US National Weather Service (work `nws-wind-chill`).
The constants are published fitted numbers.

## wind_chill_f_or_air

**Calculates:** `wind_chill_f` inside its range (`t_f <= 50` and `v_mph > 3`), otherwise `t_f`.
**Steps in the code:** check finite, test the range, evaluate or return `t_f`.
**Range and errors:** `NonFinite` only. **Source:** a definition built on `wind_chill_f`.

## wind_chill_c

**Calculates:** the wind chill in degC from `t_c` in degC and `v_kmh` in km/h.

**Derivation:** start from the equation of `wind_chill_f` and the unit relations
T_F = 1.8 T_C + 32, v_mph = v_kmh / 1.609344 and WC_C = (WC_F - 32) / 1.8. Substituting gives
WC_C = (WC_F(1.8 T_C + 32, v_kmh / 1.609344) - 32) / 1.8, which is what the code does. No new
constant is added except the mile in kilometres (1.609344, exact by definition).

**Steps in the code:** check finite; convert the inputs to degF and mph; test the range of
`wind_chill_f` (errors name `t_c` or `v_kmh`); evaluate; convert back to degC.
**Range and errors:** as `wind_chill_f`, in the converted units.

## wind_chill_c_or_air

**Calculates:** `wind_chill_c` inside the range, otherwise `t_c`.
**Steps in the code:** check finite; convert; test the range; evaluate and convert back, or
return `t_c`. **Range and errors:** `NonFinite` only. **Source:** a definition.

## humidex

**Calculates:** the humidex (a number on a degC-like scale) from `t_c` and the dew point
`dew_point_c`, both in degC.

**Equation:** with Td = `dew_point_c` + 273.15 (K):

e = 6.11 exp(5417.7530 (1/273.16 - 1/Td))   (vapour pressure, in the units of the article)
humidex = `t_c` + 0.5555 (e - 10)

**Steps in the code:** check finite; if `dew_point_c <= -273.15` the error is `OutOfRange`
(`dew_point_c`); if `dew_point_c > t_c` the error is `InconsistentInputs`; evaluate the two
lines above. No iteration.

**Source:** the article "Humidex" (work `wikipedia-humidex`), which names Masterton and
Richardson (1979); that paper was not read (work `masterton1979`, read none).

## humidex_from_rh

**Calculates:** the humidex from `t_c` and `rel_hum`.

**Steps in the code:** compute the dew point with `si::t_dew_point_from_rel_hum(t_c, rel_hum)`
(its errors pass through, `rel_hum` outside 0 to 1 is `OutOfRange`); if that dew point is
above `t_c` (it can be, by rounding, at `rel_hum = 1`) use `t_c`; then call `humidex`.
**Source:** a composition of two functions (`si::t_dew_point_from_rel_hum`, see
`docs/methods/si-ip.md`, and `humidex`); it is a helper and has no source of its own.

## humidex_band

**Calculates:** the band of a humidex value `h`: `Under20` (h < 20), `From20To29` (20 <= h < 30),
`From30To39` (30 <= h < 40), `From40To45` (40 <= h <= 45) and `Over45` (h > 45).

**Steps in the code:** comparisons in that order. NaN is not `>= 20`, so it gives `Under20`.
**Source:** the bands of the article "Humidex" (work `wikipedia-humidex`); the function is a definition.
