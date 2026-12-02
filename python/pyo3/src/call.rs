use crate::errors;
use pyo3::{
    exceptions::PyTypeError,
    prelude::*,
    types::{PyDict, PyTuple},
};
#[path = "../../../wasm/src/table.rs"]
mod table;
type Mapping<'py> = Bound<'py, PyAny>;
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
#[pymethods]
impl FunctionInfo {
    #[new]
    fn new(
        index: usize,
        name: String,
        inputs: Py<PyTuple>,
        outputs: Py<PyTuple>,
        variants: Py<PyTuple>,
    ) -> Self {
        Self {
            index,
            name,
            inputs,
            outputs,
            variants,
        }
    }
}
fn find(py: Python<'_>, name: &str, variant: &str) -> PyResult<&'static table::Entry> {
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
macro_rules! calls {
    ($($name:ident => $narrow:literal),+) => {$(
        #[doc = "Evaluate exactly the named inputs in the requested unit system."]
        #[pyfunction]
        fn $name<'py>(name: &str, variant: &str, inputs: &Mapping<'py>) -> Output<'py> {
            dispatch(name, variant, inputs, $narrow)
        }
    )+};
}
calls!(call => false, call32 => true);
fn dispatch<'py>(name: &str, variant: &str, inputs: &Mapping<'py>, narrow: bool) -> Output<'py> {
    let py = inputs.py();
    let entry = find(py, name, variant)?;
    let keys = inputs
        .call_method0("keys")?
        .try_iter()?
        .map(|key| key?.extract::<String>())
        .collect::<PyResult<Vec<_>>>()?;
    if keys.len() != entry.inputs.len()
        || keys.iter().any(|key| !entry.inputs.contains(&key.as_str()))
    {
        return Err(PyTypeError::new_err("missing or extra inputs"));
    }
    let result = if narrow {
        let values: Vec<f32> = entry
            .inputs
            .iter()
            .map(|key| inputs.get_item(key)?.extract())
            .collect::<PyResult<_>>()?;
        let run = if variant == "si" {
            entry.si32
        } else {
            entry.ip32
        };
        run.ok_or_else(|| PyTypeError::new_err("unavailable binary32 entry"))?(&values)
            .map(|(out, count)| (out.map(f64::from), count))
    } else {
        let values: Vec<f64> = entry
            .inputs
            .iter()
            .map(|key| inputs.get_item(key)?.extract())
            .collect::<PyResult<_>>()?;
        let run = if variant == "si" { entry.si } else { entry.ip };
        run.ok_or_else(|| PyTypeError::new_err("unavailable binary64 entry"))?(&values)
    }
    .map_err(|error| errors::native(py, (name, variant), entry.inputs, error))?;
    let output = PyDict::new(py);
    for (key, value) in entry.outputs.iter().zip(result.0).take(result.1) {
        output.set_item(key, value)?;
    }
    Ok(output)
}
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
