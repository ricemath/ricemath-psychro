//! Single-precision SI API, with the units and domains of [`crate::si`].
//!
//! Inputs are widened to `f64`; the complete calculation uses the f64 API.
//! Each successful scalar or state field is rounded to `f32` once at the end,
//! unless its specification states a precision exception. Errors are unchanged.
//! A finite f64 result outside the f32 range rounds to infinity; tiny results
//! may round to a subnormal or signed zero. The f64 accuracy bounds apply
//! before this final rounding, not to the returned f32 value.

#![expect(
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::{Error, MoistAir32, si};

/// Single-precision version of [`si::calc_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::calc_from_rel_hum`] on the widened inputs.
pub fn calc_from_rel_hum(
    t_dry_bulb: f32,
    rel_hum: f32,
    pressure: f32,
) -> Result<MoistAir32, Error> {
    si::calc_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`si::calc_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::calc_from_t_dew_point`] on the widened inputs.
pub fn calc_from_t_dew_point(
    t_dry_bulb: f32,
    t_dew_point: f32,
    pressure: f32,
) -> Result<MoistAir32, Error> {
    si::calc_from_t_dew_point(
        f64::from(t_dry_bulb),
        f64::from(t_dew_point),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`si::calc_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::calc_from_t_wet_bulb`] on the widened inputs.
pub fn calc_from_t_wet_bulb(
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<MoistAir32, Error> {
    si::calc_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`si::degree_of_saturation`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::degree_of_saturation`] on the widened inputs.
pub fn degree_of_saturation(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    si::degree_of_saturation(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::dry_air_density`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::dry_air_density`] on the widened inputs.
pub fn dry_air_density(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::dry_air_density(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::dry_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::dry_air_enthalpy`] on the widened inputs.
pub fn dry_air_enthalpy(t_dry_bulb: f32) -> Result<f32, Error> {
    si::dry_air_enthalpy(f64::from(t_dry_bulb)).map(|value| value as f32)
}

/// Single-precision version of [`si::dry_air_volume`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::dry_air_volume`] on the widened inputs.
pub fn dry_air_volume(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::dry_air_volume(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_enthalpy_and_t_dry_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_enthalpy_and_t_dry_bulb`] on the widened inputs.
pub fn hum_ratio_from_enthalpy_and_t_dry_bulb(
    enthalpy: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    si::hum_ratio_from_enthalpy_and_t_dry_bulb(f64::from(enthalpy), f64::from(t_dry_bulb))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_rel_hum`] on the widened inputs.
pub fn hum_ratio_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    si::hum_ratio_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_specific_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_specific_hum`] on the widened inputs.
pub fn hum_ratio_from_specific_hum(specific_hum: f32) -> Result<f32, Error> {
    si::hum_ratio_from_specific_hum(f64::from(specific_hum)).map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_t_dew_point`] on the widened inputs.
pub fn hum_ratio_from_t_dew_point(t_dew_point: f32, pressure: f32) -> Result<f32, Error> {
    si::hum_ratio_from_t_dew_point(f64::from(t_dew_point), f64::from(pressure))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_t_wet_bulb`] on the widened inputs.
pub fn hum_ratio_from_t_wet_bulb(
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<f32, Error> {
    si::hum_ratio_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::hum_ratio_from_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::hum_ratio_from_vap_pres`] on the widened inputs.
pub fn hum_ratio_from_vap_pres(vap_pres: f32, pressure: f32) -> Result<f32, Error> {
    si::hum_ratio_from_vap_pres(f64::from(vap_pres), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::moist_air_density`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::moist_air_density`] on the widened inputs.
pub fn moist_air_density(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    si::moist_air_density(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::moist_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::moist_air_enthalpy`] on the widened inputs.
pub fn moist_air_enthalpy(t_dry_bulb: f32, hum_ratio: f32) -> Result<f32, Error> {
    si::moist_air_enthalpy(f64::from(t_dry_bulb), f64::from(hum_ratio)).map(|value| value as f32)
}

/// Single-precision version of [`si::moist_air_volume`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the volume of moist air per kg of dry air; for mass per volume use
/// [`moist_air_density`]. Inputs: `t_dry_bulb` (degC, tested -100 to 200),
/// `hum_ratio` (kg/kg, 0 or more; raised to at least 1e-7) and `pressure`
/// (Pa, tested 1000 to 1000000). Result: m3 per kg of dry air.
/// Do not give the pressure in kPa. These tested ranges are not enforced.
/// Use [`si::moist_air_volume`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `hum_ratio` is below 0, `pressure` is 0 or below, or
///   `t_dry_bulb` is -273.15 degC or below.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::moist_air_volume};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_dry_bulb = 25.0_f32;
///     let hum_ratio = 0.01_f32;
///     let pressure = 101_325.0_f32;
///     let result = moist_air_volume(t_dry_bulb, hum_ratio, pressure)?;
///     let wide = si::moist_air_volume(
///         f64::from(t_dry_bulb),
///         f64::from(hum_ratio),
///         f64::from(pressure),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`moist_air_density`]: mass per volume of the same state.
/// - [`dry_air_volume`]: the same volume without water vapour.
/// - [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`]: the inverse.
/// - [`si::moist_air_volume`]: the f64 form.
pub fn moist_air_volume(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    si::moist_air_volume(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::rel_hum_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use when you know the humidity ratio; with a vapour pressure use
/// [`rel_hum_from_vap_pres`]. Inputs: `t_dry_bulb` (degC, -100 to 200),
/// `hum_ratio` (kg/kg, 0 or more; raised to at least 1e-7) and `pressure`
/// (Pa, tested 1000 to 1000000). Result: a fraction, not percent.
/// It is not clamped: a supersaturated input gives a value above 1.
/// Use [`si::rel_hum_from_hum_ratio`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `hum_ratio` is below 0, `pressure` is 0 or below, or
///   `t_dry_bulb` is outside -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::rel_hum_from_hum_ratio};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_dry_bulb = 25.0_f32;
///     let hum_ratio = 0.01_f32;
///     let pressure = 101_325.0_f32;
///     let result = rel_hum_from_hum_ratio(t_dry_bulb, hum_ratio, pressure)?;
///     let wide = si::rel_hum_from_hum_ratio(
///         f64::from(t_dry_bulb),
///         f64::from(hum_ratio),
///         f64::from(pressure),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`hum_ratio_from_rel_hum`]: the inverse.
/// - [`rel_hum_from_vap_pres`]: the same quantity from a vapour pressure.
/// - [`rel_hum_from_t_wet_bulb`]: the same quantity from a wet bulb.
/// - [`si::rel_hum_from_hum_ratio`]: the f64 form.
pub fn rel_hum_from_hum_ratio(
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    si::rel_hum_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::rel_hum_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use when you know the dew point; no pressure is needed. With a wet bulb use
/// [`rel_hum_from_t_wet_bulb`]. Inputs: `t_dry_bulb` and `t_dew_point`
/// (degC, each -100 to 200). Result: a fraction from 0 to 1, not percent.
/// Do not swap the two temperatures.
/// Use [`si::rel_hum_from_t_dew_point`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs): `t_dew_point` is above `t_dry_bulb`.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `t_dry_bulb` or `t_dew_point` is outside
///   -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::rel_hum_from_t_dew_point};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_dry_bulb = 25.0_f32;
///     let t_dew_point = 14.0_f32;
///     let result = rel_hum_from_t_dew_point(t_dry_bulb, t_dew_point)?;
///     let wide = si::rel_hum_from_t_dew_point(
///         f64::from(t_dry_bulb),
///         f64::from(t_dew_point),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`t_dew_point_from_rel_hum`]: the inverse.
/// - [`rel_hum_from_t_wet_bulb`]: the same quantity from a wet bulb.
/// - [`rel_hum_from_vap_pres`]: the same quantity from a vapour pressure.
/// - [`si::rel_hum_from_t_dew_point`]: the f64 form.
pub fn rel_hum_from_t_dew_point(t_dry_bulb: f32, t_dew_point: f32) -> Result<f32, Error> {
    si::rel_hum_from_t_dew_point(f64::from(t_dry_bulb), f64::from(t_dew_point))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::rel_hum_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for psychrometer readings; with a dew point use
/// [`rel_hum_from_t_dew_point`]. Inputs: `t_dry_bulb` and `t_wet_bulb`
/// (degC, each -100 to 200) and `pressure` (Pa, tested 1000 to 1000000).
/// Result: a fraction, not percent. Do not swap the two temperatures.
/// Use [`si::rel_hum_from_t_wet_bulb`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs): `t_wet_bulb` is above `t_dry_bulb`, or
///   the saturation pressure at the wet bulb is not below `pressure` (names `pressure`).
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `pressure` is 0 or below, or a temperature is outside
///   -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::rel_hum_from_t_wet_bulb};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_dry_bulb = 25.0_f32;
///     let t_wet_bulb = 18.0_f32;
///     let pressure = 101_325.0_f32;
///     let result = rel_hum_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)?;
///     let wide = si::rel_hum_from_t_wet_bulb(
///         f64::from(t_dry_bulb),
///         f64::from(t_wet_bulb),
///         f64::from(pressure),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`t_wet_bulb_from_rel_hum`]: the inverse.
/// - [`rel_hum_from_t_dew_point`]: the same quantity from a dew point.
/// - [`hum_ratio_from_t_wet_bulb`]: gives the humidity ratio instead.
/// - [`si::rel_hum_from_t_wet_bulb`]: the f64 form.
pub fn rel_hum_from_t_wet_bulb(
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<f32, Error> {
    si::rel_hum_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::rel_hum_from_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use when you know the vapour pressure; with a humidity ratio use
/// [`rel_hum_from_hum_ratio`]. Inputs: `t_dry_bulb` (degC, -100 to 200) and
/// `vap_pres` (Pa, 0 or more). Result: a fraction, not percent.
/// It is not clamped: above saturation it is more than 1. Do not give kPa.
/// Use [`si::rel_hum_from_vap_pres`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `vap_pres` is below 0, or
///   `t_dry_bulb` is outside -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::rel_hum_from_vap_pres};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_dry_bulb = 25.0_f32;
///     let vap_pres = 1500.0_f32;
///     let result = rel_hum_from_vap_pres(t_dry_bulb, vap_pres)?;
///     let wide = si::rel_hum_from_vap_pres(
///         f64::from(t_dry_bulb),
///         f64::from(vap_pres),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`vap_pres_from_rel_hum`]: the inverse.
/// - [`rel_hum_from_hum_ratio`]: the same quantity from a humidity ratio.
/// - [`sat_vap_pres`]: the denominator of the ratio.
/// - [`si::rel_hum_from_vap_pres`]: the f64 form.
pub fn rel_hum_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    si::rel_hum_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres)).map(|value| value as f32)
}

/// Single-precision version of [`si::sat_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the enthalpy of saturated air; for any other moisture content use
/// [`moist_air_enthalpy`]. Inputs: `t_dry_bulb` (degC, -100 to 200) and
/// `pressure` (Pa, tested 1000 to 1000000). Result: J per kg of dry air,
/// not kJ. Hot air at low pressure has no saturated state.
/// Use [`si::sat_air_enthalpy`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `pressure` is 0 or below, or
///   `t_dry_bulb` is outside -100 to 200 degC.
/// - [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs): the saturation pressure at `t_dry_bulb` is not below `pressure` (names `pressure`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::sat_air_enthalpy};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_dry_bulb = 25.0_f32;
///     let pressure = 101_325.0_f32;
///     let result = sat_air_enthalpy(t_dry_bulb, pressure)?;
///     let wide = si::sat_air_enthalpy(
///         f64::from(t_dry_bulb),
///         f64::from(pressure),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`moist_air_enthalpy`]: any humidity ratio.
/// - [`sat_hum_ratio`]: the humidity ratio of the same saturated state.
/// - [`dry_air_enthalpy`]: no water vapour.
/// - [`si::sat_air_enthalpy`]: the f64 form.
pub fn sat_air_enthalpy(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::sat_air_enthalpy(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::sat_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the humidity ratio of saturated air; below saturation use
/// [`hum_ratio_from_rel_hum`]. Inputs: `t_dry_bulb` (degC, -100 to 200) and
/// `pressure` (Pa, tested 1000 to 1000000). Result: kg/kg of dry air, at
/// least 1e-7. Hot air at low pressure has no saturated state.
/// Use [`si::sat_hum_ratio`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `pressure` is 0 or below, or
///   `t_dry_bulb` is outside -100 to 200 degC.
/// - [`ErrorKind::InconsistentInputs`](crate::ErrorKind::InconsistentInputs): the saturation pressure at `t_dry_bulb` is not below `pressure` (names `pressure`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::sat_hum_ratio};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_dry_bulb = 25.0_f32;
///     let pressure = 101_325.0_f32;
///     let result = sat_hum_ratio(t_dry_bulb, pressure)?;
///     let wide = si::sat_hum_ratio(
///         f64::from(t_dry_bulb),
///         f64::from(pressure),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`sat_vap_pres`]: the saturation pressure, not a ratio.
/// - [`hum_ratio_from_rel_hum`]: any relative humidity.
/// - [`degree_of_saturation`]: compares a humidity ratio with this one.
/// - [`si::sat_hum_ratio`]: the f64 form.
pub fn sat_hum_ratio(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    si::sat_hum_ratio(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::sat_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the saturation pressure of water vapour (over ice below 0.01 degC);
/// for unsaturated air use [`vap_pres_from_rel_hum`]. Input: `t_dry_bulb`
/// (degC, -100 to 200, not kelvin). Result: Pa, not kPa.
/// Use [`si::sat_vap_pres`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `t_dry_bulb` is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `t_dry_bulb` is outside -100 to 200 degC.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::sat_vap_pres};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_dry_bulb = 25.0_f32;
///     let result = sat_vap_pres(t_dry_bulb)?;
///     let wide = si::sat_vap_pres(
///         f64::from(t_dry_bulb),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`vap_pres_from_rel_hum`]: scales this by a relative humidity.
/// - [`vap_pres_from_t_dew_point`]: the same curve at the dew point.
/// - [`sat_hum_ratio`]: saturation as a humidity ratio.
/// - [`si::sat_vap_pres`]: the f64 form.
pub fn sat_vap_pres(t_dry_bulb: f32) -> Result<f32, Error> {
    si::sat_vap_pres(f64::from(t_dry_bulb)).map(|value| value as f32)
}

/// Single-precision version of [`si::sea_level_pressure`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to reduce a station reading to sea level; for the reverse use
/// [`station_pressure`]. Inputs: `station_pressure` (Pa, tested 30000 to
/// 110000), `altitude` (m, tested -500 to 10000) and `t_dry_bulb` (degC,
/// tested -100 to 200). Pressures are not checked. Do not give hPa or feet.
/// Use [`si::sea_level_pressure`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): names `t_dry_bulb` when the mean air column
///   temperature is -273.15 degC or below; names `altitude` when the f64
///   result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::sea_level_pressure};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let station_pressure = 95_000.0_f32;
///     let altitude = 500.0_f32;
///     let t_dry_bulb = 15.0_f32;
///     let result = sea_level_pressure(station_pressure, altitude, t_dry_bulb)?;
///     let wide = si::sea_level_pressure(
///         f64::from(station_pressure),
///         f64::from(altitude),
///         f64::from(t_dry_bulb),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`station_pressure`]: the inverse.
/// - [`standard_atm_pressure`]: pressure from altitude alone, with no reading.
/// - [`si::sea_level_pressure`]: the f64 form.
pub fn sea_level_pressure(
    station_pressure: f32,
    altitude: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    si::sea_level_pressure(
        f64::from(station_pressure),
        f64::from(altitude),
        f64::from(t_dry_bulb),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::specific_hum_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to get water mass per mass of moist air from mass per mass of dry air;
/// for the reverse use [`hum_ratio_from_specific_hum`]. Input: `hum_ratio`
/// (kg/kg, 0 or more; raised to at least 1e-7). Result: kg/kg.
/// Do not give g/kg.
/// Use [`si::specific_hum_from_hum_ratio`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `hum_ratio` is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `hum_ratio` is below 0.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::specific_hum_from_hum_ratio};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let hum_ratio = 0.01_f32;
///     let result = specific_hum_from_hum_ratio(hum_ratio)?;
///     let wide = si::specific_hum_from_hum_ratio(
///         f64::from(hum_ratio),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`hum_ratio_from_specific_hum`]: the inverse.
/// - [`si::specific_hum_from_hum_ratio`]: the f64 form.
pub fn specific_hum_from_hum_ratio(hum_ratio: f32) -> Result<f32, Error> {
    si::specific_hum_from_hum_ratio(f64::from(hum_ratio)).map(|value| value as f32)
}

/// Single-precision version of [`si::standard_atm_pressure`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to estimate pressure when you have no reading; to move a reading between
/// levels use [`station_pressure`] or [`sea_level_pressure`]. Input:
/// `altitude` (m, tested -500 to 10000; not enforced). Result: Pa.
/// Do not give feet.
/// Use [`si::standard_atm_pressure`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `altitude` is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `altitude` is so high that the base of the
///   power law is below 0.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::standard_atm_pressure};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let altitude = 1500.0_f32;
///     let result = standard_atm_pressure(altitude)?;
///     let wide = si::standard_atm_pressure(
///         f64::from(altitude),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`standard_atm_temperature`]: the temperature of the same atmosphere.
/// - [`station_pressure`]: starts from a sea level reading.
/// - [`si::standard_atm_pressure`]: the f64 form.
pub fn standard_atm_pressure(altitude: f32) -> Result<f32, Error> {
    si::standard_atm_pressure(f64::from(altitude)).map(|value| value as f32)
}

/// Single-precision version of [`si::standard_atm_temperature`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use for the temperature of the standard atmosphere, not of the weather; for
/// its pressure use [`standard_atm_pressure`]. Input: `altitude` (m, tested
/// -500 to 10000; not enforced). Result: degC. Do not give feet.
/// Use [`si::standard_atm_temperature`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `altitude` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::standard_atm_temperature};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let altitude = 1500.0_f32;
///     let result = standard_atm_temperature(altitude)?;
///     let wide = si::standard_atm_temperature(
///         f64::from(altitude),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`standard_atm_pressure`]: the pressure of the same atmosphere.
/// - [`si::standard_atm_temperature`]: the f64 form.
pub fn standard_atm_temperature(altitude: f32) -> Result<f32, Error> {
    si::standard_atm_temperature(f64::from(altitude)).map(|value| value as f32)
}

/// Single-precision version of [`si::station_pressure`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to get the pressure at a station from a sea level value; for the reverse
/// use [`sea_level_pressure`]. Inputs: `sea_level_pressure` (Pa, tested 30000
/// to 110000), `altitude` (m, tested -500 to 10000) and `t_dry_bulb` (degC,
/// tested -100 to 200). Pressures are not checked. Do not give hPa or feet.
/// Use [`si::station_pressure`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): names `t_dry_bulb` when the mean air column
///   temperature is -273.15 degC or below; names `altitude` when the f64
///   result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::station_pressure};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let sea_level_pressure = 101_325.0_f32;
///     let altitude = 500.0_f32;
///     let t_dry_bulb = 15.0_f32;
///     let result = station_pressure(sea_level_pressure, altitude, t_dry_bulb)?;
///     let wide = si::station_pressure(
///         f64::from(sea_level_pressure),
///         f64::from(altitude),
///         f64::from(t_dry_bulb),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`sea_level_pressure`]: the inverse.
/// - [`standard_atm_pressure`]: pressure from altitude alone, with no reading.
/// - [`si::station_pressure`]: the f64 form.
pub fn station_pressure(
    sea_level_pressure: f32,
    altitude: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    si::station_pressure(
        f64::from(sea_level_pressure),
        f64::from(altitude),
        f64::from(t_dry_bulb),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_celsius_from_t_kelvin`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use to convert kelvin to the degC that this module takes; for the reverse
/// use [`t_kelvin_from_t_celsius`]. Input: `t_kelvin` (K, tested 173.15 to
/// 473.15). No range is checked, so a value below 0 K is accepted.
/// Use [`si::t_celsius_from_t_kelvin`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): `t_kelvin` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::t_celsius_from_t_kelvin};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_kelvin = 298.15_f32;
///     let result = t_celsius_from_t_kelvin(t_kelvin)?;
///     let wide = si::t_celsius_from_t_kelvin(
///         f64::from(t_kelvin),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`t_kelvin_from_t_celsius`]: the inverse.
/// - [`si::t_celsius_from_t_kelvin`]: the f64 form.
pub fn t_celsius_from_t_kelvin(t_kelvin: f32) -> Result<f32, Error> {
    si::t_celsius_from_t_kelvin(f64::from(t_kelvin)).map(|value| value as f32)
}

/// Single-precision version of [`si::t_dew_point_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Usage
///
/// Use when you know the humidity ratio; with a relative humidity use
/// [`t_dew_point_from_rel_hum`]. Inputs: `t_dry_bulb` (degC, -100 to 200),
/// `hum_ratio` (kg/kg, 0 or more; raised to at least 1e-7) and `pressure`
/// (Pa, tested 1000 to 1000000). Result: degC, never above `t_dry_bulb`.
/// Use [`si::t_dew_point_from_hum_ratio`] when you need the f64 accuracy: this result is rounded to f32.
///
/// # Errors
///
/// - [`ErrorKind::NonFinite`](crate::ErrorKind::NonFinite): an input is NaN or infinite.
/// - [`ErrorKind::OutOfRange`](crate::ErrorKind::OutOfRange): `hum_ratio` is below 0, `pressure` is 0 or below,
///   `t_dry_bulb` is outside -100 to 200 degC, or the vapour pressure
///   is outside the saturation curve (names `hum_ratio`).
/// - [`ErrorKind::NoConvergence`](crate::ErrorKind::NoConvergence): the solver
///   does not converge (names `hum_ratio`).
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, si32::t_dew_point_from_hum_ratio};
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let t_dry_bulb = 25.0_f32;
///     let hum_ratio = 0.01_f32;
///     let pressure = 101_325.0_f32;
///     let result = t_dew_point_from_hum_ratio(t_dry_bulb, hum_ratio, pressure)?;
///     let wide = si::t_dew_point_from_hum_ratio(
///         f64::from(t_dry_bulb),
///         f64::from(hum_ratio),
///         f64::from(pressure),
///     )?;
///     assert_eq!(result, wide as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`hum_ratio_from_t_dew_point`]: the inverse.
/// - [`t_dew_point_from_rel_hum`]: the same quantity from a relative humidity.
/// - [`t_dew_point_from_vap_pres`]: the same quantity from a vapour pressure.
/// - [`si::t_dew_point_from_hum_ratio`]: the f64 form.
pub fn t_dew_point_from_hum_ratio(
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    si::t_dew_point_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dew_point_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dew_point_from_rel_hum`] on the widened inputs.
pub fn t_dew_point_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    si::t_dew_point_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dew_point_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dew_point_from_t_wet_bulb`] on the widened inputs.
pub fn t_dew_point_from_t_wet_bulb(
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<f32, Error> {
    si::t_dew_point_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dew_point_from_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dew_point_from_vap_pres`] on the widened inputs.
pub fn t_dew_point_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    si::t_dew_point_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dry_bulb_from_enthalpy_and_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dry_bulb_from_enthalpy_and_hum_ratio`] on the widened inputs.
pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy: f32, hum_ratio: f32) -> Result<f32, Error> {
    si::t_dry_bulb_from_enthalpy_and_hum_ratio(f64::from(enthalpy), f64::from(hum_ratio))
        .map(|value| value as f32)
}

/// Single-precision version of [`si::t_dry_bulb_from_moist_air_volume_and_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_dry_bulb_from_moist_air_volume_and_hum_ratio`] on the widened inputs.
pub fn t_dry_bulb_from_moist_air_volume_and_hum_ratio(
    volume: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    si::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
        f64::from(volume),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_kelvin_from_t_celsius`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_kelvin_from_t_celsius`] on the widened inputs.
pub fn t_kelvin_from_t_celsius(t_celsius: f32) -> Result<f32, Error> {
    si::t_kelvin_from_t_celsius(f64::from(t_celsius)).map(|value| value as f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_wet_bulb_from_hum_ratio`] on the widened inputs.
pub fn t_wet_bulb_from_hum_ratio(
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    si::t_wet_bulb_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_wet_bulb_from_rel_hum`] on the widened inputs.
pub fn t_wet_bulb_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    si::t_wet_bulb_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::t_wet_bulb_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::t_wet_bulb_from_t_dew_point`] on the widened inputs.
pub fn t_wet_bulb_from_t_dew_point(
    t_dry_bulb: f32,
    t_dew_point: f32,
    pressure: f32,
) -> Result<f32, Error> {
    si::t_wet_bulb_from_t_dew_point(
        f64::from(t_dry_bulb),
        f64::from(t_dew_point),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`si::vap_pres_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::vap_pres_from_hum_ratio`] on the widened inputs.
pub fn vap_pres_from_hum_ratio(hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    si::vap_pres_from_hum_ratio(f64::from(hum_ratio), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`si::vap_pres_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::vap_pres_from_rel_hum`] on the widened inputs.
pub fn vap_pres_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    si::vap_pres_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum)).map(|value| value as f32)
}

/// Single-precision version of [`si::vap_pres_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::vap_pres_from_t_dew_point`] on the widened inputs.
pub fn vap_pres_from_t_dew_point(t_dew_point: f32) -> Result<f32, Error> {
    si::vap_pres_from_t_dew_point(f64::from(t_dew_point)).map(|value| value as f32)
}

/// Single-precision version of [`si::vapor_pressure_deficit`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`si::vapor_pressure_deficit`] on the widened inputs.
pub fn vapor_pressure_deficit(
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    si::vapor_pressure_deficit(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}
