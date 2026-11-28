//! Verified psychrometric functions (properties of moist air).
//!
//! The crate has two modules with the same function names: [`si`] (degC, Pa, kg, m, J) and
//! [`ip`] (degF, psi, lb, ft, Btu). There is no global unit state: you pick the module, not a
//! setting. Every function takes `f64` values, returns `Result<f64, Error>` (or a
//! [`MoistAir`] state for the three `calc_from_*` functions), and never panics: NaN, infinity,
//! a pressure of zero or below and values outside the valid range give an [`Error`].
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
//! closely the formulas match published tables. The formulas are the ideal-gas equations of the
//! ASHRAE Handbook - Fundamentals (2017), chapter 1, as implemented by PsychroLib; the numbers of
//! the equations are written "as cited by PsychroLib" because the handbook itself was not read
//! (see `PROVENANCE.md`).
//!
//! # Solvers
//!
//! The dew point and the wet bulb are found by bisection to a bracket of 1e-14 degrees, which
//! is far inside the tolerance of 1e-9 K that the specifications state. The iteration is
//! capped, so the functions always end.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod error;
pub mod ip;
pub mod si;
mod system;

pub use error::{Error, ErrorKind};
pub use system::MoistAir;
