//! Single-precision IP API, with the units and domains of [`crate::ip`].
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
use crate::{Error, MoistAir32, ip};

/// Single-precision version of [`ip::calc_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::calc_from_rel_hum`] on the widened inputs.
pub fn calc_from_rel_hum(
    t_dry_bulb: f32,
    rel_hum: f32,
    pressure: f32,
) -> Result<MoistAir32, Error> {
    ip::calc_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`ip::calc_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::calc_from_t_dew_point`] on the widened inputs.
pub fn calc_from_t_dew_point(
    t_dry_bulb: f32,
    t_dew_point: f32,
    pressure: f32,
) -> Result<MoistAir32, Error> {
    ip::calc_from_t_dew_point(
        f64::from(t_dry_bulb),
        f64::from(t_dew_point),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`ip::calc_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::calc_from_t_wet_bulb`] on the widened inputs.
pub fn calc_from_t_wet_bulb(
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<MoistAir32, Error> {
    ip::calc_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(MoistAir32::from)
}

/// Single-precision version of [`ip::degree_of_saturation`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::degree_of_saturation`] on the widened inputs.
pub fn degree_of_saturation(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::degree_of_saturation(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::dry_air_density`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::dry_air_density`] on the widened inputs.
pub fn dry_air_density(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::dry_air_density(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::dry_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::dry_air_enthalpy`] on the widened inputs.
pub fn dry_air_enthalpy(t_dry_bulb: f32) -> Result<f32, Error> {
    ip::dry_air_enthalpy(f64::from(t_dry_bulb)).map(|value| value as f32)
}

/// Single-precision version of [`ip::dry_air_volume`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::dry_air_volume`] on the widened inputs.
pub fn dry_air_volume(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::dry_air_volume(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_enthalpy_and_t_dry_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_enthalpy_and_t_dry_bulb`] on the widened inputs.
pub fn hum_ratio_from_enthalpy_and_t_dry_bulb(
    enthalpy: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    ip::hum_ratio_from_enthalpy_and_t_dry_bulb(f64::from(enthalpy), f64::from(t_dry_bulb))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_rel_hum`] on the widened inputs.
pub fn hum_ratio_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_specific_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_specific_hum`] on the widened inputs.
pub fn hum_ratio_from_specific_hum(specific_hum: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_specific_hum(f64::from(specific_hum)).map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_t_dew_point`] on the widened inputs.
pub fn hum_ratio_from_t_dew_point(t_dew_point: f32, pressure: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_t_dew_point(f64::from(t_dew_point), f64::from(pressure))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_t_wet_bulb`] on the widened inputs.
pub fn hum_ratio_from_t_wet_bulb(
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::hum_ratio_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::hum_ratio_from_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::hum_ratio_from_vap_pres`] on the widened inputs.
pub fn hum_ratio_from_vap_pres(vap_pres: f32, pressure: f32) -> Result<f32, Error> {
    ip::hum_ratio_from_vap_pres(f64::from(vap_pres), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::moist_air_density`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::moist_air_density`] on the widened inputs.
pub fn moist_air_density(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::moist_air_density(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::moist_air_enthalpy`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::moist_air_enthalpy`] on the widened inputs.
pub fn moist_air_enthalpy(t_dry_bulb: f32, hum_ratio: f32) -> Result<f32, Error> {
    ip::moist_air_enthalpy(f64::from(t_dry_bulb), f64::from(hum_ratio)).map(|value| value as f32)
}

/// Single-precision version of [`ip::moist_air_volume`].
///
/// # Usage
///
/// Find specific volume in ft³/lb of dry air; use [`dry_air_volume`] for dry air.
/// `t_dry_bulb` is in °F, above absolute zero; the spec tests -148 to 392 °F.
/// `hum_ratio` is water per dry air in lb/lb, at least 0; `pressure` is positive psi.
/// Values of `hum_ratio` below 1e-7 are raised to that floor. Do not pass Pa as psi.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for negative `hum_ratio`, nonpositive
///   `pressure`, temperature at/below absolute zero, or a nonfinite f64 calculation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::moist_air_volume;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let volume = moist_air_volume(59.0, 0.01, 8.7)?;
///     let expected = ricemath_psychro::ip::moist_air_volume(59.0, f64::from(0.01_f32), f64::from(8.7_f32))?;
///     assert_eq!(volume, expected as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`dry_air_volume`] — volume without moisture.
/// * [`moist_air_density`] — mass per unit volume.
/// * [`ip::moist_air_volume`] — f64 calculation.
pub fn moist_air_volume(t_dry_bulb: f32, hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::moist_air_volume(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::rel_hum_from_hum_ratio`].
///
/// # Usage
///
/// Convert water per dry air to relative humidity as a fraction; use
/// [`rel_hum_from_t_dew_point`] when a dew-point measurement is available.
/// `t_dry_bulb` is -148 to 392 °F; `hum_ratio` is nonnegative lb/lb of dry air;
/// `pressure` is positive psi. Humidity ratios below 1e-7 are floored.
/// The result may exceed 1 for supersaturated inputs; it is not a percentage.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   negative `hum_ratio`, nonpositive `pressure`, or a nonfinite f64 calculation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::rel_hum_from_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = rel_hum_from_hum_ratio(59.0, 0.01, 8.7)?;
///     let expected = ricemath_psychro::ip::rel_hum_from_hum_ratio(59.0, f64::from(0.01_f32), f64::from(8.7_f32))?;
///     assert_eq!(humidity, expected as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`hum_ratio_from_rel_hum`] — inverse conversion.
/// * [`rel_hum_from_t_dew_point`] — uses dew point.
/// * [`ip::rel_hum_from_hum_ratio`] — f64 calculation.
pub fn rel_hum_from_hum_ratio(
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::rel_hum_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::rel_hum_from_t_dew_point`].
///
/// # Usage
///
/// Use dry-bulb and dew-point measurements to get relative humidity as a fraction.
/// Both temperatures are in °F, from -148 to 392, with dew point no higher than dry bulb.
/// Use [`rel_hum_from_t_wet_bulb`] for a wet-bulb measurement instead.
/// Do not interchange dew point and wet bulb, or read the result as a percentage.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if either temperature is outside -148 to 392 °F.
/// * [`crate::ErrorKind::InconsistentInputs`] if dew point exceeds dry bulb.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::rel_hum_from_t_dew_point;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = rel_hum_from_t_dew_point(59.0, 59.0)?;
///     assert_eq!(humidity, 1.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`t_dew_point_from_rel_hum`] — inverse conversion.
/// * [`rel_hum_from_t_wet_bulb`] — uses wet bulb.
/// * [`ip::rel_hum_from_t_dew_point`] — f64 calculation.
pub fn rel_hum_from_t_dew_point(t_dry_bulb: f32, t_dew_point: f32) -> Result<f32, Error> {
    ip::rel_hum_from_t_dew_point(f64::from(t_dry_bulb), f64::from(t_dew_point))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::rel_hum_from_t_wet_bulb`].
///
/// # Usage
///
/// Use a psychrometer's dry-bulb and wet-bulb readings to get a humidity fraction.
/// Both temperatures are in °F, from -148 to 392; wet bulb must not exceed dry bulb.
/// `pressure` is positive psi and must exceed saturation pressure at the wet bulb.
/// Use [`rel_hum_from_t_dew_point`] for dew point instead. Not all temperature pairs
/// represent positive moisture: the intermediate humidity ratio is floored at 1e-7.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   nonpositive `pressure`, a nonpositive wet-bulb equation denominator,
///   or a nonfinite f64 calculation.
/// * [`crate::ErrorKind::InconsistentInputs`] if wet bulb exceeds dry bulb,
///   or its saturation pressure is at least `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::rel_hum_from_t_wet_bulb;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = rel_hum_from_t_wet_bulb(59.0, 59.0, 8.7)?;
///     assert!((humidity - 1.0).abs() <= 2.0 * f32::EPSILON);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`t_wet_bulb_from_rel_hum`] — inverse conversion.
/// * [`rel_hum_from_t_dew_point`] — uses dew point.
/// * [`ip::rel_hum_from_t_wet_bulb`] — f64 calculation.
pub fn rel_hum_from_t_wet_bulb(
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::rel_hum_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::rel_hum_from_vap_pres`].
///
/// # Usage
///
/// Convert water-vapour partial pressure to relative humidity as a fraction.
/// `t_dry_bulb` is -148 to 392 °F; `vap_pres` is nonnegative psi, not total pressure.
/// Use [`rel_hum_from_hum_ratio`] when moisture is given as a mass ratio.
/// Zero vapour pressure gives zero humidity; supersaturation may give a result above 1.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   negative `vap_pres`, or a nonfinite f64 calculation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::rel_hum_from_vap_pres;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = rel_hum_from_vap_pres(59.0, 0.0)?;
///     assert_eq!(humidity, 0.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`vap_pres_from_rel_hum`] — inverse conversion.
/// * [`rel_hum_from_hum_ratio`] — uses a mass ratio.
/// * [`ip::rel_hum_from_vap_pres`] — f64 calculation.
pub fn rel_hum_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    ip::rel_hum_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres)).map(|value| value as f32)
}

/// Single-precision version of [`ip::sat_air_enthalpy`].
///
/// # Usage
///
/// Find saturated-air enthalpy in Btu/lb of dry air; use [`moist_air_enthalpy`]
/// when the humidity ratio is known and air need not be saturated.
/// `t_dry_bulb` is -148 to 392 °F; `pressure` is positive psi and must exceed
/// [`sat_vap_pres`] at that temperature. The humidity ratio is floored at 1e-7.
/// Do not substitute SI enthalpy: its reference zero differs from IP enthalpy.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   nonpositive `pressure`, or a nonfinite f64 calculation.
/// * [`crate::ErrorKind::InconsistentInputs`] if saturation pressure is at least `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::sat_air_enthalpy;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let enthalpy = sat_air_enthalpy(59.0, 8.7)?;
///     let expected = ricemath_psychro::ip::sat_air_enthalpy(59.0, f64::from(8.7_f32))?;
///     assert_eq!(enthalpy, expected as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`moist_air_enthalpy`] — enthalpy at a given humidity ratio.
/// * [`sat_hum_ratio`] — saturated moisture content.
/// * [`ip::sat_air_enthalpy`] — f64 calculation.
pub fn sat_air_enthalpy(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::sat_air_enthalpy(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::sat_hum_ratio`].
///
/// # Usage
///
/// Find saturated water per dry air in lb/lb; use [`hum_ratio_from_rel_hum`]
/// for air at a specified relative humidity.
/// `t_dry_bulb` is -148 to 392 °F; `pressure` is positive psi and must exceed
/// [`sat_vap_pres`] at that temperature. Results below 1e-7 are floored.
/// This is a dry-air mass ratio, not specific humidity per mass of moist air.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for temperature outside -148 to 392 °F,
///   nonpositive `pressure`, or a nonfinite f64 calculation.
/// * [`crate::ErrorKind::InconsistentInputs`] if saturation pressure is at least `pressure`.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::sat_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let ratio = sat_hum_ratio(59.0, 8.7)?;
///     assert_eq!(ratio, ricemath_psychro::ip32::hum_ratio_from_rel_hum(59.0, 1.0, 8.7)?);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`hum_ratio_from_rel_hum`] — allows unsaturated air.
/// * [`sat_air_enthalpy`] — saturated enthalpy.
/// * [`ip::sat_hum_ratio`] — f64 calculation.
pub fn sat_hum_ratio(t_dry_bulb: f32, pressure: f32) -> Result<f32, Error> {
    ip::sat_hum_ratio(f64::from(t_dry_bulb), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::sat_vap_pres`].
///
/// # Usage
///
/// Find saturation vapour pressure in psi at `t_dry_bulb`, from -148 to 392 °F.
/// Use [`vap_pres_from_rel_hum`] for actual vapour pressure at a known humidity.
/// The ice/water formula switches at 32.018 °F; do not pass Celsius or expect Pa.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if `t_dry_bulb` is outside -148 to 392 °F.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::sat_vap_pres;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = sat_vap_pres(59.0)?;
///     assert_eq!(pressure, ricemath_psychro::ip::sat_vap_pres(59.0)? as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`vap_pres_from_rel_hum`] — actual vapour pressure.
/// * [`sat_hum_ratio`] — saturated mass ratio.
/// * [`ip::sat_vap_pres`] — f64 calculation.
pub fn sat_vap_pres(t_dry_bulb: f32) -> Result<f32, Error> {
    ip::sat_vap_pres(f64::from(t_dry_bulb)).map(|value| value as f32)
}

/// Single-precision version of [`ip::sea_level_pressure`].
///
/// # Usage
///
/// Reduce observed `station_pressure` (psi) to sea-level pressure (psi).
/// `altitude` is feet above sea level; `t_dry_bulb` is °F. No source ranges are stated;
/// tested ranges are 4.4–16 psi, -1000–30000 ft and -148–392 °F, respectively.
/// The mean air-column absolute temperature must be positive. Use [`station_pressure`]
/// for the inverse, or [`standard_atm_pressure`] for a standard-atmosphere estimate.
/// Do not pass metres as feet or confuse observed pressure with sea-level pressure.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if the mean air-column temperature is at/below
///   absolute zero, or the f64 pressure calculation is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::sea_level_pressure;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = sea_level_pressure(8.7, 0.0, 59.0)?;
///     assert_eq!(pressure, 8.7);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`station_pressure`] — inverse altitude correction.
/// * [`standard_atm_pressure`] — standard-atmosphere estimate.
/// * [`ip::sea_level_pressure`] — f64 calculation.
pub fn sea_level_pressure(
    station_pressure: f32,
    altitude: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    ip::sea_level_pressure(
        f64::from(station_pressure),
        f64::from(altitude),
        f64::from(t_dry_bulb),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::specific_hum_from_hum_ratio`].
///
/// # Usage
///
/// Convert water per dry air to water per moist air, both in lb/lb.
/// `hum_ratio` must be nonnegative; values below 1e-7 are raised to that floor.
/// Use [`hum_ratio_from_specific_hum`] to convert in the other direction.
/// Do not confuse either mass ratio with relative humidity; zero input is floored.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if `hum_ratio` is negative.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::specific_hum_from_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let humidity = specific_hum_from_hum_ratio(0.01)?;
///     let expected = ricemath_psychro::ip::specific_hum_from_hum_ratio(f64::from(0.01_f32))?;
///     assert_eq!(humidity, expected as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`hum_ratio_from_specific_hum`] — inverse mass-ratio conversion.
/// * [`rel_hum_from_hum_ratio`] — relative humidity instead.
/// * [`ip::specific_hum_from_hum_ratio`] — f64 calculation.
pub fn specific_hum_from_hum_ratio(hum_ratio: f32) -> Result<f32, Error> {
    ip::specific_hum_from_hum_ratio(f64::from(hum_ratio)).map(|value| value as f32)
}

/// Single-precision version of [`ip::standard_atm_pressure`].
///
/// # Usage
///
/// Estimate standard-atmosphere pressure in psi from `altitude` in feet above sea level.
/// The source states no altitude range; the spec tests -1000 to 30000 ft.
/// The power-law base must be nonnegative; zero base returns zero pressure.
/// Use [`station_pressure`] for a correction using actual sea-level pressure and temperature.
/// Do not treat this standard profile as an observed weather pressure.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if the power-law base is negative,
///   or the f64 pressure calculation is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::standard_atm_pressure;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = standard_atm_pressure(0.0)?;
///     assert_eq!(pressure, ricemath_psychro::ip::standard_atm_pressure(0.0)? as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`standard_atm_temperature`] — temperature of the same profile.
/// * [`station_pressure`] — uses observed sea-level pressure.
/// * [`ip::standard_atm_pressure`] — f64 calculation.
pub fn standard_atm_pressure(altitude: f32) -> Result<f32, Error> {
    ip::standard_atm_pressure(f64::from(altitude)).map(|value| value as f32)
}

/// Single-precision version of [`ip::standard_atm_temperature`].
///
/// # Usage
///
/// Estimate standard-atmosphere temperature in °F from `altitude` in feet above sea level.
/// No source altitude range is stated; the spec tests -1000 to 30000 ft.
/// Use [`standard_atm_pressure`] for pressure on the same profile.
/// This is a standard profile, not a measured temperature; do not pass metres as feet.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if the f64 temperature calculation is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::standard_atm_temperature;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let temperature = standard_atm_temperature(0.0)?;
///     assert_eq!(temperature, 59.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`standard_atm_pressure`] — pressure of the same profile.
/// * [`sea_level_pressure`] — uses a measured temperature.
/// * [`ip::standard_atm_temperature`] — f64 calculation.
pub fn standard_atm_temperature(altitude: f32) -> Result<f32, Error> {
    ip::standard_atm_temperature(f64::from(altitude)).map(|value| value as f32)
}

/// Single-precision version of [`ip::station_pressure`].
///
/// # Usage
///
/// Convert `sea_level_pressure` (psi) to observed station pressure (psi).
/// `altitude` is feet above sea level; `t_dry_bulb` is °F. No source ranges are stated;
/// tested ranges are 4.4–16 psi, -1000–30000 ft and -148–392 °F, respectively.
/// The mean air-column absolute temperature must be positive. Use [`sea_level_pressure`]
/// for the inverse, or [`standard_atm_pressure`] when only altitude is known.
/// Do not pass sea-level pressure directly to functions requiring local total pressure.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] if the mean air-column temperature is at/below
///   absolute zero, or the f64 pressure calculation is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::station_pressure;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let pressure = station_pressure(8.7, 0.0, 59.0)?;
///     assert_eq!(pressure, 8.7);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`sea_level_pressure`] — inverse altitude correction.
/// * [`standard_atm_pressure`] — standard-atmosphere estimate.
/// * [`ip::station_pressure`] — f64 calculation.
pub fn station_pressure(
    sea_level_pressure: f32,
    altitude: f32,
    t_dry_bulb: f32,
) -> Result<f32, Error> {
    ip::station_pressure(
        f64::from(sea_level_pressure),
        f64::from(altitude),
        f64::from(t_dry_bulb),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dew_point_from_hum_ratio`].
///
/// # Usage
///
/// Find dew point in °F from `t_dry_bulb` (-148 to 392 °F), nonnegative
/// `hum_ratio` (lb water/lb dry air) and positive `pressure` (psi).
/// Use [`t_dew_point_from_rel_hum`] for a relative-humidity measurement instead.
/// Humidity ratios below 1e-7 are floored; the resulting vapour pressure must lie
/// between [`sat_vap_pres`] at -148 and 392 °F. Very dry inputs can still fail.
/// The result is capped at dry bulb; do not interpret that cap as a supersaturation check.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for dry bulb outside -148 to 392 °F,
///   negative `hum_ratio`, nonpositive `pressure`, or derived vapour pressure
///   outside the saturation-pressure range at -148 to 392 °F.
/// * [`crate::ErrorKind::NoConvergence`] if dew-point iteration reaches its limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_dew_point_from_hum_ratio;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let dew_point = t_dew_point_from_hum_ratio(59.0, 0.01, 8.7)?;
///     let expected = ricemath_psychro::ip::t_dew_point_from_hum_ratio(59.0, f64::from(0.01_f32), f64::from(8.7_f32))?;
///     assert_eq!(dew_point, expected as f32);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`t_dew_point_from_rel_hum`] — uses a humidity fraction.
/// * [`hum_ratio_from_t_dew_point`] — inverse moisture conversion.
/// * [`ip::t_dew_point_from_hum_ratio`] — f64 calculation.
pub fn t_dew_point_from_hum_ratio(
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_dew_point_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dew_point_from_rel_hum`].
///
/// # Usage
///
/// Find dew point in °F from `t_dry_bulb` (-148 to 392 °F) and `rel_hum` (0 to 1).
/// Use [`t_dew_point_from_hum_ratio`] when moisture is a mass ratio instead.
/// Pass humidity as a fraction, not a percentage. Zero humidity, and values whose
/// vapour pressure is below [`sat_vap_pres`] at -148 °F, have no dew point in range.
/// Inputs widen to f64 and results round once to f32. The spec allows the greater
/// of its f64 tolerance and 2 f32 ULPs; use the f64 counterpart for finer precision.
///
/// # Errors
///
/// * [`crate::ErrorKind::NonFinite`] if any input is NaN or infinite.
/// * [`crate::ErrorKind::OutOfRange`] for dry bulb outside -148 to 392 °F,
///   `rel_hum` outside 0 to 1, or humidity too low for a dew point at/above -148 °F
///   (including zero humidity).
/// * [`crate::ErrorKind::NoConvergence`] if dew-point iteration reaches its limit.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ip32::t_dew_point_from_rel_hum;
///
/// fn main() -> Result<(), ricemath_psychro::Error> {
///     let dew_point = t_dew_point_from_rel_hum(59.0, 1.0)?;
///     assert_eq!(dew_point, 59.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// * [`rel_hum_from_t_dew_point`] — inverse humidity conversion.
/// * [`t_dew_point_from_hum_ratio`] — uses a mass ratio.
/// * [`ip::t_dew_point_from_rel_hum`] — f64 calculation.
pub fn t_dew_point_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    ip::t_dew_point_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dew_point_from_t_wet_bulb`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_dew_point_from_t_wet_bulb`] on the widened inputs.
pub fn t_dew_point_from_t_wet_bulb(
    t_dry_bulb: f32,
    t_wet_bulb: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_dew_point_from_t_wet_bulb(
        f64::from(t_dry_bulb),
        f64::from(t_wet_bulb),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dew_point_from_vap_pres`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_dew_point_from_vap_pres`] on the widened inputs.
pub fn t_dew_point_from_vap_pres(t_dry_bulb: f32, vap_pres: f32) -> Result<f32, Error> {
    ip::t_dew_point_from_vap_pres(f64::from(t_dry_bulb), f64::from(vap_pres))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dry_bulb_from_enthalpy_and_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_dry_bulb_from_enthalpy_and_hum_ratio`] on the widened inputs.
pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy: f32, hum_ratio: f32) -> Result<f32, Error> {
    ip::t_dry_bulb_from_enthalpy_and_hum_ratio(f64::from(enthalpy), f64::from(hum_ratio))
        .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio`] on the widened inputs.
pub fn t_dry_bulb_from_moist_air_volume_and_hum_ratio(
    volume: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
        f64::from(volume),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_fahrenheit_from_t_rankine`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_fahrenheit_from_t_rankine`] on the widened inputs.
pub fn t_fahrenheit_from_t_rankine(t_rankine: f32) -> Result<f32, Error> {
    ip::t_fahrenheit_from_t_rankine(f64::from(t_rankine)).map(|value| value as f32)
}

/// Single-precision version of [`ip::t_rankine_from_t_fahrenheit`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_rankine_from_t_fahrenheit`] on the widened inputs.
pub fn t_rankine_from_t_fahrenheit(t_fahrenheit: f32) -> Result<f32, Error> {
    ip::t_rankine_from_t_fahrenheit(f64::from(t_fahrenheit)).map(|value| value as f32)
}

/// Single-precision version of [`ip::t_wet_bulb_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_wet_bulb_from_hum_ratio`] on the widened inputs.
pub fn t_wet_bulb_from_hum_ratio(
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_wet_bulb_from_hum_ratio(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_wet_bulb_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_wet_bulb_from_rel_hum`] on the widened inputs.
pub fn t_wet_bulb_from_rel_hum(t_dry_bulb: f32, rel_hum: f32, pressure: f32) -> Result<f32, Error> {
    ip::t_wet_bulb_from_rel_hum(
        f64::from(t_dry_bulb),
        f64::from(rel_hum),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::t_wet_bulb_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::t_wet_bulb_from_t_dew_point`] on the widened inputs.
pub fn t_wet_bulb_from_t_dew_point(
    t_dry_bulb: f32,
    t_dew_point: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::t_wet_bulb_from_t_dew_point(
        f64::from(t_dry_bulb),
        f64::from(t_dew_point),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}

/// Single-precision version of [`ip::vap_pres_from_hum_ratio`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::vap_pres_from_hum_ratio`] on the widened inputs.
pub fn vap_pres_from_hum_ratio(hum_ratio: f32, pressure: f32) -> Result<f32, Error> {
    ip::vap_pres_from_hum_ratio(f64::from(hum_ratio), f64::from(pressure)).map(|value| value as f32)
}

/// Single-precision version of [`ip::vap_pres_from_rel_hum`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::vap_pres_from_rel_hum`] on the widened inputs.
pub fn vap_pres_from_rel_hum(t_dry_bulb: f32, rel_hum: f32) -> Result<f32, Error> {
    ip::vap_pres_from_rel_hum(f64::from(t_dry_bulb), f64::from(rel_hum)).map(|value| value as f32)
}

/// Single-precision version of [`ip::vap_pres_from_t_dew_point`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::vap_pres_from_t_dew_point`] on the widened inputs.
pub fn vap_pres_from_t_dew_point(t_dew_point: f32) -> Result<f32, Error> {
    ip::vap_pres_from_t_dew_point(f64::from(t_dew_point)).map(|value| value as f32)
}

/// Single-precision version of [`ip::vapor_pressure_deficit`].
///
/// See the f64 function for units, domains, formulas, validation routes,
/// and errors. Inputs are widened and each successful output is rounded once.
///
/// # Errors
/// Returns the same [`Error`] as [`ip::vapor_pressure_deficit`] on the widened inputs.
pub fn vapor_pressure_deficit(
    t_dry_bulb: f32,
    hum_ratio: f32,
    pressure: f32,
) -> Result<f32, Error> {
    ip::vapor_pressure_deficit(
        f64::from(t_dry_bulb),
        f64::from(hum_ratio),
        f64::from(pressure),
    )
    .map(|value| value as f32)
}
