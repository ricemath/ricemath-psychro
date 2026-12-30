//! Forms with uncertainty for the process steps that return a [`ProcessState`].
//!
//! First-order rule for independent inputs; the slopes are central differences that are checked from
//! both sides (see `numeric_slope`). The value of each field is the plain result, bit for bit.

use crate::numeric_slope::std_devs;
use crate::process::{self, ProcessState};
use crate::uncertain::{Measured, Uncertain, UncertainError};

/// A state after a process step, each field with its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProcessStateU {
    /// Dry-bulb temperature (degC).
    pub t_dry_bulb: Uncertain<f64>,
    /// Humidity ratio, kg of water per kg of dry air.
    pub hum_ratio: Uncertain<f64>,
    /// Enthalpy per mass of dry air (J/kg).
    pub enthalpy: Uncertain<f64>,
    /// Relative humidity.
    pub rel_hum: Uncertain<f64>,
}

fn fields(s: ProcessState) -> [f64; 4] {
    [s.t_dry_bulb, s.hum_ratio, s.enthalpy, s.rel_hum]
}

fn build<const N: usize>(
    plain: ProcessState,
    f: impl Fn(&[f64; N]) -> Option<[f64; 4]>,
    names: &[&'static str; N],
    x: &[f64; N],
    u: &[f64; N],
) -> Result<ProcessStateU, UncertainError> {
    let (sd, warning) = std_devs(f, names, x, u)?;
    let [t, w, h, r] = fields(plain);
    let [st, sw, sh, sr] = sd;
    let one = |value, std_dev| Uncertain {
        value,
        std_dev,
        warning,
    };
    Ok(ProcessStateU {
        t_dry_bulb: one(t, st),
        hum_ratio: one(w, sw),
        enthalpy: one(h, sh),
        rel_hum: one(r, sr),
    })
}

/// [`humidify_steam`](crate::process::humidify_steam) for measured inputs.
///
/// The pressure is exact. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or differs on the two sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{process, Measured};
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = process::humidify_steam_u(
///     m(1.0, 0.01), m(20.0, 0.1), m(0.005, 0.00005),
///     m(0.002, 0.00002), m(2.676e6, 5000.0), 101_325.0,
/// ).unwrap();
/// assert!(r.hum_ratio.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`humidify_steam`](crate::process::humidify_steam): the plain function.
///
/// # References
///
/// * Same method as `humidify_steam`.
pub fn humidify_steam_u(
    m: Measured<f64>,
    t_in: Measured<f64>,
    w_in: Measured<f64>,
    steam_flow: Measured<f64>,
    steam_enthalpy: Measured<f64>,
    pressure: f64,
) -> Result<ProcessStateU, UncertainError> {
    let plain = process::humidify_steam(
        m.value(),
        t_in.value(),
        w_in.value(),
        steam_flow.value(),
        steam_enthalpy.value(),
        pressure,
    )?;
    build(
        plain,
        |[a, b, c, d, e]: &[f64; 5]| {
            process::humidify_steam(*a, *b, *c, *d, *e, pressure)
                .ok()
                .map(fields)
        },
        &["m", "t_in", "w_in", "steam_flow", "steam_enthalpy"],
        &[
            m.value(),
            t_in.value(),
            w_in.value(),
            steam_flow.value(),
            steam_enthalpy.value(),
        ],
        &[
            m.std_dev(),
            t_in.std_dev(),
            w_in.std_dev(),
            steam_flow.std_dev(),
            steam_enthalpy.std_dev(),
        ],
    )
}

/// [`humidify_adiabatic`](crate::process::humidify_adiabatic) for measured inputs.
///
/// The pressure is exact. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or differs on the two sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{process, Measured};
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = process::humidify_adiabatic_u(
///     m(35.0, 0.1), m(0.010, 0.0001), m(0.8, 0.005), 101_325.0,
/// ).unwrap();
/// assert!(r.t_dry_bulb.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`humidify_adiabatic`](crate::process::humidify_adiabatic): the plain function.
///
/// # References
///
/// * Same method as `humidify_adiabatic`.
pub fn humidify_adiabatic_u(
    t_in: Measured<f64>,
    w_in: Measured<f64>,
    effectiveness: Measured<f64>,
    pressure: f64,
) -> Result<ProcessStateU, UncertainError> {
    let plain =
        process::humidify_adiabatic(t_in.value(), w_in.value(), effectiveness.value(), pressure)?;
    build(
        plain,
        |[a, b, c]: &[f64; 3]| {
            process::humidify_adiabatic(*a, *b, *c, pressure)
                .ok()
                .map(fields)
        },
        &["t_in", "w_in", "effectiveness"],
        &[t_in.value(), w_in.value(), effectiveness.value()],
        &[t_in.std_dev(), w_in.std_dev(), effectiveness.std_dev()],
    )
}

/// [`coil_bypass`](crate::process::coil_bypass) for measured inputs.
///
/// The pressure is exact. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or differs on the two sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{process, Measured};
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = process::coil_bypass_u(
///     m(28.0, 0.1), m(0.012, 0.0001), m(8.0, 0.1), m(0.2, 0.005), 101_325.0,
/// ).unwrap();
/// assert!(r.enthalpy.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`coil_bypass`](crate::process::coil_bypass): the plain function.
///
/// # References
///
/// * Same method as `coil_bypass`.
pub fn coil_bypass_u(
    t_in: Measured<f64>,
    w_in: Measured<f64>,
    t_apparatus_dew_point: Measured<f64>,
    bypass_factor: Measured<f64>,
    pressure: f64,
) -> Result<ProcessStateU, UncertainError> {
    let plain = process::coil_bypass(
        t_in.value(),
        w_in.value(),
        t_apparatus_dew_point.value(),
        bypass_factor.value(),
        pressure,
    )?;
    build(
        plain,
        |[a, b, c, d]: &[f64; 4]| {
            process::coil_bypass(*a, *b, *c, *d, pressure)
                .ok()
                .map(fields)
        },
        &["t_in", "w_in", "t_apparatus_dew_point", "bypass_factor"],
        &[
            t_in.value(),
            w_in.value(),
            t_apparatus_dew_point.value(),
            bypass_factor.value(),
        ],
        &[
            t_in.std_dev(),
            w_in.std_dev(),
            t_apparatus_dew_point.std_dev(),
            bypass_factor.std_dev(),
        ],
    )
}
