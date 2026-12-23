//! Moist-air states: the three `calc_from_*` functions with a typed result.
use crate::call::{Mapping, check_keys, find};
use crate::errors;
use pyo3::prelude::*;
use ricemath_psychro::{Error, ip, ip32, si, si32};
macro_rules! states {
    ($fun:ident, $class:literal, $t:ty, $air:path, $si:ident, $ip:ident) => {
        #[doc = "Evaluate one `calc_from_*` function and return the state."]
        #[pyfunction]
        fn $fun<'py>(name: &str, variant: &str, inputs: &Mapping<'py>) -> PyResult<Mapping<'py>> {
            let py = inputs.py();
            if !matches!(
                name,
                "calc_from_rel_hum" | "calc_from_t_dew_point" | "calc_from_t_wet_bulb"
            ) {
                return Err(errors::failure(py, (name, variant), 100, ""));
            }
            let entry = find(py, name, variant)?;
            check_keys(inputs, entry.inputs, "inputs")?;
            let values: Vec<$t> = match entry
                .inputs
                .iter()
                .map(|key| inputs.get_item(key)?.extract())
                .collect::<PyResult<_>>()
            {
                Ok(values) => values,
                Err(_) => {
                    return py
                        .import("pyrmathpsychro._state")?
                        .getattr(stringify!($fun))?
                        .call1((name, variant, inputs))
                }
            };
            let &[a, b, c] = values.as_slice() else {
                return Err(errors::failure(py, (name, variant), 100, ""));
            };
            let metric = variant == "si";
            let state: Result<$air, Error> = match (name, metric) {
                ("calc_from_rel_hum", true) => $si::calc_from_rel_hum(a, b, c),
                ("calc_from_rel_hum", false) => $ip::calc_from_rel_hum(a, b, c),
                ("calc_from_t_dew_point", true) => $si::calc_from_t_dew_point(a, b, c),
                ("calc_from_t_dew_point", false) => $ip::calc_from_t_dew_point(a, b, c),
                (_, true) => $si::calc_from_t_wet_bulb(a, b, c),
                (_, false) => $ip::calc_from_t_wet_bulb(a, b, c),
            };
            let s = state.map_err(|e| errors::native(py, (name, variant), entry.inputs, e))?;
            // The Python dataclass, so both layers of the package return the same type.
            py.import("pyrmathpsychro._state")?.getattr($class)?.call1((
                s.hum_ratio,
                s.t_wet_bulb,
                s.t_dew_point,
                s.rel_hum,
                s.vap_pres,
                s.moist_air_enthalpy,
                s.moist_air_volume,
                s.degree_of_saturation,
            ))
        }
    };
}
states!(
    moist_air,
    "MoistAir",
    f64,
    ricemath_psychro::MoistAir,
    si,
    ip
);
states!(
    moist_air32,
    "MoistAir32",
    f32,
    ricemath_psychro::MoistAir32,
    si32,
    ip32
);
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(moist_air, m)?)?;
    m.add_function(wrap_pyfunction!(moist_air32, m)?)
}
