//! f32 solver checks supporting the unreachable error-arm analysis.

use core::ffi::CStr;
use ricemath_psychro::{Error, ErrorKind, ip32, si32};
use ricemath_psychro_capi as capi;

macro_rules! solver_checks {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $lo:expr, $hi:expr, $p:expr) => {
        #[test]
        fn $test() -> Result<(), ricemath_psychro::Error> {
            // Given f32 solver brackets spanning the temperature domain, when
            // the C exports run, then status and output bits match the core, including rounding errors.
            for dry in [$lo, $hi] {
                for source in [$lo, dry] {
                    let vap_pres = $core::sat_vap_pres(source)?;
                    let expected = $core::t_dew_point_from_vap_pres(dry, vap_pres);
                    let sentinel = f32::from_bits(0x7fc0_4321);
                    let mut out = sentinel;
                    // SAFETY: out is aligned, writable storage for one f32.
                    let code = unsafe { capi::$dew(dry, vap_pres, &raw mut out) };
                    assert_result(code, out, expected, sentinel, "vap_pres");

                    let ratio = $core::hum_ratio_from_t_dew_point(source, $p)?;
                    let expected = $core::t_wet_bulb_from_hum_ratio(dry, ratio, $p);
                    out = sentinel;
                    // SAFETY: out is aligned, writable storage for one f32.
                    let code = unsafe { capi::$wet(dry, ratio, $p, &raw mut out) };
                    assert_result(code, out, expected, sentinel, "hum_ratio");
                }
            }
            Ok(())
        }
    };
}

fn assert_result(code: i32, out: f32, expected: Result<f32, Error>, sentinel: f32, input: &str) {
    let (expected_code, name) = match expected {
        Ok(value) => {
            assert_eq!(out.to_bits(), value.to_bits());
            (0, c"ok")
        }
        Err(error) => {
            assert_eq!(error.kind(), ErrorKind::OutOfRange);
            assert_eq!(error.input(), input);
            assert_eq!(out.to_bits(), sentinel.to_bits());
            (513, c"out_of_range")
        }
    };
    assert_eq!(code, expected_code);
    assert_eq!(capi::rm_psychro_error_kind(code), expected_code & 255);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the export returns static NUL-terminated text.
    assert_eq!(unsafe { CStr::from_ptr(pointer) }, name);
}

solver_checks!(
    si_f32_solver_brackets_match_core,
    si32,
    rm_psychro_t_dew_point_from_vap_pres_si_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_si_f32,
    -100.0,
    200.0,
    10_000_000.0
);
solver_checks!(
    ip_f32_solver_brackets_match_core,
    ip32,
    rm_psychro_t_dew_point_from_vap_pres_ip_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32,
    -148.0,
    392.0,
    2_000.0
);
