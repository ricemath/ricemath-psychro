//! WebAssembly build of `ricemath-psychro`: a plain C ABI over f64 and f32 values, no wasm-bindgen.
//!
//! Use from JavaScript with `WebAssembly.instantiate` (see `tools/docsgen/assets/psychro.js`):
//!
//! 1. `psy_function_count()` and `psy_function_name(i)` list the 45 functions.
//! 2. `psy_input_name(i, k)` and `psy_output_name(i, k)` name the inputs (in call order) and outputs.
//! 3. Write the inputs as f64 to the buffer at `psy_args_ptr()`, call `psy_call(i, variant)`
//!    (variant 0 is SI, 1 is IP), read the outputs as f64 from `psy_out_ptr()`.
//! 4. A return value of 0 is success. Otherwise it is an error code (see [`Code`]), and
//!    `psy_error_kind()` and `psy_error_input()` give the kind and the input name as text.
//!
//! Single precision: write `Float32Array` values at `psy_args_ptr_f32()`, call the named
//! `<function>_f32(variant)` export or `psy_call_f32(i, variant)`, and read `Float32Array`
//! values at `psy_out_ptr_f32()`. Indices, input/output order and supported variants are
//! identical to f64; all 45 named exports delegate to the Rust `si32`/`ip32` API.
//!
//! The module keeps its buffers in static memory and has no state besides them: call it from one
//! thread, one call at a time (a WebAssembly instance is single threaded).
#![allow(unsafe_code)]

mod table;

use std::cell::UnsafeCell;

use table::{Entry, MAX_OUT, TABLE};

/// Result codes of `psy_call`.
#[repr(i32)]
pub enum Code {
    /// Success.
    Ok = 0,
    /// The error kind `out_of_range`.
    OutOfRange = 1,
    /// The error kind `inconsistent_inputs`.
    InconsistentInputs = 2,
    /// The error kind `no_convergence`.
    NoConvergence = 3,
    /// The error kind `non_finite`.
    NonFinite = 4,
    /// No function with this index.
    UnknownFunction = 100,
    /// The function has no such unit system (SI or IP).
    UnknownVariant = 101,
}

struct Buffers {
    args: [f64; 8],
    out: [f64; MAX_OUT],
    args32: [f32; 8],
    out32: [f32; MAX_OUT],
    kind: &'static str,
    input: &'static str,
}

struct Shared(UnsafeCell<Buffers>);
// SAFETY: a WebAssembly instance runs one thread; the buffers are never used from two at once.
unsafe impl Sync for Shared {}

static BUF: Shared = Shared(UnsafeCell::new(Buffers {
    args: [0.0; 8],
    out: [0.0; MAX_OUT],
    args32: [0.0; 8],
    out32: [0.0; MAX_OUT],
    kind: "",
    input: "",
}));

fn buf() -> &'static mut Buffers {
    // SAFETY: see `Shared`; no reference outlives one exported call.
    unsafe { &mut *BUF.0.get() }
}

fn entry(i: u32) -> Option<&'static Entry> {
    TABLE.get(i as usize)
}

/// Pointer and length of a static string, for `psy_*_ptr/len` pairs.
fn text(s: &'static str, want_len: bool) -> u32 {
    if want_len {
        s.len() as u32
    } else {
        s.as_ptr() as usize as u32
    }
}

/// Number of exported functions.
#[unsafe(no_mangle)]
pub extern "C" fn psy_function_count() -> u32 {
    TABLE.len() as u32
}

/// Pointer to the UTF-8 name of function `i` (0 if there is none); the length is `psy_function_name_len`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_function_name(i: u32) -> u32 {
    entry(i).map_or(0, |e| text(e.name, false))
}

/// Length in bytes of the name of function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_function_name_len(i: u32) -> u32 {
    entry(i).map_or(0, |e| text(e.name, true))
}

/// Number of inputs of function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_input_count(i: u32) -> u32 {
    entry(i).map_or(0, |e| e.inputs.len() as u32)
}

/// Pointer to the name of input `k` of function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_input_name(i: u32, k: u32) -> u32 {
    entry(i)
        .and_then(|e| e.inputs.get(k as usize))
        .map_or(0, |s| text(s, false))
}

/// Length of the name of input `k` of function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_input_name_len(i: u32, k: u32) -> u32 {
    entry(i)
        .and_then(|e| e.inputs.get(k as usize))
        .map_or(0, |s| text(s, true))
}

/// Number of outputs of function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_output_count(i: u32) -> u32 {
    entry(i).map_or(0, |e| e.outputs.len() as u32)
}

/// Pointer to the name of output `k` of function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_output_name(i: u32, k: u32) -> u32 {
    entry(i)
        .and_then(|e| e.outputs.get(k as usize))
        .map_or(0, |s| text(s, false))
}

/// Length of the name of output `k` of function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_output_name_len(i: u32, k: u32) -> u32 {
    entry(i)
        .and_then(|e| e.outputs.get(k as usize))
        .map_or(0, |s| text(s, true))
}

/// 1 when function `i` exists in the unit system `variant` (0 SI, 1 IP), else 0.
#[unsafe(no_mangle)]
pub extern "C" fn psy_has_variant(i: u32, variant: u32) -> u32 {
    u32::from(entry(i).is_some_and(|e| match variant {
        0 => e.si.is_some(),
        1 => e.ip.is_some(),
        _ => false,
    }))
}

/// Address of the input buffer (8 f64 values).
#[unsafe(no_mangle)]
pub extern "C" fn psy_args_ptr() -> u32 {
    buf().args.as_ptr() as usize as u32
}

/// Address of the output buffer (8 f64 values).
#[unsafe(no_mangle)]
pub extern "C" fn psy_out_ptr() -> u32 {
    buf().out.as_ptr() as usize as u32
}

/// Calls function `i` in the unit system `variant` (0 SI, 1 IP) on the input buffer.
#[unsafe(no_mangle)]
pub extern "C" fn psy_call(i: u32, variant: u32) -> i32 {
    let Some(e) = entry(i) else {
        return Code::UnknownFunction as i32;
    };
    let run = match variant {
        0 => e.si,
        1 => e.ip,
        _ => None,
    };
    let Some(run) = run else {
        return Code::UnknownVariant as i32;
    };
    let b = buf();
    let args = b.args;
    match run(&args[..e.inputs.len()]) {
        Ok((values, n)) => {
            b.out = values;
            debug_assert!(n <= MAX_OUT);
            b.kind = "";
            b.input = "";
            Code::Ok as i32
        }
        Err(err) => {
            b.kind = err.kind().as_str();
            b.input = err.input();
            match err.kind().as_str() {
                "out_of_range" => Code::OutOfRange as i32,
                "inconsistent_inputs" => Code::InconsistentInputs as i32,
                "no_convergence" => Code::NoConvergence as i32,
                _ => Code::NonFinite as i32,
            }
        }
    }
}

/// Pointer to the text of the kind of the last error (empty after a success).
#[unsafe(no_mangle)]
pub extern "C" fn psy_error_kind() -> u32 {
    text(buf().kind, false)
}

/// Length of `psy_error_kind`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_error_kind_len() -> u32 {
    text(buf().kind, true)
}

/// Pointer to the name of the input that the last error names.
#[unsafe(no_mangle)]
pub extern "C" fn psy_error_input() -> u32 {
    text(buf().input, false)
}

/// Length of `psy_error_input`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_error_input_len() -> u32 {
    text(buf().input, true)
}

/// Address of the single-precision input buffer (8 f32 values).
#[unsafe(no_mangle)]
pub extern "C" fn psy_args_ptr_f32() -> u32 {
    buf().args32.as_ptr() as usize as u32
}

/// Address of the single-precision output buffer (8 f32 values).
#[unsafe(no_mangle)]
pub extern "C" fn psy_out_ptr_f32() -> u32 {
    buf().out32.as_ptr() as usize as u32
}

/// Calls function `i` in the unit system `variant` (0 SI, 1 IP) on the f32 input buffer.
#[unsafe(no_mangle)]
pub extern "C" fn psy_call_f32(i: u32, variant: u32) -> i32 {
    let Some(e) = entry(i) else {
        return Code::UnknownFunction as i32;
    };
    let run = match variant {
        0 => e.si32,
        1 => e.ip32,
        _ => None,
    };
    let Some(run) = run else {
        return Code::UnknownVariant as i32;
    };
    let b = buf();
    let args = b.args32;
    match run(&args[..e.inputs.len()]) {
        Ok((values, n)) => {
            b.out32 = values;
            debug_assert!(n <= MAX_OUT);
            b.kind = "";
            b.input = "";
            Code::Ok as i32
        }
        Err(err) => {
            b.kind = err.kind().as_str();
            b.input = err.input();
            match err.kind().as_str() {
                "out_of_range" => Code::OutOfRange as i32,
                "inconsistent_inputs" => Code::InconsistentInputs as i32,
                "no_convergence" => Code::NoConvergence as i32,
                _ => Code::NonFinite as i32,
            }
        }
    }
}

// Named entry points share the metadata, variant selection and error reporting of psy_call.
macro_rules! export_f32 {
    ($($name:ident => $index:expr),+ $(,)?) => {$ (
        #[doc = concat!("Calls `", stringify!($name), "` using the f32 buffers (0 SI, 1 IP).")]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(variant: u32) -> i32 {
            psy_call_f32($index, variant)
        }
    )+};
}

export_f32! {
    calc_from_rel_hum_f32 => 0,
    calc_from_t_dew_point_f32 => 1,
    calc_from_t_wet_bulb_f32 => 2,
    degree_of_saturation_f32 => 3,
    dry_air_density_f32 => 4,
    dry_air_enthalpy_f32 => 5,
    dry_air_volume_f32 => 6,
    hum_ratio_from_enthalpy_and_t_dry_bulb_f32 => 7,
    hum_ratio_from_rel_hum_f32 => 8,
    hum_ratio_from_specific_hum_f32 => 9,
    hum_ratio_from_t_dew_point_f32 => 10,
    hum_ratio_from_t_wet_bulb_f32 => 11,
    hum_ratio_from_vap_pres_f32 => 12,
    moist_air_density_f32 => 13,
    moist_air_enthalpy_f32 => 14,
    moist_air_volume_f32 => 15,
    rel_hum_from_hum_ratio_f32 => 16,
    rel_hum_from_t_dew_point_f32 => 17,
    rel_hum_from_t_wet_bulb_f32 => 18,
    rel_hum_from_vap_pres_f32 => 19,
    sat_air_enthalpy_f32 => 20,
    sat_hum_ratio_f32 => 21,
    sat_vap_pres_f32 => 22,
    sea_level_pressure_f32 => 23,
    specific_hum_from_hum_ratio_f32 => 24,
    standard_atm_pressure_f32 => 25,
    standard_atm_temperature_f32 => 26,
    station_pressure_f32 => 27,
    t_celsius_from_t_kelvin_f32 => 28,
    t_dew_point_from_hum_ratio_f32 => 29,
    t_dew_point_from_rel_hum_f32 => 30,
    t_dew_point_from_t_wet_bulb_f32 => 31,
    t_dew_point_from_vap_pres_f32 => 32,
    t_dry_bulb_from_enthalpy_and_hum_ratio_f32 => 33,
    t_dry_bulb_from_moist_air_volume_and_hum_ratio_f32 => 34,
    t_fahrenheit_from_t_rankine_f32 => 35,
    t_kelvin_from_t_celsius_f32 => 36,
    t_rankine_from_t_fahrenheit_f32 => 37,
    t_wet_bulb_from_hum_ratio_f32 => 38,
    t_wet_bulb_from_rel_hum_f32 => 39,
    t_wet_bulb_from_t_dew_point_f32 => 40,
    vap_pres_from_hum_ratio_f32 => 41,
    vap_pres_from_rel_hum_f32 => 42,
    vap_pres_from_t_dew_point_f32 => 43,
    vapor_pressure_deficit_f32 => 44,
}
