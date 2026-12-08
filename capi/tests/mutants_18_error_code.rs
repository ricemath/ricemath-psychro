//! Error codes of the indirect solver exports, supporting the equivalent `NoConvergence` arm.
//!
//! Rows 16 and 17 swept the exports that call the solver directly. These tests sweep the
//! exports that reach the dew-point or wet-bulb solver through another core function.

use core::ffi::CStr;
use ricemath_psychro::{Error, ErrorKind};
use ricemath_psychro_capi as capi;

const EXTREMES: [f64; 10] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::MAX,
    -f64::MAX,
    f64::MIN_POSITIVE,
    0.0,
    1.0e300,
    0.5,
    -50.0,
];

/// Checks one C result against the core result for the same inputs.
fn check(code: i32, out: f64, expected: Result<f64, Error>) {
    match expected {
        Ok(value) => {
            assert_eq!(code, 0);
            assert_eq!(out.to_bits(), value.to_bits());
        }
        Err(error) => {
            // The solvers end before their iteration cap, so the core never gives this kind.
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

macro_rules! indirect_solver_codes {
    (
        $test:ident,
        $units:ident,
        $pressure:expr,
        [$($three:ident => $core3:ident),*],
        [$($two:ident => $core2:ident),*]
    ) => {
        #[test]
        fn $test() {
            // Given extreme and boundary inputs, when the indirect C solvers run, then each
            // code is 0 with the core bits, or the kind name of the core error, never kind 3.
            for dry in EXTREMES {
                for second in EXTREMES {
                    $(
                        let mut out = f64::NAN;
                        // SAFETY: out is aligned, writable storage for one f64.
                        let code = unsafe { capi::$two(dry, second, &raw mut out) };
                        check(code, out, ricemath_psychro::$units::$core2(dry, second));
                    )*
                    for pressure in [$pressure, f64::NAN, 0.0, f64::MAX] {
                        $(
                            let mut out = f64::NAN;
                            // SAFETY: out is aligned, writable storage for one f64.
                            let code = unsafe { capi::$three(dry, second, pressure, &raw mut out) };
                            check(
                                code,
                                out,
                                ricemath_psychro::$units::$core3(dry, second, pressure),
                            );
                        )*
                    }
                }
            }
        }
    };
}

indirect_solver_codes!(
    si_indirect_solver_inputs_never_give_kind_three,
    si,
    101_325.0,
    [
        rm_psychro_t_dew_point_from_hum_ratio_si => t_dew_point_from_hum_ratio,
        rm_psychro_t_dew_point_from_t_wet_bulb_si => t_dew_point_from_t_wet_bulb,
        rm_psychro_t_wet_bulb_from_rel_hum_si => t_wet_bulb_from_rel_hum,
        rm_psychro_t_wet_bulb_from_t_dew_point_si => t_wet_bulb_from_t_dew_point
    ],
    [rm_psychro_t_dew_point_from_rel_hum_si => t_dew_point_from_rel_hum]
);
indirect_solver_codes!(
    ip_indirect_solver_inputs_never_give_kind_three,
    ip,
    14.696,
    [
        rm_psychro_t_dew_point_from_hum_ratio_ip => t_dew_point_from_hum_ratio,
        rm_psychro_t_dew_point_from_t_wet_bulb_ip => t_dew_point_from_t_wet_bulb,
        rm_psychro_t_wet_bulb_from_rel_hum_ip => t_wet_bulb_from_rel_hum,
        rm_psychro_t_wet_bulb_from_t_dew_point_ip => t_wet_bulb_from_t_dew_point
    ],
    [rm_psychro_t_dew_point_from_rel_hum_ip => t_dew_point_from_rel_hum]
);
