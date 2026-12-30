// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Forms with uncertainty that are written from the plain functions by a tool.
use crate::numeric_slope::std_devs;
use crate::uncertain::UncertainError;
use num_core::measured::{Measured, Uncertain};

/// [`heat_index_f_or_air`](crate::comfort::heat_index_f_or_air) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are checked
/// from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two
/// sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_psychro::uncertain_rest::heat_index_f_or_air_u(m(95.0, 0.3), m(0.6, 0.003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`heat_index_f_or_air`](crate::comfort::heat_index_f_or_air): the plain function.
pub fn heat_index_f_or_air_u(
    t_f: Measured<f64>,
    rel_hum: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::comfort::heat_index_f_or_air(t_f.value(), rel_hum.value())?;
    let (spread, warning) = std_devs(
        |[t_f, rel_hum]: &[f64; 2]| {
            crate::comfort::heat_index_f_or_air(*t_f, *rel_hum)
                .ok()
                .map(|r| [r])
        },
        &["t_f", "rel_hum"],
        &[t_f.value(), rel_hum.value()],
        &[t_f.std_dev(), rel_hum.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`heat_index_c_or_air`](crate::comfort::heat_index_c_or_air) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are checked
/// from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two
/// sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_psychro::uncertain_rest::heat_index_c_or_air_u(m(32.0, 0.2), m(0.6, 0.003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`heat_index_c_or_air`](crate::comfort::heat_index_c_or_air): the plain function.
pub fn heat_index_c_or_air_u(
    t_c: Measured<f64>,
    rel_hum: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::comfort::heat_index_c_or_air(t_c.value(), rel_hum.value())?;
    let (spread, warning) = std_devs(
        |[t_c, rel_hum]: &[f64; 2]| {
            crate::comfort::heat_index_c_or_air(*t_c, *rel_hum)
                .ok()
                .map(|r| [r])
        },
        &["t_c", "rel_hum"],
        &[t_c.value(), rel_hum.value()],
        &[t_c.std_dev(), rel_hum.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`wind_chill_f_or_air`](crate::comfort::wind_chill_f_or_air) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are checked
/// from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two
/// sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_psychro::uncertain_rest::wind_chill_f_or_air_u(m(20.0, 0.2), m(15.0, 0.3)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`wind_chill_f_or_air`](crate::comfort::wind_chill_f_or_air): the plain function.
pub fn wind_chill_f_or_air_u(
    t_f: Measured<f64>,
    v_mph: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::comfort::wind_chill_f_or_air(t_f.value(), v_mph.value())?;
    let (spread, warning) = std_devs(
        |[t_f, v_mph]: &[f64; 2]| {
            crate::comfort::wind_chill_f_or_air(*t_f, *v_mph)
                .ok()
                .map(|r| [r])
        },
        &["t_f", "v_mph"],
        &[t_f.value(), v_mph.value()],
        &[t_f.std_dev(), v_mph.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`wind_chill_c_or_air`](crate::comfort::wind_chill_c_or_air) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are checked
/// from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two
/// sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_psychro::uncertain_rest::wind_chill_c_or_air_u(m(-5.0, 0.2), m(30.0, 0.5)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`wind_chill_c_or_air`](crate::comfort::wind_chill_c_or_air): the plain function.
pub fn wind_chill_c_or_air_u(
    t_c: Measured<f64>,
    v_kmh: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::comfort::wind_chill_c_or_air(t_c.value(), v_kmh.value())?;
    let (spread, warning) = std_devs(
        |[t_c, v_kmh]: &[f64; 2]| {
            crate::comfort::wind_chill_c_or_air(*t_c, *v_kmh)
                .ok()
                .map(|r| [r])
        },
        &["t_c", "v_kmh"],
        &[t_c.value(), v_kmh.value()],
        &[t_c.std_dev(), v_kmh.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`mix_fraction_for_temperature`](crate::process::mix_fraction_for_temperature) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are checked
/// from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two
/// sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_psychro::uncertain_rest::mix_fraction_for_temperature_u(m(30.0, 0.1), m(0.012, 0.00005), m(10.0, 0.1), m(0.004, 0.00005), m(20.0, 0.1), m(101_325.0, 0.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`mix_fraction_for_temperature`](crate::process::mix_fraction_for_temperature): the plain function.
pub fn mix_fraction_for_temperature_u(
    t1: Measured<f64>,
    w1: Measured<f64>,
    t2: Measured<f64>,
    w2: Measured<f64>,
    t_target: Measured<f64>,
    pressure: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::process::mix_fraction_for_temperature(
        t1.value(),
        w1.value(),
        t2.value(),
        w2.value(),
        t_target.value(),
        pressure.value(),
    )?;
    let (spread, warning) = std_devs(
        |[t1, w1, t2, w2, t_target, pressure]: &[f64; 6]| {
            crate::process::mix_fraction_for_temperature(*t1, *w1, *t2, *w2, *t_target, *pressure)
                .ok()
                .map(|r| [r])
        },
        &["t1", "w1", "t2", "w2", "t_target", "pressure"],
        &[
            t1.value(),
            w1.value(),
            t2.value(),
            w2.value(),
            t_target.value(),
            pressure.value(),
        ],
        &[
            t1.std_dev(),
            w1.std_dev(),
            t2.std_dev(),
            w2.std_dev(),
            t_target.std_dev(),
            pressure.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`mix_fraction_for_humidity`](crate::process::mix_fraction_for_humidity) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are checked
/// from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two
/// sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_psychro::uncertain_rest::mix_fraction_for_humidity_u(m(0.010, 0.00003), m(0.004, 0.00002), m(0.008, 0.00003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`mix_fraction_for_humidity`](crate::process::mix_fraction_for_humidity): the plain function.
pub fn mix_fraction_for_humidity_u(
    w1: Measured<f64>,
    w2: Measured<f64>,
    w_target: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::process::mix_fraction_for_humidity(w1.value(), w2.value(), w_target.value())?;
    let (spread, warning) = std_devs(
        |[w1, w2, w_target]: &[f64; 3]| {
            crate::process::mix_fraction_for_humidity(*w1, *w2, *w_target)
                .ok()
                .map(|r| [r])
        },
        &["w1", "w2", "w_target"],
        &[w1.value(), w2.value(), w_target.value()],
        &[w1.std_dev(), w2.std_dev(), w_target.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`sensible_heat`](crate::process::sensible_heat) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are checked
/// from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two
/// sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_psychro::uncertain_rest::sensible_heat_u(m(1.0, 0.005), m(10.0, 0.1), m(20.0, 0.1), m(0.005, 0.00002), m(101_325.0, 0.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`sensible_heat`](crate::process::sensible_heat): the plain function.
pub fn sensible_heat_u(
    m: Measured<f64>,
    t_in: Measured<f64>,
    t_out: Measured<f64>,
    w: Measured<f64>,
    pressure: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::process::sensible_heat(
        m.value(),
        t_in.value(),
        t_out.value(),
        w.value(),
        pressure.value(),
    )?;
    let (spread, warning) = std_devs(
        |[m, t_in, t_out, w, pressure]: &[f64; 5]| {
            crate::process::sensible_heat(*m, *t_in, *t_out, *w, *pressure)
                .ok()
                .map(|r| [r])
        },
        &["m", "t_in", "t_out", "w", "pressure"],
        &[
            m.value(),
            t_in.value(),
            t_out.value(),
            w.value(),
            pressure.value(),
        ],
        &[
            m.std_dev(),
            t_in.std_dev(),
            t_out.std_dev(),
            w.std_dev(),
            pressure.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`bypass_factor_of`](crate::process::bypass_factor_of) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are checked
/// from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two
/// sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_psychro::uncertain_rest::bypass_factor_of_u(m(80_000.0, 200.0), m(40_000.0, 200.0), m(30_000.0, 200.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`bypass_factor_of`](crate::process::bypass_factor_of): the plain function.
pub fn bypass_factor_of_u(
    h_in: Measured<f64>,
    h_out: Measured<f64>,
    h_adp: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::process::bypass_factor_of(h_in.value(), h_out.value(), h_adp.value())?;
    let (spread, warning) = std_devs(
        |[h_in, h_out, h_adp]: &[f64; 3]| {
            crate::process::bypass_factor_of(*h_in, *h_out, *h_adp)
                .ok()
                .map(|r| [r])
        },
        &["h_in", "h_out", "h_adp"],
        &[h_in.value(), h_out.value(), h_adp.value()],
        &[h_in.std_dev(), h_out.std_dev(), h_adp.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`dry_air_mass_flow`](crate::process::dry_air_mass_flow) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are checked
/// from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two
/// sides.
///
/// # Usage
///
/// Use it when the inputs are measurements with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_psychro::uncertain_rest::dry_air_mass_flow_u(m(1.0, 0.005), m(20.0, 0.1), m(0.005, 0.00002), m(101_325.0, 0.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// - [`dry_air_mass_flow`](crate::process::dry_air_mass_flow): the plain function.
pub fn dry_air_mass_flow_u(
    volume_flow: Measured<f64>,
    t: Measured<f64>,
    w: Measured<f64>,
    pressure: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::process::dry_air_mass_flow(
        volume_flow.value(),
        t.value(),
        w.value(),
        pressure.value(),
    )?;
    let (spread, warning) = std_devs(
        |[volume_flow, t, w, pressure]: &[f64; 4]| {
            crate::process::dry_air_mass_flow(*volume_flow, *t, *w, *pressure)
                .ok()
                .map(|r| [r])
        },
        &["volume_flow", "t", "w", "pressure"],
        &[volume_flow.value(), t.value(), w.value(), pressure.value()],
        &[
            volume_flow.std_dev(),
            t.std_dev(),
            w.std_dev(),
            pressure.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}
