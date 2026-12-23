//! Reachable C error codes around the equivalent `NoConvergence` arm.

use core::ffi::CStr;
use ricemath_psychro::{Error, ErrorKind};
use ricemath_psychro_capi as capi;

fn assert_text(code: i32, expected: &CStr) {
    assert_eq!(capi::rm_psychro_error_kind(code), code & 255);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper returns static NUL-terminated text.
    let text = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(text, expected);
    assert_eq!(text.to_bytes_with_nul().last(), Some(&0));
}

fn assert_success(code: i32) {
    assert_eq!(code, 0);
    assert_text(code, c"ok");
}

fn assert_core_error(code: i32, expected: i32, error: Error) {
    assert_eq!(error.kind(), ErrorKind::OutOfRange);
    assert_eq!(error.input(), "vap_pres");
    assert_eq!(code, expected);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper returns static NUL-terminated text.
    let text = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(text.to_bytes(), error.kind().as_str().as_bytes());
    assert_eq!(capi::rm_psychro_error_kind(code), expected & 255);
    assert_eq!(text.to_bytes_with_nul().last(), Some(&0));
}

#[test]
fn every_kind_name_matches_its_low_byte_and_ends_with_nul() {
    // Given every documented kind, when the exports decode it with and without
    // input bits, then the low byte and the static name stay exact, including the nul.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"out_of_range"),
        (2, c"inconsistent_inputs"),
        (3, c"no_convergence"),
        (4, c"non_finite"),
        (5, c"null_pointer"),
        (6, c"bad_std_dev"),
        (7, c"bad_correlation"),
        (8, c"unavailable"),
        (9, c"unknown"),
        (255, c"unknown"),
    ] {
        for high in [0, 256, 512, 768] {
            assert_text(high | kind, name);
        }
    }
}

macro_rules! bundle_ends {
    ($test:ident, $sat:path, $bundle:path, $call:ident, $float:ty, $lo:expr, $hi:expr, $zero:expr, $one:expr, $two:expr) => {
        #[test]
        fn $test() -> Result<(), Error> {
            // Given both dry-bulb bounds and relative humidity at 0 and 1, when
            // the bundle export runs, then success code 0 carries the core bits.
            let pressure = $sat($hi)? * $two;
            for dry in [$lo, $hi] {
                for rel_hum in [$zero, $one] {
                    let state = $bundle(dry, rel_hum, pressure)?;
                    let mut hum_ratio = <$float>::NAN;
                    let mut t_wet_bulb = <$float>::NAN;
                    let mut t_dew_point = <$float>::NAN;
                    let mut vap_pres = <$float>::NAN;
                    let mut enthalpy = <$float>::NAN;
                    let mut volume = <$float>::NAN;
                    let mut degree = <$float>::NAN;
                    // SAFETY: each pointer is aligned, writable storage for one value.
                    let code = unsafe {
                        capi::$call(
                            dry,
                            rel_hum,
                            pressure,
                            &raw mut hum_ratio,
                            &raw mut t_wet_bulb,
                            &raw mut t_dew_point,
                            &raw mut vap_pres,
                            &raw mut enthalpy,
                            &raw mut volume,
                            &raw mut degree,
                        )
                    };
                    assert_success(code);
                    assert_eq!(hum_ratio.to_bits(), state.hum_ratio.to_bits());
                    assert_eq!(t_wet_bulb.to_bits(), state.t_wet_bulb.to_bits());
                    assert_eq!(t_dew_point.to_bits(), state.t_dew_point.to_bits());
                    assert_eq!(vap_pres.to_bits(), state.vap_pres.to_bits());
                    assert_eq!(enthalpy.to_bits(), state.moist_air_enthalpy.to_bits());
                    assert_eq!(volume.to_bits(), state.moist_air_volume.to_bits());
                    assert_eq!(degree.to_bits(), state.degree_of_saturation.to_bits());
                }
            }
            Ok(())
        }
    };
}

bundle_ends!(
    si_bundle_ends_match_core,
    ricemath_psychro::si::sat_vap_pres,
    ricemath_psychro::si::calc_from_rel_hum,
    rm_psychro_calc_from_rel_hum_si,
    f64,
    -100.0,
    200.0,
    0.0,
    1.0,
    2.0
);
bundle_ends!(
    ip_bundle_ends_match_core,
    ricemath_psychro::ip::sat_vap_pres,
    ricemath_psychro::ip::calc_from_rel_hum,
    rm_psychro_calc_from_rel_hum_ip,
    f64,
    -148.0,
    392.0,
    0.0,
    1.0,
    2.0
);
bundle_ends!(
    si_f32_bundle_ends_match_core,
    ricemath_psychro::si32::sat_vap_pres,
    ricemath_psychro::si32::calc_from_rel_hum,
    rm_psychro_calc_from_rel_hum_si_f32,
    f32,
    -100.0_f32,
    200.0_f32,
    0.0_f32,
    1.0_f32,
    2.0_f32
);
bundle_ends!(
    ip_f32_bundle_ends_match_core,
    ricemath_psychro::ip32::sat_vap_pres,
    ricemath_psychro::ip32::calc_from_rel_hum,
    rm_psychro_calc_from_rel_hum_ip_f32,
    f32,
    -148.0_f32,
    392.0_f32,
    0.0_f32,
    1.0_f32,
    2.0_f32
);

macro_rules! zero_vapour {
    ($test:ident, $core:path, $call:ident, $float:ty, $dry:expr, $zero:expr, $sentinel:expr) => {
        #[test]
        fn $test() {
            // Given vapour pressure zero, when the dew-point export runs, then
            // the packed code is the core out-of-range error and the output is unchanged.
            let result = $core($dry, $zero);
            assert!(result.is_err());
            let sentinel: $float = $sentinel;
            let mut out = sentinel;
            // SAFETY: out is aligned, writable storage for one value.
            let code = unsafe { capi::$call($dry, $zero, &raw mut out) };
            if let Err(error) = result {
                // Kind 1 on the second input: 1 + 256 * 2.
                assert_core_error(code, 513, error);
            }
            assert_eq!(out.to_bits(), sentinel.to_bits());
        }
    };
}

zero_vapour!(
    si_zero_vapour_pressure_is_out_of_range,
    ricemath_psychro::si::t_dew_point_from_vap_pres,
    rm_psychro_t_dew_point_from_vap_pres_si,
    f64,
    20.0,
    0.0,
    f64::from_bits(0x7ff8_0000_0000_1234)
);
zero_vapour!(
    ip_zero_vapour_pressure_is_out_of_range,
    ricemath_psychro::ip::t_dew_point_from_vap_pres,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    f64,
    68.0,
    0.0,
    f64::from_bits(0x7ff8_0000_0000_1234)
);
zero_vapour!(
    si_f32_zero_vapour_pressure_is_out_of_range,
    ricemath_psychro::si32::t_dew_point_from_vap_pres,
    rm_psychro_t_dew_point_from_vap_pres_si_f32,
    f32,
    20.0_f32,
    0.0_f32,
    f32::from_bits(0x7fc0_1234)
);
zero_vapour!(
    ip_f32_zero_vapour_pressure_is_out_of_range,
    ricemath_psychro::ip32::t_dew_point_from_vap_pres,
    rm_psychro_t_dew_point_from_vap_pres_ip_f32,
    f32,
    68.0_f32,
    0.0_f32,
    f32::from_bits(0x7fc0_1234)
);

#[test]
fn null_dew_point_output_is_kind_five_and_not_written() {
    // Given a null dew-point output, when the export is called, then the code
    // is the null-pointer kind and no solver error is packed.
    // SAFETY: the export checks the pointer and does not write through null.
    let code = unsafe {
        capi::rm_psychro_t_dew_point_from_vap_pres_si(20.0, 1_000.0, core::ptr::null_mut())
    };
    assert_eq!(code, 5);
    assert_text(code, c"null_pointer");
}
