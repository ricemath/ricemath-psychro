//! f32 solver checks supporting the unreachable error-arm analysis.

use core::ffi::CStr;
use ricemath_psychro::{ip32, si32};
use ricemath_psychro_capi as capi;

macro_rules! solver_checks {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $lo:expr, $hi:expr, $p:expr) => {
        #[test]
        fn $test() -> Result<(), ricemath_psychro::Error> {
            // Given f32 solver brackets spanning the temperature domain, when
            // the C exports run, then status and output bits match the core.
            for dry in [$lo, $hi] {
                for source in [$lo, dry] {
                    let vap_pres = $core::sat_vap_pres(source)?;
                    let expected = $core::t_dew_point_from_vap_pres(dry, vap_pres)?;
                    let mut out = f32::NAN;
                    // SAFETY: out is aligned, writable storage for one f32.
                    let code = unsafe { capi::$dew(dry, vap_pres, &raw mut out) };
                    assert_ok(code);
                    assert_eq!(out.to_bits(), expected.to_bits());

                    let ratio = $core::hum_ratio_from_t_dew_point(source, $p)?;
                    let expected = $core::t_wet_bulb_from_hum_ratio(dry, ratio, $p)?;
                    // SAFETY: out is aligned, writable storage for one f32.
                    let code = unsafe { capi::$wet(dry, ratio, $p, &raw mut out) };
                    assert_ok(code);
                    assert_eq!(out.to_bits(), expected.to_bits());
                }
            }
            Ok(())
        }
    };
}

fn assert_ok(code: i32) {
    assert_eq!(code, 0);
    assert_eq!(capi::rm_psychro_error_kind(code), 0);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the export returns static NUL-terminated text.
    assert_eq!(unsafe { CStr::from_ptr(pointer) }, c"ok");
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
