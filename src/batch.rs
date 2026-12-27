//! Allocation-free batches with the scalar API's values and lane errors.
pub(crate) mod kernel;
#[cfg(not(feature = "simd"))]
use self::kernel as lanes;
#[cfg(feature = "simd")]
use crate::simd as lanes;
use crate::system::{
    self, System, check_finite, check_not_negative, check_pressure, finite_result,
};
use crate::{Error, ErrorKind};
use core::fmt;
pub use num_core::bulk;
use num_core::bulk::{BulkError, BulkStatistics};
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
    /// The statistics options were refused before any row was calculated, for example a
    /// group number that is out of range. No output is written.
    Statistics(BulkError),
}
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                argument,
                expected,
                found,
            } => write!(f, "length of `{argument}` is {found}, expected {expected}"),
            Self::Statistics(e) => write!(f, "statistics refused: {e}"),
        }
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
///
/// # References
///
/// * Method: `docs/methods/batch.md#batch_kernel`.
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
fn shape(
    op: Op,
    a: &[f64],
    b: &[f64],
    p: Option<&[f64]>,
    out: usize,
    status: usize,
) -> Result<(), BatchError> {
    for (argument, found) in [(op.names().1, b.len())]
        .into_iter()
        .chain(p.map(|p| ("pressure", p.len())))
        .chain([("out", out), ("status", status)])
    {
        if found != a.len() {
            return Err(BatchError::LengthMismatch {
                argument,
                expected: a.len(),
                found,
            });
        }
    }
    Ok(())
}
fn code(op: Op, error: Error) -> i32 {
    let (a, b, _) = op.names();
    let position = if error.input() == a {
        1
    } else if error.input() == b {
        2
    } else if error.input() == "pressure" {
        3
    } else {
        0
    };
    let kind = match error.kind() {
        ErrorKind::OutOfRange => 1,
        ErrorKind::InconsistentInputs => 2,
        ErrorKind::NoConvergence => 3,
        ErrorKind::NonFinite => 4,
    };
    kind + 256 * position
}
fn error(op: Op, code: i32) -> Error {
    let kind = match code % 256 {
        1 => ErrorKind::OutOfRange,
        2 => ErrorKind::InconsistentInputs,
        3 => ErrorKind::NoConvergence,
        _ => ErrorKind::NonFinite,
    };
    let (a, b, _) = op.names();
    let input = match code / 256 {
        1 => a,
        2 => b,
        3 => "pressure",
        _ => "",
    };
    Error::new(kind, input)
}
fn run_values(
    op: Op,
    units: Units,
    a: &[f64],
    b: &[f64],
    p: Option<&[f64]>,
    out: &mut [f64],
    status: &mut [i32],
) -> Result<(), BatchError> {
    shape(op, a, b, p, out.len(), status.len())?;
    let s = match units {
        Units::Si => &system::SI,
        Units::Ip => &system::IP,
    };
    for ((((a, b), p), out), status) in a
        .chunks(BATCH_CHUNK)
        .zip(b.chunks(BATCH_CHUNK))
        .zip(p.unwrap_or(a).chunks(BATCH_CHUNK))
        .zip(out.chunks_mut(BATCH_CHUNK))
        .zip(status.chunks_mut(BATCH_CHUNK))
    {
        let (mut aa, mut bb, mut pp) = ([1.0; BATCH_CHUNK], [1.0; BATCH_CHUNK], [1.0; BATCH_CHUNK]);
        for (((((&a, &b), &p), aa), (bb, pp)), status) in a
            .iter()
            .zip(b)
            .zip(p)
            .zip(&mut aa)
            .zip(bb.iter_mut().zip(&mut pp))
            .zip(status.iter_mut())
        {
            let p = if matches!(op, Op::Volume | Op::Density) {
                p
            } else {
                1.0
            };
            *status = op.validate(s, a, b, p).err().map_or(0, |e| code(op, e));
            if *status == 0 {
                *aa = a;
                *bb = b;
                *pp = p;
            }
        }
        compute(op, s, &aa, &bb, &pp, out, status);
    }
    Ok(())
}
fn compute(
    op: Op,
    s: &System,
    a: &[f64],
    b: &[f64],
    p: &[f64],
    out: &mut [f64],
    status: &mut [i32],
) {
    let (mut w, mut t) = ([1.0; BATCH_CHUNK], [1.0; BATCH_CHUNK]);
    lanes::floor_hum_ratio(b, &mut w);
    lanes::absolute(a, s.zero_offset, &mut t);
    let (ca, lh, cv, es) = (s.cp_air, s.latent_heat, s.cp_vapour, s.enthalpy_scale);
    match op {
        Op::Enthalpy => lanes::enthalpy(a, &w, ca, lh, cv, es, out),
        Op::Temperature => lanes::t_from_enthalpy(a, &w, ca, lh, cv, es, out),
        Op::Volume | Op::Density => lanes::volume(&t, &w, p, s.r_da, s.pressure_factor, out),
        Op::DryDensity => lanes::dry_density(&t, b, s.r_da, s.pressure_factor, out),
        Op::Humidity => lanes::hum_ratio_from_pw(a, b, out),
    }
    if matches!(op, Op::Density) {
        for (&v, status) in out.iter().zip(status.iter_mut()) {
            if *status == 0 {
                *status = finite_result(v, "pressure")
                    .err()
                    .map_or(0, |e| code(op, e));
            }
        }
        lanes::density_from_volume(&w, out, &mut t);
        for (out, &v) in out.iter_mut().zip(&t) {
            *out = v;
        }
    }
    for (&v, status) in out.iter().zip(status.iter_mut()) {
        if *status == 0 {
            *status = finite_result(v, op.names().2)
                .err()
                .map_or(0, |e| code(op, e));
        }
    }
    if matches!(op, Op::Humidity) {
        lanes::floor_hum_ratio(out, &mut w);
        for (out, &v) in out.iter_mut().zip(&w) {
            *out = v;
        }
    }
    for (out, &status) in out.iter_mut().zip(status.iter()) {
        if status != 0 {
            *out = f64::NAN;
        }
    }
}
macro_rules! api {
    (@pressure) => { None };
    (@pressure $p:ident) => { Some($p) };
    (@example $p:ident) => { "&[101_325.0], " };
    ($op:ident => $name:ident, $values:ident($a:ident, $b:ident $(, $p:ident)?)) => {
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
            shape(Op::$op, $a, $b, pressure, out.len(), out.len())?;
            let (mut values, mut status) = ([0.0; BATCH_CHUNK], [0; BATCH_CHUNK]);
            for (((a, b), p), out) in $a.chunks(BATCH_CHUNK).zip($b.chunks(BATCH_CHUNK))
                .zip(pressure.unwrap_or($a).chunks(BATCH_CHUNK)).zip(out.chunks_mut(BATCH_CHUNK)) {
                let n = out.len();
                let values = values.get_mut(..n).unwrap_or(&mut []);
                let status = status.get_mut(..n).unwrap_or(&mut []);
                $values(units, a, b, $( { let $p = p; $p }, )? values, status)?;
                let _ = p;
                for ((out, &v), &status) in out.iter_mut().zip(values.iter()).zip(status.iter()) {
                    *out = if status == 0 { Ok(v) } else { Err(error(Op::$op, status)) };
                }
            }
            Ok(())
        }
        #[doc = concat!("Plain values and C-compatible lane statuses for [`", stringify!($name), "`].")]
        ///
        /// # Usage
        /// Inputs, units, ranges and sources follow the linked scalar function.
        /// Pass equal-length input, output and status slices; empty slices succeed.
        /// A successful lane has status 0. Failed lanes contain NaN and a code:
        /// kind (1 range, 2 inconsistent, 3 convergence, 4 nonfinite) plus
        /// 256 times the one-based input position, or kind alone for an unnamed input.
        ///
        /// # Errors
        /// Unequal lengths return `BatchError` before either output is written.
        ///
        /// # Examples
        /// ```
        /// use ricemath_psychro::batch::{self, Units};
        /// let (mut out, mut status) = ([0.0], [-1]);
        #[doc = concat!("batch::", stringify!($values), "(Units::Si, &[0.0], &[0.01], ", $(api!(@example $p),)? "&mut out, &mut status)?;")]
        /// assert_eq!(status, [0]);
        /// assert!(out[0].is_finite());
        /// # Ok::<(), batch::BatchError>(())
        /// ```
        ///
        /// # See also
        #[doc = concat!("[`", stringify!($name), "`] returns a `Result` per lane.")]
        pub fn $values(units: Units, $a: &[f64], $b: &[f64], $($p: &[f64],)? out: &mut [f64], status: &mut [i32]) -> Result<(), BatchError> {
            run_values(Op::$op, units, $a, $b, api!(@pressure $($p)?), out, status)
        }
    };
}
api!(Enthalpy => moist_air_enthalpy, moist_air_enthalpy_values(t_dry_bulb, hum_ratio));
api!(Temperature => t_dry_bulb_from_enthalpy_and_hum_ratio, t_dry_bulb_from_enthalpy_and_hum_ratio_values(enthalpy, hum_ratio));
api!(Volume => moist_air_volume, moist_air_volume_values(t_dry_bulb, hum_ratio, pressure));
api!(Density => moist_air_density, moist_air_density_values(t_dry_bulb, hum_ratio, pressure));
api!(DryDensity => dry_air_density, dry_air_density_values(t_dry_bulb, pressure));
api!(Humidity => hum_ratio_from_vap_pres, hum_ratio_from_vap_pres_values(vap_pres, pressure));
/// The optional stored columns of a call with statistics. `Default` stores nothing: the call then
/// uses a small buffer on the stack, with no allocation.
#[derive(Debug, Default)]
pub struct Store<'a> {
    /// The result column, or `None` when only its statistics are wanted.
    pub out: Option<&'a mut [f64]>,
    /// The status codes, or `None`; the codes are those of the plain `_values` call.
    pub status: Option<&'a mut [i32]>,
}
/// Calculates one operation in chunks of [`BATCH_CHUNK`] rows and records each row in `stats`.
/// The calculation itself is [`run_values`], so the values and status codes are those of the
/// plain call. A missing `out` or `status` column uses a stack buffer.
fn run_stats(
    op: Op,
    units: Units,
    (a, b, p): (&[f64], &[f64], Option<&[f64]>),
    Store {
        mut out,
        mut status,
    }: Store<'_>,
    first_row: u64,
    stats: &mut BulkStatistics<'_, '_>,
) -> Result<(), BatchError> {
    shape(
        op,
        a,
        b,
        p,
        out.as_deref().map_or(a.len(), <[f64]>::len),
        status.as_deref().map_or(a.len(), <[i32]>::len),
    )?;
    stats.check().map_err(BatchError::Statistics)?;
    let rows = u64::try_from(a.len()).unwrap_or(u64::MAX);
    let last =
        first_row
            .checked_add(rows)
            .ok_or(BatchError::Statistics(BulkError::RowOutOfRange {
                row: first_row,
            }))?;
    if let Some(group_count) = stats
        .groups
        .as_ref()
        .map(|g| u64::try_from(g.ids.len()).unwrap_or(0))
        .filter(|&group_count| group_count < last)
    {
        return Err(BatchError::Statistics(BulkError::RowOutOfRange {
            row: group_count.max(first_row),
        }));
    }
    let (mut values, mut codes) = ([0.0; BATCH_CHUNK], [0; BATCH_CHUNK]);
    let mut start = 0;
    while start < a.len() {
        let end = (start + BATCH_CHUNK).min(a.len());
        let n = end - start;
        let v = match out.as_deref_mut() {
            Some(o) => o.get_mut(start..end).unwrap_or(&mut []),
            None => values.get_mut(..n).unwrap_or(&mut []),
        };
        let c = match status.as_deref_mut() {
            Some(s) => s.get_mut(start..end).unwrap_or(&mut []),
            None => codes.get_mut(..n).unwrap_or(&mut []),
        };
        run_values(
            op,
            units,
            a.get(start..end).unwrap_or(&[]),
            b.get(start..end).unwrap_or(&[]),
            p.map(|p| p.get(start..end).unwrap_or(&[])),
            v,
            c,
        )?;
        for (k, (&value, &code)) in v.iter().zip(c.iter()).enumerate() {
            let row = first_row.saturating_add(u64::try_from(start + k).unwrap_or(u64::MAX));
            stats
                .record(row, (code == 0).then_some(value))
                .map_err(BatchError::Statistics)?;
        }
        start = end;
    }
    Ok(())
}
macro_rules! stats_api {
    (@example $p:ident) => { "&[101_325.0, 101_325.0], " };
    ($op:ident => $name:ident, $fname:ident($a:ident, $b:ident $(, $p:ident)?)) => {
        #[doc = concat!("Like [`", stringify!($name), "`], and gives statistics of the results in the same pass.")]
        ///
        /// # Usage
        /// The values and status codes are those of the plain `_values` call, which this function
        /// runs for each chunk of rows. `store.out` and `store.status` are optional: with `None` the column
        /// is not stored and a small buffer on the stack is used, with no allocation. `first_row`
        /// is the row number of the first lane, so that a file read in chunks has correct row
        /// numbers and the same `stats` continue over the chunks. With groups, `ids` holds one
        /// number for each row of the whole file, and row `r` uses `ids[r]`.
        ///
        /// The statistics describe the results of the formula, not the uncertainty of the
        /// inputs. A failed row is counted and left out of the mean, the extreme values, the
        /// limits and the histogram. A percentile from a histogram is a range between two bin
        /// edges.
        ///
        /// # See also
        /// [`bulk::BulkStatistics`] holds the parts that are asked for.
        ///
        /// # Errors
        /// Returns [`BatchError`] on unequal lengths or on refused statistics options; both are
        /// checked before the first row, so nothing is written.
        ///
        /// # Examples
        /// ```
        /// use ricemath_psychro::batch::{self, Units};
        /// use ricemath_psychro::batch::Store;
        /// use ricemath_psychro::batch::bulk::{BulkStatistics, RunningSummary};
        /// let mut sum = RunningSummary::new();
        /// let mut stats = BulkStatistics { summary: Some(&mut sum), ..Default::default() };
        #[doc = concat!("batch::", stringify!($fname), "(Units::Si, &[0.0, f64::NAN], &[0.01, 0.01], ", $(stats_api!(@example $p),)? "Store::default(), 0, &mut stats)?;")]
        /// assert_eq!((sum.count(), sum.failed()), (1, 1));
        /// # Ok::<(), batch::BatchError>(())
        /// ```
        ///
        /// # References
        /// - Welford, B. P. (1962). Note on a Method for Calculating Corrected Sums of Squares and
        ///   Products. Technometrics 4(3), 419-420. doi:10.1080/00401706.1962.10490022.
        ///   Locator: missing. Read: none. Cited for the one-value update of the mean and of the
        ///   sum of squares.
        /// - Chan, T. F., Golub, G. H. and `LeVeque`, R. J. (1983). Algorithms for Computing the
        ///   Sample Variance: Analysis and Recommendations. The American Statistician 37(3),
        ///   242-247. doi:10.1080/00031305.1983.10483115. Locator: missing. Read: none. Cited for
        ///   the pairwise merge of two parts.
        ///
        /// The code of both methods is in the shared number crate (`num_core::bulk`), whose
        /// documents hold the derivation. This function adds no method of its own.
        pub fn $fname(units: Units, $a: &[f64], $b: &[f64], $($p: &[f64],)? store: Store<'_>, first_row: u64, stats: &mut BulkStatistics<'_, '_>) -> Result<(), BatchError> {
            run_stats(Op::$op, units, ($a, $b, api!(@pressure $($p)?)), store, first_row, stats)
        }
    };
}
stats_api!(Enthalpy => moist_air_enthalpy_values, moist_air_enthalpy_values_stats(t_dry_bulb, hum_ratio));
stats_api!(Temperature => t_dry_bulb_from_enthalpy_and_hum_ratio_values, t_dry_bulb_from_enthalpy_and_hum_ratio_values_stats(enthalpy, hum_ratio));
stats_api!(Volume => moist_air_volume_values, moist_air_volume_values_stats(t_dry_bulb, hum_ratio, pressure));
stats_api!(Density => moist_air_density_values, moist_air_density_values_stats(t_dry_bulb, hum_ratio, pressure));
stats_api!(DryDensity => dry_air_density_values, dry_air_density_values_stats(t_dry_bulb, pressure));
stats_api!(Humidity => hum_ratio_from_vap_pres_values, hum_ratio_from_vap_pres_values_stats(vap_pres, pressure));
