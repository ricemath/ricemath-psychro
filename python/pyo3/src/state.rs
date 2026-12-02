//! Moist-air states: the three `calc_from_*` functions with a typed result.
use crate::call::{Mapping, check_keys, find};
use crate::errors;
use pyo3::prelude::*;
use ricemath_psychro::{Error, ip, ip32, si, si32};
macro_rules! states {
    ($fun:ident, $class:ident, $py:literal, $t:ty, $air:path, $si:ident, $ip:ident) => {
        #[doc = "A moist-air state; the fields follow the core struct."]
        #[pyclass(frozen, eq, get_all, name = $py)]
        #[derive(Debug, PartialEq)]
        struct $class {
            hum_ratio: $t,
            t_wet_bulb: $t,
            t_dew_point: $t,
            rel_hum: $t,
            vap_pres: $t,
            moist_air_enthalpy: $t,
            moist_air_volume: $t,
            degree_of_saturation: $t,
        }
        #[doc = "Evaluate one `calc_from_*` function and return the state."]
        #[pyfunction]
        fn $fun(name: &str, variant: &str, inputs: &Mapping<'_>) -> PyResult<$class> {
            let py = inputs.py();
            if !matches!(
                name,
                "calc_from_rel_hum" | "calc_from_t_dew_point" | "calc_from_t_wet_bulb"
            ) {
                return Err(errors::failure(py, (name, variant), 100, ""));
            }
            let entry = find(py, name, variant)?;
            check_keys(inputs, entry.inputs)?;
            let values: Vec<$t> = entry
                .inputs
                .iter()
                .map(|key| inputs.get_item(key)?.extract())
                .collect::<PyResult<_>>()?;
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
            Ok($class {
                hum_ratio: s.hum_ratio,
                t_wet_bulb: s.t_wet_bulb,
                t_dew_point: s.t_dew_point,
                rel_hum: s.rel_hum,
                vap_pres: s.vap_pres,
                moist_air_enthalpy: s.moist_air_enthalpy,
                moist_air_volume: s.moist_air_volume,
                degree_of_saturation: s.degree_of_saturation,
            })
        }
    };
}
states!(
    moist_air,
    State,
    "MoistAir",
    f64,
    ricemath_psychro::MoistAir,
    si,
    ip
);
states!(
    moist_air32,
    State32,
    "MoistAir32",
    f32,
    ricemath_psychro::MoistAir32,
    si32,
    ip32
);
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<State>()?;
    m.add_class::<State32>()?;
    m.add_function(wrap_pyfunction!(moist_air, m)?)?;
    m.add_function(wrap_pyfunction!(moist_air32, m)?)
}
