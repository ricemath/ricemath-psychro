//! Solver boundary checks supporting the `NoConvergence` reachability analysis.

use core::ffi::CStr;
use ricemath_psychro::{ErrorKind, ip, si};
use ricemath_psychro_capi as capi;

fn assert_status(code: i32, expected: i32, name: &CStr) {
    assert_eq!(code, expected);
    assert_eq!(capi::rm_psychro_error_kind(code), expected & 255);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper returns a static NUL-terminated string.
    assert_eq!(unsafe { CStr::from_ptr(pointer) }, name);
}

macro_rules! solver_boundaries {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $lo:expr, $hi:expr, $p:expr) => {
        #[test]
        fn $test() -> Result<(), ricemath_psychro::Error> {
            // Given the temperature endpoints, when both C solvers run, then
            // their status and output bits equal the successful core results.
            for dry in [$lo, $hi] {
                for source in [$lo, dry] {
                    let vap_pres = $core::sat_vap_pres(source)?;
                    let expected = $core::t_dew_point_from_vap_pres(dry, vap_pres)?;
                    let mut out = f64::NAN;
                    // SAFETY: out is aligned, writable storage for one f64.
                    let code = unsafe { capi::$dew(dry, vap_pres, &raw mut out) };
                    assert_status(code, 0, c"ok");
                    assert_eq!(out.to_bits(), expected.to_bits());

                    let ratio = $core::hum_ratio_from_t_dew_point(source, $p)?;
                    let expected = $core::t_wet_bulb_from_hum_ratio(dry, ratio, $p)?;
                    // SAFETY: out is aligned, writable storage for one f64.
                    let code = unsafe { capi::$wet(dry, ratio, $p, &raw mut out) };
                    assert_status(code, 0, c"ok");
                    assert_eq!(out.to_bits(), expected.to_bits());
                }
            }

            // Given a dry bulb beyond either bound, when inversion is called,
            // then C reports the core's first-input error and preserves output.
            let vap_pres = $core::sat_vap_pres($lo)?;
            for dry in [$lo - 1.0, $hi + 1.0] {
                let result = $core::t_dew_point_from_vap_pres(dry, vap_pres);
                assert!(result.is_err());
                if let Err(error) = result {
                    assert_eq!(error.kind(), ErrorKind::OutOfRange);
                    assert_eq!(error.input(), "t_dry_bulb");
                }
                let sentinel = f64::from_bits(0x7ff8_0000_0000_4321);
                let mut out = sentinel;
                // SAFETY: out is aligned, writable storage for one f64.
                let code = unsafe { capi::$dew(dry, vap_pres, &raw mut out) };
                assert_status(code, 257, c"out_of_range");
                assert_eq!(out.to_bits(), sentinel.to_bits());
            }
            Ok(())
        }
    };
}

solver_boundaries!(
    si_solver_boundaries_match_core,
    si,
    rm_psychro_t_dew_point_from_vap_pres_si,
    rm_psychro_t_wet_bulb_from_hum_ratio_si,
    -100.0,
    200.0,
    10_000_000.0
);
solver_boundaries!(
    ip_solver_boundaries_match_core,
    ip,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip,
    -148.0,
    392.0,
    2_000.0
);
