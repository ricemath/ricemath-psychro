//! Build-only firmware usage: no entry point, allocator, or panic handler is needed.
//!
//! `cargo build --offline -p no-std-check --target thumbv7em-none-eabihf`

#![expect(
    clippy::missing_errors_doc,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#![no_std]

use core::fmt::{self, Write};
use ricemath_psychro::{Error, MoistAir32, ip32, si32};

/// Compute a controller's SI state through the f32 API, including the wet-bulb solver.
pub fn controller_state() -> Result<MoistAir32, Error> {
    si32::calc_from_rel_hum(25.0, 0.5, 101_325.0)
}

/// Compute the corresponding IP state through the f32 API.
pub fn controller_state_ip() -> Result<MoistAir32, Error> {
    ip32::calc_from_rel_hum(77.0, 0.5, 14.696)
}

/// Format an error into a caller-supplied sink without allocating.
pub fn write_error(output: &mut impl Write, error: Error) -> fmt::Result {
    write!(output, "{error}")
}
