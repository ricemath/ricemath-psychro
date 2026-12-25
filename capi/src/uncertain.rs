//! Shared conversions for the optional uncertainty ABI.
use core::ffi::c_char;
use ricemath_psychro::{Field, UncertainError, uncertain::Real};

macro_rules! measured_types {
    ($input:ident, $output:ident, $real:ty) => {
        /// Frozen C layout of a measured input.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct $input {
            /// Nominal value.
            pub value: $real,
            /// Standard deviation in the input unit.
            pub std_dev: $real,
        }
        /// Frozen C layout of a measured output.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct $output {
            /// Nominal value (NaN when unavailable).
            pub value: $real,
            /// Standard deviation (NaN when unavailable).
            pub std_dev: $real,
            /// Encoded warning or unavailable reason; always read this field.
            pub note: i32,
        }
    };
}
measured_types!(RmMeasured, RmMeasuredOut, f64);
measured_types!(RmMeasured32, RmMeasuredOut32, f32);

fn position(input: &str, inputs: &[&str]) -> i32 {
    inputs
        .iter()
        .position(|name| *name == input)
        .and_then(|i| i32::try_from(i + 1).ok())
        .map_or(0, |i| 256 * i)
}

fn uncertain_error_code(error: UncertainError, inputs: &[&str]) -> i32 {
    match error {
        UncertainError::Plain(e) => super::error_code(e, inputs),
        UncertainError::BadStdDev { input } => 6 + position(input, inputs),
        UncertainError::BadCorrelation { .. } => 7,
        _ => 8,
    }
}

fn uncertain_field<T: Real>(field: Field<T>, inputs: &[&str]) -> (T, T, i32) {
    match field {
        Ok(output) => (
            output.value,
            output.std_dev,
            output.warning.map_or(0, |w| 1 + position(w.input, inputs)),
        ),
        Err(_) => (T::from_f64(f64::NAN), T::from_f64(f64::NAN), 2),
    }
}

/// Error code of an uncertain call (for the generated comfort exports).
pub(crate) fn u_error_code(error: UncertainError, inputs: &[&str]) -> i32 {
    uncertain_error_code(error, inputs)
}

/// Value, standard deviation and note of a successful output.
pub(crate) fn u_field<T: Real>(r: ricemath_psychro::Uncertain<T>, inputs: &[&str]) -> (T, T, i32) {
    uncertain_field(Ok(r), inputs)
}

/// Build a measured input, or the error code 6 + 256 * (index + 1) for a bad standard deviation.
pub(crate) fn u_checked<T: Real>(
    value: T,
    std_dev: T,
    index: usize,
) -> Result<ricemath_psychro::Measured<T>, i32> {
    ricemath_psychro::Measured::new(value, std_dev)
        .map_err(|_| 6 + 256 * i32::try_from(index + 1).unwrap_or(0))
}

/// Static text for an output note. Input positions follow the function declaration.
#[unsafe(no_mangle)]
pub extern "C" fn rm_psychro_note_text(note: i32) -> *const c_char {
    match note {
        0 => c"nothing to report".as_ptr(),
        1 => c"near_limit: formula seam".as_ptr(),
        257 => c"near_limit: input 1".as_ptr(),
        513 => c"near_limit: input 2".as_ptr(),
        769 => c"near_limit: input 3".as_ptr(),
        2 | 258 | 514 | 770 => {
            c"unavailable: jump at a formula seam within 2 standard deviations".as_ptr()
        }
        _ => c"unknown".as_ptr(),
    }
}

include!("../generated/uncertain.rs");
