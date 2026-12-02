use pyo3::{
    exceptions::{PyArithmeticError, PyException, PyKeyError, PyValueError},
    prelude::*,
    types::PyTuple,
};
use ricemath_psychro::{Error, ErrorKind};

pyo3::create_exception!(ricemath_psychro_pyo3, PsychroError, PyException);
macro_rules! exceptions {
    ($(($class:ident, $second:ty, $code:literal, $kind:literal)),+ $(,)?) => {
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
exceptions!(
    (OutOfRangeError, PyValueError, 1, "out_of_range"),
    (
        InconsistentInputsError,
        PyValueError,
        2,
        "inconsistent_inputs"
    ),
    (NoConvergenceError, PyArithmeticError, 3, "no_convergence"),
    (NonFiniteError, PyValueError, 4, "non_finite"),
    (UnknownFunctionError, PyKeyError, 100, "unknown_function"),
    (UnknownVariantError, PyValueError, 101, "unknown_variant"),
);

pub(crate) fn failure(
    py: Python<'_>,
    name: &str,
    variant: &str,
    code: usize,
    input: &str,
    status: usize,
) -> PyErr {
    let (error, kind) = exception(code);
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
