//! Exported solver bounds and error decoding for the unreachable solver-cap error.

use core::ffi::CStr;
use ricemath_psychro::Error;
use ricemath_psychro_capi as capi;

#[test]
fn kind_codes_and_names_include_no_convergence() {
    // Given documented kinds with input-position bits, when decoded through
    // the exports, then each numeric kind and NUL-terminated name is exact.
    for (kind, expected) in [
        (0, c"ok"),
        (1, c"out_of_range"),
        (2, c"inconsistent_inputs"),
        (3, c"no_convergence"),
        (4, c"non_finite"),
        (5, c"null_pointer"),
        (255, c"unknown"),
    ] {
        for input_bits in [0, 256, 512, 768, 1024, i32::MIN] {
            let code = input_bits | kind;
            assert_eq!(capi::rm_psychro_error_kind(code), kind);
            let pointer = capi::rm_psychro_error_kind_name(code);
            assert!(!pointer.is_null());
            // SAFETY: the exported helper returns static NUL-terminated text.
            let actual = unsafe { CStr::from_ptr(pointer) };
            assert_eq!(actual.to_bytes_with_nul(), expected.to_bytes_with_nul());
        }
    }
}

macro_rules! solver_extremes {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $float:ty, $lo:expr, $hi:expr) => {
        #[test]
        fn $test() -> Result<(), Error> {
            // Given both temperature bounds, when both solver exports run at
            // saturation, then exact codes and output bits match the core,
            // including range errors caused by rounding a boundary pressure.
            let check =
                |code: i32, output: $float, expected: Result<$float, Error>, input: &str| {
                    let name = match expected {
                        Ok(value) => {
                            assert_eq!(code, 0);
                            assert_eq!(output.to_bits(), value.to_bits());
                            "ok"
                        }
                        Err(error) => {
                            assert_eq!(error.kind(), ricemath_psychro::ErrorKind::OutOfRange);
                            assert_eq!(error.input(), input);
                            assert_eq!(code, 513);
                            assert_eq!(output.to_bits(), <$float>::NAN.to_bits());
                            error.kind().as_str()
                        }
                    };
                    assert_eq!(capi::rm_psychro_error_kind(code), code & 255);
                    let pointer = capi::rm_psychro_error_kind_name(code);
                    assert!(!pointer.is_null());
                    // SAFETY: the exported helper returns static NUL-terminated text.
                    let actual = unsafe { CStr::from_ptr(pointer) };
                    assert_eq!(actual.to_bytes(), name.as_bytes());
                    assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
                };
            for dry in [$lo, $hi] {
                let vap_pres = ricemath_psychro::$core::sat_vap_pres(dry)?;
                let pressure = vap_pres * 2.0;
                let ratio = ricemath_psychro::$core::hum_ratio_from_vap_pres(vap_pres, pressure)?;
                let expected_dew =
                    ricemath_psychro::$core::t_dew_point_from_vap_pres(dry, vap_pres);
                let expected_wet =
                    ricemath_psychro::$core::t_wet_bulb_from_hum_ratio(dry, ratio, pressure);
                let mut dew: $float = <$float>::NAN;
                let mut wet: $float = <$float>::NAN;
                // SAFETY: dew is aligned, writable storage for one output.
                let code = unsafe { capi::$dew(dry, vap_pres, &raw mut dew) };
                check(code, dew, expected_dew, "vap_pres");
                // SAFETY: wet is aligned, writable storage for one output.
                let code = unsafe { capi::$wet(dry, ratio, pressure, &raw mut wet) };
                check(code, wet, expected_wet, "hum_ratio");

                // Given pressure zero, when the wet-bulb export runs, then the
                // third-input error is code 769 and leaves output bits intact.
                let result = ricemath_psychro::$core::t_wet_bulb_from_hum_ratio(dry, ratio, 0.0);
                assert!(result.is_err());
                let sentinel = wet.to_bits();
                // SAFETY: wet is aligned, writable storage for one output.
                let code = unsafe { capi::$wet(dry, ratio, 0.0, &raw mut wet) };
                assert_eq!(code, 769);
                assert_eq!(capi::rm_psychro_error_kind(code), 1);
                assert_eq!(wet.to_bits(), sentinel);
                if let Err(error) = result {
                    assert_eq!(error.input(), "pressure");
                    assert_eq!(error.kind().as_str(), "out_of_range");
                }
            }
            Ok(())
        }
    };
}

solver_extremes!(
    si_solver_extremes_match_core,
    si,
    rm_psychro_t_dew_point_from_vap_pres_si,
    rm_psychro_t_wet_bulb_from_hum_ratio_si,
    f64,
    -100.0,
    200.0
);
solver_extremes!(
    ip_solver_extremes_match_core,
    ip,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip,
    f64,
    -148.0,
    392.0
);
solver_extremes!(
    si_f32_solver_extremes_match_core,
    si32,
    rm_psychro_t_dew_point_from_vap_pres_si_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_si_f32,
    f32,
    -100.0_f32,
    200.0_f32
);
solver_extremes!(
    ip_f32_solver_extremes_match_core,
    ip32,
    rm_psychro_t_dew_point_from_vap_pres_ip_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32,
    f32,
    -148.0_f32,
    392.0_f32
);
