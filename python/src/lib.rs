//! Native module `ricemath.thermo._core`: the PyO3 binding of the `ricemath-psychro` crate.
//!
//! Every function of the core is exposed as `si_<name>` and `ip_<name>` (see `generated.rs`);
//! the Python package gives them their public names. The binding keeps no state: it only
//! converts values and errors. A core error becomes an exception made by
//! `ricemath.thermo.errors.make_error`, so the exception classes are plain Python classes.

use pyo3::prelude::*;
use pyo3::types::PyDict;
use ricemath_psychro::{Error, MoistAir as CoreState};

#[rustfmt::skip]
mod generated;

/// Turns a core error into the Python exception of its kind.
fn raise(py: Python<'_>, err: Error) -> PyErr {
    let made = py
        .import("ricemath.thermo.errors")
        .and_then(|m| m.getattr("make_error"))
        .and_then(|f| f.call1((err.kind().as_str(), err.input())));
    match made {
        Ok(exc) => PyErr::from_value(exc),
        Err(import_error) => import_error,
    }
}

/// Converts the result of a core function that returns one number.
pub(crate) fn value(py: Python<'_>, r: Result<f64, Error>) -> PyResult<f64> {
    r.map_err(|e| raise(py, e))
}

/// Converts the result of a core function that returns a state of moist air.
pub(crate) fn state(py: Python<'_>, r: Result<CoreState, Error>) -> PyResult<MoistAir> {
    r.map(MoistAir::from).map_err(|e| raise(py, e))
}

/// The state of moist air returned by the `calc_from_*` functions.
///
/// Units: SI variant kg/kg, degC, Pa, J/kg, m3/kg; IP variant lb/lb, degF, psi, Btu/lb, ft3/lb.
/// The field of the known input holds the input value.
#[pyclass(module = "ricemath.thermo.psychro", frozen, eq, get_all)]
#[derive(PartialEq)]
pub struct MoistAir {
    hum_ratio: f64,
    t_wet_bulb: f64,
    t_dew_point: f64,
    rel_hum: f64,
    vap_pres: f64,
    moist_air_enthalpy: f64,
    moist_air_volume: f64,
    degree_of_saturation: f64,
}

impl From<CoreState> for MoistAir {
    fn from(s: CoreState) -> Self {
        Self {
            hum_ratio: s.hum_ratio,
            t_wet_bulb: s.t_wet_bulb,
            t_dew_point: s.t_dew_point,
            rel_hum: s.rel_hum,
            vap_pres: s.vap_pres,
            moist_air_enthalpy: s.moist_air_enthalpy,
            moist_air_volume: s.moist_air_volume,
            degree_of_saturation: s.degree_of_saturation,
        }
    }
}

/// The eight fields of a [`MoistAir`], in field order (the arguments of its constructor).
type Fields = (f64, f64, f64, f64, f64, f64, f64, f64);

#[pymethods]
impl MoistAir {
    #[new]
    #[allow(clippy::too_many_arguments)]
    fn new(
        hum_ratio: f64,
        t_wet_bulb: f64,
        t_dew_point: f64,
        rel_hum: f64,
        vap_pres: f64,
        moist_air_enthalpy: f64,
        moist_air_volume: f64,
        degree_of_saturation: f64,
    ) -> Self {
        Self {
            hum_ratio,
            t_wet_bulb,
            t_dew_point,
            rel_hum,
            vap_pres,
            moist_air_enthalpy,
            moist_air_volume,
            degree_of_saturation,
        }
    }

    /// The fields as a dict, in field order.
    fn as_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        d.set_item("hum_ratio", self.hum_ratio)?;
        d.set_item("t_wet_bulb", self.t_wet_bulb)?;
        d.set_item("t_dew_point", self.t_dew_point)?;
        d.set_item("rel_hum", self.rel_hum)?;
        d.set_item("vap_pres", self.vap_pres)?;
        d.set_item("moist_air_enthalpy", self.moist_air_enthalpy)?;
        d.set_item("moist_air_volume", self.moist_air_volume)?;
        d.set_item("degree_of_saturation", self.degree_of_saturation)?;
        Ok(d)
    }

    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<(Bound<'py, PyAny>, Fields)> {
        let s = slf.get();
        Ok((
            slf.get_type().into_any(),
            (
                s.hum_ratio,
                s.t_wet_bulb,
                s.t_dew_point,
                s.rel_hum,
                s.vap_pres,
                s.moist_air_enthalpy,
                s.moist_air_volume,
                s.degree_of_saturation,
            ),
        ))
    }

    fn __repr__(&self) -> String {
        format!(
            "MoistAir(hum_ratio={}, t_wet_bulb={}, t_dew_point={}, rel_hum={}, vap_pres={}, \
             moist_air_enthalpy={}, moist_air_volume={}, degree_of_saturation={})",
            self.hum_ratio,
            self.t_wet_bulb,
            self.t_dew_point,
            self.rel_hum,
            self.vap_pres,
            self.moist_air_enthalpy,
            self.moist_air_volume,
            self.degree_of_saturation
        )
    }
}

/// The native module.
#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<MoistAir>()?;
    generated::register(m)
}
