//! The error type of the crate.

use core::fmt;

/// The reason a function did not return a value.
///
/// The four kinds are the ones named in the function specifications
/// (`spec/psychro/*.yaml`). The enum is `#[non_exhaustive]`: match it with a
/// wildcard arm so that a later kind does not break your code. Units and numeric
/// ranges do not apply to error categories; the constructing function documents
/// the input units and guards. See its Sources section for formula locators.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::ErrorKind;
/// assert_eq!(ErrorKind::NonFinite.as_str(), "non_finite");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// An input is outside the range in which the function is defined (for
    /// example a relative humidity above 1, or a pressure of zero or below).
    OutOfRange,
    /// Each input is valid alone, but together they are not possible (for
    /// example a wet-bulb temperature above the dry-bulb temperature).
    InconsistentInputs,
    /// An iterative solver ended without meeting its tolerance.
    NoConvergence,
    /// An input is NaN or infinite.
    NonFinite,
}

impl ErrorKind {
    /// The name of the kind as the specifications write it, for example
    /// `"out_of_range"`.
    ///
    /// # Usage
    ///
    /// Call it to print or compare the kind by the same name as the specifications.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::ErrorKind;
    ///
    /// assert_eq!(ErrorKind::NonFinite.as_str(), "non_finite");
    /// ```
    ///
    /// # See also
    ///
    /// * [`Error::kind`]: the kind of an error.
    ///
    /// # References
    ///
    /// * Method: `docs/methods/error.md#errorkindas_str`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OutOfRange => "out_of_range",
            Self::InconsistentInputs => "inconsistent_inputs",
            Self::NoConvergence => "no_convergence",
            Self::NonFinite => "non_finite",
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The error returned by every function of the crate.
///
/// It holds the [`ErrorKind`] and the name of the input that caused it. The
/// name is the parameter name used in the function signature and in the
/// specification, for example `"t_dry_bulb"`. Units and numeric ranges do not
/// apply to this diagnostic type; consult the constructing function for its
/// input units, guards and Sources section.
///
/// # Examples
///
/// ```
/// use ricemath_psychro::{si, ErrorKind};
///
/// let err = si::vap_pres_from_rel_hum(20.0, 1.5).unwrap_err();
/// assert_eq!(err.kind(), ErrorKind::OutOfRange);
/// assert_eq!(err.input(), "rel_hum");
/// assert_eq!(err.to_string(), "input `rel_hum` is out of range");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Error {
    kind: ErrorKind,
    input: &'static str,
}

impl Error {
    pub(crate) const fn new(kind: ErrorKind, input: &'static str) -> Self {
        Self { kind, input }
    }

    /// The kind of the error.
    ///
    /// # Usage
    ///
    /// Match on the kind to tell a bad input from a failed solve.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::{si, ErrorKind};
    ///
    /// let error = si::hum_ratio_from_vap_pres(f64::NAN, 60000.0).unwrap_err();
    /// assert_eq!(error.kind(), ErrorKind::NonFinite);
    /// ```
    ///
    /// # See also
    ///
    /// * [`Error::input`]: the name of the input that caused the error.
    /// * [`ErrorKind::as_str`]: the name of a kind.
    #[must_use]
    pub const fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// The name of the input that caused the error.
    ///
    /// # Usage
    ///
    /// Use it to tell the caller which argument to correct.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_psychro::si;
    ///
    /// let error = si::hum_ratio_from_vap_pres(f64::NAN, 60000.0).unwrap_err();
    /// assert_eq!(error.input(), "vap_pres");
    /// ```
    ///
    /// # See also
    ///
    /// * [`Error::kind`]: the kind of the error.
    #[must_use]
    pub const fn input(&self) -> &'static str {
        self.input
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.kind {
            ErrorKind::OutOfRange => "is out of range",
            ErrorKind::InconsistentInputs => "is inconsistent with the other inputs",
            ErrorKind::NoConvergence => "did not give a converged solution",
            ErrorKind::NonFinite => "is not a finite number",
        };
        write!(f, "input `{}` {}", self.input, what)
    }
}

#[cfg(feature = "std")]
impl core::error::Error for Error {}
