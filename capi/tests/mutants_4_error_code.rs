//! Interior solver checks supporting the equivalent error-arm analysis.

use core::ffi::CStr;
use ricemath_psychro::{ip, si};
use ricemath_psychro_capi as capi;

fn assert_success(code: i32, out: f64, expected: f64) {
    assert_eq!(code, 0);
    assert_eq!(capi::rm_psychro_error_kind(code), 0);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper returns static NUL-terminated text.
    let name = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(name.to_bytes_with_nul(), b"ok\0");
    assert_eq!(out.to_bits(), expected.to_bits());
}

macro_rules! interior_solvers {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $triple:expr, $dry:expr, $p:expr) => {
        #[test]
        fn $test() -> Result<(), ricemath_psychro::Error> {
            // Given targets around zero and adjacent to the triple point,
            // when the exported solvers run, then both converge with the core's output bits.
            let triple: f64 = $triple;
            for source in [
                -1.0e-15,
                0.0,
                1.0e-15,
                f64::from_bits(triple.to_bits() - 1),
                triple,
                f64::from_bits(triple.to_bits() + 1),
            ] {
                let vap_pres = $core::sat_vap_pres(source)?;
                let expected = $core::t_dew_point_from_vap_pres($dry, vap_pres)?;
                let mut out = f64::NAN;
                // SAFETY: out is aligned, writable storage for one f64.
                let code = unsafe { capi::$dew($dry, vap_pres, &raw mut out) };
                assert_success(code, out, expected);

                let ratio = $core::hum_ratio_from_t_dew_point(source, $p)?;
                let expected = $core::t_wet_bulb_from_hum_ratio($dry, ratio, $p)?;
                out = f64::NAN;
                // SAFETY: out is aligned, writable storage for one f64.
                let code = unsafe { capi::$wet($dry, ratio, $p, &raw mut out) };
                assert_success(code, out, expected);
            }
            Ok(())
        }
    };
}

interior_solvers!(
    si_interior_solvers_converge_and_match_core,
    si,
    rm_psychro_t_dew_point_from_vap_pres_si,
    rm_psychro_t_wet_bulb_from_hum_ratio_si,
    0.01,
    200.0,
    10_000_000.0
);
interior_solvers!(
    ip_interior_solvers_converge_and_match_core,
    ip,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip,
    32.018,
    392.0,
    2_000.0
);
