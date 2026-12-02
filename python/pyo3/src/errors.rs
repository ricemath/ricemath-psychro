//! Python exception classes and the mapping of core errors.
use pyo3::{
    exceptions::{PyArithmeticError, PyException, PyKeyError, PyValueError},
    prelude::*,
    types::PyTuple,
};
use ricemath_psychro::{Error, ErrorKind};
pyo3::create_exception!(ricemath_psychro_pyo3, PsychroError, PyException);
macro_rules! exceptions {
    ($($class:ident, $second:ty, $code:literal, $kind:literal;)+) => {
        $(pyo3::create_exception!(ricemath_psychro_pyo3, $class, PsychroError);)+
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            let py = m.py();
            let base = py.get_type::<PsychroError>();
            m.add("PsychroError", &base)?;
            $(let class = py.get_type::<$class>();
            class.setattr("__bases__", PyTuple::new(py, [&base, &py.get_type::<$second>()])?)?;
            m.add(stringify!($class), class)?;)+
            Ok(())
        }
        fn exception(code: usize) -> (PyErr, &'static str) {
            match code {
                $($code => ($class::new_err(""), $kind),)+
                _ => (PsychroError::new_err(""), "unknown"),
            }
        }
    };
}
exceptions! {
    OutOfRangeError, PyValueError, 1, "out_of_range";
    InconsistentInputsError, PyValueError, 2, "inconsistent_inputs";
    NoConvergenceError, PyArithmeticError, 3, "no_convergence";
    NonFiniteError, PyValueError, 4, "non_finite";
    UnknownFunctionError, PyKeyError, 100, "unknown_function";
    UnknownVariantError, PyValueError, 101, "unknown_variant";
    LengthMismatchError, PyValueError, 102, "length_mismatch";
}
pub(crate) fn failure(py: Python<'_>, ctx: (&str, &str), status: usize, input: &str) -> PyErr {
    decorate(py, ctx, status, input, exception(status % 256))
}
fn decorate(
    py: Python<'_>,
    ctx: (&str, &str),
    status: usize,
    input: &str,
    exception: (PyErr, &str),
) -> PyErr {
    let (name, variant) = ctx;
    let code = status % 256;
    let (error, kind) = exception;
    let instance = error.value(py);
    let mut message = format!("{name} ({variant}): {kind}");
    if !input.is_empty() {
        message.push_str(" on input ");
        message.push_str(input);
    }
    let attrs = (|| -> PyResult<()> {
        instance.setattr("args", (message,))?;
        instance.setattr("status", status)?;
        instance.setattr("code", code)?;
        for (key, value) in [
            ("kind", kind),
            ("input", input),
            ("function", name),
            ("variant", variant),
        ] {
            instance.setattr(key, value)?;
        }
        Ok(())
    })();
    attrs.err().unwrap_or(error)
}
/// Build a `LengthMismatchError` that names the argument and both lengths.
pub(crate) fn mismatch(py: Python<'_>, ctx: (&str, &str), shape: (&str, usize, usize)) -> PyErr {
    let (argument, expected, found) = shape;
    let error = failure(py, ctx, 102, "");
    let instance = error.value(py);
    let message = format!("length of `{argument}` is {found}, expected {expected}");
    let attrs = (|| -> PyResult<()> {
        instance.setattr("args", (message,))?;
        instance.setattr("argument", argument)?;
        instance.setattr("expected", expected)?;
        instance.setattr("found", found)
    })();
    attrs.err().unwrap_or(error)
}
/// The C status of a core error: the code plus 256 times the 1-based input position.
pub(crate) fn status(inputs: &[&str], e: &Error) -> usize {
    let code = match e.kind() {
        ErrorKind::OutOfRange => 1,
        ErrorKind::InconsistentInputs => 2,
        ErrorKind::NoConvergence => 3,
        _ => 4,
    };
    let index = inputs
        .iter()
        .position(|key| *key == e.input())
        .map_or(0, |i| i + 1);
    code + 256 * index
}
pub(crate) fn native(py: Python<'_>, ctx: (&str, &str), inputs: &[&str], e: Error) -> PyErr {
    let status = status(inputs, &e);
    let input = if status < 256 { "" } else { e.input() };
    let exception = match e.kind() {
        ErrorKind::OutOfRange
        | ErrorKind::InconsistentInputs
        | ErrorKind::NoConvergence
        | ErrorKind::NonFinite => exception(status % 256),
        _ => (PsychroError::new_err(""), "unknown"),
    };
    decorate(py, ctx, status, input, exception)
}
