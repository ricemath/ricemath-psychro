//! Verified psychrometric functions (properties of moist air).
//!
//! Under owner D45, every psychrometric family is a published-coefficient calculation:
//! exact conversions, closed formulas, iterative solvers, composites and bundles.
//! The solvers invert the published-coefficient saturation and wet-bulb formulas;
//! their callers follow the same f64 computation and final f32 rounding policy.
//!
//! The crate has two modules with the same function names: [`si`] (degC, Pa, kg, m, J) and
//! [`ip`] (degF, psi, lb, ft, Btu). There is no global unit state: you pick the module, not a
//! setting. The f64 functions take `f64` values, return `Result<f64, Error>` (or a
//! [`MoistAir`] state for the three `calc_from_*` functions), and never panics: NaN, infinity,
//! a pressure of zero or below and values outside the valid range give an [`Error`].
//!
//! The corresponding [`si32`] and [`ip32`] modules accept and return `f32` values
//! (or [`MoistAir32`] states), using the same [`Error`]. They widen inputs to f64,
//! compute the entire result in f64, and round each successful output once to f32,
//! unless the function specification states a precision exception. Final rounding
//! can produce infinity, subnormals, or signed zero.
//!
//! Disable the default `std` feature for allocation-free `no_std` use with `core`,
//! `libm` and `ricemath-core`. `libm` supplies elementary math functions;
//! `ricemath-core` supplies measured values, uncertainty calculations, and batch statistics.
//! All numerical APIs remain available; [`Error`] implements
//! [`core::fmt::Display`] in both modes and `std::error::Error` only with `std`.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! # Example
//!
//! ```
//! use ricemath_psychro::si;
//!
//! // Air at 25 degC and 50 % relative humidity at standard pressure.
//! let dew_point = si::t_dew_point_from_rel_hum(25.0, 0.5)?;
//! assert!((dew_point - 13.86).abs() < 0.01);
//!
//! // The same state with the wet bulb found by a solver.
//! let wet_bulb = si::t_wet_bulb_from_rel_hum(25.0, 0.5, 101_325.0)?;
//! assert!((wet_bulb - 17.9).abs() < 0.1);
//!
//! // A wrong input is an error, not a panic.
//! assert!(si::t_dew_point_from_rel_hum(25.0, 1.5).is_err());
//! # Ok::<(), ricemath_psychro::Error>(())
//! ```
//!
//! # Accuracy
//!
//! Each specification (`spec/psychro/*.yaml` in the repository) states two accuracies: how
//! closely the code matches the cited formulas (measured in `docs/accuracy-measured.md`), and how
//! closely the formulas match published tables. The formulas follow the named `PsychroLib`
//! functions and docstrings cited in each specification (see `PROVENANCE.md`).
//!
//! See also: ASHRAE Handbook - Fundamentals (2017), chapter 1. Further reading only.
//!
//! # Solvers
//!
//! The dew point and the wet bulb are found by bisection to a bracket of 1e-14 degrees, which
//! is far inside the tolerance of 1e-9 K that the specifications state. The iteration is
//! capped, so the functions always end.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

pub mod batch;
pub mod comfort;
mod error;
pub mod ip;
pub mod ip32;
mod math;
mod number;
mod numeric_slope;
pub mod process;
mod process_state_u;
pub mod si;
pub mod si32;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
mod single_precision;
mod system;
pub mod uncertain;
#[path = "generated/uncertain_rest.rs"]
pub mod uncertain_rest;
pub mod whole_task;

pub use error::{Error, ErrorKind};
pub use number::ExactNumber;
pub use single_precision::MoistAir32;
pub use system::MoistAir;
pub use uncertain::{
    Field, Fraction, Measured, MoistAirPropagated, MoistAirU, Propagated, Real, Unavailable,
    Uncertain, UncertainError, Warning, WarningKind,
};
