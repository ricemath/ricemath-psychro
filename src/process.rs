//! Air-conditioning processes: mixing of two streams, coil loads, humidifiers and the bypass
//! factor.
//!
//! The functions of the crate give the state of humid air at one point. This module gives the
//! step between two points. The top-level functions use SI units (degC, Pa, kg/s of dry air,
//! J/kg of dry air); the module [`ip`] has the same functions in IP units (degF, psi, lb/s of dry
//! air, Btu/lb of dry air).
//!
//! Every balance is per mass flow of DRY air. The balances are derived for this crate from the
//! conservation of dry air, water and energy at constant pressure; no handbook was read (the
//! property functions cite their sources in `PROVENANCE.md`). The properties come from [`crate::si`] (or [`crate::ip`]); this module has no
//! second property formula. There is no allocation: the module is `no_std`.
//!
//! # Examples
//!
//! ```
//! use ricemath_psychro::process;
//!
//! // Two parts of air at 0.010 kg/kg and one part at 0.004 kg/kg give 0.008 kg/kg.
//! let f = process::mix_fraction_for_humidity(0.010, 0.004, 0.008)?;
//! assert!((f - 2.0 / 3.0).abs() < 1e-15);
//! # Ok::<(), ricemath_psychro::Error>(())
//! ```

use crate::error::{Error, ErrorKind};
pub use crate::process_state_u::{
    ProcessStateU, coil_bypass_u, humidify_adiabatic_u, humidify_steam_u,
};
use crate::uncertain::{Measured, Uncertain, UncertainError};
use crate::{ip as ip_units, si as si_units};

/// Liquid-water heat capacity, in J/(kg K): round value, not from a read source. It is used only
/// for the enthalpy of the condensate in [`coil_loads`].
pub const LIQUID_WATER_HEAT_CAPACITY: f64 = 4186.0;

/// The same value in Btu/(lb degF): round value, not from a read source.
pub const LIQUID_WATER_HEAT_CAPACITY_IP: f64 = 1.0;

type F1 = fn(f64, f64) -> Result<f64, Error>;
type F2 = fn(f64, f64, f64) -> Result<f64, Error>;

/// The functions of one unit system. The same process code runs on both tables.
struct Units {
    enthalpy: F1,
    t_from_enthalpy: F1,
    sat_hum_ratio: F1,
    volume: F2,
    rel_hum: F2,
    t_wet_bulb: F2,
    hum_ratio_from_wb: F2,
    c_water: f64,
    t_liquid_zero: f64,
}

const SI_TABLE: Units = Units {
    enthalpy: si_units::moist_air_enthalpy,
    t_from_enthalpy: si_units::t_dry_bulb_from_enthalpy_and_hum_ratio,
    sat_hum_ratio: si_units::sat_hum_ratio,
    volume: si_units::moist_air_volume,
    rel_hum: si_units::rel_hum_from_hum_ratio,
    t_wet_bulb: si_units::t_wet_bulb_from_hum_ratio,
    hum_ratio_from_wb: si_units::hum_ratio_from_t_wet_bulb,
    c_water: LIQUID_WATER_HEAT_CAPACITY,
    t_liquid_zero: 0.0,
};

const IP_TABLE: Units = Units {
    enthalpy: ip_units::moist_air_enthalpy,
    t_from_enthalpy: ip_units::t_dry_bulb_from_enthalpy_and_hum_ratio,
    sat_hum_ratio: ip_units::sat_hum_ratio,
    volume: ip_units::moist_air_volume,
    rel_hum: ip_units::rel_hum_from_hum_ratio,
    t_wet_bulb: ip_units::t_wet_bulb_from_hum_ratio,
    hum_ratio_from_wb: ip_units::hum_ratio_from_t_wet_bulb,
    c_water: LIQUID_WATER_HEAT_CAPACITY_IP,
    t_liquid_zero: 32.0,
};

/// The state after a mixing step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MixResult {
    /// Dry-air mass flow of the mixture (kg/s, or lb/s in IP).
    pub dry_air_flow: f64,
    /// Dry-bulb temperature (degC, or degF in IP).
    pub t_dry_bulb: f64,
    /// Humidity ratio, kg of water per kg of dry air.
    pub hum_ratio: f64,
    /// Enthalpy per mass of dry air (J/kg, or Btu/lb in IP).
    pub enthalpy: f64,
    /// Relative humidity of the formal state. It is above 1 when `fog` is true.
    pub rel_hum: f64,
    /// True when the humidity ratio is above saturation at the final temperature. Then liquid
    /// water forms, the returned state is the formal one and the true final state is not computed.
    pub fog: bool,
}

/// A state after a process step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProcessState {
    /// Dry-bulb temperature (degC, or degF in IP).
    pub t_dry_bulb: f64,
    /// Humidity ratio, kg of water per kg of dry air.
    pub hum_ratio: f64,
    /// Enthalpy per mass of dry air (J/kg, or Btu/lb in IP).
    pub enthalpy: f64,
    /// Relative humidity (a formal value above 1 is possible after a bypass mix).
    pub rel_hum: f64,
}

/// The loads of a cooling and dehumidifying coil. Heat is positive when removed from the air.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoilLoads {
    /// Condensate flow, `m (w_in - w_out)` (kg/s, or lb/s in IP).
    pub condensate_flow: f64,
    /// Total heat removed, `m (h_in - h_out) - mc h_liquid` (W, or Btu/s in IP).
    pub total: f64,
    /// Sensible part, `m (h(t_in, w_out) - h(t_out, w_out))`.
    pub sensible: f64,
    /// Latent part, `total - sensible`.
    pub latent: f64,
    /// Sensible heat ratio, `sensible / total`.
    pub sensible_heat_ratio: f64,
}

/// The result of [`mix_streams_u`]: each number with a standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MixResultU {
    /// Dry-air flow of the mixture.
    pub dry_air_flow: Uncertain<f64>,
    /// Dry-bulb temperature.
    pub t_dry_bulb: Uncertain<f64>,
    /// Humidity ratio.
    pub hum_ratio: Uncertain<f64>,
    /// Enthalpy.
    pub enthalpy: Uncertain<f64>,
    /// Relative humidity.
    pub rel_hum: Uncertain<f64>,
    /// The fog flag of the central values.
    pub fog: bool,
}

/// The result of [`coil_loads_u`]: each number with a standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoilLoadsU {
    /// Condensate flow.
    pub condensate_flow: Uncertain<f64>,
    /// Total heat removed.
    pub total: Uncertain<f64>,
    /// Sensible part.
    pub sensible: Uncertain<f64>,
    /// Latent part.
    pub latent: Uncertain<f64>,
    /// Sensible heat ratio.
    pub sensible_heat_ratio: Uncertain<f64>,
}

/// Equality of two finite numbers (a difference of exactly zero).
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.0
}

const fn err(kind: ErrorKind, input: &'static str) -> Error {
    Error::new(kind, input)
}

fn finite(x: f64, input: &'static str) -> Result<f64, Error> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(err(ErrorKind::NonFinite, input))
    }
}

fn flow(x: f64, input: &'static str) -> Result<f64, Error> {
    finite(x, input)?;
    if x > 0.0 {
        Ok(x)
    } else {
        Err(err(ErrorKind::OutOfRange, input))
    }
}

fn ratio(x: f64, input: &'static str) -> Result<f64, Error> {
    finite(x, input)?;
    if x >= 0.0 {
        Ok(x)
    } else {
        Err(err(ErrorKind::OutOfRange, input))
    }
}

fn unit_interval(x: f64, input: &'static str) -> Result<f64, Error> {
    finite(x, input)?;
    if (0.0..=1.0).contains(&x) {
        Ok(x)
    } else {
        Err(err(ErrorKind::OutOfRange, input))
    }
}

fn pressure_ok(p: f64) -> Result<f64, Error> {
    finite(p, "pressure")?;
    if p > 0.0 {
        Ok(p)
    } else {
        Err(err(ErrorKind::OutOfRange, "pressure"))
    }
}

/// Mix of two streams with flows that may be zero (not both).
fn mix_core(
    u: &Units,
    (m1, t1, w1): (f64, f64, f64),
    (m2, t2, w2): (f64, f64, f64),
    pressure: f64,
) -> Result<MixResult, Error> {
    let h1 = (u.enthalpy)(t1, w1)?;
    let h2 = (u.enthalpy)(t2, w2)?;
    let m3 = m1 + m2;
    let w3 = (m1 * w1 + m2 * w2) / m3;
    let h3 = (m1 * h1 + m2 * h2) / m3;
    let t3 = (u.t_from_enthalpy)(h3, w3)?;
    let w_sat = (u.sat_hum_ratio)(t3, pressure)?;
    let rel_hum = (u.rel_hum)(t3, w3, pressure)?;
    Ok(MixResult {
        dry_air_flow: m3,
        t_dry_bulb: t3,
        hum_ratio: w3,
        enthalpy: h3,
        rel_hum,
        fog: w3 > w_sat,
    })
}

fn mix_streams_with(
    u: &Units,
    s1: (f64, f64, f64),
    s2: (f64, f64, f64),
    pressure: f64,
) -> Result<MixResult, Error> {
    flow(s1.0, "m1")?;
    finite(s1.1, "t1")?;
    ratio(s1.2, "w1")?;
    flow(s2.0, "m2")?;
    finite(s2.1, "t2")?;
    ratio(s2.2, "w2")?;
    pressure_ok(pressure)?;
    mix_core(u, s1, s2, pressure)
}

fn fraction_for_humidity(w1: f64, w2: f64, w_target: f64) -> Result<f64, Error> {
    ratio(w1, "w1")?;
    ratio(w2, "w2")?;
    ratio(w_target, "w_target")?;
    if same(w1, w2) {
        return Err(err(ErrorKind::InconsistentInputs, "w2"));
    }
    let f = (w_target - w2) / (w1 - w2);
    if (0.0..=1.0).contains(&f) {
        Ok(f)
    } else {
        Err(err(ErrorKind::OutOfRange, "w_target"))
    }
}

fn fraction_for_temperature(
    u: &Units,
    (t1, w1): (f64, f64),
    (t2, w2): (f64, f64),
    t_target: f64,
    pressure: f64,
) -> Result<f64, Error> {
    finite(t1, "t1")?;
    finite(t2, "t2")?;
    finite(t_target, "t_target")?;
    ratio(w1, "w1")?;
    ratio(w2, "w2")?;
    pressure_ok(pressure)?;
    if t_target < t1.min(t2) || t_target > t1.max(t2) {
        return Err(err(ErrorKind::OutOfRange, "t_target"));
    }
    if same(t1, t2) {
        return Err(err(ErrorKind::InconsistentInputs, "t2"));
    }
    if same(t_target, t1) {
        return Ok(1.0);
    }
    if same(t_target, t2) {
        return Ok(0.0);
    }
    let h1 = (u.enthalpy)(t1, w1)?;
    let h2 = (u.enthalpy)(t2, w2)?;
    let g = |f: f64| -> Result<f64, Error> {
        let w = f * w1 + (1.0 - f) * w2;
        let h = f * h1 + (1.0 - f) * h2;
        Ok((u.t_from_enthalpy)(h, w)? - t_target)
    };
    // Bracket [0, 1]; the sign at the ends is the sign of (t2 - t_target) and (t1 - t_target).
    let mut lo = 0.0_f64;
    let mut hi = 1.0_f64;
    let sign_lo = (t2 - t_target).is_sign_positive();
    // The relation is close to linear: the first probe is the linear guess.
    let mut f = (t_target - t2) / (t1 - t2);
    for _ in 0..200 {
        let gv = g(f)?;
        if gv == 0.0 || (hi - lo) < 1.0e-15 {
            return Ok(f);
        }
        if gv.is_sign_positive() == sign_lo {
            lo = f;
        } else {
            hi = f;
        }
        f = lo.midpoint(hi);
    }
    Err(err(ErrorKind::NoConvergence, "t_target"))
}

fn state_of(u: &Units, t: f64, w: f64, pressure: f64) -> Result<ProcessState, Error> {
    Ok(ProcessState {
        t_dry_bulb: t,
        hum_ratio: w,
        enthalpy: (u.enthalpy)(t, w)?,
        rel_hum: (u.rel_hum)(t, w, pressure)?,
    })
}

fn sensible_with(u: &Units, m: f64, t_in: f64, t_out: f64, w: f64, p: f64) -> Result<f64, Error> {
    finite(m, "m")?;
    ratio(w, "w")?;
    pressure_ok(p)?;
    Ok(m * ((u.enthalpy)(t_out, w)? - (u.enthalpy)(t_in, w)?))
}

fn coil_with(
    u: &Units,
    m: f64,
    (t_in, w_in): (f64, f64),
    (t_out, w_out): (f64, f64),
    t_condensate: f64,
) -> Result<CoilLoads, Error> {
    flow(m, "m")?;
    finite(t_in, "t_in")?;
    finite(t_out, "t_out")?;
    finite(t_condensate, "t_condensate")?;
    ratio(w_in, "w_in")?;
    ratio(w_out, "w_out")?;
    if w_out > w_in {
        return Err(err(ErrorKind::InconsistentInputs, "w_out"));
    }
    let mc = m * (w_in - w_out);
    let h_in = (u.enthalpy)(t_in, w_in)?;
    let h_out = (u.enthalpy)(t_out, w_out)?;
    let h_liquid = u.c_water * (t_condensate - u.t_liquid_zero);
    let total = m * (h_in - h_out) - mc * h_liquid;
    let sensible = m * ((u.enthalpy)(t_in, w_out)? - h_out);
    if total == 0.0 {
        return Err(err(ErrorKind::InconsistentInputs, "t_out"));
    }
    let latent = total - sensible;
    let ratio_out = sensible / total;
    for (x, name) in [
        (mc, "m"),
        (total, "total"),
        (sensible, "sensible"),
        (latent, "latent"),
        (ratio_out, "sensible_heat_ratio"),
    ] {
        finite(x, name)?;
    }
    Ok(CoilLoads {
        condensate_flow: mc,
        total,
        sensible,
        latent,
        sensible_heat_ratio: ratio_out,
    })
}

fn steam_with(
    u: &Units,
    (m, t_in, w_in): (f64, f64, f64),
    steam_flow: f64,
    steam_enthalpy: f64,
    pressure: f64,
) -> Result<ProcessState, Error> {
    flow(m, "m")?;
    finite(t_in, "t_in")?;
    ratio(w_in, "w_in")?;
    ratio(steam_flow, "steam_flow")?;
    finite(steam_enthalpy, "steam_enthalpy")?;
    pressure_ok(pressure)?;
    let h_in = (u.enthalpy)(t_in, w_in)?;
    let w_out = w_in + steam_flow / m;
    let h_out = h_in + (steam_flow / m) * steam_enthalpy;
    let t_out = (u.t_from_enthalpy)(h_out, w_out)?;
    state_of(u, t_out, w_out, pressure)
}

fn adiabatic_with(
    u: &Units,
    t_in: f64,
    w_in: f64,
    effectiveness: f64,
    pressure: f64,
) -> Result<ProcessState, Error> {
    finite(t_in, "t_in")?;
    ratio(w_in, "w_in")?;
    unit_interval(effectiveness, "effectiveness")?;
    pressure_ok(pressure)?;
    let t_wb = (u.t_wet_bulb)(t_in, w_in, pressure)?.min(t_in);
    let t_out = (t_in - effectiveness * (t_in - t_wb)).max(t_wb);
    let w_out = (u.hum_ratio_from_wb)(t_out, t_wb, pressure)?;
    state_of(u, t_out, w_out, pressure)
}

fn bypass_with(
    u: &Units,
    t_in: f64,
    w_in: f64,
    t_adp: f64,
    bypass_factor: f64,
    pressure: f64,
) -> Result<ProcessState, Error> {
    finite(t_in, "t_in")?;
    ratio(w_in, "w_in")?;
    finite(t_adp, "t_apparatus_dew_point")?;
    unit_interval(bypass_factor, "bypass_factor")?;
    pressure_ok(pressure)?;
    let w_adp = (u.sat_hum_ratio)(t_adp, pressure)?;
    let m = mix_core(
        u,
        (bypass_factor, t_in, w_in),
        (1.0 - bypass_factor, t_adp, w_adp),
        pressure,
    )?;
    Ok(ProcessState {
        t_dry_bulb: m.t_dry_bulb,
        hum_ratio: m.hum_ratio,
        enthalpy: m.enthalpy,
        rel_hum: m.rel_hum,
    })
}

fn bypass_factor_core(h_in: f64, h_out: f64, h_adp: f64) -> Result<f64, Error> {
    finite(h_in, "h_in")?;
    finite(h_out, "h_out")?;
    finite(h_adp, "h_adp")?;
    if same(h_in, h_adp) {
        return Err(err(ErrorKind::InconsistentInputs, "h_adp"));
    }
    Ok((h_out - h_adp) / (h_in - h_adp))
}

fn mass_flow_with(
    u: &Units,
    volume_flow: f64,
    t: f64,
    w: f64,
    pressure: f64,
) -> Result<f64, Error> {
    flow(volume_flow, "volume_flow")?;
    finite(t, "t")?;
    ratio(w, "w")?;
    pressure_ok(pressure)?;
    Ok(volume_flow / (u.volume)(t, w, pressure)?)
}

/// Mix two air streams at the same pressure.
///
/// Dry air, water and energy are conserved: `m3 = m1 + m2`, `w3 = (m1 w1 + m2 w2) / m3`,
/// `h3 = (m1 h1 + m2 h2) / m3`, and `t3` comes from `(h3, w3)` with
/// [`crate::si::t_dry_bulb_from_enthalpy_and_hum_ratio`]. When `w3` is above the saturation value
/// at `t3`, `fog` is true: liquid water forms, the returned state is the formal one and the true
/// final state is not computed.
///
/// # Usage
///
/// Use it to mix return air with outside air. Flows are kg/s of dry air (above 0), temperatures
/// in degC, humidity ratios in kg/kg (0 or more), `pressure` in Pa. Same-name IP form: [`ip`].
/// Tolerance against the independent generator: 1e-9 relative. Derived for this crate; no
/// handbook was read.
///
/// # Errors
///
/// [`Error`] for a flow of 0 or below, a humidity ratio below 0, a pressure of 0 or below, a
/// non-finite number, or a state that the property functions refuse.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// let r = process::mix_streams(1.0, 5.0, 0.004, 1.0, 25.0, 0.010, 101_325.0)?;
/// assert!((r.hum_ratio - 0.007).abs() < 1e-15 && !r.fog);
/// assert!(r.t_dry_bulb > 14.0 && r.t_dry_bulb < 16.0);
/// assert!(process::mix_streams(0.0, 5.0, 0.004, 1.0, 25.0, 0.010, 101_325.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`mix_fraction_for_temperature`], [`mix_fraction_for_humidity`]: the fraction for a target.
/// - [`mix_streams_u`]: the same with standard uncertainties.
///
/// # References
///
/// * Method: `docs/methods/process.md#mix_streams`.
pub fn mix_streams(
    m1: f64,
    t1: f64,
    w1: f64,
    m2: f64,
    t2: f64,
    w2: f64,
    pressure: f64,
) -> Result<MixResult, Error> {
    mix_streams_with(&SI_TABLE, (m1, t1, w1), (m2, t2, w2), pressure)
}

/// Dry-air mass fraction of stream 1 that gives a target dry-bulb temperature.
///
/// Solves `t(h3(f), w3(f)) = t_target` for `f` in [0, 1] with a bracketing (bisection) solver
/// that starts at the linear guess `(t_target - t2) / (t1 - t2)`.
///
/// # Usage
///
/// Temperatures in degC, humidity ratios in kg/kg, `pressure` in Pa. The result is the fraction
/// of the dry-air mass that comes from stream 1. Tolerance: 1e-12 in the fraction.
///
/// # Errors
///
/// [`Error`] when `t_target` is outside the two stream temperatures (`OutOfRange`), when
/// `t1 == t2` (`InconsistentInputs`), or for a bad humidity ratio or pressure.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// let f = process::mix_fraction_for_temperature(30.0, 0.012, 10.0, 0.004, 20.0, 101_325.0)?;
/// assert!((f - 0.5).abs() < 0.01);
/// assert!(process::mix_fraction_for_temperature(30.0, 0.012, 10.0, 0.004, 40.0, 101_325.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`mix_fraction_for_humidity`]: the fraction for a target humidity ratio.
///
/// # References
///
/// * Method: `docs/methods/process.md#mix_fraction_for_temperature`.
pub fn mix_fraction_for_temperature(
    t1: f64,
    w1: f64,
    t2: f64,
    w2: f64,
    t_target: f64,
    pressure: f64,
) -> Result<f64, Error> {
    fraction_for_temperature(&SI_TABLE, (t1, w1), (t2, w2), t_target, pressure)
}

/// Dry-air mass fraction of stream 1 that gives a target humidity ratio.
///
/// `f = (w_target - w2) / (w1 - w2)`.
///
/// # Usage
///
/// Humidity ratios in kg/kg (0 or more). The result is in [0, 1]. Exact to rounding.
///
/// # Errors
///
/// [`Error`] when `w_target` is outside the two streams (`OutOfRange`), when `w1 == w2`
/// (`InconsistentInputs`), or for a negative or non-finite humidity ratio.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// let f = process::mix_fraction_for_humidity(0.010, 0.004, 0.008)?;
/// assert!((f - 2.0 / 3.0).abs() < 1e-15);
/// assert!(process::mix_fraction_for_humidity(0.010, 0.004, 0.02).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`mix_fraction_for_temperature`]: the fraction for a target temperature.
///
/// # References
///
/// * Method: `docs/methods/process.md#mix_fraction_for_humidity`.
pub fn mix_fraction_for_humidity(w1: f64, w2: f64, w_target: f64) -> Result<f64, Error> {
    fraction_for_humidity(w1, w2, w_target)
}

/// Heat to change the temperature of air with no change of humidity ratio.
///
/// `m (h(t_out, w) - h(t_in, w))`; positive for heating.
///
/// # Usage
///
/// `m` in kg/s of dry air, temperatures in degC, `w` in kg/kg, `pressure` in Pa (checked, not used
/// by the formula). The result is in W.
///
/// # Errors
///
/// [`Error`] for a negative `w`, a pressure of 0 or below, or a non-finite number.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// let q = process::sensible_heat(1.0, 10.0, 20.0, 0.005, 101_325.0)?;
/// assert!(q > 10_000.0 && q < 11_000.0);
/// assert!(process::sensible_heat(1.0, 10.0, 20.0, -0.1, 101_325.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`coil_loads`]: cooling with dehumidification.
///
/// # References
///
/// * Method: `docs/methods/process.md#sensible_heat`.
pub fn sensible_heat(m: f64, t_in: f64, t_out: f64, w: f64, pressure: f64) -> Result<f64, Error> {
    sensible_with(&SI_TABLE, m, t_in, t_out, w, pressure)
}

/// Loads of a cooling and dehumidifying coil.
///
/// Condensate `mc = m (w_in - w_out)`; total heat removed
/// `Q = m (h_in - h_out) - mc h_liquid(t_condensate)` with `h_liquid(t) = c_w t` (liquid water at
/// 0 degC has enthalpy 0, the reference state of the enthalpy function; `c_w` is
/// [`LIQUID_WATER_HEAT_CAPACITY`], a round value, not from a read source). The split is a
/// convention: the sensible part is `Q_s = m (h(t_in, w_out) - h(t_out, w_out))` (cooling at the
/// outlet humidity ratio), the latent part is `Q - Q_s`, and the sensible heat ratio is `Q_s / Q`.
///
/// # Usage
///
/// `m` in kg/s of dry air, temperatures in degC, humidity ratios in kg/kg. Loads in W.
///
/// # Errors
///
/// [`Error`] for a flow of 0 or below, a humidity ratio below 0, `w_out > w_in`
/// (`InconsistentInputs`), a total load of exactly 0, or a non-finite number.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// let c = process::coil_loads(1.0, 30.0, 0.0140, 12.0, 0.0085, 12.0)?;
/// assert!((c.condensate_flow - 0.0055).abs() < 1e-15);
/// assert!(c.sensible_heat_ratio > 0.0 && c.sensible_heat_ratio < 1.0);
/// assert!(process::coil_loads(1.0, 30.0, 0.008, 12.0, 0.0140, 12.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`coil_loads_u`]: the same with standard uncertainties.
/// - [`sensible_heat`]: cooling with no condensate.
///
/// # References
///
/// * Method: `docs/methods/process.md#coil_loads`.
pub fn coil_loads(
    m: f64,
    t_in: f64,
    w_in: f64,
    t_out: f64,
    w_out: f64,
    t_condensate: f64,
) -> Result<CoilLoads, Error> {
    coil_with(&SI_TABLE, m, (t_in, w_in), (t_out, w_out), t_condensate)
}

/// Add steam to an air stream.
///
/// `w_out = w_in + steam_flow / m`; `h_out = h_in + (steam_flow / m) steam_enthalpy`; `t_out` from
/// `(h_out, w_out)`. The caller gives the specific enthalpy of the steam in the reference state of
/// the crate (liquid water at 0 degC is 0); the crate has no steam table.
///
/// # Usage
///
/// `m` and `steam_flow` in kg/s, `steam_enthalpy` in J/kg, `pressure` in Pa. The state is the
/// formal one when it is above saturation (see `rel_hum`).
///
/// # Errors
///
/// [`Error`] for a flow of 0 or below, a negative steam flow or humidity ratio, or a refused
/// state.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// let s = process::humidify_steam(1.0, 20.0, 0.005, 0.002, 2.676e6, 101_325.0)?;
/// assert!((s.hum_ratio - 0.007).abs() < 1e-15);
/// assert!(process::humidify_steam(0.0, 20.0, 0.005, 0.002, 2.676e6, 101_325.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`humidify_adiabatic`]: spray or pad humidifier.
///
/// # References
///
/// * Method: `docs/methods/process.md#humidify_steam`.
pub fn humidify_steam(
    m: f64,
    t_in: f64,
    w_in: f64,
    steam_flow: f64,
    steam_enthalpy: f64,
    pressure: f64,
) -> Result<ProcessState, Error> {
    steam_with(
        &SI_TABLE,
        (m, t_in, w_in),
        steam_flow,
        steam_enthalpy,
        pressure,
    )
}

/// Adiabatic humidifier (spray, pad, direct evaporative cooler).
///
/// The wet-bulb temperature stays constant. `t_out = t_in - effectiveness (t_in - t_wb)` (this
/// is the definition of the saturation effectiveness); `w_out` comes from `(t_out, t_wb)`.
///
/// # Usage
///
/// Temperatures in degC, `w_in` in kg/kg, `effectiveness` in [0, 1], `pressure` in Pa.
///
/// # Errors
///
/// [`Error`] for an effectiveness outside [0, 1], a negative humidity ratio, a pressure of 0 or
/// below, or a refused state.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// let s = process::humidify_adiabatic(35.0, 0.010, 0.8, 101_325.0)?;
/// assert!(s.t_dry_bulb < 35.0 && s.hum_ratio > 0.010);
/// assert!(process::humidify_adiabatic(35.0, 0.010, 1.5, 101_325.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`humidify_steam`]: steam injection.
///
/// # References
///
/// * Method: `docs/methods/process.md#humidify_adiabatic`.
pub fn humidify_adiabatic(
    t_in: f64,
    w_in: f64,
    effectiveness: f64,
    pressure: f64,
) -> Result<ProcessState, Error> {
    adiabatic_with(&SI_TABLE, t_in, w_in, effectiveness, pressure)
}

/// Coil outlet state from the bypass factor and the apparatus dew point.
///
/// It is [`mix_streams`] of the fraction `bypass_factor` of the inlet air with the fraction
/// `1 - bypass_factor` of saturated air at the apparatus dew point. Textbooks often define the
/// factor with temperatures; the values differ a little from this enthalpy form
/// ([`bypass_factor_of`]).
///
/// # Usage
///
/// Temperatures in degC, `w_in` in kg/kg, `bypass_factor` in [0, 1], `pressure` in Pa. Factor 1
/// returns the inlet, factor 0 the saturated state.
///
/// # Errors
///
/// [`Error`] for a bypass factor outside [0, 1], a negative humidity ratio, a pressure of 0 or
/// below, or a refused state.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// let s = process::coil_bypass(28.0, 0.012, 8.0, 0.2, 101_325.0)?;
/// assert!(s.t_dry_bulb > 8.0 && s.t_dry_bulb < 28.0);
/// assert!(process::coil_bypass(28.0, 0.012, 8.0, -0.2, 101_325.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`bypass_factor_of`]: the factor from enthalpies.
///
/// # References
///
/// * Method: `docs/methods/process.md#coil_bypass`.
pub fn coil_bypass(
    t_in: f64,
    w_in: f64,
    t_apparatus_dew_point: f64,
    bypass_factor: f64,
    pressure: f64,
) -> Result<ProcessState, Error> {
    bypass_with(
        &SI_TABLE,
        t_in,
        w_in,
        t_apparatus_dew_point,
        bypass_factor,
        pressure,
    )
}

/// Bypass factor from enthalpies: `(h_out - h_adp) / (h_in - h_adp)`.
///
/// # Usage
///
/// The three enthalpies are in the same unit (J/kg of dry air). The result is dimensionless.
///
/// # Errors
///
/// [`Error`] when `h_in == h_adp` (`InconsistentInputs`) or a number is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// assert_eq!(process::bypass_factor_of(80_000.0, 40_000.0, 30_000.0)?, 0.2);
/// assert!(process::bypass_factor_of(30_000.0, 40_000.0, 30_000.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`coil_bypass`]: the outlet state from the factor.
///
/// # References
///
/// * Method: `docs/methods/process.md#bypass_factor_of`.
pub fn bypass_factor_of(h_in: f64, h_out: f64, h_adp: f64) -> Result<f64, Error> {
    bypass_factor_core(h_in, h_out, h_adp)
}

/// Dry-air mass flow from a volume flow: `volume_flow / v`, with `v` the specific volume per kg
/// of dry air ([`crate::si::moist_air_volume`]).
///
/// # Usage
///
/// `volume_flow` in m3/s (above 0), `t` in degC, `w` in kg/kg, `pressure` in Pa. The result is in
/// kg/s of dry air.
///
/// # Errors
///
/// [`Error`] for a volume flow of 0 or below, a negative humidity ratio, a pressure of 0 or below.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::process;
///
/// let m = process::dry_air_mass_flow(1.0, 20.0, 0.005, 101_325.0)?;
/// assert!(m > 1.1 && m < 1.2);
/// assert!(process::dry_air_mass_flow(-1.0, 20.0, 0.005, 101_325.0).is_err());
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
///
/// # See also
///
/// - [`mix_streams`]: uses the dry-air flow.
///
/// # References
///
/// * Method: `docs/methods/process.md#dry_air_mass_flow`.
pub fn dry_air_mass_flow(volume_flow: f64, t: f64, w: f64, pressure: f64) -> Result<f64, Error> {
    mass_flow_with(&SI_TABLE, volume_flow, t, w, pressure)
}

// ---- uncertainty (first order, independent inputs) ----------------------------------------

/// Standard deviations of K outputs from N inputs by central differences of the plain function
/// (step 1e-6 of the input, at least 1e-8). The other `_u` functions of the crate use exact
/// derivatives; these functions have 6 inputs, so they use central differences.
type Moments<const K: usize> = ([f64; K], [f64; K]);

fn propagate<const N: usize, const K: usize, F>(
    x: &[Measured<f64>; N],
    f: &F,
) -> Result<Moments<K>, UncertainError>
where
    F: Fn(&[f64; N]) -> Result<[f64; K], Error>,
{
    let mut v = [0.0; N];
    for (dest, m) in v.iter_mut().zip(x) {
        *dest = m.value();
    }
    let centre = f(&v)?;
    let mut var = [0.0; K];
    for (i, m) in x.iter().enumerate() {
        let s = m.std_dev();
        if s <= 0.0 {
            continue;
        }
        let step = (m.value().abs() * 1.0e-6).max(1.0e-8);
        let (mut up, mut down) = (v, v);
        for (u, d) in up.iter_mut().zip(down.iter_mut()).skip(i).take(1) {
            *u += step;
            *d -= step;
        }
        let (a, b) = (f(&up)?, f(&down)?);
        for ((acc, hi), lo) in var.iter_mut().zip(a).zip(b) {
            let d = (hi - lo) / (2.0 * step) * s;
            *acc += d * d;
        }
    }
    let mut sd = [0.0; K];
    for (dest, var) in sd.iter_mut().zip(var) {
        *dest = crate::math::sqrt(var);
    }
    Ok((centre, sd))
}

fn unc(value: f64, std_dev: f64) -> Uncertain<f64> {
    Uncertain {
        value,
        std_dev,
        warning: None,
    }
}

/// [`mix_streams`] with a standard uncertainty for each input.
///
/// The inputs are independent. The standard deviations come from first-order propagation with
/// central differences of the plain function (step 1e-6 of the input).
///
/// # Usage
///
/// Same units as [`mix_streams`]; `pressure` is exact. The values have the bits of the plain
/// function. The relative humidity has a standard deviation too.
/// Flows are in kg/s of dry air, temperatures in degC, humidity ratios in kg/kg and `pressure` in
/// Pa. The result has the same units, with enthalpy in J/kg; each standard deviation has the unit
/// of its value.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of the plain function. A negative standard deviation
/// is refused by [`Measured::new`].
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{process, Measured};
///
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = process::mix_streams_u(
///     m(1.0, 0.01), m(5.0, 0.2), m(0.004, 0.0002),
///     m(1.0, 0.01), m(25.0, 0.2), m(0.010, 0.0002),
///     101_325.0,
/// )?;
/// assert!(r.t_dry_bulb.std_dev > 0.0);
/// # Ok::<(), ricemath_psychro::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`mix_streams`]: the plain function.
///
/// # References
///
/// * Same method as `mix_streams`.
pub fn mix_streams_u(
    m1: Measured<f64>,
    t1: Measured<f64>,
    w1: Measured<f64>,
    m2: Measured<f64>,
    t2: Measured<f64>,
    w2: Measured<f64>,
    pressure: f64,
) -> Result<MixResultU, UncertainError> {
    let f = |v: &[f64; 6]| -> Result<[f64; 5], Error> {
        let r = mix_streams(v[0], v[1], v[2], v[3], v[4], v[5], pressure)?;
        Ok([
            r.dry_air_flow,
            r.t_dry_bulb,
            r.hum_ratio,
            r.enthalpy,
            r.rel_hum,
        ])
    };
    let (c, s) = propagate(&[m1, t1, w1, m2, t2, w2], &f)?;
    let fog = mix_streams(
        m1.value(),
        t1.value(),
        w1.value(),
        m2.value(),
        t2.value(),
        w2.value(),
        pressure,
    )?
    .fog;
    Ok(MixResultU {
        dry_air_flow: unc(c[0], s[0]),
        t_dry_bulb: unc(c[1], s[1]),
        hum_ratio: unc(c[2], s[2]),
        enthalpy: unc(c[3], s[3]),
        rel_hum: unc(c[4], s[4]),
        fog,
    })
}

/// [`coil_loads`] with a standard uncertainty for each input.
///
/// The inputs are independent. The standard deviations come from first-order propagation with
/// central differences of the plain function (step 1e-6 of the input).
///
/// # Usage
///
/// Same units as [`coil_loads`]. The values have the bits of the plain function.
/// The flow is in kg/s of dry air, temperatures in degC, humidity ratios in kg/kg. Loads are in W
/// and the condensate flow is in kg/s; each standard deviation has the unit of its value.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{process, Measured};
///
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let c = process::coil_loads_u(
///     m(1.0, 0.01), m(30.0, 0.2), m(0.014, 0.0002),
///     m(12.0, 0.2), m(0.0085, 0.0002), m(12.0, 0.5),
/// )?;
/// assert!(c.total.std_dev > 0.0);
/// # Ok::<(), ricemath_psychro::UncertainError>(())
/// ```
///
/// # See also
///
/// - [`coil_loads`]: the plain function.
///
/// # References
///
/// * Same method as `coil_loads`.
pub fn coil_loads_u(
    m: Measured<f64>,
    t_in: Measured<f64>,
    w_in: Measured<f64>,
    t_out: Measured<f64>,
    w_out: Measured<f64>,
    t_condensate: Measured<f64>,
) -> Result<CoilLoadsU, UncertainError> {
    let f = |v: &[f64; 6]| -> Result<[f64; 5], Error> {
        let c = coil_loads(v[0], v[1], v[2], v[3], v[4], v[5])?;
        Ok([
            c.condensate_flow,
            c.total,
            c.sensible,
            c.latent,
            c.sensible_heat_ratio,
        ])
    };
    let (c, s) = propagate(&[m, t_in, w_in, t_out, w_out, t_condensate], &f)?;
    Ok(CoilLoadsU {
        condensate_flow: unc(c[0], s[0]),
        total: unc(c[1], s[1]),
        sensible: unc(c[2], s[2]),
        latent: unc(c[3], s[3]),
        sensible_heat_ratio: unc(c[4], s[4]),
    })
}

/// The process functions in IP units: degF, psi, lb/s (or lb) of dry air, Btu/lb of dry air,
/// ft3/s for a volume flow. The properties come from [`crate::ip`]. Liquid water has enthalpy 0 at
/// 32 degF (the reference of [`crate::ip::moist_air_enthalpy`]) and a heat capacity of 1 Btu/(lb
/// degF), a round value, not from a read source. The `_u` forms exist in SI only.
pub mod ip {
    use super::{
        CoilLoads, Error, IP_TABLE, MixResult, ProcessState, adiabatic_with, bypass_factor_core,
        bypass_with, coil_with, fraction_for_humidity, fraction_for_temperature, mass_flow_with,
        mix_streams_with, sensible_with, steam_with,
    };

    /// IP form of [`super::mix_streams`] (degF, psi, lb/s of dry air).
    ///
    /// # Usage
    ///
    /// Same balances as the SI function, with IP properties.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// let r = ip::mix_streams(1.0, 41.0, 0.004, 1.0, 77.0, 0.010, 14.696)?;
    /// assert!((r.hum_ratio - 0.007).abs() < 1e-15);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::mix_streams`]: the SI form.
    pub fn mix_streams(
        m1: f64,
        t1: f64,
        w1: f64,
        m2: f64,
        t2: f64,
        w2: f64,
        pressure: f64,
    ) -> Result<MixResult, Error> {
        mix_streams_with(&IP_TABLE, (m1, t1, w1), (m2, t2, w2), pressure)
    }

    /// IP form of [`super::mix_fraction_for_temperature`] (degF, psi).
    ///
    /// # Usage
    ///
    /// Same as the SI function, with degF and psi.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// let f = ip::mix_fraction_for_temperature(86.0, 0.012, 50.0, 0.004, 68.0, 14.696)?;
    /// assert!(f > 0.4 && f < 0.6);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::mix_fraction_for_temperature`]: the SI form.
    pub fn mix_fraction_for_temperature(
        t1: f64,
        w1: f64,
        t2: f64,
        w2: f64,
        t_target: f64,
        pressure: f64,
    ) -> Result<f64, Error> {
        fraction_for_temperature(&IP_TABLE, (t1, w1), (t2, w2), t_target, pressure)
    }

    /// IP form of [`super::mix_fraction_for_humidity`] (no unit enters: same as the SI form).
    ///
    /// # Usage
    ///
    /// Humidity ratios in lb/lb.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// assert!((ip::mix_fraction_for_humidity(0.010, 0.004, 0.008)? - 2.0 / 3.0).abs() < 1e-15);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::mix_fraction_for_humidity`]: the SI form.
    pub fn mix_fraction_for_humidity(w1: f64, w2: f64, w_target: f64) -> Result<f64, Error> {
        fraction_for_humidity(w1, w2, w_target)
    }

    /// IP form of [`super::sensible_heat`] (Btu/s).
    ///
    /// # Usage
    ///
    /// `m` in lb/s of dry air, temperatures in degF, `pressure` in psi.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// assert!(ip::sensible_heat(1.0, 50.0, 68.0, 0.005, 14.696)? > 0.0);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::sensible_heat`]: the SI form.
    pub fn sensible_heat(
        m: f64,
        t_in: f64,
        t_out: f64,
        w: f64,
        pressure: f64,
    ) -> Result<f64, Error> {
        sensible_with(&IP_TABLE, m, t_in, t_out, w, pressure)
    }

    /// IP form of [`super::coil_loads`] (Btu/s, degF).
    ///
    /// # Usage
    ///
    /// `m` in lb/s of dry air. Condensate enthalpy is `1.0 (t - 32)` Btu/lb.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// let c = ip::coil_loads(1.0, 86.0, 0.0140, 54.0, 0.0085, 54.0)?;
    /// assert!(c.total > 0.0);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::coil_loads`]: the SI form.
    pub fn coil_loads(
        m: f64,
        t_in: f64,
        w_in: f64,
        t_out: f64,
        w_out: f64,
        t_condensate: f64,
    ) -> Result<CoilLoads, Error> {
        coil_with(&IP_TABLE, m, (t_in, w_in), (t_out, w_out), t_condensate)
    }

    /// IP form of [`super::humidify_steam`]; `steam_enthalpy` in Btu/lb, liquid water at 32 degF
    /// is 0.
    ///
    /// # Usage
    ///
    /// `m` and `steam_flow` in lb/s, `pressure` in psi.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// let s = ip::humidify_steam(1.0, 68.0, 0.005, 0.002, 1150.0, 14.696)?;
    /// assert!((s.hum_ratio - 0.007).abs() < 1e-15);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::humidify_steam`]: the SI form.
    pub fn humidify_steam(
        m: f64,
        t_in: f64,
        w_in: f64,
        steam_flow: f64,
        steam_enthalpy: f64,
        pressure: f64,
    ) -> Result<ProcessState, Error> {
        steam_with(
            &IP_TABLE,
            (m, t_in, w_in),
            steam_flow,
            steam_enthalpy,
            pressure,
        )
    }

    /// IP form of [`super::humidify_adiabatic`].
    ///
    /// # Usage
    ///
    /// Temperatures in degF, `pressure` in psi.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// let s = ip::humidify_adiabatic(95.0, 0.010, 0.8, 14.696)?;
    /// assert!(s.t_dry_bulb < 95.0);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::humidify_adiabatic`]: the SI form.
    pub fn humidify_adiabatic(
        t_in: f64,
        w_in: f64,
        effectiveness: f64,
        pressure: f64,
    ) -> Result<ProcessState, Error> {
        adiabatic_with(&IP_TABLE, t_in, w_in, effectiveness, pressure)
    }

    /// IP form of [`super::coil_bypass`].
    ///
    /// # Usage
    ///
    /// Temperatures in degF, `pressure` in psi.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// let s = ip::coil_bypass(82.0, 0.012, 46.0, 0.2, 14.696)?;
    /// assert!(s.t_dry_bulb < 82.0);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::coil_bypass`]: the SI form.
    pub fn coil_bypass(
        t_in: f64,
        w_in: f64,
        t_apparatus_dew_point: f64,
        bypass_factor: f64,
        pressure: f64,
    ) -> Result<ProcessState, Error> {
        bypass_with(
            &IP_TABLE,
            t_in,
            w_in,
            t_apparatus_dew_point,
            bypass_factor,
            pressure,
        )
    }

    /// IP form of [`super::bypass_factor_of`] (enthalpies in Btu/lb).
    ///
    /// # Usage
    ///
    /// The three enthalpies are in the same unit.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// assert_eq!(ip::bypass_factor_of(37.5, 17.5, 12.5)?, 0.2);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::bypass_factor_of`]: the SI form.
    pub fn bypass_factor_of(h_in: f64, h_out: f64, h_adp: f64) -> Result<f64, Error> {
        bypass_factor_core(h_in, h_out, h_adp)
    }

    /// IP form of [`super::dry_air_mass_flow`] (ft3/s to lb/s of dry air).
    ///
    /// # Usage
    ///
    /// `t` in degF, `pressure` in psi.
    ///
    /// # Errors
    ///
    /// [`Error`] as the SI function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::process::ip;
    ///
    /// assert!(ip::dry_air_mass_flow(100.0, 68.0, 0.005, 14.696)? > 0.0);
    /// # Ok::<(), ricemath_psychro::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`super::dry_air_mass_flow`]: the SI form.
    pub fn dry_air_mass_flow(
        volume_flow: f64,
        t: f64,
        w: f64,
        pressure: f64,
    ) -> Result<f64, Error> {
        mass_flow_with(&IP_TABLE, volume_flow, t, w, pressure)
    }
}

#[rustfmt::skip]
#[path = "generated/process.rs"]
mod forms;
pub use forms::*;
