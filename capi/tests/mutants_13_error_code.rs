//! C error decoding and solver boundaries for the unreachable convergence error.

use core::ffi::CStr;
use ricemath_psychro::{Error, ip, si};
use ricemath_psychro_capi as capi;

fn assert_status(code: i32, expected: i32, name: &CStr) {
    assert_eq!(code, expected);
    assert_eq!(capi::rm_psychro_error_kind(code), expected & 255);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper returns a static NUL-terminated string.
    let actual = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(actual.to_bytes_with_nul(), name.to_bytes_with_nul());
}

#[test]
fn all_kinds_decode_exactly_with_input_bits() {
    // Given each documented kind and an unknown kind, when input bits are
    // present, then the exported kind and NUL-terminated name stay exact.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"out_of_range"),
        (2, c"inconsistent_inputs"),
        (3, c"no_convergence"),
        (4, c"non_finite"),
        (5, c"null_pointer"),
        (255, c"unknown"),
    ] {
        for high in [0, 256, 512, 768, i32::MIN] {
            assert_status(high | kind, high | kind, name);
        }
    }
}

macro_rules! solver_brackets {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $lo:expr, $triple:expr, $hi:expr) => {
        #[test]
        fn $test() -> Result<(), Error> {
            // Given endpoint saturation pressures and adjacent pressures around
            // the triple point, when C inversion runs, then it succeeds with core bits.
            let triple_pressure = $core::sat_vap_pres($triple)?;
            for pressure in [
                $core::sat_vap_pres($lo)?,
                f64::from_bits(triple_pressure.to_bits() - 1),
                triple_pressure,
                f64::from_bits(triple_pressure.to_bits() + 1),
                $core::sat_vap_pres($hi)?,
            ] {
                for dry in [$lo, $triple, $hi] {
                    let expected = $core::t_dew_point_from_vap_pres(dry, pressure)?;
                    let mut output = f64::NAN;
                    // SAFETY: output is aligned, writable storage for one f64.
                    let code = unsafe { capi::$dew(dry, pressure, &raw mut output) };
                    assert_status(code, 0, c"ok");
                    assert_eq!(output.to_bits(), expected.to_bits());
                }
            }

            // Given the largest temperature bracket and humidity endpoints,
            // when C wet-bulb inversion runs, then it succeeds with core bits.
            let pressure = 2.0 * $core::sat_vap_pres($hi)?;
            let saturated = $core::sat_hum_ratio($hi, pressure)?;
            for ratio in [0.0, saturated] {
                let expected = $core::t_wet_bulb_from_hum_ratio($hi, ratio, pressure)?;
                let mut output = f64::NAN;
                // SAFETY: output is aligned, writable storage for one f64.
                let code = unsafe { capi::$wet($hi, ratio, pressure, &raw mut output) };
                assert_status(code, 0, c"ok");
                assert_eq!(output.to_bits(), expected.to_bits());
            }
            Ok(())
        }
    };
}

solver_brackets!(
    si_solver_brackets_match_core,
    si,
    rm_psychro_t_dew_point_from_vap_pres_si,
    rm_psychro_t_wet_bulb_from_hum_ratio_si,
    -100.0,
    0.01,
    200.0
);
solver_brackets!(
    ip_solver_brackets_match_core,
    ip,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip,
    -148.0,
    32.018,
    392.0
);
