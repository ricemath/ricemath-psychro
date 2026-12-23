//! Kind, kind name and position packing of codes, through the exported functions.

use core::ffi::CStr;
use ricemath_psychro_capi as capi;

fn name(code: i32) -> String {
    // SAFETY: the function returns a static, NUL-terminated string.
    let s = unsafe { CStr::from_ptr(capi::rm_psychro_error_kind_name(code)) };
    s.to_string_lossy().into_owned()
}

#[test]
fn kind_three_has_the_no_convergence_name_at_any_position() {
    for pos in 0..4 {
        let code = 3 + 256 * pos;
        assert_eq!(capi::rm_psychro_error_kind(code), 3);
        assert_eq!(name(code), "no_convergence");
    }
}

#[test]
fn neighbour_kinds_and_unknown_codes() {
    assert_eq!(name(2), "inconsistent_inputs");
    assert_eq!(name(4), "non_finite");
    assert_eq!(name(6), "bad_std_dev");
    assert_eq!(name(7), "bad_correlation");
    assert_eq!(name(8), "unavailable");
    assert_eq!(name(9), "unknown");
    assert_eq!(name(255), "unknown");
    assert_eq!(name(256), "ok");
    assert_eq!(capi::rm_psychro_error_kind(256 + 3), 3);
}
