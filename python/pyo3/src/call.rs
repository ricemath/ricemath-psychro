use crate::errors;
use pyo3::{
    exceptions::PyTypeError,
    prelude::*,
    types::{PyDict, PyTuple},
};
#[path = "../../../wasm/src/table.rs"]
pub(crate) mod table;
pub(crate) type Mapping<'py> = Bound<'py, PyAny>;
type Output<'py> = PyResult<Bound<'py, PyDict>>;
/// The signature and unit systems of one core function.
#[pyclass(frozen, get_all)]
#[derive(Debug)]
struct FunctionInfo {
    index: usize,
    name: String,
    inputs: Py<PyTuple>,
    outputs: Py<PyTuple>,
    variants: Py<PyTuple>,
}
pub(crate) fn find(py: Python<'_>, name: &str, variant: &str) -> PyResult<&'static table::Entry> {
    let entry = table::TABLE
        .iter()
        .find(|e| e.name == name)
        .ok_or_else(|| errors::failure(py, (name, variant), 100, ""))?;
    if !matches!(variant, "si" | "ip")
        || (variant == "si" && entry.si.is_none())
        || (variant == "ip" && entry.ip.is_none())
    {
        return Err(errors::failure(py, (name, variant), 101, ""));
    }
    Ok(entry)
}
/// Return whether a function supports the requested unit system.
#[pyfunction]
fn has(py: Python<'_>, name: &str, variant: &str) -> bool {
    find(py, name, variant).is_ok()
}
/// Raise `TypeError` unless the mapping has exactly the expected keys.
pub(crate) fn check_keys(mapping: &Mapping<'_>, expected: &[&str], what: &str) -> PyResult<()> {
    let keys = mapping
        .call_method0("keys")?
        .try_iter()?
        .map(|key| key?.extract::<String>())
        .collect::<PyResult<Vec<_>>>()?;
    let mut missing: Vec<_> = expected
        .iter()
        .filter(|name| !keys.iter().any(|key| key == *name))
        .collect();
    let mut extra: Vec<_> = keys
        .iter()
        .filter(|key| !expected.contains(&key.as_str()))
        .collect();
    if missing.is_empty() && extra.is_empty() {
        return Ok(());
    }
    missing.sort_unstable();
    extra.sort_unstable();
    Err(PyTypeError::new_err(format!(
        "missing {what}: {missing:?}; extra {what}: {extra:?}"
    )))
}
macro_rules! calls {
    ($($name:ident($scalar:ty, $si:ident, $ip:ident)),+) => {$(
        #[doc = "Evaluate exactly the named inputs in the requested unit system."]
        #[pyfunction]
        fn $name<'py>(name: &str, variant: &str, inputs: &Mapping<'py>) -> Output<'py> {
            let py = inputs.py();
            let entry = find(py, name, variant)?;
            check_keys(inputs, entry.inputs, "inputs")?;
            let values: Vec<$scalar> = match entry.inputs.iter()
                .map(|key| inputs.get_item(key)?.extract()).collect::<PyResult<_>>() {
                Ok(values) => values,
                Err(_) => return Ok(py.import("pyrmathpsychro._call")?
                    .getattr(stringify!($name))?.call1((name, variant, inputs))?.cast_into::<PyDict>()?),
            };
            let run = if variant == "si" { entry.$si } else { entry.$ip };
            let (values, count) = run
                .ok_or_else(|| PyTypeError::new_err("unavailable entry"))?(&values)
                .map_err(|error| errors::native(py, (name, variant), entry.inputs, error))?;
            let output = PyDict::new(py);
            for (key, value) in entry.outputs.iter().zip(values).take(count) {
                output.set_item(key, value)?;
            }
            Ok(output)
        }
    )+};
}
calls!(call(f64, si, ip), call32(f32, si32, ip32));
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let functions = PyDict::new(py);
    for (index, entry) in table::TABLE.iter().enumerate() {
        let variants: Vec<_> = [("si", entry.si.is_some()), ("ip", entry.ip.is_some())]
            .into_iter()
            .filter_map(|(name, yes)| yes.then_some(name))
            .collect();
        let info = FunctionInfo {
            index,
            name: entry.name.to_owned(),
            inputs: PyTuple::new(py, entry.inputs)?.unbind(),
            outputs: PyTuple::new(py, entry.outputs)?.unbind(),
            variants: PyTuple::new(py, variants)?.unbind(),
        };
        functions.set_item(entry.name, Py::new(py, info)?)?;
    }
    m.add_class::<FunctionInfo>()?;
    m.add(
        "names",
        PyTuple::new(py, table::TABLE.iter().map(|e| e.name))?,
    )?;
    m.add("functions", functions)?;
    m.add_function(wrap_pyfunction!(has, m)?)?;
    m.add_function(wrap_pyfunction!(call, m)?)?;
    m.add_function(wrap_pyfunction!(call32, m)?)
}
