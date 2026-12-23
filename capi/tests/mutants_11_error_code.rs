//! C error decoding and solver checks supporting the equivalent-arm analysis.

use core::ffi::CStr;
use ricemath_psychro::{Error, ErrorKind};
use ricemath_psychro_capi as capi;

#[test]
fn every_kind_ignores_signed_input_bits() {
    // Given all kinds and signed input bits, when C helpers decode a code,
    // then the exact low byte and NUL-terminated name match the C contract.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"out_of_range"),
        (2, c"inconsistent_inputs"),
        (3, c"no_convergence"),
        (4, c"non_finite"),
        (5, c"null_pointer"),
        (6, c"bad_std_dev"),
        (7, c"bad_correlation"),
        (8, c"unavailable"),
        (9, c"unknown"),
        (255, c"unknown"),
    ] {
        for input_bits in [0, 256, 512, 768, i32::MIN, -256] {
            let code = input_bits | kind;
            assert_eq!(capi::rm_psychro_error_kind(code), kind);
            let pointer = capi::rm_psychro_error_kind_name(code);
            assert!(!pointer.is_null());
            // SAFETY: the exported helper returns a static NUL-terminated string.
            let actual = unsafe { CStr::from_ptr(pointer) };
            assert_eq!(actual.to_bytes_with_nul(), name.to_bytes_with_nul());
        }
    }
}

macro_rules! near_zero_solver {
    ($test:ident, $core:ident, $export:ident, $lo:expr, $hi:expr) => {
        #[test]
        fn $test() -> Result<(), Error> {
            // Given pressures at temperature bounds and near a zero-temperature
            // root, when the C dew-point solver runs, then code and output match
            // the core, including exact packed errors outside the pressure bounds.
            let sentinel = f64::from_bits(0x7ff8_0000_0000_0011);
            for temperature in [$lo, -f64::EPSILON, 0.0, f64::EPSILON, $hi] {
                let pressure = ricemath_psychro::$core::sat_vap_pres(temperature)?;
                for vap_pres in [
                    f64::from_bits(pressure.to_bits() - 1),
                    pressure,
                    f64::from_bits(pressure.to_bits() + 1),
                ] {
                    let expected =
                        ricemath_psychro::$core::t_dew_point_from_vap_pres($hi, vap_pres);
                    let mut output = sentinel;
                    // SAFETY: output is aligned, writable storage for one f64.
                    let code = unsafe { capi::$export($hi, vap_pres, &raw mut output) };
                    let name = match expected {
                        Ok(value) => {
                            assert_eq!(code, 0);
                            assert_eq!(output.to_bits(), value.to_bits());
                            c"ok"
                        }
                        Err(error) => {
                            assert_eq!(error.kind(), ErrorKind::OutOfRange);
                            assert_eq!(error.input(), "vap_pres");
                            assert_eq!(code, 513);
                            assert_eq!(output.to_bits(), sentinel.to_bits());
                            c"out_of_range"
                        }
                    };
                    assert_eq!(capi::rm_psychro_error_kind(code), code & 255);
                    let pointer = capi::rm_psychro_error_kind_name(code);
                    assert!(!pointer.is_null());
                    // SAFETY: the exported helper returns static NUL-terminated text.
                    let actual = unsafe { CStr::from_ptr(pointer) };
                    assert_eq!(actual.to_bytes_with_nul(), name.to_bytes_with_nul());
                }
            }
            Ok(())
        }
    };
}

near_zero_solver!(
    si_near_zero_and_endpoint_solvers_match_core,
    si,
    rm_psychro_t_dew_point_from_vap_pres_si,
    -100.0,
    200.0
);
near_zero_solver!(
    ip_near_zero_and_endpoint_solvers_match_core,
    ip,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    -148.0,
    392.0
);
