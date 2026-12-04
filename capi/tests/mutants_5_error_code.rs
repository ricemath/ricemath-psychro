//! Single-precision solver checks supporting the error-code equivalence analysis.

use core::ffi::CStr;
use ricemath_psychro::{Error, ip32, si32};
use ricemath_psychro_capi as capi;

fn assert_success(code: i32, output: f32, expected: f32) {
    assert_eq!(code, 0);
    assert_eq!(capi::rm_psychro_error_kind(code), 0);
    let name = capi::rm_psychro_error_kind_name(code);
    assert!(!name.is_null());
    // SAFETY: the exported helper returns static NUL-terminated text.
    assert_eq!(unsafe { CStr::from_ptr(name) }, c"ok");
    assert_eq!(output.to_bits(), expected.to_bits());
}

macro_rules! solver_boundaries {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $lo:expr, $hi:expr, $p:expr) => {
        #[test]
        fn $test() -> Result<(), Error> {
            // Given f32 dry-bulb bounds, when the exported solvers run, then
            // both terminate successfully with the core's exact output bits.
            let vap_pres = $core::sat_vap_pres(($lo + $hi) * 0.5)?;
            for dry in [$lo, $hi] {
                let expected = $core::t_dew_point_from_vap_pres(dry, vap_pres)?;
                let mut out = f32::from_bits(0x7fc0_1234);
                // SAFETY: out is aligned, writable storage for one f32.
                let code = unsafe { capi::$dew(dry, vap_pres, &raw mut out) };
                assert_success(code, out, expected);

                for ratio in [1.0e-7, 0.01] {
                    let expected = $core::t_wet_bulb_from_hum_ratio(dry, ratio, $p)?;
                    // SAFETY: out is aligned, writable storage for one f32.
                    let code = unsafe { capi::$wet(dry, ratio, $p, &raw mut out) };
                    assert_success(code, out, expected);
                }
            }
            Ok(())
        }
    };
}

solver_boundaries!(
    si_f32_solver_bounds_match_core,
    si32,
    rm_psychro_t_dew_point_from_vap_pres_si_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_si_f32,
    -100.0,
    200.0,
    101_325.0
);
solver_boundaries!(
    ip_f32_solver_bounds_match_core,
    ip32,
    rm_psychro_t_dew_point_from_vap_pres_ip_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32,
    -148.0,
    392.0,
    14.696
);
