//! The whole-task function `air_state` for the WebAssembly build: one call, 13 results.

use ricemath_psychro::Error;
use ricemath_psychro::whole_task::{AirInput, air_state};

/// Number of results.
pub(crate) const FIELDS: usize = 13;

/// Names of the results, in output order.
pub(crate) static NAMES: [&str; FIELDS] = [
    "t_dry_bulb",
    "pressure",
    "rel_hum",
    "hum_ratio",
    "specific_hum",
    "t_wet_bulb",
    "t_dew_point",
    "vap_pres",
    "vapor_pressure_deficit",
    "enthalpy",
    "volume",
    "density",
    "degree_of_saturation",
];

/// Runs `air_state`. `kind` 0 is relative humidity, 1 dew point, 2 wet bulb. The JavaScript layer
/// refuses another kind; here it is passed as a NaN humidity, so the core error names `rel_hum`.
pub(crate) fn run(t: f64, kind: u32, second: f64, pressure: f64) -> Result<[f64; FIELDS], Error> {
    let input = match kind {
        1 => AirInput::DewPoint(second),
        2 => AirInput::WetBulb(second),
        0 => AirInput::RelativeHumidity(second),
        _ => AirInput::RelativeHumidity(f64::NAN),
    };
    let s = air_state(t, input, pressure)?;
    Ok([
        s.t_dry_bulb,
        s.pressure,
        s.rel_hum,
        s.hum_ratio,
        s.specific_hum,
        s.t_wet_bulb,
        s.t_dew_point,
        s.vap_pres,
        s.vapor_pressure_deficit,
        s.enthalpy,
        s.volume,
        s.density,
        s.degree_of_saturation,
    ])
}
