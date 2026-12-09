//! f32 solver error codes at extreme inputs, supporting the equivalent `NoConvergence` arm.

use core::ffi::CStr;
use ricemath_psychro::{Error, ErrorKind};
use ricemath_psychro_capi as capi;

const EXTREMES: [f32; 12] = [
    f32::NAN,
    f32::INFINITY,
    f32::NEG_INFINITY,
    f32::MAX,
    -f32::MAX,
    f32::MIN_POSITIVE,
    -0.0,
    0.0,
    1.0e30,
    -1.0e30,
    1.0,
    -1.0,
];

/// Checks one C result against the core result for the same f32 inputs.
fn check(code: i32, out: f32, expected: Result<f32, Error>) {
    match expected {
        Ok(value) => {
            assert_eq!(code, 0);
            assert_eq!(out.to_bits(), value.to_bits());
        }
        Err(error) => {
            // The f32 wrappers use the f64 solvers, which end before their iteration cap.
            assert_ne!(error.kind(), ErrorKind::NoConvergence);
            assert_ne!(code & 255, 3);
            assert_eq!(capi::rm_psychro_error_kind(code), code & 255);
            // SAFETY: the function returns a static, NUL-terminated string.
            let name = unsafe { CStr::from_ptr(capi::rm_psychro_error_kind_name(code)) };
            assert_eq!(name.to_bytes(), error.kind().as_str().as_bytes());
            assert!(code >= 256, "the code names the input");
        }
    }
}

macro_rules! extreme_f32_solver_codes {
    ($test:ident, $units:ident, $dew:ident, $wet:ident, $pressure:expr) => {
        #[test]
        fn $test() {
            // Given extreme f32 inputs, when the f32 C solvers run, then each code is 0
            // with the core bits, or the kind name of the core error, never kind 3.
            for dry in EXTREMES {
                for second in EXTREMES {
                    let mut dew = f32::NAN;
                    // SAFETY: dew is aligned, writable storage for one f32.
                    let code = unsafe { capi::$dew(dry, second, &raw mut dew) };
                    check(
                        code,
                        dew,
                        ricemath_psychro::$units::t_dew_point_from_vap_pres(dry, second),
                    );
                    for pressure in [$pressure, f32::NAN, 0.0, f32::MAX] {
                        let mut wet = f32::NAN;
                        // SAFETY: wet is aligned, writable storage for one f32.
                        let code = unsafe { capi::$wet(dry, second, pressure, &raw mut wet) };
                        check(
                            code,
                            wet,
                            ricemath_psychro::$units::t_wet_bulb_from_hum_ratio(
                                dry, second, pressure,
                            ),
                        );
                    }
                }
            }
        }
    };
}

extreme_f32_solver_codes!(
    si32_extreme_solver_inputs_never_give_kind_three,
    si32,
    rm_psychro_t_dew_point_from_vap_pres_si_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_si_f32,
    101_325.0
);

extreme_f32_solver_codes!(
    ip32_extreme_solver_inputs_never_give_kind_three,
    ip32,
    rm_psychro_t_dew_point_from_vap_pres_ip_f32,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32,
    14.696
);

#[test]
fn kind_three_decodes_to_no_convergence_with_any_input_position() {
    // Given code 3 with input positions 0 to 3 in the high bits, when it is decoded,
    // then the kind is 3 and the name is the core name of `NoConvergence`.
    for position in 0..4 {
        let code = 3 + 256 * position;
        assert_eq!(capi::rm_psychro_error_kind(code), 3);
        // SAFETY: the function returns a static, NUL-terminated string.
        let name = unsafe { CStr::from_ptr(capi::rm_psychro_error_kind_name(code)) };
        assert_eq!(
            name.to_bytes(),
            ErrorKind::NoConvergence.as_str().as_bytes()
        );
    }
}
