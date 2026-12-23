//! Kind and kind-name checks for every code kind, through the exported functions.

use core::ffi::CStr;
use ricemath_psychro_capi as capi;

#[test]
fn kind_and_name_for_each_kind() {
    let names = [
        "ok",
        "out_of_range",
        "inconsistent_inputs",
        "no_convergence",
        "non_finite",
        "null_pointer",
        "bad_std_dev",
        "bad_correlation",
        "unavailable",
        "unknown",
    ];
    for (kind, name) in (0i32..).zip(names.iter()) {
        for pos in [0i32, 1, 5] {
            let code = kind + 256 * pos;
            assert_eq!(capi::rm_psychro_error_kind(code), kind);
            // SAFETY: the function returns a static, NUL-terminated string.
            let got = unsafe { CStr::from_ptr(capi::rm_psychro_error_kind_name(code)) };
            assert_eq!(got.to_bytes(), name.as_bytes());
        }
    }
    assert_eq!(capi::rm_psychro_error_kind(-1), 255);
}
