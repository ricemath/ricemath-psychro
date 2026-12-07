//! Allocation-free batches with the scalar API's values and lane errors.
pub(crate) mod kernel;
#[cfg(not(feature = "simd"))]
use self::kernel as lanes;
#[cfg(feature = "simd")]
use crate::simd as lanes;
use crate::system::{
    self, System, Value, check_finite, check_not_negative, check_pressure, finite_result,
};
use crate::{Error, ErrorKind};
use core::fmt;
/// Unit system used by a batch. This selector has no numeric range; each variant
/// names its units. Values, ranges and source locators follow the corresponding
/// [`crate::si`] or [`crate::ip`] function.
///
/// # Examples
/// ```
/// let units = ricemath_psychro::batch::Units::Si;
/// assert_eq!(units, ricemath_psychro::batch::Units::Si);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Units {
    /// Celsius, pascals, kilograms, metres and joules.
    Si,
    /// Fahrenheit, psi, pounds, feet and Btu.
    Ip,
}
/// Maximum number of lanes processed together on the stack, in elements.
/// This is a chunk size, not a limit on the input slice length; batch functions
/// accept any equal slice lengths, including zero. No physical formula applies.
///
/// # Examples
/// ```
/// let scratch = [0.0_f64; ricemath_psychro::batch::BATCH_CHUNK];
/// assert!(!scratch.is_empty());
/// ```
pub const BATCH_CHUNK: usize = 64;
/// A batch shape error; no output is written when this error is returned.
/// Lengths count elements, from zero to the slice length allowed by Rust;
/// `argument` is a parameter name without units. No physical formula applies.
///
/// # Examples
/// ```
/// use ricemath_psychro::batch::{self, BatchError, Units};
/// let mut out = [Ok(0.0)];
/// let error = batch::dry_air_density(Units::Si, &[], &[], &mut out).unwrap_err();
/// assert!(matches!(error, BatchError::LengthMismatch { .. }));
/// ```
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
///
/// # Usage
/// Use this for batch diagnostics or benchmark reports. It takes no inputs and
/// returns `"x86-64-v3 avx2"`, `"aarch64 neon"`, or `"scalar"`; no units or numeric ranges apply.
/// Without the opt-in `simd` feature, this always returns `"scalar"`.
/// With `simd` and `std`, x86-64 dispatch detects AVX2 and FMA once; setting
/// `RICEMATH_PSYCHRO_BATCH_KERNEL=scalar` before the first batch call or this
/// query selects scalar kernels. `aarch64` targets with NEON select NEON unless
/// that override is set. Without `std`, the build target decides and the
/// environment override does not apply.
/// This reports the selection; it does not change it. Use [`moist_air_enthalpy`]
/// to compute batch values, or [`crate::si::moist_air_enthalpy`] for one SI state.
///
/// # Examples
/// ```
/// use ricemath_psychro::batch::batch_kernel;
///
/// let kernel = batch_kernel();
/// assert!(matches!(kernel, "x86-64-v3 avx2" | "aarch64 neon" | "scalar"));
/// ```
///
/// # See also
/// - [`moist_air_enthalpy`]: compute enthalpy lanes using the active kernel.
/// - [`crate::si::moist_air_enthalpy`]: compute enthalpy for one state in SI units.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    {
        crate::simd::kernel_name()
    }
    #[cfg(not(feature = "simd"))]
    {
        "scalar"
    }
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
    fn names(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Temperature => ("enthalpy", "hum_ratio", "enthalpy"),
            Self::Enthalpy => ("t_dry_bulb", "hum_ratio", "t_dry_bulb"),
            Self::DryDensity => ("t_dry_bulb", "pressure", "pressure"),
            Self::Humidity => ("vap_pres", "pressure", "pressure"),
            _ => ("t_dry_bulb", "hum_ratio", "pressure"),
        }
    }
    fn validate(self, s: &System, a: f64, b: f64, p: f64) -> Result<(), Error> {
        let (an, bn, _) = self.names();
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
    let dummy = [1.0; BATCH_CHUNK];
    for (((a, b), p), out) in a
        .chunks(BATCH_CHUNK)
        .zip(b.chunks(BATCH_CHUNK))
        .zip(p.unwrap_or(a).chunks(BATCH_CHUNK))
        .zip(out.chunks_mut(BATCH_CHUNK))
    {
        let (mut aa, mut bb, mut pp) = ([1.0; BATCH_CHUNK], [1.0; BATCH_CHUNK], [1.0; BATCH_CHUNK]);
        let p = if matches!(op, Op::Volume | Op::Density) {
            p
        } else {
            &dummy
        };
        let inputs = a.iter().zip(b).zip(p);
        let buffers = aa.iter_mut().zip(&mut bb).zip(&mut pp);
        for ((((&a, &b), &p), ((aa, bb), pp)), out) in inputs.zip(buffers).zip(out.iter_mut()) {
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
    lanes::floor_hum_ratio(b, &mut w);
    lanes::absolute(a, s.zero_offset, &mut t);
    let (ca, lh, cv, es) = (s.cp_air, s.latent_heat, s.cp_vapour, s.enthalpy_scale);
    match op {
        Op::Enthalpy => lanes::enthalpy(a, &w, ca, lh, cv, es, &mut result),
        Op::Temperature => lanes::t_from_enthalpy(a, &w, ca, lh, cv, es, &mut result),
        Op::Volume | Op::Density => {
            lanes::volume(&t, &w, p, s.r_da, s.pressure_factor, &mut result);
        }
        Op::DryDensity => lanes::dry_density(&t, b, s.r_da, s.pressure_factor, &mut result),
        Op::Humidity => lanes::hum_ratio_from_pw(a, b, &mut result),
    }
    if matches!(op, Op::Density) {
        for (out, &v) in out.iter_mut().zip(&result) {
            *out = out.and_then(|_| finite_result(v, "pressure"));
        }
        lanes::density_from_volume(&w, &result, &mut t);
        result = t;
    }
    for (out, &v) in out.iter_mut().zip(&result) {
        *out = out.and_then(|_| finite_result(v, op.names().2));
    }
    if matches!(op, Op::Humidity) {
        for (v, lane) in result.iter_mut().zip(out.iter()) {
            *v = lane.unwrap_or(1.0);
        }
        lanes::floor_hum_ratio(&result, &mut w);
        for (out, &v) in out.iter_mut().zip(&w) {
            *out = out.map(|_| v);
        }
    }
}
macro_rules! api {
    (@pressure) => { None };
    (@pressure $p:ident) => { Some($p) };
    (@example $p:ident) => { "&[101_325.0], " };
    ($op:ident => $name:ident($a:ident, $b:ident $(, $p:ident)?)) => {
        #[doc = concat!("Batch version of [`crate::si::", stringify!($name), "`] and [`crate::ip::", stringify!($name), "`].")]
        ///
        /// # Usage
        /// Pass equal-length slices; empty slices succeed. Units, ranges, physical
        /// guards and source locators follow the linked scalar function in the
        /// selected unit system. Each lane uses the f64 scalar precision contract.
        ///
        /// # See also
        /// [`Units`] selects the scalar unit system; [`BatchError`] describes shape errors.
        ///
        /// # Errors
        /// Returns [`BatchError`] on unequal lengths, checked in signature order before writing.
        /// Each output lane otherwise holds the scalar value or input error.
        ///
        /// # Examples
        /// ```
        /// use ricemath_psychro::batch::{self, Units};
        /// let mut out = [Ok(0.0)];
        #[doc = concat!("batch::", stringify!($name), "(Units::Si, &[0.0], &[0.01], ", $(api!(@example $p),)? "&mut out)?;")]
        /// assert!(out[0].is_ok());
        /// # Ok::<(), batch::BatchError>(())
        /// ```
        pub fn $name(units: Units, $a: &[f64], $b: &[f64], $($p: &[f64],)? out: &mut [Result<f64, Error>]) -> Result<(), BatchError> {
            let pressure = api!(@pressure $($p)?);
            run(Op::$op, units, $a, $b, pressure, out)
        }
    };
}
api!(Enthalpy => moist_air_enthalpy(t_dry_bulb, hum_ratio));
api!(Temperature => t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio));
api!(Volume => moist_air_volume(t_dry_bulb, hum_ratio, pressure));
api!(Density => moist_air_density(t_dry_bulb, hum_ratio, pressure));
api!(DryDensity => dry_air_density(t_dry_bulb, pressure));
api!(Humidity => hum_ratio_from_vap_pres(vap_pres, pressure));
