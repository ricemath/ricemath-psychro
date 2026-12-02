use pyo3::{
    exceptions::{PyArithmeticError, PyException, PyKeyError, PyValueError},
    prelude::*,
    types::PyTuple,
};
use ricemath_psychro::{Error, ErrorKind};

pyo3::create_exception!(ricemath_psychro_pyo3, PsychroError, PyException);
pyo3::create_exception!(ricemath_psychro_pyo3, OutOfRangeError, PyValueError);
pyo3::create_exception!(ricemath_psychro_pyo3, InconsistentInputsError, PyValueError);
pyo3::create_exception!(ricemath_psychro_pyo3, NoConvergenceError, PyArithmeticError);
pyo3::create_exception!(ricemath_psychro_pyo3, NonFiniteError, PyValueError);
pyo3::create_exception!(ricemath_psychro_pyo3, UnknownFunctionError, PyKeyError);
pyo3::create_exception!(ricemath_psychro_pyo3, UnknownVariantError, PyValueError);

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = py.get_type::<PsychroError>();
    m.add("PsychroError", &base)?;
    for (class, second) in [
        (
            py.get_type::<OutOfRangeError>(),
            py.get_type::<PyValueError>(),
        ),
        (
            py.get_type::<InconsistentInputsError>(),
            py.get_type::<PyValueError>(),
        ),
        (
            py.get_type::<NoConvergenceError>(),
            py.get_type::<PyArithmeticError>(),
        ),
        (
            py.get_type::<NonFiniteError>(),
            py.get_type::<PyValueError>(),
        ),
        (
            py.get_type::<UnknownFunctionError>(),
            py.get_type::<PyKeyError>(),
        ),
        (
            py.get_type::<UnknownVariantError>(),
            py.get_type::<PyValueError>(),
        ),
    ] {
        class.setattr("__bases__", PyTuple::new(py, [&base, &second])?)?;
        m.add(class.name()?, class)?;
    }
    Ok(())
}

pub(crate) fn failure(
    py: Python<'_>,
    name: &str,
    variant: &str,
    code: usize,
    input: &str,
    status: usize,
) -> PyErr {
    let (error, kind) = match code {
        1 => (OutOfRangeError::new_err(""), "out_of_range"),
        2 => (InconsistentInputsError::new_err(""), "inconsistent_inputs"),
        3 => (NoConvergenceError::new_err(""), "no_convergence"),
        4 => (NonFiniteError::new_err(""), "non_finite"),
        100 => (UnknownFunctionError::new_err(""), "unknown_function"),
        _ => (UnknownVariantError::new_err(""), "unknown_variant"),
    };
    let instance = error.value(py);
    let message = format!(
        "{name} ({variant}): {kind}{}",
        if input.is_empty() {
            String::new()
        } else {
            format!(" on input {input}")
        }
    );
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

pub(crate) fn native(
    py: Python<'_>,
    name: &str,
    variant: &str,
    inputs: &[&str],
    error: Error,
) -> PyErr {
    let code = match error.kind() {
        ErrorKind::OutOfRange => 1,
        ErrorKind::InconsistentInputs => 2,
        ErrorKind::NoConvergence => 3,
        _ => 4,
    };
    let index = inputs
        .iter()
        .position(|key| *key == error.input())
        .map_or(0, |i| i + 1);
    failure(
        py,
        name,
        variant,
        code,
        if index == 0 { "" } else { error.input() },
        code + 256 * index,
    )
}
