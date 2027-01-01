//! Whole-task functions: one call gives the complete answer in one record.
//!
//! [`air_state`] takes the dry-bulb temperature, one more measured value (relative humidity, dew
//! point or wet bulb) and the pressure, and returns every common property of the moist air in one
//! [`AirState`]. All values are in SI units: degC, Pa, kg, m and J. The module calls the public
//! functions of [`crate::si`]; it holds no formula of its own.
//!
//! # Examples
//!
//! ```
//! use ricemath_psychro::whole_task::{air_state, AirInput};
//!
//! let s = air_state(25.0, AirInput::RelativeHumidity(0.5), 101_325.0)?;
//! assert!((s.t_dew_point - 13.86397327).abs() < 1e-6);
//! # Ok::<(), ricemath_psychro::Error>(())
//! ```

use crate::error::Error;
use crate::si;
use crate::uncertain::{
    Field, Measured, MoistAirU, Unavailable, Uncertain, UncertainError, analyze_air_extra,
};

/// The second measured value of [`air_state`], with the dry-bulb temperature and the pressure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AirInput {
    /// Relative humidity, a fraction from 0 to 1 (write 0.5, not 50).
    RelativeHumidity(f64),
    /// Dew-point temperature in degC.
    DewPoint(f64),
    /// Wet-bulb temperature in degC.
    WetBulb(f64),
}

/// The state of moist air from [`air_state`]. SI units only.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct AirState {
    /// Dry-bulb temperature (degC).
    pub t_dry_bulb: f64,
    /// Pressure (Pa).
    pub pressure: f64,
    /// Relative humidity (fraction from 0 to 1).
    pub rel_hum: f64,
    /// Humidity ratio (kg/kg dry air).
    pub hum_ratio: f64,
    /// Specific humidity (kg/kg moist air).
    pub specific_hum: f64,
    /// Wet-bulb temperature (degC).
    pub t_wet_bulb: f64,
    /// Dew-point temperature (degC).
    pub t_dew_point: f64,
    /// Partial pressure of water vapour (Pa).
    pub vap_pres: f64,
    /// Vapour pressure deficit (Pa).
    pub vapor_pressure_deficit: f64,
    /// Enthalpy (J/kg dry air).
    pub enthalpy: f64,
    /// Specific volume (m3/kg dry air).
    pub volume: f64,
    /// Density (kg moist air/m3).
    pub density: f64,
    /// Degree of saturation (fraction).
    pub degree_of_saturation: f64,
}

/// The whole state of moist air from the dry-bulb temperature, one more value and the pressure.
///
/// Gives all common properties in one record, so you do not select and join small functions.
///
/// # Usage
///
/// Use it when you ask for a whole task and not for one property. Units are SI only:
/// `t_dry_bulb` in degC, `second` in the unit of its variant (fraction, degC or degC) and
/// `pressure` in Pa. Two common mistakes: 50 in place of 0.5 for the relative humidity, and kPa
/// in place of Pa for the pressure (101.325 is not an air pressure in Pa).
///
/// # Errors
///
/// Range and errors are those of [`si::calc_from_rel_hum`], [`si::calc_from_t_dew_point`] and
/// [`si::calc_from_t_wet_bulb`], returned without change; the error names the input. No input
/// makes the function panic.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::whole_task::{air_state, AirInput};
///
/// let s = air_state(25.0, AirInput::RelativeHumidity(0.5), 101_325.0)?;
/// assert!((s.hum_ratio - 0.00988104369).abs() <= 1e-9 * 0.00988104369);
/// let err = air_state(25.0, AirInput::RelativeHumidity(50.0), 101_325.0);
/// assert!(err.is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// * [`si::calc_from_rel_hum`], [`si::calc_from_t_dew_point`], [`si::calc_from_t_wet_bulb`]:
///   the eight main fields.
/// * [`si::specific_hum_from_hum_ratio`], [`si::vapor_pressure_deficit`],
///   [`si::moist_air_density`]: the three other fields.
///
/// # Sources
///
/// * Method: `docs/methods/whole_task.md#air_state`.
///
/// # References
///
/// * Method: `docs/methods/whole_task.md#air_state`.
pub fn air_state(t_dry_bulb: f64, second: AirInput, pressure: f64) -> Result<AirState, Error> {
    let m = match second {
        AirInput::RelativeHumidity(x) => si::calc_from_rel_hum(t_dry_bulb, x, pressure)?,
        AirInput::DewPoint(x) => si::calc_from_t_dew_point(t_dry_bulb, x, pressure)?,
        AirInput::WetBulb(x) => si::calc_from_t_wet_bulb(t_dry_bulb, x, pressure)?,
    };
    Ok(AirState {
        t_dry_bulb,
        pressure,
        rel_hum: m.rel_hum,
        hum_ratio: m.hum_ratio,
        specific_hum: si::specific_hum_from_hum_ratio(m.hum_ratio)?,
        t_wet_bulb: m.t_wet_bulb,
        t_dew_point: m.t_dew_point,
        vap_pres: m.vap_pres,
        vapor_pressure_deficit: si::vapor_pressure_deficit(t_dry_bulb, m.hum_ratio, pressure)?,
        enthalpy: m.moist_air_enthalpy,
        volume: m.moist_air_volume,
        density: si::moist_air_density(t_dry_bulb, m.hum_ratio, pressure)?,
        degree_of_saturation: m.degree_of_saturation,
    })
}

/// The second measured value of [`air_state_u`], each with a standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AirInputU {
    /// Relative humidity (fraction from 0 to 1).
    RelativeHumidity(Measured<f64>),
    /// Dew-point temperature (degC).
    DewPoint(Measured<f64>),
    /// Wet-bulb temperature (degC).
    WetBulb(Measured<f64>),
}

/// The state of moist air with an uncertainty for each field (see [`AirState`]).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct AirStateU {
    /// Dry-bulb temperature (degC), as given.
    pub t_dry_bulb: Measured<f64>,
    /// Pressure (Pa), as given.
    pub pressure: Measured<f64>,
    /// Relative humidity.
    pub rel_hum: Field<f64>,
    /// Humidity ratio.
    pub hum_ratio: Field<f64>,
    /// Specific humidity.
    pub specific_hum: Field<f64>,
    /// Wet-bulb temperature.
    pub t_wet_bulb: Field<f64>,
    /// Dew-point temperature.
    pub t_dew_point: Field<f64>,
    /// Vapour pressure.
    pub vap_pres: Field<f64>,
    /// Vapour pressure deficit.
    pub vapor_pressure_deficit: Field<f64>,
    /// Enthalpy.
    pub enthalpy: Field<f64>,
    /// Specific volume.
    pub volume: Field<f64>,
    /// Density.
    pub density: Field<f64>,
    /// Degree of saturation.
    pub degree_of_saturation: Field<f64>,
}

/// [`air_state`] for measured inputs: each field has a standard deviation.
///
/// # Usage
///
/// Use it when the inputs have a standard deviation. The values are those of [`air_state`]. The
/// eight fields of [`MoistAirU`] come from the `calc_from_*_u` form; specific humidity, vapour
/// pressure deficit and density come from exact derivatives with respect to the three original
/// inputs (they are not independent of each other).
///
/// Units are as in [`air_state`]: `t_dry_bulb` in degC, `pressure` in Pa, relative humidity as a
/// fraction, humidity ratio in kg/kg. Each standard deviation has the unit of its value.
///
/// # Errors
///
/// The error of [`air_state`] ([`UncertainError::Plain`]) or a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::whole_task::{air_state_u, AirInputU};
/// use ricemath_psychro::Measured;
///
/// let t = Measured::new(25.0, 0.2)?;
/// let rh = Measured::new(0.5, 0.02)?;
/// let p = Measured::new(101_325.0, 100.0)?;
/// let s = air_state_u(t, AirInputU::RelativeHumidity(rh), p)?;
/// assert!(s.density.is_ok());
/// # Ok::<(), ricemath_psychro::UncertainError>(())
/// ```
///
/// # See also
///
/// * [`air_state`]: the same state without a standard deviation.
/// * [`si::calc_from_rel_hum_u`], [`si::calc_from_t_dew_point_u`],
///   [`si::calc_from_t_wet_bulb_u`]: the eight main fields.
///
/// # References
///
/// * Same method as `air_state`.
pub fn air_state_u(
    t_dry_bulb: Measured<f64>,
    second: AirInputU,
    pressure: Measured<f64>,
) -> Result<AirStateU, UncertainError> {
    let (kind, m, x, name): (_, _, _, &'static str) = match second {
        AirInputU::RelativeHumidity(m) => (
            AirInput::RelativeHumidity(m.value()),
            m,
            "rel_hum",
            "air_extra_rel_hum",
        ),
        AirInputU::DewPoint(m) => (
            AirInput::DewPoint(m.value()),
            m,
            "t_dew_point",
            "air_extra_t_dew_point",
        ),
        AirInputU::WetBulb(m) => (
            AirInput::WetBulb(m.value()),
            m,
            "t_wet_bulb",
            "air_extra_t_wet_bulb",
        ),
    };
    let plain = air_state(t_dry_bulb.value(), kind, pressure.value())?;
    let moist: MoistAirU<f64> = match second {
        AirInputU::RelativeHumidity(_) => si::calc_from_rel_hum_u(t_dry_bulb, m, pressure)?,
        AirInputU::DewPoint(_) => si::calc_from_t_dew_point_u(t_dry_bulb, m, pressure)?,
        AirInputU::WetBulb(_) => si::calc_from_t_wet_bulb_u(t_dry_bulb, m, pressure)?,
    };
    let names = ["t_dry_bulb", x, "pressure"];
    let values = [t_dry_bulb.value(), m.value(), pressure.value()];
    let sd = [t_dry_bulb.std_dev(), m.std_dev(), pressure.std_dev()];
    let extra = analyze_air_extra(name, &names, &values, &sd)?;
    let field = |k: usize, value: f64| -> Field<f64> {
        match extra.get(k).copied().unwrap_or(Err("not an output")) {
            Ok(o) => Ok(Uncertain {
                value,
                std_dev: o.std_dev,
                warning: o.warning,
            }),
            Err(reason) => Err(Unavailable { reason }),
        }
    };
    Ok(AirStateU {
        t_dry_bulb,
        pressure,
        rel_hum: moist.rel_hum,
        hum_ratio: moist.hum_ratio,
        specific_hum: field(0, plain.specific_hum),
        t_wet_bulb: moist.t_wet_bulb,
        t_dew_point: moist.t_dew_point,
        vap_pres: moist.vap_pres,
        vapor_pressure_deficit: field(1, plain.vapor_pressure_deficit),
        enthalpy: moist.moist_air_enthalpy,
        volume: moist.moist_air_volume,
        density: field(2, plain.density),
        degree_of_saturation: moist.degree_of_saturation,
    })
}

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;
