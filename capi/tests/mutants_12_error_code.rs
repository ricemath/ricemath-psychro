//! Kind decoding around code 3 (`NoConvergence`) through the exported helpers.

use core::ffi::CStr;
use ricemath_psychro::ErrorKind;
use ricemath_psychro_capi as capi;

#[test]
fn kind_three_decodes_to_the_core_name_with_and_without_input_bits() {
    // Given code 3 with input positions 0 to 3, when decoded, then kind and name are exact.
    for high in [0, 256, 512, 768] {
        let code = high | 3;
        assert_eq!(capi::rm_psychro_error_kind(code), 3);
        let pointer = capi::rm_psychro_error_kind_name(code);
        assert!(!pointer.is_null());
        // SAFETY: the exported helper returns static NUL-terminated text.
        let text = unsafe { CStr::from_ptr(pointer) };
        assert_eq!(
            text.to_bytes(),
            ErrorKind::NoConvergence.as_str().as_bytes()
        );
        assert_eq!(text.to_bytes(), b"no_convergence");
        assert_eq!(text.to_bytes_with_nul().last(), Some(&0));
    }
}

#[test]
fn neighbours_of_kind_three_keep_distinct_names() {
    // Given codes 2 and 4, when decoded, then they are not the name of code 3.
    for (code, name) in [(2, c"inconsistent_inputs"), (4, c"non_finite")] {
        // SAFETY: the exported helper returns static NUL-terminated text.
        let text = unsafe { CStr::from_ptr(capi::rm_psychro_error_kind_name(code)) };
        assert_eq!(text, name);
    }
}
