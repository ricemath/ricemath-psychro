//! Comfort indices: heat index, wind chill and humidex.
//!
//! Relative humidity is a fraction from 0 to 1, as in the other functions of the crate; the
//! heat-index formulas convert it to percent inside. Every function is `no_std`, allocates
//! nothing and returns the crate [`Error`]. The `_u` forms follow the style of
//! [`crate::uncertain`]: exact partial derivatives of the formulas, inputs independent, plus a
//! `fit_uncertainty` (a standard deviation of the fit itself, in the unit of the result, 0 for
//! none) added in quadrature. The module [`single`] has the `f32` forms.
//!
//! Heat index and wind chill have a fitted range; the plain functions return
//! [`ErrorKind::OutOfRange`] outside it, and the `_or_air` forms return the air temperature.
//!
//! # Sources
//!
//! * US National Weather Service, <https://www.weather.gov/ama/heatindex>, heat-index equation
//!   in degrees Fahrenheit and the fit error of 1.3 degF (read: via; read on 2026-12-24).
//! * Article "Heat index", Wikipedia: fitted range and the coefficients for degrees Celsius
//!   (read: via; read on 2026-12-24).
//! * US National Weather Service, <https://www.weather.gov/safety/cold-wind-chill-chart>, wind
//!   chill equation (read: via; read on 2026-12-24).
//! * Article "Humidex", Wikipedia, after Masterton and Richardson (1979): humidex equation and
//!   bands (read: via; read on 2026-12-24).
//! * Not read, so not built: the low- and high-humidity adjustments of the heat index and its
//!   simple formula under 80 degF (<https://www.wpc.ncep.noaa.gov/html/heatindex_equation.shtml>).
//!   Open: they need a copy in `docs/sources/`.

use crate::error::{Error, ErrorKind};
use crate::math;
use crate::si;
use crate::uncertain::{Measured, Real, Uncertain, UncertainError};

const MPH_IN_KMH: f64 = 1.609_344;
const HI_MIN_T_F: f64 = 80.0;
const HI_MIN_RH: f64 = 0.4;
const WC_MAX_T_F: f64 = 50.0;
const WC_MIN_V_MPH: f64 = 3.0;

/// Humidex bands of the article "Humidex": under 20, 20 to 29, 30 to 39, 40 to 45, over 45.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HumidexBand {
    /// Humidex under 20.
    Under20,
    /// Humidex from 20 up to (not including) 30.
    From20To29,
    /// Humidex from 30 up to (not including) 40.
    From30To39,
    /// Humidex from 40 up to and including 45.
    From40To45,
    /// Humidex over 45.
    Over45,
}

fn err(kind: ErrorKind, input: &'static str) -> Error {
    Error::new(kind, input)
}

fn finite(pairs: &[(&'static str, f64)]) -> Result<(), Error> {
    for &(name, v) in pairs {
        if !v.is_finite() {
            return Err(err(ErrorKind::NonFinite, name));
        }
    }
    Ok(())
}

fn check_rh(rh: f64) -> Result<(), Error> {
    if (0.0..=1.0).contains(&rh) {
        Ok(())
    } else {
        Err(err(ErrorKind::OutOfRange, "rel_hum"))
    }
}

/// A result that overflowed to infinity or NaN is an error, never a value.
fn finite_result(x: f64, name: &'static str) -> Result<f64, Error> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(err(ErrorKind::NonFinite, name))
    }
}

fn hi_args(t: f64, rh: f64, t_name: &'static str) -> Result<(), Error> {
    finite(&[(t_name, t), ("rel_hum", rh)])?;
    check_rh(rh)
}

fn c_to_f(t_c: f64) -> f64 {
    t_c * 1.8 + 32.0
}

fn heat_index_f_raw(t: f64, rh: f64) -> f64 {
    let r = rh * 100.0;
    -42.379 + 2.049_015_23 * t + 10.143_331_27 * r
        - 0.224_755_41 * t * r
        - 0.006_837_83 * t * t
        - 0.054_817_17 * r * r
        + 0.001_228_74 * t * t * r
        + 0.000_852_82 * t * r * r
        - 0.000_001_99 * t * t * r * r
}

/// The value and the partial derivatives (by `t_f`, by `rel_hum` as a fraction) of the
/// Fahrenheit formula.
fn heat_index_f_grad(t: f64, rh: f64) -> (f64, f64, f64) {
    let r = rh * 100.0;
    let dt = 2.049_015_23 - 0.224_755_41 * r - 2.0 * 0.006_837_83 * t
        + 2.0 * 0.001_228_74 * t * r
        + 0.000_852_82 * r * r
        - 2.0 * 0.000_001_99 * t * r * r;
    let dr = 10.143_331_27 - 0.224_755_41 * t - 2.0 * 0.054_817_17 * r
        + 0.001_228_74 * t * t
        + 2.0 * 0.000_852_82 * t * r
        - 2.0 * 0.000_001_99 * t * t * r;
    (heat_index_f_raw(t, rh), dt, dr * 100.0)
}

fn heat_index_c_grad(t: f64, rh: f64) -> (f64, f64, f64) {
    let (c1, c2, c3, c4, c5) = (
        -8.784_694_755_56,
        1.611_394_11,
        2.338_548_838_89,
        -0.146_116_05,
        -0.012_308_094,
    );
    let (c6, c7, c8, c9) = (-0.016_424_827_777_8, 2.211_732e-3, 7.2546e-4, -3.582e-6);
    let r = rh * 100.0;
    let v = c1
        + c2 * t
        + c3 * r
        + c4 * t * r
        + c5 * t * t
        + c6 * r * r
        + c7 * t * t * r
        + c8 * t * r * r
        + c9 * t * t * r * r;
    let dt = c2 + c4 * r + 2.0 * c5 * t + 2.0 * c7 * t * r + c8 * r * r + 2.0 * c9 * t * r * r;
    let dr = c3 + c4 * t + 2.0 * c6 * r + c7 * t * t + 2.0 * c8 * t * r + 2.0 * c9 * t * t * r;
    (v, dt, dr * 100.0)
}

fn in_range_f(t_f: f64, rh: f64) -> bool {
    t_f >= HI_MIN_T_F && rh >= HI_MIN_RH
}

fn hi_range_err(in_range: bool, t_name: &'static str, t_ok: bool) -> Result<(), Error> {
    if in_range {
        Ok(())
    } else if t_ok {
        Err(err(ErrorKind::OutOfRange, "rel_hum"))
    } else {
        Err(err(ErrorKind::OutOfRange, t_name))
    }
}

/// Heat index in degrees Fahrenheit from air temperature in degrees Fahrenheit and relative
/// humidity (fraction).
///
/// # Usage
///
/// Valid for `t_f >= 80` and `rel_hum >= 0.4` (40 %), the range of the fit; the fit is within
/// about 1.3 degF of the model it approximates. Use [`heat_index_f_or_air`] to get the air
/// temperature outside the range.
///
/// # Errors
///
/// [`ErrorKind::NonFinite`] for a NaN or infinite input; [`ErrorKind::OutOfRange`] for a
/// `rel_hum` outside 0 to 1, and for an input outside the fitted range.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::heat_index_f;
/// let hi = heat_index_f(90.0, 0.85)?;
/// assert!((hi - 117.4700859).abs() < 1e-6);
/// assert!(heat_index_f(70.0, 0.85).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`heat_index_c`]: Celsius coefficients.
/// * [`heat_index_f_or_air`]: no error outside the range.
/// * [`single::heat_index_f`]: the `f32` form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#heat_index_f`.
/// * US National Weather Service (n.d.), NWS heat index page; heat-index equation in degF and
///   the fit error of 1.3 degF; known through an unnamed copy of the page (`src/comfort.rs`
///   does not name it).
pub fn heat_index_f(t_f: f64, rel_hum: f64) -> Result<f64, Error> {
    hi_args(t_f, rel_hum, "t_f")?;
    hi_range_err(in_range_f(t_f, rel_hum), "t_f", t_f >= HI_MIN_T_F)?;
    finite_result(heat_index_f_raw(t_f, rel_hum), "t_f")
}

/// Heat index in degrees Celsius from air temperature in degrees Celsius and relative humidity
/// (fraction), with the Celsius coefficients of the article "Heat index".
///
/// # Usage
///
/// Valid for `t_c >= 26.666...` (80 degF) and `rel_hum >= 0.4`. The published coefficients are
/// rounded: the result differs from the Fahrenheit form by less than 1e-6 K on the fitted range.
///
/// # Errors
///
/// As [`heat_index_f`].
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::heat_index_c;
/// let hi = heat_index_c(35.0, 0.6)?;
/// assert!((hi - 45.05017127776).abs() < 1e-6);
/// assert!(heat_index_c(20.0, 0.6).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`heat_index_f`]: Fahrenheit form.
/// * [`heat_index_c_or_air`]: no error outside the range.
/// * [`single::heat_index_c`]: the `f32` form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#heat_index_c`.
/// * Wikipedia contributors (n.d.), Heat index; fitted range and the coefficients for degrees
///   Celsius; known through an unnamed copy of the page (`src/comfort.rs` does not name it).
pub fn heat_index_c(t_c: f64, rel_hum: f64) -> Result<f64, Error> {
    hi_args(t_c, rel_hum, "t_c")?;
    hi_range_err(
        in_range_f(c_to_f(t_c), rel_hum),
        "t_c",
        c_to_f(t_c) >= HI_MIN_T_F,
    )?;
    finite_result(heat_index_c_grad(t_c, rel_hum).0, "t_c")
}

/// Heat index in degrees Fahrenheit, or the air temperature outside the fitted range.
///
/// # Usage
///
/// Use it for a display that must always show a number. Inputs are as for [`heat_index_f`].
///
/// # Arguments
///
/// * `t_f`: air temperature in degF.
/// * `rel_hum`: relative humidity, unit fraction, from 0 to 1.
///
/// # Returns
///
/// The heat index in degF, or `t_f` in degF outside the fitted range.
///
/// # Errors
///
/// [`ErrorKind::NonFinite`] and, for `rel_hum` outside 0 to 1, [`ErrorKind::OutOfRange`]. The
/// fitted range is not an error here.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::heat_index_f_or_air;
/// assert_eq!(heat_index_f_or_air(70.0, 0.85)?, 70.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`heat_index_f`]: the error form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#heat_index_f_or_air`.
pub fn heat_index_f_or_air(t_f: f64, rel_hum: f64) -> Result<f64, Error> {
    hi_args(t_f, rel_hum, "t_f")?;
    finite_result(
        if in_range_f(t_f, rel_hum) {
            heat_index_f_raw(t_f, rel_hum)
        } else {
            t_f
        },
        "t_f",
    )
}

/// Heat index in degrees Celsius, or the air temperature outside the fitted range.
///
/// # Usage
///
/// Use it for a display that must always show a number. Inputs are as for [`heat_index_c`].
///
/// # Arguments
///
/// * `t_c`: air temperature in degC.
/// * `rel_hum`: relative humidity, unit fraction, from 0 to 1.
///
/// # Returns
///
/// The heat index in degC, or `t_c` in degC outside the fitted range.
///
/// # Errors
///
/// As [`heat_index_f_or_air`].
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::heat_index_c_or_air;
/// assert_eq!(heat_index_c_or_air(20.0, 0.6)?, 20.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`heat_index_c`]: the error form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#heat_index_c_or_air`.
pub fn heat_index_c_or_air(t_c: f64, rel_hum: f64) -> Result<f64, Error> {
    hi_args(t_c, rel_hum, "t_c")?;
    finite_result(
        if in_range_f(c_to_f(t_c), rel_hum) {
            heat_index_c_grad(t_c, rel_hum).0
        } else {
            t_c
        },
        "t_c",
    )
}

/// True when `t_f` (degF) and `rel_hum` (fraction) are in the fitted range of the heat index.
///
/// # Usage
///
/// Use it before [`heat_index_f`] when you want to branch yourself. A NaN gives `false`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::heat_index_in_fitted_range;
/// assert!(heat_index_in_fitted_range(80.0, 0.4));
/// assert!(!heat_index_in_fitted_range(79.9, 0.4));
/// ```
///
/// # See also
///
/// * [`heat_index_f`]: the function that has this range.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#heat_index_in_fitted_range`.
#[must_use]
pub fn heat_index_in_fitted_range(t_f: f64, rel_hum: f64) -> bool {
    in_range_f(t_f, rel_hum)
}

fn wc_raw_grad(t: f64, v: f64) -> (f64, f64, f64) {
    let p = math::pow(v, 0.16);
    let val = 35.74 + 0.6215 * t - 35.75 * p + 0.4275 * t * p;
    let dt = 0.6215 + 0.4275 * p;
    let dv = 0.16 * p / v * (0.4275 * t - 35.75);
    (val, dt, dv)
}

fn wc_args(t: f64, v: f64, tn: &'static str, vn: &'static str) -> Result<(), Error> {
    finite(&[(tn, t), (vn, v)])
}

fn wc_in_range(t_f: f64, v_mph: f64) -> bool {
    t_f <= WC_MAX_T_F && v_mph > WC_MIN_V_MPH
}

fn wc_range_err(t_f: f64, v_mph: f64, tn: &'static str, vn: &'static str) -> Result<(), Error> {
    if t_f > WC_MAX_T_F {
        Err(err(ErrorKind::OutOfRange, tn))
    } else if v_mph <= WC_MIN_V_MPH {
        Err(err(ErrorKind::OutOfRange, vn))
    } else {
        Ok(())
    }
}

/// Wind chill in degrees Fahrenheit from air temperature (degF) and wind speed (miles per hour).
///
/// # Usage
///
/// Valid for `t_f <= 50` and `v_mph > 3`.
///
/// # Errors
///
/// [`ErrorKind::NonFinite`] for a NaN or infinite input; [`ErrorKind::OutOfRange`] outside the
/// valid range.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::wind_chill_f;
/// assert!((wind_chill_f(0.0, 15.0)? - -19.397954107996384).abs() < 1e-9);
/// assert!(wind_chill_f(60.0, 15.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`wind_chill_c`]: metric units.
/// * [`wind_chill_f_or_air`]: no error outside the range.
/// * [`single::wind_chill_f`]: the `f32` form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#wind_chill_f`.
/// * US National Weather Service (n.d.), NWS wind chill chart page; wind chill equation; known
///   through an unnamed copy of the page (`src/comfort.rs` does not name it).
pub fn wind_chill_f(t_f: f64, v_mph: f64) -> Result<f64, Error> {
    wc_args(t_f, v_mph, "t_f", "v_mph")?;
    wc_range_err(t_f, v_mph, "t_f", "v_mph")?;
    Ok(wc_raw_grad(t_f, v_mph).0)
}

/// Wind chill in degrees Fahrenheit, or the air temperature outside the valid range.
///
/// # Usage
///
/// Use it for a display that must always show a number.
///
/// # Errors
///
/// [`ErrorKind::NonFinite`] only.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::wind_chill_f_or_air;
/// assert_eq!(wind_chill_f_or_air(60.0, 15.0)?, 60.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`wind_chill_f`]: the error form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#wind_chill_f_or_air`.
pub fn wind_chill_f_or_air(t_f: f64, v_mph: f64) -> Result<f64, Error> {
    wc_args(t_f, v_mph, "t_f", "v_mph")?;
    Ok(if wc_in_range(t_f, v_mph) {
        wc_raw_grad(t_f, v_mph).0
    } else {
        t_f
    })
}

/// Wind chill in degrees Celsius from air temperature (degC) and wind speed (km/h): the
/// Fahrenheit formula after exact unit conversion (1 mph = 1.609344 km/h).
///
/// # Usage
///
/// Valid for `t_c <= 10` and `v_kmh > 4.828032` (3 mph). The Canadian metric coefficients are
/// not used.
///
/// # Errors
///
/// As [`wind_chill_f`].
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::wind_chill_c;
/// assert!((wind_chill_c(-10.0, 30.0)? - -19.494718940442564).abs() < 1e-9);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`wind_chill_f`]: Fahrenheit form.
/// * [`wind_chill_c_or_air`]: no error outside the range.
/// * [`single::wind_chill_c`]: the `f32` form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#wind_chill_c`.
/// * US National Weather Service (n.d.), NWS wind chill chart page; wind chill equation; known
///   through an unnamed copy of the page (`src/comfort.rs` does not name it).
pub fn wind_chill_c(t_c: f64, v_kmh: f64) -> Result<f64, Error> {
    wc_args(t_c, v_kmh, "t_c", "v_kmh")?;
    let (t_f, v) = (c_to_f(t_c), v_kmh / MPH_IN_KMH);
    wc_range_err(t_f, v, "t_c", "v_kmh")?;
    Ok((wc_raw_grad(t_f, v).0 - 32.0) / 1.8)
}

/// Wind chill in degrees Celsius, or the air temperature outside the valid range.
///
/// # Usage
///
/// Use it for a display that must always show a number.
///
/// # Errors
///
/// [`ErrorKind::NonFinite`] only.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::wind_chill_c_or_air;
/// assert_eq!(wind_chill_c_or_air(20.0, 30.0)?, 20.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`wind_chill_c`]: the error form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#wind_chill_c_or_air`.
pub fn wind_chill_c_or_air(t_c: f64, v_kmh: f64) -> Result<f64, Error> {
    wc_args(t_c, v_kmh, "t_c", "v_kmh")?;
    let (t_f, v) = (c_to_f(t_c), v_kmh / MPH_IN_KMH);
    Ok(if wc_in_range(t_f, v) {
        (wc_raw_grad(t_f, v).0 - 32.0) / 1.8
    } else {
        t_c
    })
}

/// Vapour pressure (hPa) of the humidex formula and its derivative by the dew point (degC).
fn humidex_e(dew_c: f64) -> (f64, f64) {
    let td = dew_c + 273.15;
    let e = 6.11 * math::exp(5417.7530 * (1.0 / 273.16 - 1.0 / td));
    (e, e * 5417.7530 / (td * td))
}

fn humidex_args(t_c: f64, dew_c: f64) -> Result<(), Error> {
    finite(&[("t_c", t_c), ("dew_point_c", dew_c)])?;
    if dew_c <= -273.15 {
        return Err(err(ErrorKind::OutOfRange, "dew_point_c"));
    }
    if dew_c > t_c {
        return Err(err(ErrorKind::InconsistentInputs, "dew_point_c"));
    }
    Ok(())
}

/// Humidex (degC-like index) from air temperature and dew point, both in degrees Celsius.
///
/// # Usage
///
/// Uses its own vapour-pressure formula `e = 6.11 exp(5417.7530 (1/273.16 - 1/Td))` in hPa,
/// with `Td` in kelvin; it does not use the saturation function of the crate.
///
/// # Errors
///
/// [`ErrorKind::NonFinite`]; [`ErrorKind::OutOfRange`] for a dew point at or below absolute
/// zero; [`ErrorKind::InconsistentInputs`] for a dew point above the air temperature.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::humidex;
/// assert!((humidex(30.0, 15.0)? - 33.96900405064647).abs() < 1e-9);
/// assert!(humidex(10.0, 15.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`humidex_from_rh`]: from relative humidity.
/// * [`humidex_band`]: the band of a value.
/// * [`single::humidex`]: the `f32` form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#humidex`.
/// * Wikipedia contributors (n.d.), Humidex; humidex equation; known through an unnamed copy of
///   the page (`src/comfort.rs` does not name it).
/// * Masterton and Richardson (1979), Title not recorded here; the work is named only by the
///   Wikipedia article Humidex; missing; not read.
pub fn humidex(t_c: f64, dew_point_c: f64) -> Result<f64, Error> {
    humidex_args(t_c, dew_point_c)?;
    Ok(t_c + 0.5555 * (humidex_e(dew_point_c).0 - 10.0))
}

/// Humidex from air temperature (degC) and relative humidity (fraction); the dew point comes
/// from [`si::t_dew_point_from_rel_hum`].
///
/// # Usage
///
/// Use it when a sensor gives relative humidity.
///
/// # Errors
///
/// The errors of [`si::t_dew_point_from_rel_hum`] and of [`humidex`].
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::humidex_from_rh;
/// let h = humidex_from_rh(30.0, 0.5)?;
/// assert!(h > 30.0);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`humidex`]: from the dew point.
/// * [`single::humidex_from_rh`]: the `f32` form.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#humidex_from_rh`.
pub fn humidex_from_rh(t_c: f64, rel_hum: f64) -> Result<f64, Error> {
    let dew = si::t_dew_point_from_rel_hum(t_c, rel_hum)?;
    // The dew point of the crate can exceed t_c by rounding at rh = 1.
    humidex(t_c, if dew > t_c { t_c } else { dew })
}

/// The humidex band of a humidex value.
///
/// # Usage
///
/// Bands: under 20, 20 to 29, 30 to 39, 40 to 45, over 45 (the article gives no health advice
/// and neither does this crate). A value between 29 and 30 is in the 20-to-29 band, one between
/// 39 and 40 in the 30-to-39 band. A NaN gives [`HumidexBand::Under20`].
///
/// # Examples
///
/// ```
/// use ricemath_psychro::comfort::{humidex_band, HumidexBand};
/// assert_eq!(humidex_band(33.9), HumidexBand::From30To39);
/// assert_eq!(humidex_band(46.0), HumidexBand::Over45);
/// ```
///
/// # See also
///
/// * [`humidex`]: the value.
///
/// # References
///
/// * Method: `docs/methods/comfort.md#humidex_band`.
/// * Wikipedia contributors (n.d.), Humidex; humidex bands; known through an unnamed copy of
///   the page (`src/comfort.rs` does not name it).
#[must_use]
pub fn humidex_band(h: f64) -> HumidexBand {
    if h >= 20.0 {
        if h < 30.0 {
            HumidexBand::From20To29
        } else if h < 40.0 {
            HumidexBand::From30To39
        } else if h <= 45.0 {
            HumidexBand::From40To45
        } else {
            HumidexBand::Over45
        }
    } else {
        HumidexBand::Under20
    }
}

// ---- numbers with an uncertainty -----------------------------------------------------------

fn fit_check(fit: f64) -> Result<(), UncertainError> {
    if fit.is_finite() && fit >= 0.0 {
        Ok(())
    } else {
        Err(UncertainError::BadStdDev {
            input: "fit_uncertainty",
        })
    }
}

fn pack<T: Real>(value: f64, parts: &[(f64, f64)], fit: f64) -> Uncertain<T> {
    let mut var = fit * fit;
    for &(g, u) in parts {
        var += g * g * u * u;
    }
    Uncertain {
        value: T::from_f64(value),
        std_dev: T::from_f64(math::pow(var, 0.5)),
        warning: None,
    }
}

/// Heat index (degF) with its standard deviation.
///
/// # Usage
///
/// Inputs are [`Measured`] values (independent). `fit_uncertainty` is the standard deviation
/// of the fit in degF, added in quadrature; 0 for none (the Weather Service figure is 1.3 degF,
/// not known to be a standard deviation). The value is that of [`heat_index_f`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`heat_index_f`]; [`UncertainError::BadStdDev`]
/// for a negative or non-finite `fit_uncertainty`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{comfort::heat_index_f_u, Measured};
/// let r = heat_index_f_u(Measured::new(90.0, 1.0)?, Measured::new(0.85, 0.03)?, 0.0)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_psychro::UncertainError>(())
/// ```
///
/// # See also
///
/// * [`heat_index_f`]: the plain function.
///
/// # References
///
/// * Same method as `heat_index_f`.
pub fn heat_index_f_u<T: Real>(
    t_f: Measured<T>,
    rel_hum: Measured<T>,
    fit_uncertainty: f64,
) -> Result<Uncertain<T>, UncertainError> {
    fit_check(fit_uncertainty)?;
    let (t, h) = (t_f.value().to_f64(), rel_hum.value().to_f64());
    let v = heat_index_f(t, h).map_err(UncertainError::Plain)?;
    let (_, dt, dh) = heat_index_f_grad(t, h);
    Ok(pack(
        v,
        &[
            (dt, t_f.std_dev().to_f64()),
            (dh, rel_hum.std_dev().to_f64()),
        ],
        fit_uncertainty,
    ))
}

/// Heat index (degC) with its standard deviation.
///
/// # Usage
///
/// As [`heat_index_f_u`], with `fit_uncertainty` in degC.
///
/// # Errors
///
/// As [`heat_index_f_u`], with the error of [`heat_index_c`].
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{comfort::heat_index_c_u, Measured};
/// let r = heat_index_c_u(Measured::new(35.0, 0.5)?, Measured::new(0.6, 0.03)?, 0.7)?;
/// assert!(r.std_dev >= 0.7);
/// # Ok::<(), ricemath_psychro::UncertainError>(())
/// ```
///
/// # See also
///
/// * [`heat_index_c`]: the plain function.
///
/// # References
///
/// * Same method as `heat_index_c`.
pub fn heat_index_c_u<T: Real>(
    t_c: Measured<T>,
    rel_hum: Measured<T>,
    fit_uncertainty: f64,
) -> Result<Uncertain<T>, UncertainError> {
    fit_check(fit_uncertainty)?;
    let (t, h) = (t_c.value().to_f64(), rel_hum.value().to_f64());
    let v = heat_index_c(t, h).map_err(UncertainError::Plain)?;
    let (_, dt, dh) = heat_index_c_grad(t, h);
    Ok(pack(
        v,
        &[
            (dt, t_c.std_dev().to_f64()),
            (dh, rel_hum.std_dev().to_f64()),
        ],
        fit_uncertainty,
    ))
}

/// Wind chill (degF) with its standard deviation.
///
/// # Usage
///
/// Inputs are independent [`Measured`] values in degF and mph; `fit_uncertainty` is in degF.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`wind_chill_f`]; [`UncertainError::BadStdDev`]
/// for a bad `fit_uncertainty`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{comfort::wind_chill_f_u, Measured};
/// let r = wind_chill_f_u(Measured::new(0.0, 1.0)?, Measured::new(15.0, 2.0)?, 0.0)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_psychro::UncertainError>(())
/// ```
///
/// # See also
///
/// * [`wind_chill_f`]: the plain function.
///
/// # References
///
/// * Same method as `wind_chill_f`.
pub fn wind_chill_f_u<T: Real>(
    t_f: Measured<T>,
    v_mph: Measured<T>,
    fit_uncertainty: f64,
) -> Result<Uncertain<T>, UncertainError> {
    fit_check(fit_uncertainty)?;
    let (t, v) = (t_f.value().to_f64(), v_mph.value().to_f64());
    let val = wind_chill_f(t, v).map_err(UncertainError::Plain)?;
    let (_, dt, dv) = wc_raw_grad(t, v);
    Ok(pack(
        val,
        &[(dt, t_f.std_dev().to_f64()), (dv, v_mph.std_dev().to_f64())],
        fit_uncertainty,
    ))
}

/// Wind chill (degC) with its standard deviation.
///
/// # Usage
///
/// Inputs are independent [`Measured`] values in degC and km/h; `fit_uncertainty` is in degC.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`wind_chill_c`]; [`UncertainError::BadStdDev`]
/// for a bad `fit_uncertainty`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{comfort::wind_chill_c_u, Measured};
/// let r = wind_chill_c_u(Measured::new(-10.0, 0.5)?, Measured::new(30.0, 3.0)?, 0.0)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_psychro::UncertainError>(())
/// ```
///
/// # See also
///
/// * [`wind_chill_c`]: the plain function.
///
/// # References
///
/// * Same method as `wind_chill_c`.
pub fn wind_chill_c_u<T: Real>(
    t_c: Measured<T>,
    v_kmh: Measured<T>,
    fit_uncertainty: f64,
) -> Result<Uncertain<T>, UncertainError> {
    fit_check(fit_uncertainty)?;
    let (t, v) = (t_c.value().to_f64(), v_kmh.value().to_f64());
    let val = wind_chill_c(t, v).map_err(UncertainError::Plain)?;
    let (_, dt, dv) = wc_raw_grad(c_to_f(t), v / MPH_IN_KMH);
    Ok(pack(
        val,
        &[
            (dt, t_c.std_dev().to_f64()),
            (dv / MPH_IN_KMH / 1.8, v_kmh.std_dev().to_f64()),
        ],
        fit_uncertainty,
    ))
}

/// Humidex with its standard deviation, from air temperature and dew point (degC).
///
/// # Usage
///
/// Inputs are independent [`Measured`] values; `fit_uncertainty` is in the unit of the humidex.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`humidex`]; [`UncertainError::BadStdDev`] for a
/// bad `fit_uncertainty`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{comfort::humidex_u, Measured};
/// let r = humidex_u(Measured::new(30.0, 0.5)?, Measured::new(15.0, 1.0)?, 0.0)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_psychro::UncertainError>(())
/// ```
///
/// # See also
///
/// * [`humidex`]: the plain function.
///
/// # References
///
/// * Same method as `humidex`.
pub fn humidex_u<T: Real>(
    t_c: Measured<T>,
    dew_point_c: Measured<T>,
    fit_uncertainty: f64,
) -> Result<Uncertain<T>, UncertainError> {
    fit_check(fit_uncertainty)?;
    let (t, d) = (t_c.value().to_f64(), dew_point_c.value().to_f64());
    let val = humidex(t, d).map_err(UncertainError::Plain)?;
    let dd = 0.5555 * humidex_e(d).1;
    Ok(pack(
        val,
        &[
            (1.0, t_c.std_dev().to_f64()),
            (dd, dew_point_c.std_dev().to_f64()),
        ],
        fit_uncertainty,
    ))
}

/// Humidex with its standard deviation, from air temperature (degC) and relative humidity
/// (fraction).
///
/// # Usage
///
/// The dew point is the one of [`si::t_dew_point_from_rel_hum`]. Its derivatives come from the
/// relation `p_ws(Td) = rel_hum p_ws(t)`; the slope of `p_ws` is read from
/// [`si::sat_vap_pres_u`] with a standard deviation of 1e-3, so it is exact to about 1e-12
/// relative.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the errors of [`humidex_from_rh`]; [`UncertainError::BadStdDev`]
/// for a bad `fit_uncertainty`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{comfort::humidex_from_rh_u, Measured};
/// let r = humidex_from_rh_u(Measured::new(30.0, 0.5)?, Measured::new(0.5, 0.05)?, 0.0)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_psychro::UncertainError>(())
/// ```
///
/// # See also
///
/// * [`humidex_from_rh`]: the plain function.
///
/// # References
///
/// * Same method as `humidex_from_rh`.
pub fn humidex_from_rh_u<T: Real>(
    t_c: Measured<T>,
    rel_hum: Measured<T>,
    fit_uncertainty: f64,
) -> Result<Uncertain<T>, UncertainError> {
    fit_check(fit_uncertainty)?;
    let (t, h) = (t_c.value().to_f64(), rel_hum.value().to_f64());
    let val = humidex_from_rh(t, h).map_err(UncertainError::Plain)?;
    let dew = si::t_dew_point_from_rel_hum(t, h).map_err(UncertainError::Plain)?;
    let dew = if dew > t { t } else { dew };
    let h_ = 1e-3;
    let slope = |x: f64| -> Result<f64, UncertainError> {
        Ok(si::sat_vap_pres_u(Measured::new(x, h_)?)?.std_dev / h_)
    };
    let (p_t, p_dew) = (slope(t)?, slope(dew)?);
    let pws_t = si::sat_vap_pres(t).map_err(UncertainError::Plain)?;
    let dew_by_t = h * p_t / p_dew;
    let dew_by_rh = pws_t / p_dew;
    let de = 0.5555 * humidex_e(dew).1;
    Ok(pack(
        val,
        &[
            (1.0 + de * dew_by_t, t_c.std_dev().to_f64()),
            (de * dew_by_rh, rel_hum.std_dev().to_f64()),
        ],
        fit_uncertainty,
    ))
}

/// Single-precision forms: the inputs are `f32`, the work is done in `f64` and the result is
/// rounded once to `f32`. No allocation.
pub mod single {
    use super::{ErrorKind, HumidexBand};
    use crate::error::Error;

    // Callers give f32 values; a value that overflows f32 on the way back is an error.
    fn back(v: f64, input: &'static str) -> Result<f32, Error> {
        let r = crate::single_precision::round_to_f32(v);
        if r.is_finite() {
            Ok(r)
        } else {
            Err(Error::new(ErrorKind::OutOfRange, input))
        }
    }

    macro_rules! single_fn {
        ($name:ident, $out:expr, $doc:literal, $a:ident, $b:ident, $ex:literal) => {
            #[doc = $doc]
            ///
            /// # Usage
            ///
            /// Single-precision version of the `f64` function of the same name: units,
            /// ranges and sources are those of that function; the inputs are widened to `f64`,
            /// the result is rounded once to `f32`.
            ///
            /// # Errors
            ///
            /// The errors of the `f64` function.
            ///
            /// # Examples
            ///
            #[doc = $ex]
            ///
            /// # See also
            ///
            /// * The `f64` function of the same name in the parent module.
            pub fn $name($a: f32, $b: f32) -> Result<f32, Error> {
                back(super::$name(f64::from($a), f64::from($b))?, $out)
            }
        };
    }

    single_fn!(
        heat_index_f,
        "t_f",
        "Heat index in degF, `f32` form.",
        t_f,
        rel_hum,
        "```\nuse ricemath_psychro::comfort::single::heat_index_f;\nassert!((heat_index_f(90.0, 0.85).unwrap() - 117.47009).abs() < 1e-3);\n```"
    );
    single_fn!(
        heat_index_c,
        "t_c",
        "Heat index in degC, `f32` form.",
        t_c,
        rel_hum,
        "```\nuse ricemath_psychro::comfort::single::heat_index_c;\nassert!((heat_index_c(35.0, 0.6).unwrap() - 45.05017).abs() < 1e-3);\n```"
    );
    single_fn!(
        heat_index_f_or_air,
        "t_f",
        "Heat index in degF or the air temperature, `f32` form.",
        t_f,
        rel_hum,
        "```\nuse ricemath_psychro::comfort::single::heat_index_f_or_air;\nassert_eq!(heat_index_f_or_air(70.0, 0.85).unwrap(), 70.0);\n```"
    );
    single_fn!(
        heat_index_c_or_air,
        "t_c",
        "Heat index in degC or the air temperature, `f32` form.",
        t_c,
        rel_hum,
        "```\nuse ricemath_psychro::comfort::single::heat_index_c_or_air;\nassert_eq!(heat_index_c_or_air(20.0, 0.6).unwrap(), 20.0);\n```"
    );
    single_fn!(
        wind_chill_f,
        "t_f",
        "Wind chill in degF, `f32` form.",
        t_f,
        v_mph,
        "```\nuse ricemath_psychro::comfort::single::wind_chill_f;\nassert!((wind_chill_f(0.0, 15.0).unwrap() + 19.397955).abs() < 1e-3);\n```"
    );
    single_fn!(
        wind_chill_f_or_air,
        "t_f",
        "Wind chill in degF or the air temperature, `f32` form.",
        t_f,
        v_mph,
        "```\nuse ricemath_psychro::comfort::single::wind_chill_f_or_air;\nassert_eq!(wind_chill_f_or_air(60.0, 15.0).unwrap(), 60.0);\n```"
    );
    single_fn!(
        wind_chill_c,
        "t_c",
        "Wind chill in degC, `f32` form.",
        t_c,
        v_kmh,
        "```\nuse ricemath_psychro::comfort::single::wind_chill_c;\nassert!((wind_chill_c(-10.0, 30.0).unwrap() + 19.494719).abs() < 1e-3);\n```"
    );
    single_fn!(
        wind_chill_c_or_air,
        "t_c",
        "Wind chill in degC or the air temperature, `f32` form.",
        t_c,
        v_kmh,
        "```\nuse ricemath_psychro::comfort::single::wind_chill_c_or_air;\nassert_eq!(wind_chill_c_or_air(20.0, 30.0).unwrap(), 20.0);\n```"
    );
    single_fn!(
        humidex,
        "t_c",
        "Humidex from temperature and dew point, `f32` form.",
        t_c,
        dew_point_c,
        "```\nuse ricemath_psychro::comfort::single::humidex;\nassert!((humidex(30.0, 15.0).unwrap() - 33.969).abs() < 1e-3);\n```"
    );
    single_fn!(
        humidex_from_rh,
        "t_c",
        "Humidex from temperature and relative humidity, `f32` form.",
        t_c,
        rel_hum,
        "```\nuse ricemath_psychro::comfort::single::humidex_from_rh;\nassert!(humidex_from_rh(30.0, 0.5).unwrap() > 30.0);\n```"
    );

    /// The humidex band of an `f32` humidex value.
    ///
    /// # Usage
    ///
    /// Single-precision version of [`super::humidex_band`]; the value is widened to `f64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::comfort::{single::humidex_band, HumidexBand};
    /// assert_eq!(humidex_band(10.0), HumidexBand::Under20);
    /// ```
    ///
    /// # See also
    ///
    /// * [`super::humidex_band`]: the `f64` form.
    #[must_use]
    pub fn humidex_band(h: f32) -> HumidexBand {
        super::humidex_band(f64::from(h))
    }

    /// True when `t_f` and `rel_hum` are in the fitted range of the heat index, `f32` form.
    ///
    /// # Usage
    ///
    /// Single-precision version of [`super::heat_index_in_fitted_range`]; widened to `f64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::comfort::single::heat_index_in_fitted_range;
    /// assert!(heat_index_in_fitted_range(90.0, 0.5));
    /// ```
    ///
    /// # See also
    ///
    /// * [`super::heat_index_in_fitted_range`]: the `f64` form.
    #[must_use]
    pub fn heat_index_in_fitted_range(t_f: f32, rel_hum: f32) -> bool {
        super::heat_index_in_fitted_range(f64::from(t_f), f64::from(rel_hum))
    }
}

#[rustfmt::skip]
#[path = "generated/comfort.rs"]
mod forms;
pub use forms::*;
