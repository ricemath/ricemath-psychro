//! Portable transcendental operations. Keep the backend and its feature selection fixed
//! so platform C libraries and target-specific intrinsics cannot change output bits.

#[inline]
pub(crate) fn exp(value: f64) -> f64 {
    libm::exp(value)
}

#[inline]
pub(crate) fn ln(value: f64) -> f64 {
    libm::log(value)
}

#[inline]
pub(crate) fn pow(base: f64, exponent: f64) -> f64 {
    libm::pow(base, exponent)
}

#[inline]
pub(crate) fn round(value: f64) -> f64 {
    libm::round(value)
}

#[inline]
pub(crate) fn sqrt(value: f64) -> f64 {
    libm::sqrt(value)
}
