//! Stateless native C interface to `ricemath-psychro`.
//!
//! Include `capi/generated/ricemath_psychro.h` from C or C++.
//! Outputs are committed only after every pointer is checked and the core succeeds.
//! Non-null output pointers must be aligned, writable and valid for one value.
//! Aliased outputs are written in declaration order. Calls with independent outputs
//! can run concurrently. Returned strings have static lifetime and must not be freed.
//! Without the default feature `std`, the crate is `no_std`.
//! The gate builds the static library for `thumbv7em-none-eabihf`.

#![expect(clippy::cast_possible_truncation, clippy::cast_possible_wrap, reason = "lint standard v1 baseline: refactory clears it")]
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_psychro::{Error, ErrorKind};

// The core functions return errors and do not panic. A static library is the last Rust
// artifact of a firmware image, so it must hold the handler. Firmware links one Rust
// static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[expect(unfulfilled_lint_expectations, reason = "Clippy exempts extern C functions from its argument limit; generated annotations document the baseline")]
mod generated {
    use super::error_code;
    include!("../generated/api.rs");
}
pub use generated::*;

fn error_code(error: Error, inputs: &[&str]) -> i32 {
    let kind = match error.kind() {
        ErrorKind::OutOfRange => 1,
        ErrorKind::InconsistentInputs => 2,
        ErrorKind::NoConvergence => 3,
        _ => 4,
    };
    let position = inputs.iter().position(|name| *name == error.input());
    kind + position.map_or(0, |k| 256 * (k as i32 + 1))
}

/// Returns the low byte of an encoded error (zero for success).
#[unsafe(no_mangle)]
pub extern "C" fn rm_psychro_error_kind(code: i32) -> i32 {
    code & 255
}

/// Returns static, NUL-terminated text for a kind, or `unknown` for an unknown code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_psychro_error_kind_name(code: i32) -> *const c_char {
    match rm_psychro_error_kind(code) {
        0 => c"ok".as_ptr(),
        1 => c"out_of_range".as_ptr(),
        2 => c"inconsistent_inputs".as_ptr(),
        3 => c"no_convergence".as_ptr(),
        4 => c"non_finite".as_ptr(),
        5 => c"null_pointer".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}

/// Returns the core crate version as static, NUL-terminated text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_psychro_version() -> *const c_char {
    CORE_VERSION.as_ptr()
}
