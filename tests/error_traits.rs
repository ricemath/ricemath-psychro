//! Error contracts across the std feature boundary.

use ricemath_psychro::{ErrorKind, si32};

#[test]
fn display_and_error_kinds_work_without_std() {
    let out_of_range = si32::calc_from_rel_hum(25.0, 1.5, 101_325.0).unwrap_err();
    assert_eq!(out_of_range.kind(), ErrorKind::OutOfRange);
    assert_eq!(out_of_range.to_string(), "input `rel_hum` is out of range");
    let non_finite = si32::sat_vap_pres(f32::NAN).unwrap_err();
    assert_eq!(non_finite.kind(), ErrorKind::NonFinite);
    assert_eq!(non_finite.kind().to_string(), "non_finite");
}

#[cfg(feature = "std")]
#[test]
fn default_error_implements_std_error() {
    let error = si32::sat_vap_pres(f32::INFINITY).unwrap_err();
    let erased: &dyn core::error::Error = &error;
    assert!(erased.source().is_none());
    assert_eq!(erased.to_string(), error.to_string());
}
