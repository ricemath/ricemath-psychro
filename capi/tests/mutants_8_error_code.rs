//! Single-precision discontinuity checks supporting error-code equivalence.

use core::ffi::CStr;
use ricemath_psychro::Error;
use ricemath_psychro_capi as capi;

fn assert_success(code: i32, output: f32, expected: f32) {
    assert_eq!(code, 0);
    assert_eq!(capi::rm_psychro_error_kind(code), 0);
    let name = capi::rm_psychro_error_kind_name(code);
    assert!(!name.is_null());
    // SAFETY: the exported helper returns static NUL-terminated text.
    let name = unsafe { CStr::from_ptr(name) };
    assert_eq!(name.to_bytes_with_nul(), b"ok\0");
    assert_eq!(output.to_bits(), expected.to_bits());
}

macro_rules! discontinuity_probes {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $triple:expr, $dry:expr, $pressure:expr) => {
        #[test]
        fn $test() -> Result<(), Error> {
            // Given adjacent f32 inputs around the saturation branch boundary,
            // when both C solvers run, then status and output bits match the core.
            let triple: f32 = $triple;
            for temperature in [
                f32::from_bits(triple.to_bits() - 1),
                triple,
                f32::from_bits(triple.to_bits() + 1),
            ] {
                let vapour = ricemath_psychro::$core::sat_vap_pres(temperature)?;
                let expected = ricemath_psychro::$core::t_dew_point_from_vap_pres($dry, vapour)?;
                let mut output = f32::from_bits(0x7fc0_4321);
                // SAFETY: output is aligned, writable storage for one f32.
                let code = unsafe { capi::$dew($dry, vapour, &raw mut output) };
                assert_success(code, output, expected);

                let humidity = ricemath_psychro::$core::hum_ratio_from_vap_pres(vapour, $pressure)?;
                let expected =
                    ricemath_psychro::$core::t_wet_bulb_from_hum_ratio($dry, humidity, $pressure)?;
                // SAFETY: output is aligned, writable storage for one f32.
                let code = unsafe { capi::$wet($dry, humidity, $pressure, &raw mut output) };
                assert_success(code, output, expected);
            }
            Ok(())
        }
    };
}

discontinuity_probes!(
    si_f32_solvers_converge_around_triple_point,
    si32,
    rm_psychro_t_dew_point_from_vap_pres_si_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_si_f32,
    0.01,
    20.0,
    101_325.0
);

discontinuity_probes!(
    ip_f32_solvers_converge_around_triple_point,
    ip32,
    rm_psychro_t_dew_point_from_vap_pres_ip_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32,
    32.018,
    68.0,
    14.696
);
