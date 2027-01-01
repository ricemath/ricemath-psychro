//! The calculation core, shared by the `si` and `ip` modules.
//!
//! A [`System`] holds the constants of one unit system. The public modules
//! `si` and `ip` are thin layers that call the methods of [`SI`] and [`IP`].
//! There is no global state: both values are immutable constants.
//!
//! Every method checks its inputs in the same order and with the same names as
//! the specifications: first that each input is finite (in parameter order),
//! then the ranges, then the relations between the inputs.

use crate::error::{Error, ErrorKind};
use crate::math;

/// Floor of the humidity ratio (design point P4 of the plan).
pub(crate) const MIN_HUM_RATIO: f64 = 1.0e-7;
/// Ratio of the molar masses of water and dry air.
pub(crate) const MOLAR_MASS_RATIO: f64 = 0.621_945;
/// Factor of the volume equation: `1 + 1.607858 W`.
pub(crate) const VOLUME_FACTOR: f64 = 1.607_858;
/// Bisection stops when the bracket is this narrow (in degC or degF).
const BRACKET_WIDTH: f64 = 1.0e-14;
/// Cap on the iterations of the solvers. Bisection needs about 60.
const MAX_ITERATIONS: u32 = 200;

pub(crate) type Value = Result<f64, Error>;

/// Coefficients of the equation for the logarithm of the saturation pressure.
#[derive(Clone, Copy)]
pub(crate) struct LnPws {
    pub(crate) inverse: f64,
    pub(crate) constant: f64,
    pub(crate) linear: f64,
    pub(crate) square: f64,
    pub(crate) cube: f64,
    pub(crate) fourth: f64,
    pub(crate) log: f64,
}

impl LnPws {
    /// `ln p_ws` at the absolute temperature `t` (kelvin or degrees Rankine).
    fn ln_pws(&self, t: f64) -> f64 {
        let poly = t * (self.linear + t * (self.square + t * (self.cube + t * self.fourth)));
        self.inverse / t + self.constant + poly + self.log * math::ln(t)
    }
}

/// Constants of the wet-bulb equation: `W = ((a - b t*) Ws* - c (t - t*)) / (a + d t - e t*)`.
#[derive(Clone, Copy)]
pub(crate) struct WetBulbSet {
    pub(crate) a: f64,
    pub(crate) b: f64,
    pub(crate) c: f64,
    pub(crate) d: f64,
    pub(crate) e: f64,
}

/// The constants of one unit system.
pub(crate) struct System {
    /// Offset from the temperature scale to the absolute scale.
    pub(crate) zero_offset: f64,
    /// Gas constant of dry air.
    pub(crate) r_da: f64,
    pws_min: f64,
    pws_max: f64,
    pub(crate) t_min: f64,
    pub(crate) t_max: f64,
    pub(crate) t_triple: f64,
    pub(crate) t_freeze: f64,
    pub(crate) ice: LnPws,
    pub(crate) water: LnPws,
    pub(crate) wet_bulb_above: WetBulbSet,
    pub(crate) wet_bulb_below: WetBulbSet,
    /// Divisor of the pressure in the volume equations (144 for psi to lbf/ft2).
    pub(crate) pressure_factor: f64,
    /// Scale of the enthalpy (1000 for J/kg, 1 for Btu/lb).
    pub(crate) enthalpy_scale: f64,
    /// Specific heat of dry air in the enthalpy equation.
    pub(crate) cp_air: f64,
    /// Latent term of the enthalpy equation (2501 kJ/kg, 1061 Btu/lb).
    pub(crate) latent_heat: f64,
    /// Specific heat of the vapour in the enthalpy equation.
    pub(crate) cp_vapour: f64,
    pub(crate) std_pressure_0: f64,
    pub(crate) std_pressure_k: f64,
    pub(crate) std_temperature_0: f64,
    pub(crate) std_temperature_k: f64,
    pub(crate) lapse_half: f64,
    pub(crate) scale_height_r: f64,
    pub(crate) scale_height_g: f64,
}

/// Constants of the SI system (degC, Pa, kg, m, J).
pub(crate) const SI: System = System {
    zero_offset: 273.15,
    r_da: 287.042,
    // BEGIN GENERATED SI ENDPOINTS
    // tools/sverif/vap_pres_ends.py; Model.pws, 50 digits.
    pws_min: 0.001_405_102_123_874_165,
    pws_max: 1_555_073.745_636_210_8,
    // END GENERATED SI ENDPOINTS
    t_min: -100.0,
    t_max: 200.0,
    t_triple: 0.01,
    t_freeze: 0.0,
    ice: LnPws {
        inverse: -5.674_535_9E+03,
        constant: 6.392_524_7,
        linear: -9.677_843E-03,
        square: 6.221_570_1E-07,
        cube: 2.074_782_5E-09,
        fourth: -9.484_024E-13,
        log: 4.163_501_9,
    },
    water: LnPws {
        inverse: -5.800_220_6E+03,
        constant: 1.391_499_3,
        linear: -4.864_023_9E-02,
        square: 4.176_476_8E-05,
        cube: -1.445_209_3E-08,
        fourth: 0.0,
        log: 6.545_967_3,
    },
    wet_bulb_above: WetBulbSet {
        a: 2501.0,
        b: 2.326,
        c: 1.006,
        d: 1.86,
        e: 4.186,
    },
    wet_bulb_below: WetBulbSet {
        a: 2830.0,
        b: 0.24,
        c: 1.006,
        d: 1.86,
        e: 2.1,
    },
    pressure_factor: 1.0,
    enthalpy_scale: 1000.0,
    cp_air: 1.006,
    latent_heat: 2501.0,
    cp_vapour: 1.86,
    std_pressure_0: 101_325.0,
    std_pressure_k: 2.255_77e-05,
    std_temperature_0: 15.0,
    std_temperature_k: 0.0065,
    lapse_half: 0.0065,
    scale_height_r: 287.055,
    scale_height_g: 9.807,
};

/// Constants of the IP system (degF, psi, lb, ft, Btu).
pub(crate) const IP: System = System {
    zero_offset: 459.67,
    r_da: 53.350,
    // BEGIN GENERATED IP ENDPOINTS
    // tools/sverif/vap_pres_ends.py; Model.pws, 50 digits.
    pws_min: 2.037_925_847_377_873_3e-07,
    pws_max: 225.544_219_264_738_47,
    // END GENERATED IP ENDPOINTS
    t_min: -148.0,
    t_max: 392.0,
    t_triple: 32.018,
    t_freeze: 32.0,
    ice: LnPws {
        inverse: -1.021_416_5E+04,
        constant: -4.893_242_8,
        linear: -5.376_579_4E-03,
        square: 1.920_237_7E-07,
        cube: 3.557_583_2E-10,
        fourth: -9.034_468_8E-14,
        log: 4.163_501_9,
    },
    water: LnPws {
        inverse: -1.044_039_7E+04,
        constant: -1.129_465_0E+01,
        linear: -2.702_235_5E-02,
        square: 1.289_036_0E-05,
        cube: -2.478_068_1E-09,
        fourth: 0.0,
        log: 6.545_967_3,
    },
    wet_bulb_above: WetBulbSet {
        a: 1093.0,
        b: 0.556,
        c: 0.240,
        d: 0.444,
        e: 1.0,
    },
    wet_bulb_below: WetBulbSet {
        a: 1220.0,
        b: 0.04,
        c: 0.240,
        d: 0.444,
        e: 0.48,
    },
    pressure_factor: 144.0,
    enthalpy_scale: 1.0,
    cp_air: 0.240,
    latent_heat: 1061.0,
    cp_vapour: 0.444,
    std_pressure_0: 14.696,
    std_pressure_k: 6.8754e-06,
    std_temperature_0: 59.0,
    std_temperature_k: 0.003_566_20,
    lapse_half: 0.0036,
    scale_height_r: 53.351,
    scale_height_g: 1.0,
};

/// The state of moist air that the three `calc_from_*` functions return.
///
/// Every field has the name and the unit of the output of the function with
/// the same name. The field that was an input of the `calc_from_*` function
/// holds that input unchanged. Ranges and guards are those of the constructing
/// [`crate::si::calc_from_rel_hum`] or its SI/IP siblings, whose Sources sections
/// give the specification locators. Humidity ratio uses dry-air mass; relative
/// humidity and degree of saturation are dimensionless fractions.
///
/// # Examples
///
/// ```
/// let state = ricemath_psychro::si::calc_from_rel_hum(25.0, 0.5, 101_325.0)?;
/// assert_eq!(state.rel_hum, 0.5);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct MoistAir {
    /// Humidity ratio (kg/kg in SI, lb/lb in IP).
    pub hum_ratio: f64,
    /// Wet-bulb temperature (degC in SI, degF in IP).
    pub t_wet_bulb: f64,
    /// Dew-point temperature (degC in SI, degF in IP).
    pub t_dew_point: f64,
    /// Relative humidity (a fraction from 0 to 1).
    pub rel_hum: f64,
    /// Partial pressure of water vapour (Pa in SI, psi in IP).
    pub vap_pres: f64,
    /// Enthalpy of the moist air per mass of dry air (J/kg in SI, Btu/lb in IP).
    pub moist_air_enthalpy: f64,
    /// Specific volume of the moist air per mass of dry air (m3/kg in SI, ft3/lb in IP).
    pub moist_air_volume: f64,
    /// Degree of saturation (the humidity ratio over the saturated humidity ratio).
    pub degree_of_saturation: f64,
}

// ---- input checks ------------------------------------------------------------------------------

const fn err(kind: ErrorKind, input: &'static str) -> Error {
    Error::new(kind, input)
}

/// Names `to` instead of `from` in an error of an inner step.
///
/// A composite function must name one of its own inputs. The inner steps pass the humidity ratio
/// from one to the next, and an error about it is an error about the input that carried the
/// moisture (`rel_hum`, `t_dew_point` or `t_wet_bulb`).
fn name_input<T>(
    result: Result<T, Error>,
    from: &'static str,
    to: &'static str,
) -> Result<T, Error> {
    result.map_err(|e| {
        if e.input() == from {
            err(e.kind(), to)
        } else {
            e
        }
    })
}

/// Error `non_finite` for the first input that is NaN or infinite.
pub(crate) fn check_finite(inputs: &[(&'static str, f64)]) -> Result<(), Error> {
    for &(name, value) in inputs {
        if !value.is_finite() {
            return Err(err(ErrorKind::NonFinite, name));
        }
    }
    Ok(())
}

pub(crate) fn check_pressure(pressure: f64) -> Result<(), Error> {
    if pressure <= 0.0 {
        return Err(err(ErrorKind::OutOfRange, "pressure"));
    }
    Ok(())
}

pub(crate) fn check_not_negative(name: &'static str, value: f64) -> Result<(), Error> {
    if value < 0.0 {
        return Err(err(ErrorKind::OutOfRange, name));
    }
    Ok(())
}

fn check_rel_hum(rel_hum: f64) -> Result<(), Error> {
    if !(0.0..=1.0).contains(&rel_hum) {
        return Err(err(ErrorKind::OutOfRange, "rel_hum"));
    }
    Ok(())
}

/// A result that overflowed is reported against the named input.
pub(crate) fn finite_result(value: f64, input: &'static str) -> Value {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(err(ErrorKind::OutOfRange, input))
    }
}

fn floor_hum_ratio(hum_ratio: f64) -> f64 {
    hum_ratio.max(MIN_HUM_RATIO)
}

/// `t + delta` for the exact temperature conversions.
pub(crate) fn shift(name: &'static str, value: f64, delta: f64) -> Value {
    check_finite(&[(name, value)])?;
    let sum = value + delta;
    // `delta` is a decimal with two places (273.15 or 459.67), which a binary float holds only
    // approximately. Where the sum cancels to a tiny number near the zero of the scale, the part
    // of the decimal that the float lost is added back: the result then follows the decimal
    // offset (finding F6, D2.3). Elsewhere the plain sum is kept, so usual results do not change.
    if sum.abs() > delta.abs() * 1e-12 {
        return finite_result(sum, name);
    }
    let hundredths = math::round(delta * 100.0);
    let (product, product_error) = two_product(delta, 100.0);
    let low = ((hundredths - product) - product_error) / 100.0;
    let virtual_delta = sum - value;
    let rounding = (value - (sum - virtual_delta)) + (delta - virtual_delta);
    finite_result(sum + (rounding + low), name)
}

/// Splits `a` into two halves of 26 bits each (Veltkamp), so that their products are exact.
fn split_26(a: f64) -> (f64, f64) {
    let c = 134_217_729.0 * a;
    let high = c - (c - a);
    (high, a - high)
}

/// The product `a * b` and its rounding error, as an exact sum (Dekker), with no fused multiply.
fn two_product(a: f64, b: f64) -> (f64, f64) {
    let product = a * b;
    let (a_high, a_low) = split_26(a);
    let (b_high, b_low) = split_26(b);
    let error = ((a_high * b_high - product) + a_high * b_low + a_low * b_high) + a_low * b_low;
    (product, error)
}

// ---- bisection ---------------------------------------------------------------------------------

/// Finds the point in `[lo, hi]` where `at_or_above` changes from false to true.
///
/// `at_or_above(x)` must be false below the root and true above it. A step in
/// the function (the saturation pressure at the triple point) is no problem:
/// the result is the place where the answer flips. The loop always ends: it
/// stops when the bracket is narrow, and gives `no_convergence` after
/// `max_iterations` halvings.
fn bisect<F>(
    mut lo: f64,
    mut hi: f64,
    max_iterations: u32,
    input: &'static str,
    mut at_or_above: F,
) -> Value
where
    F: FnMut(f64) -> Result<bool, Error>,
{
    for _ in 0..max_iterations {
        // `lo + hi` overflows for ends near the largest float; halving each end first avoids
        // that, but loses the last bit of a subnormal end, so it is the fallback only.
        let sum = lo + hi;
        let mid = if sum.is_finite() {
            0.5 * sum
        } else {
            0.5 * lo + 0.5 * hi
        };
        // Done when the bracket is narrow, or when no float lies between its ends.
        if hi - lo <= BRACKET_WIDTH || mid <= lo || mid >= hi {
            return Ok(mid);
        }
        if at_or_above(mid)? {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Err(err(ErrorKind::NoConvergence, input))
}

impl System {
    // ---- saturation pressure -------------------------------------------------------------

    /// Saturation pressure without a range check.
    fn pws_unchecked(&self, t: f64) -> f64 {
        if t.to_bits() == self.t_min.to_bits() {
            return self.pws_min;
        }
        if t.to_bits() == self.t_max.to_bits() {
            return self.pws_max;
        }
        // The decimal triple point is not a binary64 number: the float nearest to 0.01 (and to
        // 32.018) lies just above it. A float at that value is therefore on the liquid side, and
        // only the floats below it use the ice equation.
        let coefficients = if t < self.t_triple {
            &self.ice
        } else {
            &self.water
        };
        math::exp(coefficients.ln_pws(t + self.zero_offset))
    }

    /// Saturation pressure; `name` is the input reported when `t` is out of range.
    fn pws(&self, t: f64, name: &'static str) -> Value {
        if t < self.t_min || t > self.t_max {
            return Err(err(ErrorKind::OutOfRange, name));
        }
        Ok(self.pws_unchecked(t))
    }

    pub(crate) fn sat_vap_pres(&self, t_dry_bulb: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb)])?;
        self.pws(t_dry_bulb, "t_dry_bulb")
    }

    // ---- vapour pressure, relative humidity, dew point -----------------------------------

    pub(crate) fn vap_pres_from_rel_hum(&self, t_dry_bulb: f64, rel_hum: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("rel_hum", rel_hum)])?;
        check_rel_hum(rel_hum)?;
        Ok(rel_hum * self.pws(t_dry_bulb, "t_dry_bulb")?)
    }

    pub(crate) fn rel_hum_from_vap_pres(&self, t_dry_bulb: f64, vap_pres: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("vap_pres", vap_pres)])?;
        check_not_negative("vap_pres", vap_pres)?;
        finite_result(vap_pres / self.pws(t_dry_bulb, "t_dry_bulb")?, "vap_pres")
    }

    pub(crate) fn vap_pres_from_t_dew_point(&self, t_dew_point: f64) -> Value {
        check_finite(&[("t_dew_point", t_dew_point)])?;
        self.pws(t_dew_point, "t_dew_point")
    }

    /// Dew point for a vapour pressure that is already known to be finite.
    ///
    /// `name` is the input reported when the vapour pressure is outside the
    /// range of the saturation pressure (the input the caller was given).
    pub(crate) fn dew_point_from_pw(
        &self,
        t_dry_bulb: f64,
        vap_pres: f64,
        name: &'static str,
    ) -> Value {
        let lowest = self.pws_unchecked(self.t_min);
        let highest = self.pws_unchecked(self.t_max);
        if vap_pres < lowest || vap_pres > highest {
            return Err(err(ErrorKind::OutOfRange, name));
        }
        // PsychroLib starts its iteration at the dry bulb and evaluates the saturation pressure
        // there, so a dry bulb outside the temperature range is an error (finding J1 of
        // docs/psy-8-review.md). The vapour pressure is checked first, as PsychroLib does.
        if t_dry_bulb < self.t_min || t_dry_bulb > self.t_max {
            return Err(err(ErrorKind::OutOfRange, "t_dry_bulb"));
        }
        // The saturation pressure rises with the temperature. Its smallest
        // temperature with a value of at least `vap_pres` is the dew point; in
        // the small gap at the triple point this is the triple point itself.
        let t_dew = bisect(self.t_min, self.t_max, MAX_ITERATIONS, name, |t| {
            Ok(self.pws_unchecked(t) >= vap_pres)
        })?;
        Ok(t_dew.min(t_dry_bulb))
    }

    pub(crate) fn t_dew_point_from_vap_pres32(&self, t: f32, pw: f32) -> Result<f32, Error> {
        check_finite(&[("t_dry_bulb", f64::from(t)), ("vap_pres", f64::from(pw))])?;
        let low = crate::single_precision::round_to_f32(self.pws_min);
        let high = crate::single_precision::round_to_f32(self.pws_max);
        if pw < low || pw > high {
            return Err(err(ErrorKind::OutOfRange, "vap_pres"));
        }
        let wide = if pw.to_bits() == low.to_bits() {
            self.pws_min
        } else if pw.to_bits() == high.to_bits() {
            self.pws_max
        } else {
            f64::from(pw)
        };
        self.dew_point_from_pw(f64::from(t), wide, "vap_pres")
            .map(crate::single_precision::round_to_f32)
    }

    pub(crate) fn t_dew_point_from_vap_pres(&self, t_dry_bulb: f64, vap_pres: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("vap_pres", vap_pres)])?;
        self.dew_point_from_pw(t_dry_bulb, vap_pres, "vap_pres")
    }

    pub(crate) fn rel_hum_from_t_dew_point(&self, t_dry_bulb: f64, t_dew_point: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("t_dew_point", t_dew_point)])?;
        if t_dew_point > t_dry_bulb {
            return Err(err(ErrorKind::InconsistentInputs, "t_dew_point"));
        }
        let pw = self.pws(t_dew_point, "t_dew_point")?;
        Ok(pw / self.pws(t_dry_bulb, "t_dry_bulb")?)
    }

    pub(crate) fn t_dew_point_from_rel_hum(&self, t_dry_bulb: f64, rel_hum: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("rel_hum", rel_hum)])?;
        check_rel_hum(rel_hum)?;
        let pw = rel_hum * self.pws(t_dry_bulb, "t_dry_bulb")?;
        self.dew_point_from_pw(t_dry_bulb, pw, "rel_hum")
    }

    // ---- humidity ratio ------------------------------------------------------------------

    /// Humidity ratio from a vapour pressure and a pressure that were checked.
    fn hum_ratio_from_pw(vap_pres: f64, pressure: f64) -> Value {
        if vap_pres >= pressure {
            return Err(err(ErrorKind::InconsistentInputs, "pressure"));
        }
        let w = MOLAR_MASS_RATIO * vap_pres / (pressure - vap_pres);
        Ok(floor_hum_ratio(finite_result(w, "pressure")?))
    }

    /// Vapour pressure from a humidity ratio and a pressure that were checked.
    fn pw_from_hum_ratio(hum_ratio: f64, pressure: f64) -> f64 {
        let w = floor_hum_ratio(hum_ratio);
        // Equal denominator terms give an exact half. Preserve that identity
        // before the product can round a saturation endpoint outside its inverse range.
        if w.to_bits() == MOLAR_MASS_RATIO.to_bits() {
            return pressure / 2.0;
        }
        let direct = pressure * w / (MOLAR_MASS_RATIO + w);
        if direct.is_finite() {
            direct
        } else {
            // The product overflowed; w / (m + w) is at most one.
            pressure * (w / (MOLAR_MASS_RATIO + w))
        }
    }

    pub(crate) fn hum_ratio_from_vap_pres(vap_pres: f64, pressure: f64) -> Value {
        check_finite(&[("vap_pres", vap_pres), ("pressure", pressure)])?;
        check_not_negative("vap_pres", vap_pres)?;
        check_pressure(pressure)?;
        Self::hum_ratio_from_pw(vap_pres, pressure)
    }

    pub(crate) fn vap_pres_from_hum_ratio(hum_ratio: f64, pressure: f64) -> Value {
        check_finite(&[("hum_ratio", hum_ratio), ("pressure", pressure)])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        check_pressure(pressure)?;
        Ok(Self::pw_from_hum_ratio(hum_ratio, pressure))
    }

    pub(crate) fn hum_ratio_from_rel_hum(
        &self,
        t_dry_bulb: f64,
        rel_hum: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("rel_hum", rel_hum),
            ("pressure", pressure),
        ])?;
        check_rel_hum(rel_hum)?;
        check_pressure(pressure)?;
        let pw = rel_hum * self.pws(t_dry_bulb, "t_dry_bulb")?;
        Self::hum_ratio_from_pw(pw, pressure)
    }

    pub(crate) fn rel_hum_from_hum_ratio(
        &self,
        t_dry_bulb: f64,
        hum_ratio: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("hum_ratio", hum_ratio),
            ("pressure", pressure),
        ])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        check_pressure(pressure)?;
        let pw = Self::pw_from_hum_ratio(hum_ratio, pressure);
        finite_result(pw / self.pws(t_dry_bulb, "t_dry_bulb")?, "pressure")
    }

    pub(crate) fn hum_ratio_from_t_dew_point(&self, t_dew_point: f64, pressure: f64) -> Value {
        check_finite(&[("t_dew_point", t_dew_point), ("pressure", pressure)])?;
        check_pressure(pressure)?;
        let pw = self.pws(t_dew_point, "t_dew_point")?;
        Self::hum_ratio_from_pw(pw, pressure)
    }

    pub(crate) fn t_dew_point_from_hum_ratio(
        &self,
        t_dry_bulb: f64,
        hum_ratio: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("hum_ratio", hum_ratio),
            ("pressure", pressure),
        ])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        check_pressure(pressure)?;
        let mut pw = Self::pw_from_hum_ratio(hum_ratio, pressure);
        // Preserve an exact forward endpoint match: rounding the humidity ratio
        // can otherwise reconstruct a pressure just outside the inverse domain.
        // A floored ratio is not an endpoint identity: many pressures share it.
        for endpoint in [self.pws_min, self.pws_max] {
            if (pw < self.pws_min || pw > self.pws_max)
                && Self::hum_ratio_from_pw(endpoint, pressure).is_ok_and(|w| {
                    w > MIN_HUM_RATIO && w.to_bits() == floor_hum_ratio(hum_ratio).to_bits()
                })
            {
                pw = endpoint;
            }
        }
        self.dew_point_from_pw(t_dry_bulb, pw, "hum_ratio")
    }

    pub(crate) fn specific_hum_from_hum_ratio(hum_ratio: f64) -> Value {
        check_finite(&[("hum_ratio", hum_ratio)])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        let w = floor_hum_ratio(hum_ratio);
        Ok(w / (1.0 + w))
    }

    pub(crate) fn hum_ratio_from_specific_hum(specific_hum: f64) -> Value {
        check_finite(&[("specific_hum", specific_hum)])?;
        if !(0.0..1.0).contains(&specific_hum) {
            return Err(err(ErrorKind::OutOfRange, "specific_hum"));
        }
        Ok(floor_hum_ratio(specific_hum / (1.0 - specific_hum)))
    }

    // ---- wet bulb ------------------------------------------------------------------------

    pub(crate) fn hum_ratio_from_t_wet_bulb(
        &self,
        t_dry_bulb: f64,
        t_wet_bulb: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("t_wet_bulb", t_wet_bulb),
            ("pressure", pressure),
        ])?;
        check_pressure(pressure)?;
        if t_wet_bulb > t_dry_bulb {
            return Err(err(ErrorKind::InconsistentInputs, "t_wet_bulb"));
        }
        // Humidity ratio of saturated air at the wet-bulb temperature.
        let pws = self.pws(t_wet_bulb, "t_wet_bulb")?;
        let w_sat = Self::hum_ratio_from_pw(pws, pressure)?;
        self.wet_bulb_equation(t_dry_bulb, t_wet_bulb, w_sat)
    }

    /// Eqn 33 and 35: the humidity ratio from the two temperatures and the humidity ratio of
    /// saturated air at the wet bulb.
    fn wet_bulb_equation(&self, t_dry_bulb: f64, t_wet_bulb: f64, w_sat: f64) -> Value {
        let k = if t_wet_bulb >= self.t_freeze {
            &self.wet_bulb_above
        } else {
            &self.wet_bulb_below
        };
        let denominator = k.a + k.d * t_dry_bulb - k.e * t_wet_bulb;
        if denominator <= 0.0 {
            return Err(err(ErrorKind::OutOfRange, "t_dry_bulb"));
        }
        let numerator = (k.a - k.b * t_wet_bulb) * w_sat - k.c * (t_dry_bulb - t_wet_bulb);
        Ok(floor_hum_ratio(finite_result(
            numerator / denominator,
            "t_dry_bulb",
        )?))
    }

    /// One step of the wet-bulb solver: is the humidity ratio of the wet-bulb equation at
    /// `t_wet_bulb` above `target`?
    ///
    /// The probe lies between the dew point and the dry bulb, and it may be a temperature whose
    /// saturation pressure is not below the total pressure (hot, humid states). The humidity
    /// ratio of saturated air is then not defined. `PsychroLib` divides by the negative difference
    /// and floors the result, so the equation gives the floor, which is "not above"; this does
    /// the same. At equal pressures the ratio is infinite: "above". An error of the probe names
    /// `t_dry_bulb`, because the probe is out of range only when the dry bulb is.
    fn wet_bulb_probe_is_above(
        &self,
        t_dry_bulb: f64,
        t_wet_bulb: f64,
        pressure: f64,
        target: f64,
    ) -> Result<bool, Error> {
        let pws = self.pws(t_wet_bulb, "t_dry_bulb")?;
        let w_sat = match pws.partial_cmp(&pressure) {
            Some(core::cmp::Ordering::Greater) => MIN_HUM_RATIO,
            Some(core::cmp::Ordering::Equal) => return Ok(true),
            _ => Self::hum_ratio_from_pw(pws, pressure)?,
        };
        Ok(self.wet_bulb_equation(t_dry_bulb, t_wet_bulb, w_sat)? > target)
    }

    pub(crate) fn t_wet_bulb_from_hum_ratio(
        &self,
        t_dry_bulb: f64,
        hum_ratio: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("hum_ratio", hum_ratio),
            ("pressure", pressure),
        ])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        check_pressure(pressure)?;
        let target = floor_hum_ratio(hum_ratio);
        // The wet bulb lies between the dew point and the dry bulb, and the
        // humidity ratio of the wet-bulb equation rises with the wet bulb.
        let dew = self.t_dew_point_from_hum_ratio(t_dry_bulb, target, pressure)?;
        bisect(dew, t_dry_bulb, MAX_ITERATIONS, "hum_ratio", |t_wet| {
            self.wet_bulb_probe_is_above(t_dry_bulb, t_wet, pressure, target)
        })
    }

    pub(crate) fn t_wet_bulb_from_t_dew_point(
        &self,
        t_dry_bulb: f64,
        t_dew_point: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("t_dew_point", t_dew_point),
            ("pressure", pressure),
        ])?;
        if t_dew_point > t_dry_bulb {
            return Err(err(ErrorKind::InconsistentInputs, "t_dew_point"));
        }
        let w = self.hum_ratio_from_t_dew_point(t_dew_point, pressure)?;
        name_input(
            self.t_wet_bulb_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "t_dew_point",
        )
    }

    pub(crate) fn t_wet_bulb_from_rel_hum(
        &self,
        t_dry_bulb: f64,
        rel_hum: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("rel_hum", rel_hum),
            ("pressure", pressure),
        ])?;
        check_rel_hum(rel_hum)?;
        let w = self.hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure)?;
        name_input(
            self.t_wet_bulb_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "rel_hum",
        )
    }

    pub(crate) fn rel_hum_from_t_wet_bulb(
        &self,
        t_dry_bulb: f64,
        t_wet_bulb: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("t_wet_bulb", t_wet_bulb),
            ("pressure", pressure),
        ])?;
        if t_wet_bulb > t_dry_bulb {
            return Err(err(ErrorKind::InconsistentInputs, "t_wet_bulb"));
        }
        let w = self.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)?;
        name_input(
            self.rel_hum_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "t_wet_bulb",
        )
    }

    pub(crate) fn t_dew_point_from_t_wet_bulb(
        &self,
        t_dry_bulb: f64,
        t_wet_bulb: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("t_wet_bulb", t_wet_bulb),
            ("pressure", pressure),
        ])?;
        if t_wet_bulb > t_dry_bulb {
            return Err(err(ErrorKind::InconsistentInputs, "t_wet_bulb"));
        }
        let w = self.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)?;
        name_input(
            self.t_dew_point_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "t_wet_bulb",
        )
    }

    // ---- saturated air, degree of saturation, deficit ------------------------------------

    pub(crate) fn sat_hum_ratio(&self, t_dry_bulb: f64, pressure: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("pressure", pressure)])?;
        check_pressure(pressure)?;
        let pws = self.pws(t_dry_bulb, "t_dry_bulb")?;
        Self::hum_ratio_from_pw(pws, pressure)
    }

    pub(crate) fn sat_air_enthalpy(&self, t_dry_bulb: f64, pressure: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("pressure", pressure)])?;
        let w_sat = self.sat_hum_ratio(t_dry_bulb, pressure)?;
        self.moist_air_enthalpy(t_dry_bulb, w_sat)
    }

    pub(crate) fn degree_of_saturation(
        &self,
        t_dry_bulb: f64,
        hum_ratio: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("hum_ratio", hum_ratio),
            ("pressure", pressure),
        ])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        let w_sat = self.sat_hum_ratio(t_dry_bulb, pressure)?;
        finite_result(floor_hum_ratio(hum_ratio) / w_sat, "hum_ratio")
    }

    pub(crate) fn vapor_pressure_deficit(
        &self,
        t_dry_bulb: f64,
        hum_ratio: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("hum_ratio", hum_ratio),
            ("pressure", pressure),
        ])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        let rel_hum = self.rel_hum_from_hum_ratio(t_dry_bulb, hum_ratio, pressure)?;
        finite_result(
            self.pws(t_dry_bulb, "t_dry_bulb")? * (1.0 - rel_hum),
            "pressure",
        )
    }

    // ---- dry and moist air ---------------------------------------------------------------

    /// Absolute temperature of a dry-bulb temperature; zero or below is out of range.
    pub(crate) fn absolute(&self, t_dry_bulb: f64) -> Value {
        let t = t_dry_bulb + self.zero_offset;
        if t <= 0.0 {
            return Err(err(ErrorKind::OutOfRange, "t_dry_bulb"));
        }
        Ok(t)
    }

    pub(crate) fn dry_air_enthalpy(&self, t_dry_bulb: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb)])?;
        finite_result(self.enthalpy_scale * self.cp_air * t_dry_bulb, "t_dry_bulb")
    }

    pub(crate) fn dry_air_volume(&self, t_dry_bulb: f64, pressure: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("pressure", pressure)])?;
        check_pressure(pressure)?;
        let t = self.absolute(t_dry_bulb)?;
        finite_result(
            self.r_da * t / (self.pressure_factor * pressure),
            "pressure",
        )
    }

    pub(crate) fn dry_air_density(&self, t_dry_bulb: f64, pressure: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("pressure", pressure)])?;
        check_pressure(pressure)?;
        let t = self.absolute(t_dry_bulb)?;
        finite_result(
            self.pressure_factor * pressure / (self.r_da * t),
            "pressure",
        )
    }

    pub(crate) fn moist_air_enthalpy(&self, t_dry_bulb: f64, hum_ratio: f64) -> Value {
        check_finite(&[("t_dry_bulb", t_dry_bulb), ("hum_ratio", hum_ratio)])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        let w = floor_hum_ratio(hum_ratio);
        let per_unit =
            self.cp_air * t_dry_bulb + w * (self.latent_heat + self.cp_vapour * t_dry_bulb);
        finite_result(self.enthalpy_scale * per_unit, "t_dry_bulb")
    }

    pub(crate) fn t_dry_bulb_from_enthalpy_and_hum_ratio(
        &self,
        enthalpy: f64,
        hum_ratio: f64,
    ) -> Value {
        check_finite(&[("enthalpy", enthalpy), ("hum_ratio", hum_ratio)])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        let w = floor_hum_ratio(hum_ratio);
        let t = (enthalpy / self.enthalpy_scale - self.latent_heat * w)
            / (self.cp_air + self.cp_vapour * w);
        finite_result(t, "enthalpy")
    }

    pub(crate) fn hum_ratio_from_enthalpy_and_t_dry_bulb(
        &self,
        enthalpy: f64,
        t_dry_bulb: f64,
    ) -> Value {
        check_finite(&[("enthalpy", enthalpy), ("t_dry_bulb", t_dry_bulb)])?;
        let denominator = self.latent_heat + self.cp_vapour * t_dry_bulb;
        if denominator <= 0.0 {
            return Err(err(ErrorKind::OutOfRange, "t_dry_bulb"));
        }
        let w = (enthalpy / self.enthalpy_scale - self.cp_air * t_dry_bulb) / denominator;
        Ok(floor_hum_ratio(finite_result(w, "enthalpy")?))
    }

    pub(crate) fn moist_air_volume(&self, t_dry_bulb: f64, hum_ratio: f64, pressure: f64) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("hum_ratio", hum_ratio),
            ("pressure", pressure),
        ])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        check_pressure(pressure)?;
        let w = floor_hum_ratio(hum_ratio);
        let t = self.absolute(t_dry_bulb)?;
        finite_result(
            self.r_da * t * (1.0 + VOLUME_FACTOR * w) / (self.pressure_factor * pressure),
            "pressure",
        )
    }

    pub(crate) fn t_dry_bulb_from_moist_air_volume_and_hum_ratio(
        &self,
        volume: f64,
        hum_ratio: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("volume", volume),
            ("hum_ratio", hum_ratio),
            ("pressure", pressure),
        ])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        check_pressure(pressure)?;
        let w = floor_hum_ratio(hum_ratio);
        let t = volume * self.pressure_factor * pressure / (self.r_da * (1.0 + VOLUME_FACTOR * w));
        finite_result(t - self.zero_offset, "volume")
    }

    pub(crate) fn moist_air_density(
        &self,
        t_dry_bulb: f64,
        hum_ratio: f64,
        pressure: f64,
    ) -> Value {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("hum_ratio", hum_ratio),
            ("pressure", pressure),
        ])?;
        check_not_negative("hum_ratio", hum_ratio)?;
        check_pressure(pressure)?;
        let w = floor_hum_ratio(hum_ratio);
        let volume = self.moist_air_volume(t_dry_bulb, w, pressure)?;
        finite_result((1.0 + w) / volume, "pressure")
    }

    // ---- standard atmosphere, sea-level pressure -----------------------------------------

    pub(crate) fn standard_atm_pressure(&self, altitude: f64) -> Value {
        check_finite(&[("altitude", altitude)])?;
        let base = 1.0 - self.std_pressure_k * altitude;
        if base < 0.0 {
            return Err(err(ErrorKind::OutOfRange, "altitude"));
        }
        finite_result(self.std_pressure_0 * math::pow(base, 5.2559), "altitude")
    }

    pub(crate) fn standard_atm_temperature(&self, altitude: f64) -> Value {
        check_finite(&[("altitude", altitude)])?;
        finite_result(
            self.std_temperature_0 - self.std_temperature_k * altitude,
            "altitude",
        )
    }

    /// Scale height of the mean temperature of the air column.
    fn scale_height(&self, altitude: f64, t_dry_bulb: f64) -> Value {
        let t_column = t_dry_bulb + self.lapse_half * altitude / 2.0;
        let t = self
            .absolute(t_column)
            .map_err(|_| err(ErrorKind::OutOfRange, "t_dry_bulb"))?;
        Ok(self.scale_height_r * t / self.scale_height_g)
    }

    pub(crate) fn sea_level_pressure(
        &self,
        station_pressure: f64,
        altitude: f64,
        t_dry_bulb: f64,
    ) -> Value {
        check_finite(&[
            ("station_pressure", station_pressure),
            ("altitude", altitude),
            ("t_dry_bulb", t_dry_bulb),
        ])?;
        let h = self.scale_height(altitude, t_dry_bulb)?;
        finite_result(station_pressure * math::exp(altitude / h), "altitude")
    }

    pub(crate) fn station_pressure(
        &self,
        sea_level_pressure: f64,
        altitude: f64,
        t_dry_bulb: f64,
    ) -> Value {
        check_finite(&[
            ("sea_level_pressure", sea_level_pressure),
            ("altitude", altitude),
            ("t_dry_bulb", t_dry_bulb),
        ])?;
        let h = self.scale_height(altitude, t_dry_bulb)?;
        finite_result(sea_level_pressure / math::exp(altitude / h), "altitude")
    }

    // ---- bundles -------------------------------------------------------------------------

    /// The four outputs that every bundle computes from the humidity ratio.
    ///
    /// `moisture` is the input of the bundle that carried the humidity; an error about the
    /// humidity ratio names it.
    fn bundle_tail(
        &self,
        t_dry_bulb: f64,
        w: f64,
        pressure: f64,
        moisture: &'static str,
    ) -> Result<(f64, f64, f64, f64), Error> {
        let tail = || -> Result<(f64, f64, f64, f64), Error> {
            Ok((
                Self::vap_pres_from_hum_ratio(w, pressure)?,
                self.moist_air_enthalpy(t_dry_bulb, w)?,
                self.moist_air_volume(t_dry_bulb, w, pressure)?,
                self.degree_of_saturation(t_dry_bulb, w, pressure)?,
            ))
        };
        name_input(tail(), "hum_ratio", moisture)
    }

    pub(crate) fn calc_from_t_wet_bulb(
        &self,
        t_dry_bulb: f64,
        t_wet_bulb: f64,
        pressure: f64,
    ) -> Result<MoistAir, Error> {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("t_wet_bulb", t_wet_bulb),
            ("pressure", pressure),
        ])?;
        let w = self.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)?;
        let t_dew_point = name_input(
            self.t_dew_point_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "t_wet_bulb",
        )?;
        let rel_hum = name_input(
            self.rel_hum_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "t_wet_bulb",
        )?;
        let (vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation) =
            self.bundle_tail(t_dry_bulb, w, pressure, "t_wet_bulb")?;
        Ok(MoistAir {
            hum_ratio: w,
            t_wet_bulb,
            t_dew_point,
            rel_hum,
            vap_pres,
            moist_air_enthalpy,
            moist_air_volume,
            degree_of_saturation,
        })
    }

    pub(crate) fn calc_from_t_dew_point(
        &self,
        t_dry_bulb: f64,
        t_dew_point: f64,
        pressure: f64,
    ) -> Result<MoistAir, Error> {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("t_dew_point", t_dew_point),
            ("pressure", pressure),
        ])?;
        if t_dew_point > t_dry_bulb {
            return Err(err(ErrorKind::InconsistentInputs, "t_dew_point"));
        }
        let w = self.hum_ratio_from_t_dew_point(t_dew_point, pressure)?;
        let t_wet_bulb = name_input(
            self.t_wet_bulb_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "t_dew_point",
        )?;
        let rel_hum = name_input(
            self.rel_hum_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "t_dew_point",
        )?;
        let (vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation) =
            self.bundle_tail(t_dry_bulb, w, pressure, "t_dew_point")?;
        Ok(MoistAir {
            hum_ratio: w,
            t_wet_bulb,
            t_dew_point,
            rel_hum,
            vap_pres,
            moist_air_enthalpy,
            moist_air_volume,
            degree_of_saturation,
        })
    }

    pub(crate) fn calc_from_rel_hum(
        &self,
        t_dry_bulb: f64,
        rel_hum: f64,
        pressure: f64,
    ) -> Result<MoistAir, Error> {
        check_finite(&[
            ("t_dry_bulb", t_dry_bulb),
            ("rel_hum", rel_hum),
            ("pressure", pressure),
        ])?;
        let w = self.hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure)?;
        let t_wet_bulb = name_input(
            self.t_wet_bulb_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "rel_hum",
        )?;
        let t_dew_point = name_input(
            self.t_dew_point_from_hum_ratio(t_dry_bulb, w, pressure),
            "hum_ratio",
            "rel_hum",
        )?;
        let (vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation) =
            self.bundle_tail(t_dry_bulb, w, pressure, "rel_hum")?;
        Ok(MoistAir {
            hum_ratio: w,
            t_wet_bulb,
            t_dew_point,
            rel_hum,
            vap_pres,
            moist_air_enthalpy,
            moist_air_volume,
            degree_of_saturation,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bisect_ends_with_no_convergence_when_the_cap_is_too_small() {
        let result = bisect(0.0, 100.0, 3, "x", |x| Ok(x >= 10.0));
        assert_eq!(result.unwrap_err().kind(), ErrorKind::NoConvergence);
    }

    #[test]
    fn bisect_finds_a_step() {
        // A step function, like the saturation pressure at the triple point.
        let root = bisect(0.0, 100.0, MAX_ITERATIONS, "x", |x| Ok(x >= 33.3)).unwrap();
        assert!((root - 33.3).abs() < 1.0e-13);
    }

    #[test]
    fn bisect_overflow_fallback_returns_halfway_point() {
        let lo = 0.5 * f64::MAX;
        let hi = f64::MAX;
        let root = bisect(lo, hi, MAX_ITERATIONS, "x", |x| Ok(x >= 0.75 * f64::MAX)).unwrap();
        assert_eq!(root.to_bits(), (0.75 * f64::MAX).to_bits() - 1);
    }

    #[test]
    fn wet_bulb_probe_equal_equation_value_is_not_above() {
        let dry = 35.0;
        let wet = 30.0;
        let pressure = SI.pws(wet, "t_dry_bulb").unwrap() * 0.5;
        let saturated = MIN_HUM_RATIO;
        let target = SI.wet_bulb_equation(dry, wet, saturated).unwrap();
        assert!(
            !SI.wet_bulb_probe_is_above(dry, wet, pressure, target)
                .unwrap()
        );
    }

    #[test]
    fn wet_bulb_probe_at_equal_pressures_is_above() {
        let wet = 30.0;
        let pressure = SI.pws(wet, "t_dry_bulb").unwrap();
        assert!(
            SI.wet_bulb_probe_is_above(35.0, wet, pressure, 0.0)
                .unwrap()
        );
    }

    #[test]
    fn bisect_passes_an_error_of_the_function_on() {
        let result = bisect(0.0, 100.0, MAX_ITERATIONS, "y", |_| {
            Err(err(ErrorKind::OutOfRange, "x"))
        });
        assert_eq!(result.unwrap_err().input(), "x");
    }
}
