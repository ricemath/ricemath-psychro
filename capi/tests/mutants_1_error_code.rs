//! Regression tests for the C error-code and static-string contract.

use core::ffi::{CStr, c_char};
use ricemath_psychro::{Error, ErrorKind, si};
use ricemath_psychro_capi as capi;

fn assert_text(pointer: *const c_char, expected: &CStr) {
    assert!(!pointer.is_null());
    // SAFETY: the exported helper promises a static NUL-terminated string.
    let actual = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(actual, expected);
    assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
}

#[test]
fn every_kind_has_its_exact_name_with_and_without_input_bits() {
    // Given every documented kind and unknown low bytes, when decoded through
    // the exports, then input bits do not change either the kind or its name.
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
        for high_bits in [0, 256, 768, 0x1234_5600, i32::MIN, -256] {
            let code = high_bits | kind;
            assert_eq!(capi::rm_psychro_error_kind(code), kind);
            assert_text(capi::rm_psychro_error_kind_name(code), name);
        }
    }
}

fn assert_error(code: i32, expected: i32, error: Error, input: &str, kind: ErrorKind) {
    assert_eq!(error.input(), input);
    assert_eq!(error.kind(), kind);
    assert_eq!(code, expected);
    assert_eq!(capi::rm_psychro_error_kind(code), expected & 255);
    let pointer = capi::rm_psychro_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper promises a static NUL-terminated string.
    let name = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(name.to_bytes(), error.kind().as_str().as_bytes());
}

#[test]
fn exported_errors_pack_first_second_and_third_input_positions() {
    // Given bad inputs at each argument position, when C and Rust are called,
    // then the exact packed code identifies the core error and preserves output.
    let sentinel = f64::from_bits(0x7ff8_0000_0000_1234);
    for (t, rh, p, expected, input, kind) in [
        (
            -101.0,
            0.5,
            101_325.0,
            257,
            "t_dry_bulb",
            ErrorKind::OutOfRange,
        ),
        (20.0, 1.5, 101_325.0, 513, "rel_hum", ErrorKind::OutOfRange),
        (20.0, 0.5, 0.0, 769, "pressure", ErrorKind::OutOfRange),
        (
            f64::NAN,
            0.5,
            101_325.0,
            260,
            "t_dry_bulb",
            ErrorKind::NonFinite,
        ),
        (
            20.0,
            f64::INFINITY,
            101_325.0,
            516,
            "rel_hum",
            ErrorKind::NonFinite,
        ),
        (
            20.0,
            0.5,
            f64::NEG_INFINITY,
            772,
            "pressure",
            ErrorKind::NonFinite,
        ),
    ] {
        let result = si::hum_ratio_from_rel_hum(t, rh, p);
        assert!(result.is_err());
        let mut out = sentinel;
        // SAFETY: out is aligned, writable storage for one f64.
        let code = unsafe { capi::rm_psychro_hum_ratio_from_rel_hum_si(t, rh, p, &raw mut out) };
        if let Err(error) = result {
            assert_error(code, expected, error, input, kind);
        }
        assert_eq!(out.to_bits(), sentinel.to_bits());
    }
}

#[test]
fn inconsistent_inputs_keep_the_exact_error_code_and_output() {
    // Given a wet bulb above the dry bulb, when both APIs are called, then
    // the C error identifies the same second input and leaves output untouched.
    let result = si::hum_ratio_from_t_wet_bulb(20.0, 21.0, 101_325.0);
    assert!(result.is_err());
    let mut out = -123.0_f64;
    // SAFETY: out is aligned, writable storage for one f64.
    let code = unsafe {
        capi::rm_psychro_hum_ratio_from_t_wet_bulb_si(20.0, 21.0, 101_325.0, &raw mut out)
    };
    if let Err(error) = result {
        assert_error(
            code,
            514,
            error,
            "t_wet_bulb",
            ErrorKind::InconsistentInputs,
        );
    }
    assert_eq!(out.to_bits(), (-123.0_f64).to_bits());
}

#[test]
fn boundary_success_and_null_output_have_exact_codes() -> Result<(), Error> {
    // Given exact relative-humidity bounds, when called through C, then the
    // successful output matches Rust bit for bit; a null output returns kind 5.
    for rh in [0.0, 1.0] {
        let expected = si::hum_ratio_from_rel_hum(20.0, rh, 101_325.0)?;
        let mut out = -123.0;
        // SAFETY: out is aligned, writable storage for one f64.
        let code = unsafe {
            capi::rm_psychro_hum_ratio_from_rel_hum_si(20.0, rh, 101_325.0, &raw mut out)
        };
        assert_eq!(code, 0);
        assert_eq!(out.to_bits(), expected.to_bits());
        assert_eq!(capi::rm_psychro_error_kind(code), 0);
        assert_text(capi::rm_psychro_error_kind_name(code), c"ok");
    }
    // SAFETY: the export accepts null pointers and returns before writing.
    let code = unsafe {
        capi::rm_psychro_hum_ratio_from_rel_hum_si(20.0, 0.5, 101_325.0, core::ptr::null_mut())
    };
    assert_eq!(code, 5);
    assert_eq!(capi::rm_psychro_error_kind(code), 5);
    assert_text(capi::rm_psychro_error_kind_name(code), c"null_pointer");
    Ok(())
}

#[test]
fn version_is_the_exact_core_package_version_and_nul_terminated() {
    // Given the workspace's matching package versions, when C requests its
    // version, then it returns the exact version bytes and their final NUL.
    assert_text(capi::rm_psychro_version(), c"0.1.2");
}
