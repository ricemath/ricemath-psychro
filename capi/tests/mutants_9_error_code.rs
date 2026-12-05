//! Boundary checks supporting the equivalent solver-error arm analysis.

use core::ffi::CStr;
use ricemath_psychro::{Error, ErrorKind};
use ricemath_psychro_capi as capi;

fn assert_solver_result(code: i32, output: f64, expected: Result<f64, Error>, sentinel: f64) {
    let name = match expected {
        Ok(value) => {
            assert_eq!(code, 0);
            assert_eq!(output.to_bits(), value.to_bits());
            c"ok"
        }
        Err(error) => {
            assert_eq!(error.kind(), ErrorKind::OutOfRange);
            assert_eq!(error.input(), "vap_pres");
            assert_eq!(code, 513);
            assert_eq!(output.to_bits(), sentinel.to_bits());
            c"out_of_range"
        }
    };
    assert_eq!(capi::rm_psychro_error_kind(code), code & 255);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper returns a static NUL-terminated string.
    let text = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(text, name);
    assert_eq!(text.to_bytes_with_nul().last(), Some(&0));
}

// Every caller supplies a finite, positive, normal value.
fn adjacent_positive(value: f64) -> [f64; 3] {
    [
        f64::from_bits(value.to_bits() - 1),
        value,
        f64::from_bits(value.to_bits() + 1),
    ]
}

macro_rules! solver_boundaries {
    ($test:ident, $core:ident, $dew:ident, $wet:ident, $lo:expr, $hi:expr, $triple:expr) => {
        #[test]
        fn $test() -> Result<(), Error> {
            // Given endpoint and triple-point pressures and their adjacent floats,
            // when C solvers run, then codes, names and output bits match the core.
            let lo: f64 = $lo;
            let hi: f64 = $hi;
            let triple: f64 = $triple;
            let pressure = ricemath_psychro::$core::sat_vap_pres(hi)? * 2.0;
            let sentinel = f64::from_bits(0x7ff8_0000_0000_4321);
            for source in [lo, hi].into_iter().chain(adjacent_positive(triple)) {
                let pw = ricemath_psychro::$core::sat_vap_pres(source)?;
                for vap_pres in adjacent_positive(pw) {
                    let expected =
                        ricemath_psychro::$core::t_dew_point_from_vap_pres(hi, vap_pres);
                    let mut output = sentinel;
                    // SAFETY: output is aligned, writable storage for one f64.
                    let code = unsafe { capi::$dew(hi, vap_pres, &raw mut output) };
                    assert_solver_result(code, output, expected, sentinel);
                }
                let ratio =
                    ricemath_psychro::$core::hum_ratio_from_t_dew_point(source, pressure)?;
                for hum_ratio in adjacent_positive(ratio) {
                    let expected = ricemath_psychro::$core::t_wet_bulb_from_hum_ratio(
                        hi, hum_ratio, pressure,
                    );
                    let mut output = sentinel;
                    // SAFETY: output is aligned, writable storage for one f64.
                    let code = unsafe { capi::$wet(hi, hum_ratio, pressure, &raw mut output) };
                    assert_solver_result(code, output, expected, sentinel);
                }
            }
            Ok(())
        }
    };
}

solver_boundaries!(
    si_adjacent_solver_boundaries_match_core,
    si,
    rm_psychro_t_dew_point_from_vap_pres_si,
    rm_psychro_t_wet_bulb_from_hum_ratio_si,
    -100.0,
    200.0,
    0.01
);
solver_boundaries!(
    ip_adjacent_solver_boundaries_match_core,
    ip,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip,
    -148.0,
    392.0,
    32.018
);
