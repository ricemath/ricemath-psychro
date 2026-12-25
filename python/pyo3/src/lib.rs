//! The compiled module `pyrmathpsychro._native_pyo3` over the psychrometrics core.
mod batch;
mod call;
mod errors;
mod keep;
mod state;
use pyo3::prelude::*;
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    errors::register(m)?;
    call::register(m)?;
    state::register(m)?;
    batch::register(m)
}
