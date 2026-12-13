//! The mapping of core errors to the exception classes of `pyrmathpsychro._errors`.
use pyo3::{prelude::*, types::PyTuple};
use ricemath_psychro::{Error, ErrorKind};
/// The module that defines the exception classes; the ctypes layer raises the same classes.
const MODULE: &str = "pyrmathpsychro._errors";
const CLASSES: [(usize, &str, &str); 6] = [
    (1, "OutOfRangeError", "out_of_range"),
    (2, "InconsistentInputsError", "inconsistent_inputs"),
    (3, "NoConvergenceError", "no_convergence"),
    (4, "NonFiniteError", "non_finite"),
    (100, "UnknownFunctionError", "unknown_function"),
    (101, "UnknownVariantError", "unknown_variant"),
];
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let errors = m.py().import(MODULE)?;
    for name in CLASSES
        .iter()
        .map(|(_, class, _)| *class)
        .chain(["PsychroError", "LengthMismatchError"])
    {
        m.add(name, errors.getattr(name)?)?;
    }
    Ok(())
}
/// Call one exception class and return the instance as an error.
fn build<'py>(py: Python<'py>, class: &str, args: PyResult<Bound<'py, PyTuple>>) -> PyErr {
    let error = || {
        py.import(MODULE)?
            .getattr(class)?
            .call1(args?)
            .map(PyErr::from_value)
    };
    error().unwrap_or_else(|failure| failure)
}
/// Build the exception of a status: the code plus 256 times the 1-based input position.
pub(crate) fn failure(py: Python<'_>, ctx: (&str, &str), status: usize, input: &str) -> PyErr {
    let (name, variant) = ctx;
    let (class, kind) = CLASSES
        .iter()
        .find(|(code, ..)| *code == status % 256)
        .map_or(("PsychroError", "unknown"), |(_, class, kind)| {
            (*class, *kind)
        });
    let args = (status, kind, input, name, variant).into_pyobject(py);
    build(py, class, args)
}
/// Build a `LengthMismatchError` that names the argument and both lengths.
pub(crate) fn mismatch(py: Python<'_>, ctx: (&str, &str), shape: (&str, usize, usize)) -> PyErr {
    let (argument, expected, found) = shape;
    let args = (ctx.0, ctx.1, argument, expected, found).into_pyobject(py);
    build(py, "LengthMismatchError", args)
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
    failure(py, ctx, status, if status < 256 { "" } else { e.input() })
}
