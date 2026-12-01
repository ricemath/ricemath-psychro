//! Allocation-free batches with the scalar API's values and lane errors.
mod kernel;
use crate::{
    Error, ErrorKind,
    system::{
        self, System, Value, check_finite, check_not_negative, check_pressure, finite_result,
    },
};
use core::fmt;
/// Unit system used by a batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Units {
    /// Celsius, pascals, kilograms, metres and joules.
    Si,
    /// Fahrenheit, psi, pounds, feet and Btu.
    Ip,
}
/// Maximum number of lanes processed together on the stack.
pub const BATCH_CHUNK: usize = 64;
/// A batch shape error; no output is written when this error is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice differs in length from the first input.
    LengthMismatch {
        /// Parameter with the wrong length.
        argument: &'static str,
        /// Length of the first input.
        expected: usize,
        /// Length of this parameter.
        found: usize,
    },
}
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch {
            argument,
            expected,
            found,
        } = self;
        write!(f, "length of `{argument}` is {found}, expected {expected}")
    }
}
#[cfg(feature = "std")]
impl core::error::Error for BatchError {}
/// Name of the active lane kernel.
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}
#[derive(Clone, Copy)]
enum Op {
    Enthalpy,
    Temperature,
    Volume,
    Density,
    DryDensity,
    Humidity,
}
impl Op {
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Temperature => ("enthalpy", "hum_ratio"),
            Self::DryDensity => ("t_dry_bulb", "pressure"),
            Self::Humidity => ("vap_pres", "pressure"),
            _ => ("t_dry_bulb", "hum_ratio"),
        }
    }
    fn validate(self, s: &System, a: f64, b: f64, p: f64) -> Result<(), Error> {
        let (an, bn) = self.names();
        check_finite(&[(an, a), (bn, b), ("pressure", p)])?;
        match self {
            Self::Humidity => {
                check_not_negative("vap_pres", a)?;
                check_pressure(b)?;
                if a >= b {
                    return Err(Error::new(ErrorKind::InconsistentInputs, "pressure"));
                }
            }
            Self::DryDensity => {
                check_pressure(b)?;
                s.absolute(a)?;
            }
            _ => {
                check_not_negative("hum_ratio", b)?;
                if matches!(self, Self::Volume | Self::Density) {
                    check_pressure(p)?;
                    s.absolute(a)?;
                }
            }
        }
        Ok(())
    }
    fn result_name(self) -> &'static str {
        match self {
            Self::Enthalpy => "t_dry_bulb",
            Self::Temperature => "enthalpy",
            _ => "pressure",
        }
    }
}
fn run(
    op: Op,
    units: Units,
    a: &[f64],
    b: &[f64],
    p: Option<&[f64]>,
    out: &mut [Value],
) -> Result<(), BatchError> {
    for (argument, found) in [(op.names().1, b.len())]
        .into_iter()
        .chain(p.map(|p| ("pressure", p.len())))
        .chain(core::iter::once(("out", out.len())))
    {
        if found != a.len() {
            return Err(BatchError::LengthMismatch {
                argument,
                expected: a.len(),
                found,
            });
        }
    }
    let s = match units {
        Units::Si => &system::SI,
        Units::Ip => &system::IP,
    };
    for (((a, b), p), out) in a
        .chunks(BATCH_CHUNK)
        .zip(b.chunks(BATCH_CHUNK))
        .zip(p.unwrap_or(a).chunks(BATCH_CHUNK))
        .zip(out.chunks_mut(BATCH_CHUNK))
    {
        let (mut aa, mut bb, mut pp) = ([1.0; BATCH_CHUNK], [1.0; BATCH_CHUNK], [1.0; BATCH_CHUNK]);
        for ((((((&a, &b), &p), aa), bb), pp), out) in a
            .iter()
            .zip(b)
            .zip(p)
            .zip(&mut aa)
            .zip(&mut bb)
            .zip(&mut pp)
            .zip(out.iter_mut())
        {
            let p = if matches!(op, Op::Volume | Op::Density) {
                p
            } else {
                1.0
            };
            *out = op.validate(s, a, b, p).map(|()| 1.0);
            if out.is_ok() {
                *aa = a;
                *bb = b;
                *pp = p;
            }
        }
        compute(op, s, &aa, &bb, &pp, out);
    }
    Ok(())
}
fn compute(op: Op, s: &System, a: &[f64], b: &[f64], p: &[f64], out: &mut [Value]) {
    let (mut w, mut t, mut result) = ([1.0; BATCH_CHUNK], [1.0; BATCH_CHUNK], [1.0; BATCH_CHUNK]);
    kernel::floor_hum_ratio(b, &mut w);
    kernel::absolute(a, s.zero_offset, &mut t);
    match op {
        Op::Enthalpy => kernel::enthalpy(
            a,
            &w,
            s.cp_air,
            s.latent_heat,
            s.cp_vapour,
            s.enthalpy_scale,
            &mut result,
        ),
        Op::Temperature => kernel::t_from_enthalpy(
            a,
            &w,
            s.cp_air,
            s.latent_heat,
            s.cp_vapour,
            s.enthalpy_scale,
            &mut result,
        ),
        Op::Volume | Op::Density => {
            kernel::volume(&t, &w, p, s.r_da, s.pressure_factor, &mut result)
        }
        Op::DryDensity => kernel::dry_density(&t, b, s.r_da, s.pressure_factor, &mut result),
        Op::Humidity => kernel::hum_ratio_from_pw(a, b, &mut result),
    }
    if matches!(op, Op::Density) {
        for (out, &v) in out.iter_mut().zip(&result) {
            *out = out.and_then(|_| finite_result(v, "pressure"));
        }
        kernel::density_from_volume(&w, &result, &mut t);
        result = t;
    }
    for (out, &v) in out.iter_mut().zip(&result) {
        *out = out.and_then(|_| finite_result(v, op.result_name()));
    }
    if matches!(op, Op::Humidity) {
        kernel::floor_hum_ratio(&result, &mut w);
        for (out, &v) in out.iter_mut().zip(&w) {
            *out = out.map(|_| v);
        }
    }
}
/// Batch version of [`crate::si::moist_air_enthalpy`] or [`crate::ip::moist_air_enthalpy`].
///
/// # Errors
/// Returns [`BatchError`] for unequal lengths, checked in signature order before writing.
/// Each output lane otherwise holds the scalar result, including its input error.
///
/// # Examples
/// ```
/// use ricemath_psychro::batch::{self, Units};
/// let mut out = [Ok(0.0)];
/// batch::moist_air_enthalpy(Units::Si, &[20.0], &[0.01], &mut out)?;
/// assert!(out[0].is_ok());
/// # Ok::<(), batch::BatchError>(())
/// ```
pub fn moist_air_enthalpy(
    units: Units,
    t_dry_bulb: &[f64],
    hum_ratio: &[f64],
    out: &mut [Result<f64, Error>],
) -> Result<(), BatchError> {
    run(Op::Enthalpy, units, t_dry_bulb, hum_ratio, None, out)
}
/// Batch version of [`crate::si::t_dry_bulb_from_enthalpy_and_hum_ratio`] or [`crate::ip::t_dry_bulb_from_enthalpy_and_hum_ratio`].
///
/// # Errors
/// Returns [`BatchError`] for unequal lengths, checked in signature order before writing.
/// Each output lane otherwise holds the scalar result, including its input error.
///
/// # Examples
/// ```
/// use ricemath_psychro::batch::{self, Units};
/// let mut out = [Ok(0.0)];
/// batch::t_dry_bulb_from_enthalpy_and_hum_ratio(Units::Si, &[40_000.0], &[0.01], &mut out)?;
/// assert!(out[0].is_ok());
/// # Ok::<(), batch::BatchError>(())
/// ```
pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(
    units: Units,
    enthalpy: &[f64],
    hum_ratio: &[f64],
    out: &mut [Result<f64, Error>],
) -> Result<(), BatchError> {
    run(Op::Temperature, units, enthalpy, hum_ratio, None, out)
}
/// Batch version of [`crate::si::moist_air_volume`] or [`crate::ip::moist_air_volume`].
///
/// # Errors
/// Returns [`BatchError`] for unequal lengths, checked in signature order before writing.
/// Each output lane otherwise holds the scalar result, including its input error.
///
/// # Examples
/// ```
/// use ricemath_psychro::batch::{self, Units};
/// let mut out = [Ok(0.0)];
/// batch::moist_air_volume(Units::Si, &[20.0], &[0.01], &[101_325.0], &mut out)?;
/// assert!(out[0].is_ok());
/// # Ok::<(), batch::BatchError>(())
/// ```
pub fn moist_air_volume(
    units: Units,
    t_dry_bulb: &[f64],
    hum_ratio: &[f64],
    pressure: &[f64],
    out: &mut [Result<f64, Error>],
) -> Result<(), BatchError> {
    run(
        Op::Volume,
        units,
        t_dry_bulb,
        hum_ratio,
        Some(pressure),
        out,
    )
}
/// Batch version of [`crate::si::moist_air_density`] or [`crate::ip::moist_air_density`].
///
/// # Errors
/// Returns [`BatchError`] for unequal lengths, checked in signature order before writing.
/// Each output lane otherwise holds the scalar result, including its input error.
///
/// # Examples
/// ```
/// use ricemath_psychro::batch::{self, Units};
/// let mut out = [Ok(0.0)];
/// batch::moist_air_density(Units::Si, &[20.0], &[0.01], &[101_325.0], &mut out)?;
/// assert!(out[0].is_ok());
/// # Ok::<(), batch::BatchError>(())
/// ```
pub fn moist_air_density(
    units: Units,
    t_dry_bulb: &[f64],
    hum_ratio: &[f64],
    pressure: &[f64],
    out: &mut [Result<f64, Error>],
) -> Result<(), BatchError> {
    run(
        Op::Density,
        units,
        t_dry_bulb,
        hum_ratio,
        Some(pressure),
        out,
    )
}
/// Batch version of [`crate::si::dry_air_density`] or [`crate::ip::dry_air_density`].
///
/// # Errors
/// Returns [`BatchError`] for unequal lengths, checked in signature order before writing.
/// Each output lane otherwise holds the scalar result, including its input error.
///
/// # Examples
/// ```
/// use ricemath_psychro::batch::{self, Units};
/// let mut out = [Ok(0.0)];
/// batch::dry_air_density(Units::Si, &[20.0], &[101_325.0], &mut out)?;
/// assert!(out[0].is_ok());
/// # Ok::<(), batch::BatchError>(())
/// ```
pub fn dry_air_density(
    units: Units,
    t_dry_bulb: &[f64],
    pressure: &[f64],
    out: &mut [Result<f64, Error>],
) -> Result<(), BatchError> {
    run(Op::DryDensity, units, t_dry_bulb, pressure, None, out)
}
/// Batch version of [`crate::si::hum_ratio_from_vap_pres`] or [`crate::ip::hum_ratio_from_vap_pres`].
///
/// # Errors
/// Returns [`BatchError`] for unequal lengths, checked in signature order before writing.
/// Each output lane otherwise holds the scalar result, including its input error.
///
/// # Examples
/// ```
/// use ricemath_psychro::batch::{self, Units};
/// let mut out = [Ok(0.0)];
/// batch::hum_ratio_from_vap_pres(Units::Si, &[1000.0], &[101_325.0], &mut out)?;
/// assert!(out[0].is_ok());
/// # Ok::<(), batch::BatchError>(())
/// ```
pub fn hum_ratio_from_vap_pres(
    units: Units,
    vap_pres: &[f64],
    pressure: &[f64],
    out: &mut [Result<f64, Error>],
) -> Result<(), BatchError> {
    run(Op::Humidity, units, vap_pres, pressure, None, out)
}
