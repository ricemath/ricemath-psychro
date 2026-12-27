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
mod bulk;
mod comfort;
mod comfort_u;
mod process;
mod table;
#[macro_use]
mod uncertain;
mod whole;

use core::cell::UnsafeCell;

use table::{Entry, MAX_OUT, TABLE};

/// Result codes of `psy_call`.
#[derive(Debug)]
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
    std: [f64; 8],
    uout: uncertain::UOut,
    air: [f64; whole::FIELDS],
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
    std: [0.0; 8],
    uout: uncertain::UOut::new(),
    air: [0.0; whole::FIELDS],
}));

fn buf() -> &'static mut Buffers {
    // SAFETY: see `Shared`; no reference outlives one exported call.
    unsafe { &mut *BUF.0.get() }
}

fn entry(i: u32) -> Option<&'static Entry> {
    TABLE.get(i as usize)
}

// The wasm32 ABI uses 32-bit addresses. Keep the same low 32 bits when
// native tools compile this crate on a host with wider pointers.
fn address<T>(pointer: *const T) -> u32 {
    let [a, b, c, d, ..] = (pointer as usize).to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

/// Pointer and length of a static string, for `psy_*_ptr/len` pairs.
fn text(s: &'static str, want_len: bool) -> u32 {
    if want_len {
        u32::try_from(s.len()).unwrap_or(0)
    } else {
        address(s.as_ptr())
    }
}

/// Number of exported functions.
#[unsafe(no_mangle)]
pub extern "C" fn psy_function_count() -> u32 {
    u32::try_from(TABLE.len()).unwrap_or(0)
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
    entry(i).map_or(0, |e| u32::try_from(e.inputs.len()).unwrap_or(0))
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
    entry(i).map_or(0, |e| u32::try_from(e.outputs.len()).unwrap_or(0))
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
    address(buf().args.as_ptr())
}

/// Address of the output buffer (8 f64 values).
#[unsafe(no_mangle)]
pub extern "C" fn psy_out_ptr() -> u32 {
    address(buf().out.as_ptr())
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
    finish(b, run(&args), |b, v| b.out = v)
}

fn finish<T>(
    b: &mut Buffers,
    result: Result<([T; MAX_OUT], usize), ricemath_psychro::Error>,
    write: fn(&mut Buffers, [T; MAX_OUT]),
) -> i32 {
    match result {
        Ok((values, n)) => {
            write(b, values);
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
    address(buf().args32.as_ptr())
}

/// Address of the single-precision output buffer (8 f32 values).
#[unsafe(no_mangle)]
pub extern "C" fn psy_out_ptr_f32() -> u32 {
    address(buf().out32.as_ptr())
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
    finish(b, run(&args), |b, v| b.out32 = v)
}

/// Address of the buffer of standard deviations (8 f64 values) for `psy_call_u`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_std_ptr() -> u32 {
    address(buf().std.as_ptr())
}

/// Address of the uncertain values (8 f64): outputs of the last `psy_call_u`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_u_value_ptr() -> u32 {
    address(buf().uout.value.as_ptr())
}

/// Address of the uncertain standard deviations (8 f64) of the last `psy_call_u`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_u_std_ptr() -> u32 {
    address(buf().uout.std_dev.as_ptr())
}

/// Address of the notes (8 i32): 0 none, 1 `near_limit`, 2 unavailable.
#[unsafe(no_mangle)]
pub extern "C" fn psy_u_note_ptr() -> u32 {
    address(buf().uout.note.as_ptr())
}

/// Address of the gradients (8 outputs by 8 inputs, f64, row for each output).
#[unsafe(no_mangle)]
pub extern "C" fn psy_u_grad_ptr() -> u32 {
    address(buf().uout.gradient.as_ptr())
}

/// Pointer to the text of output `k`: the input a warning names, or the reason of an unavailable output.
#[unsafe(no_mangle)]
pub extern "C" fn psy_u_text(k: u32) -> u32 {
    buf()
        .uout
        .text
        .get(k as usize)
        .map_or(0, |s| text(s, false))
}

/// Length of `psy_u_text`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_u_text_len(k: u32) -> u32 {
    buf().uout.text.get(k as usize).map_or(0, |s| text(s, true))
}

/// Calls function `i` with numbers that have an uncertainty: values at `psy_args_ptr()`, standard
/// deviations at `psy_std_ptr()` (inputs independent). Returns 0, a plain error code (1 to 4,
/// 100, 101), 6 for a bad standard deviation (`psy_error_input` names the input) or 8 when no
/// output is left (`psy_error_input` holds the reason).
#[unsafe(no_mangle)]
pub extern "C" fn psy_call_u(i: u32, variant: u32) -> i32 {
    let Some(e) = entry(i) else {
        return Code::UnknownFunction as i32;
    };
    if variant > 1 || (variant == 0 && e.si.is_none()) || (variant == 1 && e.ip.is_none()) {
        return Code::UnknownVariant as i32;
    }
    let b = buf();
    let (args, std) = (b.args, b.std);
    let Some(run) = uncertain::run(e.name, variant, &args, &std) else {
        return Code::UnknownFunction as i32;
    };
    u_finish(b, run)
}

/// Writes the outputs of an uncertain call, or the error, and gives the result code.
fn u_finish(b: &mut Buffers, run: uncertain::URun) -> i32 {
    match run {
        Ok(out) => {
            b.uout = out;
            b.kind = "";
            b.input = "";
            Code::Ok as i32
        }
        Err(err) => {
            use ricemath_psychro::UncertainError as U;
            match err {
                U::Plain(plain) => finish::<()>(b, Err(plain), |_, _| ()),
                U::BadStdDev { input } => {
                    b.kind = "bad_std_dev";
                    b.input = input;
                    6
                }
                U::BadCorrelation { reason } => {
                    b.kind = "bad_correlation";
                    b.input = reason;
                    7
                }
                U::Unavailable(u) => {
                    b.kind = "unavailable";
                    b.input = u.reason;
                    8
                }
                _ => {
                    b.kind = "unavailable";
                    b.input = "";
                    8
                }
            }
        }
    }
}

// Named entry points follow the dispatcher table's names and indices.
include!(concat!(env!("OUT_DIR"), "/exports.rs"));

// Comfort indices: a table of its own (see `comfort.rs`); the same buffers as `psy_call`.
fn comfort_entry(i: u32) -> Option<&'static comfort::Entry> {
    comfort::COMFORT.get(i as usize)
}

/// Number of comfort functions.
#[unsafe(no_mangle)]
pub extern "C" fn psy_comfort_count() -> u32 {
    u32::try_from(comfort::COMFORT.len()).unwrap_or(0)
}

/// Address of the name of comfort function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_comfort_name(i: u32) -> u32 {
    comfort_entry(i).map_or(0, |e| text(e.name, false))
}

/// Length of that name.
#[unsafe(no_mangle)]
pub extern "C" fn psy_comfort_name_len(i: u32) -> u32 {
    comfort_entry(i).map_or(0, |e| text(e.name, true))
}

/// Number of inputs of comfort function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_comfort_input_count(i: u32) -> u32 {
    comfort_entry(i).map_or(0, |e| u32::try_from(e.inputs.len()).unwrap_or(0))
}

/// Address of the name of input `k`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_comfort_input_name(i: u32, k: u32) -> u32 {
    comfort_entry(i)
        .and_then(|e| e.inputs.get(k as usize))
        .map_or(0, |s| text(s, false))
}

/// Length of that name.
#[unsafe(no_mangle)]
pub extern "C" fn psy_comfort_input_name_len(i: u32, k: u32) -> u32 {
    comfort_entry(i)
        .and_then(|e| e.inputs.get(k as usize))
        .map_or(0, |s| text(s, true))
}

/// Call comfort function `i` with the f64 inputs at `psy_args_ptr()`; the result is `out[0]`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_comfort_call(i: u32) -> i32 {
    let Some(e) = comfort_entry(i) else {
        return Code::UnknownFunction as i32;
    };
    let b = buf();
    let args = b.args;
    finish(b, (e.run)(&args).map(|v| (v, 1)), |b, v| b.out = v)
}

/// The same with the f32 buffers (`psy_args_ptr_f32()`, `psy_out_ptr_f32()`).
#[unsafe(no_mangle)]
pub extern "C" fn psy_comfort_call_f32(i: u32) -> i32 {
    let Some(e) = comfort_entry(i) else {
        return Code::UnknownFunction as i32;
    };
    let b = buf();
    let args = b.args32;
    finish(b, (e.run32)(&args).map(|v| (v, 1)), |b, v| b.out32 = v)
}

// Air-conditioning processes: a table of its own (see `process.rs`); the same buffers as
// `psy_call`. The result is `out[0..psy_process_output_count(i)]`.
fn process_entry(i: u32) -> Option<&'static process::Entry> {
    process::PROCESS.get(i as usize)
}

/// Number of process functions (10 processes in SI and IP units).
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_count() -> u32 {
    u32::try_from(process::PROCESS.len()).unwrap_or(0)
}

/// Address of the name of process function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_name(i: u32) -> u32 {
    process_entry(i).map_or(0, |e| text(e.name, false))
}

/// Length of that name.
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_name_len(i: u32) -> u32 {
    process_entry(i).map_or(0, |e| text(e.name, true))
}

/// Number of inputs of process function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_input_count(i: u32) -> u32 {
    process_entry(i).map_or(0, |e| u32::try_from(e.inputs.len()).unwrap_or(0))
}

/// Address of the name of input `k`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_input_name(i: u32, k: u32) -> u32 {
    process_entry(i)
        .and_then(|e| e.inputs.get(k as usize))
        .map_or(0, |s| text(s, false))
}

/// Length of that name.
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_input_name_len(i: u32, k: u32) -> u32 {
    process_entry(i)
        .and_then(|e| e.inputs.get(k as usize))
        .map_or(0, |s| text(s, true))
}

/// Number of outputs of process function `i`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_output_count(i: u32) -> u32 {
    process_entry(i).map_or(0, |e| u32::try_from(e.outputs.len()).unwrap_or(0))
}

/// Address of the name of output `k`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_output_name(i: u32, k: u32) -> u32 {
    process_entry(i)
        .and_then(|e| e.outputs.get(k as usize))
        .map_or(0, |s| text(s, false))
}

/// Length of that name.
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_output_name_len(i: u32, k: u32) -> u32 {
    process_entry(i)
        .and_then(|e| e.outputs.get(k as usize))
        .map_or(0, |s| text(s, true))
}

/// Call process function `i` with the f64 inputs at `psy_args_ptr()`; the results are at
/// `psy_out_ptr()`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_process_call(i: u32) -> i32 {
    let Some(e) = process_entry(i) else {
        return Code::UnknownFunction as i32;
    };
    let b = buf();
    let args = b.args;
    finish(b, (e.run)(&args), |b, v| b.out = v)
}

// Comfort indices and air processes with an uncertainty: a table of its own (see `comfort_u.rs`).
fn cu_entry(i: u32) -> Option<&'static comfort_u::Entry> {
    comfort_u::COMFORT_U.get(i as usize)
}

/// Number of comfort and process functions with an uncertainty.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_count() -> u32 {
    u32::try_from(comfort_u::COMFORT_U.len()).unwrap_or(0)
}

/// Address of the name of function `i` of that table.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_name(i: u32) -> u32 {
    cu_entry(i).map_or(0, |e| text(e.name, false))
}

/// Length of that name.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_name_len(i: u32) -> u32 {
    cu_entry(i).map_or(0, |e| text(e.name, true))
}

/// Number of inputs of function `i` of that table.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_input_count(i: u32) -> u32 {
    cu_entry(i).map_or(0, |e| u32::try_from(e.inputs.len()).unwrap_or(0))
}

/// Address of the name of input `k`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_input_name(i: u32, k: u32) -> u32 {
    cu_entry(i)
        .and_then(|e| e.inputs.get(k as usize))
        .map_or(0, |s| text(s, false))
}

/// Length of that name.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_input_name_len(i: u32, k: u32) -> u32 {
    cu_entry(i)
        .and_then(|e| e.inputs.get(k as usize))
        .map_or(0, |s| text(s, true))
}

/// Number of outputs of function `i` of that table.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_output_count(i: u32) -> u32 {
    cu_entry(i).map_or(0, |e| u32::try_from(e.outputs.len()).unwrap_or(0))
}

/// Address of the name of output `k`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_output_name(i: u32, k: u32) -> u32 {
    cu_entry(i)
        .and_then(|e| e.outputs.get(k as usize))
        .map_or(0, |s| text(s, false))
}

/// Length of that name.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_output_name_len(i: u32, k: u32) -> u32 {
    cu_entry(i)
        .and_then(|e| e.outputs.get(k as usize))
        .map_or(0, |s| text(s, true))
}

/// Calls function `i` of that table: values at `psy_args_ptr()`, standard deviations at
/// `psy_std_ptr()`; the outputs are at `psy_u_value_ptr()` and `psy_u_std_ptr()`. The result codes
/// are those of `psy_call_u`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_cu_call(i: u32) -> i32 {
    let Some(e) = cu_entry(i) else {
        return Code::UnknownFunction as i32;
    };
    let b = buf();
    let (args, std) = (b.args, b.std);
    u_finish(b, (e.run)(&args, &std))
}

// Whole-task function `air_state` (see `whole.rs`): inputs `t_dry_bulb`, `second`, `pressure` at
// `psy_args_ptr()`; the 13 results at `psy_air_state_ptr()`.

/// Address of the 13 f64 results of `psy_air_state_call`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_air_state_ptr() -> u32 {
    address(buf().air.as_ptr())
}

/// Number of results of `psy_air_state_call`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_air_state_count() -> u32 {
    u32::try_from(whole::FIELDS).unwrap_or(0)
}

/// Address of the name of result `k` of `psy_air_state_call`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_air_state_name(k: u32) -> u32 {
    whole::NAMES.get(k as usize).map_or(0, |s| text(s, false))
}

/// Length of that name.
#[unsafe(no_mangle)]
pub extern "C" fn psy_air_state_name_len(k: u32) -> u32 {
    whole::NAMES.get(k as usize).map_or(0, |s| text(s, true))
}

/// The state of moist air. `kind` is 0 (relative humidity), 1 (dew point) or 2 (wet bulb); the
/// inputs are `t_dry_bulb`, the second value and `pressure` at `psy_args_ptr()`.
#[unsafe(no_mangle)]
pub extern "C" fn psy_air_state_call(kind: u32) -> i32 {
    let b = buf();
    let [t, second, pressure, ..] = b.args;
    match whole::run(t, kind, second, pressure) {
        Ok(v) => {
            b.air = v;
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
