//! Solver discontinuity checks supporting the error-code equivalence analysis.

use core::ffi::CStr;
use ricemath_psychro::Error;
use ricemath_psychro_capi as capi;

fn assert_success(code: i32) {
    assert_eq!(code, 0);
    assert_eq!(capi::rm_psychro_error_kind(code), 0);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper returns static NUL-terminated text.
    let name = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(name.to_bytes_with_nul(), b"ok\0");
}

macro_rules! triple_point_probes {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $triple:expr, $dry:expr, $pressure:expr) => {
        #[test]
        fn $test() -> Result<(), Error> {
            // Given adjacent temperatures around the saturation branch boundary,
            // when both C solvers run, then they succeed with the exact core bits.
            let triple: f64 = $triple;
            for temperature in [
                f64::from_bits(triple.to_bits() - 1),
                triple,
                f64::from_bits(triple.to_bits() + 1),
            ] {
                let vapour = ricemath_psychro::$core::sat_vap_pres(temperature)?;
                let expected =
                    ricemath_psychro::$core::t_dew_point_from_vap_pres($dry, vapour)?;
                let mut output = f64::NAN;
                // SAFETY: output is aligned, writable storage for one f64.
                let code = unsafe { capi::$dew($dry, vapour, &raw mut output) };
                assert_success(code);
                assert_eq!(output.to_bits(), expected.to_bits());

                let humidity =
                    ricemath_psychro::$core::hum_ratio_from_vap_pres(vapour, $pressure)?;
                let expected = ricemath_psychro::$core::t_wet_bulb_from_hum_ratio(
                    $dry, humidity, $pressure,
                )?;
                let mut output = f64::NAN;
                // SAFETY: output is aligned, writable storage for one f64.
                let code = unsafe { capi::$wet($dry, humidity, $pressure, &raw mut output) };
                assert_success(code);
                assert_eq!(output.to_bits(), expected.to_bits());
            }
            Ok(())
        }
    };
}

triple_point_probes!(
    si_solvers_converge_around_triple_point,
    si,
    rm_psychro_t_dew_point_from_vap_pres_si,
    rm_psychro_t_wet_bulb_from_hum_ratio_si,
    0.01,
    20.0,
    101_325.0
);

triple_point_probes!(
    ip_solvers_converge_around_triple_point,
    ip,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip,
    32.018,
    68.0,
    14.696
);
