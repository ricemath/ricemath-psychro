//! C error-code checks supporting the solver exhaustion equivalence report.

use core::ffi::CStr;
use ricemath_psychro::{ErrorKind, si};
use ricemath_psychro_capi as capi;

fn assert_status(code: i32, expected: i32, name: &CStr) {
    assert_eq!(code, expected);
    assert_eq!(capi::rm_psychro_error_kind(code), expected & 255);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper returns static NUL-terminated text.
    let actual = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(actual.to_bytes_with_nul(), name.to_bytes_with_nul());
}

#[test]
fn kind_names_ignore_all_bits_above_the_low_byte() {
    // Given every documented kind, when decoded with signed and unsigned upper
    // bits, then the exact low byte and NUL-terminated name match the C contract.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"out_of_range"),
        (2, c"inconsistent_inputs"),
        (3, c"no_convergence"),
        (4, c"non_finite"),
        (5, c"null_pointer"),
        (255, c"unknown"),
    ] {
        for upper in [0, 256, 768, i32::MIN, -256] {
            assert_status(upper | kind, upper | kind, name);
        }
    }
}

#[test]
fn reachable_solver_errors_match_core_and_preserve_output_bits() {
    // Given invalid solver inputs, when the C export runs, then each reachable
    // core kind has its exact packed code and leaves the output bits untouched.
    for (dry, dew, pressure, kind, input, code, name) in [
        (
            201.0,
            10.0,
            101_325.0,
            ErrorKind::OutOfRange,
            "t_dry_bulb",
            257,
            c"out_of_range",
        ),
        (
            20.0,
            21.0,
            101_325.0,
            ErrorKind::InconsistentInputs,
            "t_dew_point",
            514,
            c"inconsistent_inputs",
        ),
        (
            20.0,
            10.0,
            f64::INFINITY,
            ErrorKind::NonFinite,
            "pressure",
            772,
            c"non_finite",
        ),
    ] {
        let error = si::t_wet_bulb_from_t_dew_point(dry, dew, pressure)
            .expect_err("invalid solver input must fail in the core");
        assert_eq!(error.kind(), kind);
        assert_eq!(error.input(), input);
        let sentinel = f64::from_bits(0x7ff8_0000_0000_1234);
        let mut output = sentinel;
        // SAFETY: output is aligned writable storage for one f64.
        let actual = unsafe {
            capi::rm_psychro_t_wet_bulb_from_t_dew_point_si(dry, dew, pressure, &raw mut output)
        };
        assert_status(actual, code, name);
        assert_eq!(output.to_bits(), sentinel.to_bits());
    }
    // SAFETY: the export checks a null output before attempting to write it.
    let code = unsafe {
        capi::rm_psychro_t_wet_bulb_from_t_dew_point_si(
            20.0,
            10.0,
            101_325.0,
            core::ptr::null_mut(),
        )
    };
    assert_status(code, 5, c"null_pointer");
}

macro_rules! dew_point_near_zero {
    ($test:ident, $core:ident, $call:ident, $dry:expr, $triple:expr) => {
        #[test]
        fn $test() -> Result<(), ricemath_psychro::Error> {
            // Given temperatures on both sides of zero and the triple point,
            // when the exported inverse bisects, then it succeeds with core bits.
            // These exercise narrow final brackets without claiming exhaustion.
            for temperature in [-1.0e-12, -0.0, 0.0, 1.0e-12, $triple] {
                let vapour = ricemath_psychro::$core::sat_vap_pres(temperature)?;
                let expected = ricemath_psychro::$core::t_dew_point_from_vap_pres($dry, vapour)?;
                let mut output = f64::NAN;
                // SAFETY: output is aligned writable storage for one f64.
                let code = unsafe { capi::$call($dry, vapour, &raw mut output) };
                assert_status(code, 0, c"ok");
                assert_eq!(output.to_bits(), expected.to_bits());
            }
            Ok(())
        }
    };
}

dew_point_near_zero!(
    si_inverse_near_zero_matches_core,
    si,
    rm_psychro_t_dew_point_from_vap_pres_si,
    200.0,
    0.01
);
dew_point_near_zero!(
    ip_inverse_near_zero_matches_core,
    ip,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    392.0,
    32.018
);
