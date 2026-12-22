//! Numbers with an uncertainty: the `_u` functions and their `_propagate` forms.
//!
//! A plain call such as [`crate::si::sat_vap_pres`] is not changed by this module. The `_u` form
//! of each scalar function takes one [`Measured`] (value and standard deviation) for each input,
//! in the order of the plain function, and returns the value of the plain function with its
//! standard deviation.
//!
//! The variance of a result is the sum over `i` and `j` of `g[i] g[j] u[i] u[j] r[i][j]`: `g` are
//! the exact partial derivatives (forward-mode derivatives written beside the formulas of
//! `system.rs`, no finite differences), `u` the standard deviations and `r` the correlation
//! matrix (the identity when none is given). A standard deviation of 0 is an exact input.
//!
//! # Seams
//!
//! A *seam* is a place where the formula changes. When the nominal point is within 2 standard
//! deviations of a seam, the module calculates the step `s` of the output across the seam and
//! the standard deviation `u` that the full gradient of each side gives (`u` is the largest).
//! A *corner* (`s <= 0.01 u`) returns `u + s` and the `near_limit` warning. A *jump* makes that
//! output unavailable, with a reason; the other outputs stay normal.
//!
//! # Examples
//!
//! ```
//! use ricemath_psychro::{si, Measured};
//! let t = Measured::new(25.0, 0.2)?;
//! let rh = Measured::new(0.5, 0.02)?;
//! let pw = si::vap_pres_from_rel_hum_u(t, rh)?;
//! assert_eq!(pw.value, si::vap_pres_from_rel_hum(25.0, 0.5)?);
//! assert!(pw.std_dev > 0.0);
//! # Ok::<(), ricemath_psychro::UncertainError>(())
//! ```

use crate::error::Error;
use crate::math;
use crate::system::{LnPws, MIN_HUM_RATIO, MOLAR_MASS_RATIO, System, VOLUME_FACTOR, WetBulbSet};
use core::fmt;

// ---- public types ------------------------------------------------------------------------------

mod sealed {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A number type of the uncertain API: `f32` or `f64`. The `f32` forms calculate in `f64` and
/// round once at the end.
pub trait Real: Copy + fmt::Display + fmt::Debug + PartialEq + sealed::Sealed {
    /// Widen to `f64`.
    fn to_f64(self) -> f64;
    /// Round once from `f64`.
    fn from_f64(value: f64) -> Self;
}
impl Real for f64 {
    fn to_f64(self) -> f64 {
        self
    }
    fn from_f64(value: f64) -> Self {
        value
    }
}
impl Real for f32 {
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    fn from_f64(value: f64) -> Self {
        crate::single_precision::round_to_f32(value)
    }
}

/// A measured number: a value and its standard deviation (same unit; for a temperature the
/// standard deviation is a difference).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Real> Measured<T> {
    /// A measured number. The standard deviation must be finite and not negative.
    ///
    /// # Usage
    ///
    /// Use it for each input of a `_u` function: the value and its standard deviation.
    ///
    /// # Errors
    ///
    /// [`crate::UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::Measured;
    /// let t = Measured::new(25.0, 0.2)?;
    /// assert_eq!(t.value(), 25.0);
    /// assert!(Measured::new(25.0, -1.0).is_err());
    /// # Ok::<(), ricemath_psychro::UncertainError>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::exact`]: an input without uncertainty.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        check_std_dev("", std_dev.to_f64())?;
        Ok(Self { value, std_dev })
    }

    /// An exact number (standard deviation 0).
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty, such as a fixed pressure.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::Measured;
    /// assert_eq!(Measured::exact(101_325.0).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::new`]: a number with a standard deviation.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::from_f64(0.0),
        }
    }

    /// The nominal value.
    ///
    /// # Usage
    ///
    /// Read the value that was given to [`Measured::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::Measured;
    /// assert_eq!(Measured::exact(1.5).value(), 1.5);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::std_dev`]: the standard deviation.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the standard deviation that was given to [`Measured::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::Measured;
    /// assert_eq!(Measured::exact(1.5).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::value`]: the nominal value.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// What a warning is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// Nominal +/- 2 standard deviations of an input leaves its range, or the nominal point is
    /// within 2 standard deviations of a seam (a corner).
    NearLimit,
}

/// A warning on a result. It names the input, or the seam, that is near.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of the warning.
    pub kind: WarningKind,
    /// The name of the input (or of the seam) that is near its limit.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}

/// A result with an uncertainty.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value; its bits are those of the plain function.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
    /// The `near_limit` warning, when there is one. It is never silent.
    pub warning: Option<Warning>,
}

impl<T: Real> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that is not available, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why the output is not available.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

#[cfg(feature = "std")]
impl core::error::Error for Unavailable {}

/// One output of a function with more outputs: available, or unavailable with a reason.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The state of moist air with an uncertainty for each field (see [`crate::MoistAir`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoistAirU<T> {
    /// Humidity ratio.
    pub hum_ratio: Field<T>,
    /// Wet-bulb temperature.
    pub t_wet_bulb: Field<T>,
    /// Dew-point temperature.
    pub t_dew_point: Field<T>,
    /// Relative humidity.
    pub rel_hum: Field<T>,
    /// Vapour pressure.
    pub vap_pres: Field<T>,
    /// Enthalpy of the moist air.
    pub moist_air_enthalpy: Field<T>,
    /// Specific volume of the moist air.
    pub moist_air_volume: Field<T>,
    /// Degree of saturation.
    pub degree_of_saturation: Field<T>,
}

/// The error of an uncertain call. A plain error type has no new variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// The plain call fails with this error (same error as the plain function).
    Plain(Error),
    /// A standard deviation is negative, infinite or NaN (`input` is empty for [`Measured::new`]).
    BadStdDev {
        /// The input, or an empty text.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not positive
    /// semidefinite.
    BadCorrelation {
        /// Which rule failed.
        reason: &'static str,
    },
    /// A function with one output has no output left.
    Unavailable(Unavailable),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plain(e) => write!(f, "{e}"),
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` call: the output and the gradient (partial derivatives of the
/// value with respect to each input, in the order of the plain function).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivatives. At a corner they are multiplied by `(u + s) / u`, so that the
    /// gradient and the standard deviation agree.
    pub gradient: [T; N],
}

/// The result of a `_propagate` call of a `calc_from_*` function.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoistAirPropagated<T> {
    /// The state.
    pub state: MoistAirU<T>,
    /// The gradient of each field (order of the fields of [`MoistAirU`]); zeros when the field is
    /// unavailable.
    pub gradient: [[T; 3]; 8],
}

fn check_std_dev(input: &'static str, std_dev: f64) -> Result<(), UncertainError> {
    if std_dev.is_finite() && std_dev >= 0.0 {
        Ok(())
    } else {
        Err(UncertainError::BadStdDev { input })
    }
}

// ---- forward-mode derivatives ------------------------------------------------------------------

/// A value with its gradient with respect to the (at most 3) inputs.
#[derive(Clone, Copy)]
struct D {
    v: f64,
    g: [f64; 3],
}

impl D {
    const fn c(v: f64) -> Self {
        Self { v, g: [0.0; 3] }
    }
    fn var(v: f64, i: usize) -> Self {
        let g = core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 });
        Self { v, g }
    }
    fn map(self, v: f64, slope: f64) -> Self {
        Self {
            v,
            g: [self.g[0] * slope, self.g[1] * slope, self.g[2] * slope],
        }
    }
    fn exp_d(self) -> Self {
        let e = math::exp(self.v);
        self.map(e, e)
    }
    fn ln_d(self) -> Self {
        self.map(math::ln(self.v), 1.0 / self.v)
    }
    fn pow_d(self, e: f64) -> Self {
        self.map(math::pow(self.v, e), e * math::pow(self.v, e - 1.0))
    }
}

macro_rules! dual_ops {
    ($tr:ident, $f:ident, |$a:ident, $b:ident| $val:expr, |$ga:ident, $gb:ident| $grad:expr) => {
        impl core::ops::$tr<D> for D {
            type Output = D;
            fn $f(self, rhs: D) -> D {
                let ($a, $b) = (self.v, rhs.v);
                let v = $val;
                let mut g = [0.0; 3];
                for ((out, $ga), $gb) in g.iter_mut().zip(self.g).zip(rhs.g) {
                    *out = $grad;
                }
                D { v, g }
            }
        }
        impl core::ops::$tr<f64> for D {
            type Output = D;
            fn $f(self, rhs: f64) -> D {
                core::ops::$tr::$f(self, D::c(rhs))
            }
        }
        impl core::ops::$tr<D> for f64 {
            type Output = D;
            fn $f(self, rhs: D) -> D {
                core::ops::$tr::$f(D::c(self), rhs)
            }
        }
    };
}
dual_ops!(Add, add, |a, b| a + b, |ga, gb| ga + gb);
dual_ops!(Sub, sub, |a, b| a - b, |ga, gb| ga - gb);
dual_ops!(Mul, mul, |a, b| a * b, |ga, gb| ga * b + a * gb);
dual_ops!(Div, div, |a, b| a / b, |ga, gb| (ga * b - a * gb) / (b * b));

impl core::ops::Neg for D {
    type Output = D;
    fn neg(self) -> D {
        self.map(-self.v, -1.0)
    }
}

fn abs(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

fn sigma(cov: &[[f64; 3]; 3], g: &[f64; 3]) -> f64 {
    let mut s = 0.0;
    for (&gi, row) in g.iter().zip(cov) {
        for (&gj, &cij) in g.iter().zip(row) {
            s += gi * gj * cij;
        }
    }
    math::pow(s.max(0.0), 0.5)
}

// ---- seams -------------------------------------------------------------------------------------

const MAX_SITES: usize = 6;

#[derive(Clone, Copy)]
struct Site {
    q: D,
    th: f64,
    name: &'static str,
}

/// The state of one evaluation: the covariance of the inputs, the sides that are forced, and the
/// branch points that the evaluation met.
struct Ctx {
    cov: [[f64; 3]; 3],
    forced: [Option<bool>; MAX_SITES],
    sites: [Site; MAX_SITES],
    n: usize,
    notes: [Site; MAX_SITES],
    nn: usize,
}

impl Ctx {
    fn new(cov: [[f64; 3]; 3]) -> Self {
        let s = Site {
            q: D::c(0.0),
            th: 0.0,
            name: "",
        };
        Self {
            cov,
            forced: [None; MAX_SITES],
            sites: [s; MAX_SITES],
            n: 0,
            notes: [s; MAX_SITES],
            nn: 0,
        }
    }

    /// A place where the formula changes. `true` is the side with `q >= th`.
    fn branch(&mut self, q: D, th: f64, name: &'static str) -> bool {
        let natural = q.v >= th;
        if self.n >= MAX_SITES {
            return natural;
        }
        let k = self.n;
        self.n += 1;
        if let Some(site) = self.sites.get_mut(k) {
            *site = Site { q, th, name };
        }
        self.forced.get(k).copied().flatten().unwrap_or(natural)
    }

    /// A place where the value is continuous and the slope used is that of one side only: it
    /// gives a warning, and nothing else.
    fn note(&mut self, q: D, th: f64, name: &'static str) {
        if let Some(note) = self.notes.get_mut(self.nn) {
            *note = Site { q, th, name };
            self.nn += 1;
        }
    }

    fn sigma(&self, q: &D) -> f64 {
        sigma(&self.cov, &q.g)
    }
}

type Res = Result<D, &'static str>;

// ---- the formulas, with derivatives --------------------------------------------------------------

const ICE_WATER: &str = "ice/water saturation pressure at the triple point";
const DEW_LIMIT: &str = "dew point limited to the dry bulb";
const WET_BULB_FREEZING: &str = "wet-bulb equation at freezing";
const FLOOR: &str = "hum_ratio floor";

fn ln_pws_d(c: &LnPws, t: D) -> D {
    let poly = t * (c.linear + t * (c.square + t * (c.cube + t * c.fourth)));
    c.inverse / t + c.constant + poly + c.log * t.ln_d()
}

/// Saturation pressure on a fixed side of the triple point.
fn pws_fixed(sys: &System, t: D, upper: bool) -> D {
    let c = if upper { &sys.water } else { &sys.ice };
    ln_pws_d(c, t + sys.zero_offset).exp_d()
}

/// Saturation pressure; the triple point is a seam.
fn pws_d(sys: &System, t: D, ctx: &mut Ctx) -> D {
    let upper = ctx.branch(t, sys.t_triple, ICE_WATER);
    pws_fixed(sys, t, upper)
}

fn floor_plain(w: D) -> D {
    D {
        v: w.v.max(MIN_HUM_RATIO),
        g: w.g,
    }
}

/// The floor keeps the slope of the value without the floor.
fn floor_d(w: D, ctx: &mut Ctx) -> D {
    ctx.note(w, MIN_HUM_RATIO, FLOOR);
    floor_plain(w)
}

fn w_from_pw(pw: D, p: D, ctx: &mut Ctx) -> D {
    floor_d(MOLAR_MASS_RATIO * pw / (p - pw), ctx)
}

fn pw_from_w(w: D, p: D, ctx: &mut Ctx) -> D {
    let w = floor_d(w, ctx);
    p * w / (MOLAR_MASS_RATIO + w)
}

/// The dew point by the implicit derivative of `pws(t) = pw` (never a derivative of the loop).
fn dew_raw(sys: &System, pw: D, ctx: &mut Ctx) -> Result<D, Error> {
    let t0 = sys.dew_point_from_pw(sys.t_max, pw.v, "vap_pres")?;
    let slope = |upper: bool, t: f64| pws_fixed(sys, D::var(t, 0), upper).g[0];
    let nat = t0 >= sys.t_triple;
    let q = pw.map(t0, 1.0 / slope(nat, t0));
    let upper = ctx.branch(q, sys.t_triple, ICE_WATER);
    if upper == nat {
        return Ok(q);
    }
    let mut t = t0;
    for _ in 0..8 {
        let f = pws_fixed(sys, D::var(t, 0), upper);
        t -= (f.v - pw.v) / f.g[0];
    }
    Ok(pw.map(t, 1.0 / slope(upper, t)))
}

fn dew_limited(sys: &System, td: D, pw: D, ctx: &mut Ctx) -> Result<D, Error> {
    let raw = dew_raw(sys, pw, ctx)?;
    // A dew point above the dry bulb is the dry bulb.
    Ok(if ctx.branch(raw - td, 0.0, DEW_LIMIT) {
        td
    } else {
        raw
    })
}

fn wb_formula(sys: &System, td: D, twb: D, wsat: D, upper: bool) -> D {
    let k: &WetBulbSet = if upper {
        &sys.wet_bulb_above
    } else {
        &sys.wet_bulb_below
    };
    let den = k.a + k.d * td - k.e * twb;
    let num = (k.a - k.b * twb) * wsat - k.c * (td - twb);
    floor_plain(num / den)
}

fn wb_forward(sys: &System, td: D, twb: D, p: D, ctx: &mut Ctx) -> D {
    let pws = pws_d(sys, twb, ctx);
    let wsat = w_from_pw(pws, p, ctx);
    let upper = ctx.branch(twb, sys.t_freeze, WET_BULB_FREEZING);
    wb_formula(sys, td, twb, wsat, upper)
}

/// Wet-bulb equation on a fixed side, with the saturation pressure of the natural side.
fn wb_fixed(sys: &System, td: D, twb: D, p: D, upper: bool) -> D {
    let pws = pws_fixed(sys, twb, twb.v >= sys.t_triple);
    let wsat = floor_plain(MOLAR_MASS_RATIO * pws / (p - pws));
    wb_formula(sys, td, twb, wsat, upper)
}

/// The wet bulb from the humidity ratio, by the implicit derivative of the wet-bulb equation.
fn wb_inverse(sys: &System, td: D, w: D, p: D, ctx: &mut Ctx) -> Result<Res, Error> {
    let t0 = sys.t_wet_bulb_from_hum_ratio(td.v, w.v, p.v)?;
    // The two sets of constants do not meet at freezing: between their two values at the freezing
    // point there are two wet bulbs, so the wet bulb is not available there.
    let at = |upper| wb_fixed(sys, D::c(td.v), D::c(sys.t_freeze), D::c(p.v), upper).v;
    let (a, b) = (at(true), at(false));
    let (lo, hi) = (a.min(b), a.max(b));
    let s2 = 2.0 * ctx.sigma(&w);
    if w.v + s2 >= lo && w.v - s2 <= hi {
        return Ok(Err(
            "the humidity ratio is in or near the band where two wet bulbs fit (freezing)",
        ));
    }
    let f = wb_fixed(
        sys,
        D::var(td.v, 0),
        D::var(t0, 1),
        D::var(p.v, 2),
        t0 >= sys.t_freeze,
    );
    let mut g = [0.0; 3];
    for (((gi, wg), tdg), pg) in g.iter_mut().zip(w.g).zip(td.g).zip(p.g) {
        *gi = (wg - f.g[0] * tdg - f.g[2] * pg) / f.g[1];
    }
    Ok(Ok(D { v: t0, g }))
}

fn enthalpy(sys: &System, t: D, w: D) -> D {
    sys.enthalpy_scale * (sys.cp_air * t + w * (sys.latent_heat + sys.cp_vapour * t))
}

fn volume(sys: &System, t: D, w: D, p: D) -> D {
    sys.r_da * (t + sys.zero_offset) * (1.0 + VOLUME_FACTOR * w) / (sys.pressure_factor * p)
}

fn scale_height(sys: &System, z: D, t: D) -> D {
    sys.scale_height_r * (t + sys.lapse_half * z / 2.0 + sys.zero_offset) / sys.scale_height_g
}

type Out = [Res; 8];

fn one(d: D) -> Out {
    let mut o = [Err("not an output"); 8];
    o[0] = Ok(d);
    o
}

/// Evaluate one function: values and gradients of all its outputs.
fn eval(sys: &System, name: &str, x: [f64; 3], ctx: &mut Ctx) -> Result<Out, Error> {
    let v = [D::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2)];
    let (a, b, c) = (v[0], v[1], v[2]);
    Ok(match name {
        "sat_vap_pres" | "vap_pres_from_t_dew_point" => one(pws_d(sys, a, ctx)),
        "vap_pres_from_rel_hum" => one(b * pws_d(sys, a, ctx)),
        "rel_hum_from_vap_pres" => one(b / pws_d(sys, a, ctx)),
        "t_dew_point_from_vap_pres" => one(dew_limited(sys, a, b, ctx)?),
        "rel_hum_from_t_dew_point" => {
            let pt = pws_d(sys, a, ctx);
            one(pws_d(sys, b, ctx) / pt)
        }
        "t_dew_point_from_rel_hum" => {
            let pt = pws_d(sys, a, ctx);
            one(dew_limited(sys, a, b * pt, ctx)?)
        }
        "hum_ratio_from_vap_pres" => one(w_from_pw(a, b, ctx)),
        "vap_pres_from_hum_ratio" => one(pw_from_w(a, b, ctx)),
        "hum_ratio_from_rel_hum" => {
            let pt = pws_d(sys, a, ctx);
            one(w_from_pw(b * pt, c, ctx))
        }
        "rel_hum_from_hum_ratio" => {
            let pw = pw_from_w(b, c, ctx);
            one(pw / pws_d(sys, a, ctx))
        }
        "hum_ratio_from_t_dew_point" | "sat_hum_ratio" => {
            let pd = pws_d(sys, a, ctx);
            one(w_from_pw(pd, b, ctx))
        }
        "t_dew_point_from_hum_ratio" => {
            let pw = pw_from_w(b, c, ctx);
            one(dew_limited(sys, a, pw, ctx)?)
        }
        "specific_hum_from_hum_ratio" => {
            let w = floor_d(a, ctx);
            one(w / (1.0 + w))
        }
        "hum_ratio_from_specific_hum" => one(floor_d(a / (1.0 - a), ctx)),
        "hum_ratio_from_t_wet_bulb" => one(wb_forward(sys, a, b, c, ctx)),
        "t_wet_bulb_from_hum_ratio" | "t_wet_bulb_from_t_dew_point" | "t_wet_bulb_from_rel_hum" => {
            wet_bulb_output(sys, name, [a, b, c], ctx)?
        }
        "rel_hum_from_t_wet_bulb" => {
            let w = wb_forward(sys, a, b, c, ctx);
            let pw = pw_from_w(w, c, ctx);
            one(pw / pws_d(sys, a, ctx))
        }
        "t_dew_point_from_t_wet_bulb" => {
            let w = wb_forward(sys, a, b, c, ctx);
            let pw = pw_from_w(w, c, ctx);
            one(dew_limited(sys, a, pw, ctx)?)
        }
        "sat_air_enthalpy" => {
            let pt = pws_d(sys, a, ctx);
            let ws = w_from_pw(pt, b, ctx);
            one(enthalpy(sys, a, ws))
        }
        "degree_of_saturation" => {
            let pt = pws_d(sys, a, ctx);
            let ws = w_from_pw(pt, c, ctx);
            one(floor_d(b, ctx) / ws)
        }
        "vapor_pressure_deficit" => {
            let pt = pws_d(sys, a, ctx);
            let pw = pw_from_w(b, c, ctx);
            one(pt * (1.0 - pw / pt))
        }
        _ => return eval_thermal(sys, name, [a, b, c], ctx),
    })
}

fn wet_bulb_output(
    sys: &System,
    name: &str,
    [a, b, c]: [D; 3],
    ctx: &mut Ctx,
) -> Result<Out, Error> {
    let w = match name {
        "t_wet_bulb_from_t_dew_point" => {
            let pd = pws_d(sys, b, ctx);
            w_from_pw(pd, c, ctx)
        }
        "t_wet_bulb_from_rel_hum" => {
            let pt = pws_d(sys, a, ctx);
            w_from_pw(b * pt, c, ctx)
        }
        _ => b,
    };
    let mut o = one(D::c(0.0));
    o[0] = wb_inverse(sys, a, w, c, ctx)?;
    Ok(o)
}

/// Thermal, volume and atmosphere formulas share the same dual-number inputs.
fn eval_thermal(sys: &System, name: &str, [a, b, c]: [D; 3], ctx: &mut Ctx) -> Result<Out, Error> {
    Ok(match name {
        "dry_air_enthalpy" => one(sys.enthalpy_scale * sys.cp_air * a),
        "dry_air_volume" => one(sys.r_da * (a + sys.zero_offset) / (sys.pressure_factor * b)),
        "dry_air_density" => one(sys.pressure_factor * b / (sys.r_da * (a + sys.zero_offset))),
        "moist_air_enthalpy" => {
            let w = floor_d(b, ctx);
            one(enthalpy(sys, a, w))
        }
        "t_dry_bulb_from_enthalpy_and_hum_ratio" => {
            let w = floor_d(b, ctx);
            one((a / sys.enthalpy_scale - sys.latent_heat * w) / (sys.cp_air + sys.cp_vapour * w))
        }
        "hum_ratio_from_enthalpy_and_t_dry_bulb" => one(floor_d(
            (a / sys.enthalpy_scale - sys.cp_air * b) / (sys.latent_heat + sys.cp_vapour * b),
            ctx,
        )),
        "moist_air_volume" => {
            let w = floor_d(b, ctx);
            one(volume(sys, a, w, c))
        }
        "t_dry_bulb_from_moist_air_volume_and_hum_ratio" => {
            let w = floor_d(b, ctx);
            one(
                a * sys.pressure_factor * c / (sys.r_da * (1.0 + VOLUME_FACTOR * w))
                    - sys.zero_offset,
            )
        }
        "moist_air_density" => {
            let w = floor_d(b, ctx);
            one((1.0 + w) / volume(sys, a, w, c))
        }
        "standard_atm_pressure" => {
            one(sys.std_pressure_0 * (1.0 - sys.std_pressure_k * a).pow_d(5.2559))
        }
        "standard_atm_temperature" => one(sys.std_temperature_0 - sys.std_temperature_k * a),
        "sea_level_pressure" => one(a * (b / scale_height(sys, b, c)).exp_d()),
        "station_pressure" => one(a / (b / scale_height(sys, b, c)).exp_d()),
        "t_kelvin_from_t_celsius" | "t_rankine_from_t_fahrenheit" => one(a + sys.zero_offset),
        "t_celsius_from_t_kelvin" | "t_fahrenheit_from_t_rankine" => one(a - sys.zero_offset),
        "calc_from_rel_hum" | "calc_from_t_dew_point" | "calc_from_t_wet_bulb" => {
            calc(sys, name, a, b, c, ctx)?
        }
        _ => return Err(Error::new(crate::ErrorKind::OutOfRange, "function")),
    })
}

/// The three `calc_from_*` functions. Each saturation pressure is used once, so that both sides
/// of a seam are never mixed.
fn calc(sys: &System, name: &str, t: D, m: D, p: D, ctx: &mut Ctx) -> Result<Out, Error> {
    let pws_t = pws_d(sys, t, ctx);
    let mut o = [Err("not an output"); 8];
    let w;
    match name {
        "calc_from_rel_hum" => {
            w = w_from_pw(m * pws_t, p, ctx);
            o[1] = wb_inverse(sys, t, w, p, ctx)?;
            let pw = pw_from_w(w, p, ctx);
            o[2] = Ok(dew_limited(sys, t, pw, ctx)?);
            o[3] = Ok(m);
        }
        "calc_from_t_dew_point" => {
            let pd = pws_d(sys, m, ctx);
            w = w_from_pw(pd, p, ctx);
            o[1] = wb_inverse(sys, t, w, p, ctx)?;
            o[2] = Ok(m);
            let pw = pw_from_w(w, p, ctx);
            o[3] = Ok(pw / pws_t);
        }
        _ => {
            w = wb_forward(sys, t, m, p, ctx);
            o[1] = Ok(m);
            let pw = pw_from_w(w, p, ctx);
            o[2] = Ok(dew_limited(sys, t, pw, ctx)?);
            o[3] = Ok(pw / pws_t);
        }
    }
    let pw = pw_from_w(w, p, ctx);
    let ws = w_from_pw(pws_t, p, ctx);
    let wf = floor_plain(w);
    o[0] = Ok(w);
    o[4] = Ok(pw);
    o[5] = Ok(enthalpy(sys, t, wf));
    o[6] = Ok(volume(sys, t, wf, p));
    o[7] = Ok(wf / ws);
    Ok(o)
}

// ---- analysis ----------------------------------------------------------------------------------

/// The range of an input, by its name; `None` for no limit.
fn range(sys: &System, name: &str) -> (f64, f64) {
    match name {
        "t_dry_bulb" | "t_dew_point" | "t_wet_bulb" => (sys.t_min, sys.t_max),
        "rel_hum" | "specific_hum" => (0.0, 1.0),
        "hum_ratio" | "vap_pres" | "pressure" | "station_pressure" | "sea_level_pressure" => {
            (0.0, f64::INFINITY)
        }
        _ => (f64::NEG_INFINITY, f64::INFINITY),
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Outcome {
    pub(crate) std_dev: f64,
    pub(crate) gradient: [f64; 3],
    pub(crate) warning: Option<Warning>,
}

pub(crate) type Analysis = [Result<Outcome, &'static str>; 8];

fn cov_from(sd: &[f64], corr: Option<&[[f64; 3]; 3]>) -> [[f64; 3]; 3] {
    let mut cov = [[0.0; 3]; 3];
    for (i, (row, &si)) in cov.iter_mut().zip(sd).enumerate() {
        for (j, (cell, &sj)) in row.iter_mut().zip(sd).enumerate() {
            let r = corr.map_or_else(
                || if i == j { 1.0 } else { 0.0 },
                |r| r.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0),
            );
            *cell = si * sj * r;
        }
    }
    cov
}

/// Refuse a matrix that is not symmetric, has a diagonal other than 1, or is not positive
/// semidefinite (every principal minor is at least 0, within 1e-12).
pub(crate) fn check_correlation(r: &[[f64; 3]; 3], n: usize) -> Result<(), UncertainError> {
    const TOL: f64 = 1e-12;
    let psd = |reason| UncertainError::BadCorrelation { reason };
    for (i, row) in r.iter().enumerate().take(n) {
        if row
            .get(i)
            .is_none_or(|d| !d.is_finite() || abs(d - 1.0) > TOL)
        {
            return Err(psd("has a diagonal other than 1"));
        }
        for (j, &entry) in row.iter().enumerate().take(i) {
            let transpose = r
                .get(j)
                .and_then(|other| other.get(i))
                .copied()
                .unwrap_or(f64::NAN);
            if !entry.is_finite() || !transpose.is_finite() || abs(entry - transpose) > TOL {
                return Err(psd("is not symmetric"));
            }
            if 1.0 - entry * entry < -TOL {
                return Err(psd("is not positive semidefinite"));
            }
        }
    }
    if n == 3 {
        let det = r[0][0] * (r[1][1] * r[2][2] - r[1][2] * r[2][1])
            - r[0][1] * (r[1][0] * r[2][2] - r[1][2] * r[2][0])
            + r[0][2] * (r[1][0] * r[2][1] - r[1][1] * r[2][0]);
        if det < -TOL {
            return Err(psd("is not positive semidefinite"));
        }
    }
    Ok(())
}

/// Nearby seams retain their evaluation index so each side can be forced independently.
struct Neighborhood {
    sites: [Option<(usize, Site)>; MAX_SITES],
    len: usize,
}

impl Neighborhood {
    fn new(ctx: &Ctx) -> Self {
        let mut sites = [None; MAX_SITES];
        let mut len = 0;
        let nearby = ctx
            .sites
            .iter()
            .copied()
            .enumerate()
            .take(ctx.n)
            .filter(|(_, s)| {
                let sg = ctx.sigma(&s.q);
                sg > 0.0 && abs(s.q.v - s.th) <= 2.0 * sg
            });
        for (slot, site) in sites.iter_mut().zip(nearby) {
            *slot = Some(site);
            len += 1;
        }
        Self { sites, len }
    }

    fn iter(&self) -> impl Iterator<Item = &(usize, Site)> {
        self.sites.iter().flatten()
    }

    fn warning(&self) -> Option<Warning> {
        self.iter().next().map(|(_, site)| Warning {
            kind: WarningKind::NearLimit,
            input: site.name,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Sides {
    std_dev: f64,
    gradient: [f64; 3],
    changed: bool,
}

/// Fold combinations into each output's largest full-gradient uncertainty, without allocation.
fn combinations(
    sys: &System,
    name: &str,
    x: [f64; 3],
    cov: [[f64; 3]; 3],
    nominal: &Out,
    near: &Neighborhood,
) -> [Sides; 8] {
    let mut sides = nominal.map(|r| {
        r.map_or(Sides::default(), |d| Sides {
            std_dev: sigma(&cov, &d.g),
            gradient: d.g,
            changed: false,
        })
    });
    for mask in 1..(1 << near.len) {
        let mut c = Ctx::new(cov);
        for (bit, &(k, site)) in near.iter().enumerate() {
            let natural = site.q.v >= site.th;
            if let Some(forced) = c.forced.get_mut(k) {
                *forced = Some(if mask >> bit & 1 == 1 {
                    !natural
                } else {
                    natural
                });
            }
        }
        if let Ok(combo) = eval(sys, name, x, &mut c) {
            for ((side, d), r0) in sides.iter_mut().zip(combo).zip(nominal) {
                if let (Ok(d), Ok(r0)) = (d, r0) {
                    side.changed |=
                        d.g.iter()
                            .zip(r0.g)
                            .any(|(a, b)| a.partial_cmp(&b) != Some(core::cmp::Ordering::Equal));
                    let u = sigma(&cov, &d.g);
                    if u > side.std_dev {
                        side.std_dev = u;
                        side.gradient = d.g;
                    }
                }
            }
        }
    }
    sides
}

#[derive(Clone, Copy, Default)]
struct Step {
    value: f64,
    bad: bool,
}

/// Project the nominal point onto the seam using its deciding quantity's covariance.
fn at_seam(x: [f64; 3], cov: &[[f64; 3]; 3], site: Site) -> [f64; 3] {
    let var = sigma(cov, &site.q.g);
    let shift = (site.th - site.q.v) / (var * var);
    let mut xs = x;
    for (xi, row) in xs.iter_mut().zip(cov) {
        let mut cg = 0.0;
        for (&cij, &gj) in row.iter().zip(&site.q.g) {
            cg += cij * gj;
        }
        *xi += cg * shift;
    }
    xs
}

fn seam_steps(
    sys: &System,
    name: &str,
    x: [f64; 3],
    cov: [[f64; 3]; 3],
    near: &Neighborhood,
) -> [Step; 8] {
    let mut steps = [Step::default(); 8];
    for &(k, site) in near.iter() {
        let xs = at_seam(x, &cov, site);
        let at = |upper: bool| {
            let mut c = Ctx::new(cov);
            if let Some(forced) = c.forced.get_mut(k) {
                *forced = Some(upper);
            }
            eval(sys, name, xs, &mut c).ok()
        };
        if let (Some(hi), Some(lo)) = (at(true), at(false)) {
            for ((step, a), b) in steps.iter_mut().zip(hi).zip(lo) {
                if let (Ok(a), Ok(b)) = (a, b) {
                    let s = abs(a.v - b.v);
                    let s = if s <= 1e-13 * abs(a.v).max(abs(b.v)) {
                        0.0
                    } else {
                        s
                    };
                    if s.is_finite() {
                        step.value = step.value.max(s);
                    } else {
                        step.bad = true;
                    }
                }
            }
        }
    }
    steps
}

fn input_warning(
    sys: &System,
    names: &[&'static str],
    values: &[f64],
    sd: &[f64],
) -> Option<Warning> {
    names
        .iter()
        .zip(values)
        .zip(sd)
        .find_map(|((&name, &value), &sd)| {
            let (lo, hi) = range(sys, name);
            (sd > 0.0 && (value - 2.0 * sd < lo || value + 2.0 * sd > hi)).then_some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            })
        })
}

fn note_warning(ctx: &Ctx) -> Option<Warning> {
    ctx.notes
        .iter()
        .take(ctx.nn)
        .filter_map(|s| {
            let sg = ctx.sigma(&s.q);
            (sg > 0.0 && abs(s.q.v - s.th) <= 2.0 * sg).then_some(Warning {
                kind: WarningKind::NearLimit,
                input: s.name,
            })
        })
        .next_back()
}

fn output_analysis(
    r0: D,
    side: Sides,
    cov: &[[f64; 3]; 3],
    step: Step,
    warning: Option<Warning>,
    seam_warning: Option<Warning>,
) -> Result<Outcome, &'static str> {
    let u0 = sigma(cov, &r0.g);
    let u = side.std_dev;
    let mut outcome = Outcome {
        std_dev: u0,
        gradient: r0.g,
        warning,
    };
    if seam_warning.is_some() && (side.changed || step.value > 0.0) {
        if step.bad || step.value > 0.01 * u {
            return Err(
                "jump: the formula changes by a step at a seam within 2 standard deviations",
            );
        }
        outcome.std_dev = u + step.value;
        let f = if u > 0.0 { outcome.std_dev / u } else { 0.0 };
        outcome.gradient = side.gradient.map(|g| g * f);
        outcome.warning = warning.or(seam_warning);
    }
    Ok(outcome)
}

/// Propagate the uncertainty through one function after the plain call has succeeded.
pub(crate) fn analyze(
    sys: &System,
    name: &'static str,
    names: &[&'static str],
    values: &[f64],
    sd: &[f64],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Analysis, UncertainError> {
    for (&name, &sd) in names.iter().zip(sd) {
        check_std_dev(name, sd)?;
    }
    if let Some(r) = corr {
        check_correlation(r, values.len())?;
    }
    let cov = cov_from(sd, corr);
    let mut x = [0.0; 3];
    for (dest, &value) in x.iter_mut().zip(values) {
        *dest = value;
    }
    let mut ctx = Ctx::new(cov);
    let nominal = eval(sys, name, x, &mut ctx)?;
    let near = Neighborhood::new(&ctx);
    let warning = input_warning(sys, names, values, sd).or(note_warning(&ctx));
    let sides = combinations(sys, name, x, cov, &nominal, &near);
    let steps = seam_steps(sys, name, x, cov, &near);
    let mut out = [Err("not an output"); 8];
    for (((slot, nominal), step), side) in out.iter_mut().zip(nominal).zip(steps).zip(sides) {
        *slot =
            nominal.and_then(|r0| output_analysis(r0, side, &cov, step, warning, near.warning()));
    }
    Ok(out)
}

/// The one output of a scalar function, from its analysis (used by the generated functions).
pub(crate) fn finish_scalar<T: Real, const N: usize>(
    value: T,
    analysis: &Analysis,
) -> Result<Propagated<T, N>, UncertainError> {
    match analysis[0] {
        Ok(o) => {
            let mut gradient = [T::from_f64(0.0); N];
            for (g, x) in gradient.iter_mut().zip(o.gradient) {
                *g = T::from_f64(x);
            }
            Ok(Propagated {
                output: Uncertain {
                    value,
                    std_dev: T::from_f64(o.std_dev),
                    warning: o.warning,
                },
                gradient,
            })
        }
        Err(reason) => Err(UncertainError::Unavailable(Unavailable { reason })),
    }
}

/// One field of a `calc_from_*` state, with its gradient written into `gradient`.
pub(crate) fn finish_field<T: Real>(
    analysis: &Analysis,
    k: usize,
    value: T,
    gradient: &mut [[T; 3]; 8],
) -> Field<T> {
    match analysis.get(k).copied().unwrap_or(Err("not an output")) {
        Ok(o) => {
            if let Some(row) = gradient.get_mut(k) {
                for (g, x) in row.iter_mut().zip(o.gradient) {
                    *g = T::from_f64(x);
                }
            }
            Ok(Uncertain {
                value,
                std_dev: T::from_f64(o.std_dev),
                warning: o.warning,
            })
        }
        Err(reason) => Err(Unavailable { reason }),
    }
}

// ---- generated functions -----------------------------------------------------------------------

macro_rules! count {
    () => { 0usize };
    ($h:ident $($t:ident)*) => { 1usize + $crate::uncertain::count!($($t)*) };
}
pub(crate) use count;

/// One scalar `_u` function and its `_propagate` form, beside the plain function of the same
/// module (the macro is used inside `si`, `ip`, `si32` and `ip32`).
macro_rules! scalar_u {
    ($ty:ty, $sys:expr, $module:literal, $name:ident, $u:ident, $prop:ident, [$($arg:ident),+]) => {
        #[doc = concat!(
            "Uncertain form of [`", stringify!($name), "`]: one `Measured` for each input, in the ",
            "order of the plain function.\n\n",
            "The value has the bits of the plain result. The standard deviation comes from exact ",
            "derivatives; a corner gives the `near_limit` warning and a jump gives an error.\n\n",
            "# Usage\n\nUse it when an input is a measurement with a standard deviation. Inputs: ",
            stringify!($($arg),+), ". Output: the unit of the plain result.\n\n",
            "# Errors\n\nThe error of the plain function ([`crate::UncertainError::Plain`]), a bad ",
            "standard deviation ([`crate::UncertainError::BadStdDev`]), or no output left ",
            "([`crate::UncertainError::Unavailable`]).\n\n",
            "# Examples\n\n```no_run\nuse ricemath_psychro::{", $module, ", Measured};\n",
            "let m = Measured::new(1.0, 0.01)?;\n",
            "let [", stringify!($($arg),+), ", ..] = [m; 3];\n",
            "let r = ", $module, "::", stringify!($u), "(", stringify!($($arg),+), ")?;\n",
            "# Ok::<(), ricemath_psychro::UncertainError>(())\n```\n\n",
            "# See also\n\n- [`", stringify!($name), "`]: the plain function.\n",
            "- [`", stringify!($prop), "`]: arrays and a correlation matrix.\n",
        )]
        pub fn $u($($arg: $crate::uncertain::Measured<$ty>),+)
            -> Result<$crate::uncertain::Uncertain<$ty>, $crate::uncertain::UncertainError>
        {
            $prop(
                &[$($arg.value()),+],
                &[$($arg.std_dev()),+],
                None,
            )
            .map(|p| p.output)
        }

        #[doc = concat!(
            "Lower form of [`", stringify!($u), "`]: arrays of values and standard deviations in the ",
            "order of the plain function, an optional correlation matrix (identity when `None`), ",
            "and the gradient in the result.\n\n",
            "The matrix is refused when it is not symmetric, has a diagonal other than 1, or is ",
            "not positive semidefinite.\n\n",
            "# Usage\n\nUse it for many inputs in arrays, or for linked (correlated) inputs.\n\n",
            "# Errors\n\nAs [`", stringify!($u), "`], and [`crate::UncertainError::BadCorrelation`].\n\n",
            "# Examples\n\n```no_run\nuse ricemath_psychro::", $module, ";\n",
            "let [", stringify!($($arg),+), ", ..] = [1.0; 3];\nlet values = [", stringify!($($arg),+), "];\n",
            "let [", stringify!($($arg),+), ", ..] = [0.01; 3];\nlet std_devs = [", stringify!($($arg),+), "];\n",
            "let r = ", $module, "::", stringify!($prop), "(&values, &std_devs, None)?;\n",
            "# Ok::<(), ricemath_psychro::UncertainError>(())\n```\n\n",
            "# See also\n\n- [`", stringify!($u), "`]: one `Measured` for each input.\n",
        )]
        pub fn $prop(
            values: &[$ty; $crate::uncertain::count!($($arg)+)],
            std_devs: &[$ty; $crate::uncertain::count!($($arg)+)],
            correlation: Option<&[[$ty; $crate::uncertain::count!($($arg)+)]; $crate::uncertain::count!($($arg)+)]>,
        ) -> Result<
            $crate::uncertain::Propagated<$ty, { $crate::uncertain::count!($($arg)+) }>,
            $crate::uncertain::UncertainError,
        > {
            const N: usize = $crate::uncertain::count!($($arg)+);
            let [$($arg),+] = *values;
            let value = $name($($arg),+)?;
            let (v, s, r) = $crate::uncertain::widen::<$ty, N>(values, std_devs, correlation);
            let names: [&'static str; N] = [$(stringify!($arg)),+];
            let a = $crate::uncertain::analyze(&$sys, stringify!($name), &names, &v, &s, r.as_ref())?;
            $crate::uncertain::finish_scalar(value, &a)
        }
    };
}
pub(crate) use scalar_u;

pub(crate) fn widen<T: Real, const N: usize>(
    values: &[T; N],
    std_devs: &[T; N],
    correlation: Option<&[[T; N]; N]>,
) -> (Vec3, Vec3, Option<[[f64; 3]; 3]>) {
    let mut v = Vec3::new();
    let mut s = Vec3::new();
    for (&value, &sd) in values.iter().zip(std_devs) {
        v.push(value.to_f64());
        s.push(sd.to_f64());
    }
    let r = correlation.map(|r| {
        let mut m = [[0.0; 3]; 3];
        for (dest, source) in m.iter_mut().zip(r) {
            for (dest, &source) in dest.iter_mut().zip(source) {
                *dest = source.to_f64();
            }
        }
        m
    });
    (v, s, r)
}

/// A tiny array with a length (no allocation).
#[derive(Clone, Copy)]
pub(crate) struct Vec3 {
    a: [f64; 3],
    n: usize,
}
impl Vec3 {
    fn new() -> Self {
        Self { a: [0.0; 3], n: 0 }
    }
    fn push(&mut self, x: f64) {
        if let Some(slot) = self.a.get_mut(self.n) {
            *slot = x;
            self.n += 1;
        }
    }
}
impl core::ops::Deref for Vec3 {
    type Target = [f64];
    fn deref(&self) -> &[f64] {
        self.a.get(..self.n).unwrap_or(&[])
    }
}

/// The three `calc_from_*` functions.
macro_rules! calc_u {
    ($ty:ty, $sys:expr, $module:literal, $name:ident, $u:ident, $prop:ident, [$a:ident, $b:ident, $c:ident]) => {
        #[doc = concat!(
            "Uncertain form of [`", stringify!($name), "`]: one `Measured` for each input. Each ",
            "field of the state is available or has a reason; the wet bulb is unavailable near ",
            "the freezing seam of its equation.\n\n",
            "# Usage\n\nUse it when the inputs are measurements with a standard deviation.\n\n",
            "# Errors\n\nThe error of the plain function, or a bad standard deviation.\n\n",
            "# Examples\n\n```no_run\nuse ricemath_psychro::{", $module, ", Measured};\n",
            "let m = Measured::new(1.0, 0.01)?;\n",
            "let r = ", $module, "::", stringify!($u), "(m, m, m)?;\n",
            "# Ok::<(), ricemath_psychro::UncertainError>(())\n```\n\n",
            "# See also\n\n- [`", stringify!($name), "`]: the plain function.\n",
        )]
        pub fn $u(
            $a: $crate::uncertain::Measured<$ty>,
            $b: $crate::uncertain::Measured<$ty>,
            $c: $crate::uncertain::Measured<$ty>,
        ) -> Result<$crate::uncertain::MoistAirU<$ty>, $crate::uncertain::UncertainError> {
            $prop(
                &[$a.value(), $b.value(), $c.value()],
                &[$a.std_dev(), $b.std_dev(), $c.std_dev()],
                None,
            )
            .map(|p| p.state)
        }

        #[doc = concat!(
            "Lower form of [`", stringify!($u), "`]: arrays, an optional correlation matrix and the ",
            "gradient of each field.\n\n",
            "# Usage\n\nUse it for linked (correlated) inputs.\n\n",
            "# Errors\n\nAs [`", stringify!($u), "`], and [`crate::UncertainError::BadCorrelation`].\n\n",
            "# Examples\n\n```no_run\nuse ricemath_psychro::", $module, ";\n",
            "let r = ", $module, "::", stringify!($prop), "(&[1.0; 3], &[0.01; 3], None)?;\n",
            "# Ok::<(), ricemath_psychro::UncertainError>(())\n```\n\n",
            "# See also\n\n- [`", stringify!($u), "`]: one `Measured` for each input.\n",
        )]
        pub fn $prop(
            values: &[$ty; 3],
            std_devs: &[$ty; 3],
            correlation: Option<&[[$ty; 3]; 3]>,
        ) -> Result<$crate::uncertain::MoistAirPropagated<$ty>, $crate::uncertain::UncertainError> {
                        let [$a, $b, $c] = *values;
            let plain = $name($a, $b, $c)?;
            let (v, s, r) = $crate::uncertain::widen::<$ty, 3>(values, std_devs, correlation);
            let names: [&'static str; 3] = [stringify!($a), stringify!($b), stringify!($c)];
            let an = $crate::uncertain::analyze(&$sys, stringify!($name), &names, &v, &s, r.as_ref())?;
            let mut gradient = [[<$ty as $crate::uncertain::Real>::from_f64(0.0); 3]; 8];
            let mut field = |k: usize, value: $ty| {
                $crate::uncertain::finish_field(&an, k, value, &mut gradient)
            };
            let state = $crate::uncertain::MoistAirU {
                hum_ratio: field(0, plain.hum_ratio),
                t_wet_bulb: field(1, plain.t_wet_bulb),
                t_dew_point: field(2, plain.t_dew_point),
                rel_hum: field(3, plain.rel_hum),
                vap_pres: field(4, plain.vap_pres),
                moist_air_enthalpy: field(5, plain.moist_air_enthalpy),
                moist_air_volume: field(6, plain.moist_air_volume),
                degree_of_saturation: field(7, plain.degree_of_saturation),
            };
            Ok($crate::uncertain::MoistAirPropagated { state, gradient })
        }
    };
}
pub(crate) use calc_u;

/// All `_u` and `_propagate` functions that `si`, `ip`, `si32` and `ip32` have in common. The
/// plain functions are those of the module where the macro is used.
macro_rules! define_u_functions {
    ($ty:ty, $sys:expr, $module:literal) => {
        $crate::uncertain::calc_u!(
            $ty,
            $sys,
            $module,
            calc_from_rel_hum,
            calc_from_rel_hum_u,
            calc_from_rel_hum_propagate,
            [t_dry_bulb, rel_hum, pressure]
        );
        $crate::uncertain::calc_u!(
            $ty,
            $sys,
            $module,
            calc_from_t_dew_point,
            calc_from_t_dew_point_u,
            calc_from_t_dew_point_propagate,
            [t_dry_bulb, t_dew_point, pressure]
        );
        $crate::uncertain::calc_u!(
            $ty,
            $sys,
            $module,
            calc_from_t_wet_bulb,
            calc_from_t_wet_bulb_u,
            calc_from_t_wet_bulb_propagate,
            [t_dry_bulb, t_wet_bulb, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            degree_of_saturation,
            degree_of_saturation_u,
            degree_of_saturation_propagate,
            [t_dry_bulb, hum_ratio, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            dry_air_density,
            dry_air_density_u,
            dry_air_density_propagate,
            [t_dry_bulb, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            dry_air_enthalpy,
            dry_air_enthalpy_u,
            dry_air_enthalpy_propagate,
            [t_dry_bulb]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            dry_air_volume,
            dry_air_volume_u,
            dry_air_volume_propagate,
            [t_dry_bulb, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            hum_ratio_from_enthalpy_and_t_dry_bulb,
            hum_ratio_from_enthalpy_and_t_dry_bulb_u,
            hum_ratio_from_enthalpy_and_t_dry_bulb_propagate,
            [enthalpy, t_dry_bulb]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            hum_ratio_from_rel_hum,
            hum_ratio_from_rel_hum_u,
            hum_ratio_from_rel_hum_propagate,
            [t_dry_bulb, rel_hum, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            hum_ratio_from_specific_hum,
            hum_ratio_from_specific_hum_u,
            hum_ratio_from_specific_hum_propagate,
            [specific_hum]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            hum_ratio_from_t_dew_point,
            hum_ratio_from_t_dew_point_u,
            hum_ratio_from_t_dew_point_propagate,
            [t_dew_point, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            hum_ratio_from_t_wet_bulb,
            hum_ratio_from_t_wet_bulb_u,
            hum_ratio_from_t_wet_bulb_propagate,
            [t_dry_bulb, t_wet_bulb, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            hum_ratio_from_vap_pres,
            hum_ratio_from_vap_pres_u,
            hum_ratio_from_vap_pres_propagate,
            [vap_pres, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            moist_air_density,
            moist_air_density_u,
            moist_air_density_propagate,
            [t_dry_bulb, hum_ratio, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            moist_air_enthalpy,
            moist_air_enthalpy_u,
            moist_air_enthalpy_propagate,
            [t_dry_bulb, hum_ratio]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            moist_air_volume,
            moist_air_volume_u,
            moist_air_volume_propagate,
            [t_dry_bulb, hum_ratio, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            rel_hum_from_hum_ratio,
            rel_hum_from_hum_ratio_u,
            rel_hum_from_hum_ratio_propagate,
            [t_dry_bulb, hum_ratio, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            rel_hum_from_t_dew_point,
            rel_hum_from_t_dew_point_u,
            rel_hum_from_t_dew_point_propagate,
            [t_dry_bulb, t_dew_point]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            rel_hum_from_t_wet_bulb,
            rel_hum_from_t_wet_bulb_u,
            rel_hum_from_t_wet_bulb_propagate,
            [t_dry_bulb, t_wet_bulb, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            rel_hum_from_vap_pres,
            rel_hum_from_vap_pres_u,
            rel_hum_from_vap_pres_propagate,
            [t_dry_bulb, vap_pres]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            sat_air_enthalpy,
            sat_air_enthalpy_u,
            sat_air_enthalpy_propagate,
            [t_dry_bulb, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            sat_hum_ratio,
            sat_hum_ratio_u,
            sat_hum_ratio_propagate,
            [t_dry_bulb, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            sat_vap_pres,
            sat_vap_pres_u,
            sat_vap_pres_propagate,
            [t_dry_bulb]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            sea_level_pressure,
            sea_level_pressure_u,
            sea_level_pressure_propagate,
            [station_pressure, altitude, t_dry_bulb]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            specific_hum_from_hum_ratio,
            specific_hum_from_hum_ratio_u,
            specific_hum_from_hum_ratio_propagate,
            [hum_ratio]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            standard_atm_pressure,
            standard_atm_pressure_u,
            standard_atm_pressure_propagate,
            [altitude]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            standard_atm_temperature,
            standard_atm_temperature_u,
            standard_atm_temperature_propagate,
            [altitude]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            station_pressure,
            station_pressure_u,
            station_pressure_propagate,
            [sea_level_pressure, altitude, t_dry_bulb]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            t_dew_point_from_hum_ratio,
            t_dew_point_from_hum_ratio_u,
            t_dew_point_from_hum_ratio_propagate,
            [t_dry_bulb, hum_ratio, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            t_dew_point_from_rel_hum,
            t_dew_point_from_rel_hum_u,
            t_dew_point_from_rel_hum_propagate,
            [t_dry_bulb, rel_hum]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            t_dew_point_from_t_wet_bulb,
            t_dew_point_from_t_wet_bulb_u,
            t_dew_point_from_t_wet_bulb_propagate,
            [t_dry_bulb, t_wet_bulb, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            t_dew_point_from_vap_pres,
            t_dew_point_from_vap_pres_u,
            t_dew_point_from_vap_pres_propagate,
            [t_dry_bulb, vap_pres]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            t_dry_bulb_from_enthalpy_and_hum_ratio,
            t_dry_bulb_from_enthalpy_and_hum_ratio_u,
            t_dry_bulb_from_enthalpy_and_hum_ratio_propagate,
            [enthalpy, hum_ratio]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            t_dry_bulb_from_moist_air_volume_and_hum_ratio,
            t_dry_bulb_from_moist_air_volume_and_hum_ratio_u,
            t_dry_bulb_from_moist_air_volume_and_hum_ratio_propagate,
            [volume, hum_ratio, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            t_wet_bulb_from_hum_ratio,
            t_wet_bulb_from_hum_ratio_u,
            t_wet_bulb_from_hum_ratio_propagate,
            [t_dry_bulb, hum_ratio, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            t_wet_bulb_from_rel_hum,
            t_wet_bulb_from_rel_hum_u,
            t_wet_bulb_from_rel_hum_propagate,
            [t_dry_bulb, rel_hum, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            t_wet_bulb_from_t_dew_point,
            t_wet_bulb_from_t_dew_point_u,
            t_wet_bulb_from_t_dew_point_propagate,
            [t_dry_bulb, t_dew_point, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            vap_pres_from_hum_ratio,
            vap_pres_from_hum_ratio_u,
            vap_pres_from_hum_ratio_propagate,
            [hum_ratio, pressure]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            vap_pres_from_rel_hum,
            vap_pres_from_rel_hum_u,
            vap_pres_from_rel_hum_propagate,
            [t_dry_bulb, rel_hum]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            vap_pres_from_t_dew_point,
            vap_pres_from_t_dew_point_u,
            vap_pres_from_t_dew_point_propagate,
            [t_dew_point]
        );
        $crate::uncertain::scalar_u!(
            $ty,
            $sys,
            $module,
            vapor_pressure_deficit,
            vapor_pressure_deficit_u,
            vapor_pressure_deficit_propagate,
            [t_dry_bulb, hum_ratio, pressure]
        );
    };
}
pub(crate) use define_u_functions;
