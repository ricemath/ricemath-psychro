//! Unpublished Python binding checks for the psychrometrics core.
mod call;
mod errors;

use pyo3::prelude::*;

#[pymodule]
fn ricemath_psychro_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    errors::register(m)?;
    call::register(m)
}
