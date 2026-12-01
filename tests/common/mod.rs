//! Helpers shared by the integration tests: fixture and spec reading, a dispatcher that calls a
//! function by name, and the error measures that the specifications name.
//!
//! Tolerances are never written here: they come from `spec/psychro/<function>.yaml` (fixture rule 5
//! of AGENTS.md). The only numbers in this file are the unit conversion factors of route U and
//! the floors (scales) that the fixture generator uses to form a relative difference.
#![allow(dead_code)]
// `!(e <= tol)` is deliberate: a NaN error must fail, which `e > tol` would not do.
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::needless_lifetimes,
    clippy::type_complexity
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ricemath_psychro::{Error, MoistAir, ip, si};
use serde_json::Value;

pub mod findings;
pub mod replay;

pub type Args = BTreeMap<String, f64>;
pub type Outputs = BTreeMap<String, f64>;
pub type Called = Result<Outputs, Error>;

pub const ROOT: &str = env!("CARGO_MANIFEST_DIR");

// ---- calling a function by name ----------------------------------------------------------------

fn arg(a: &Args, name: &str) -> f64 {
    *a.get(name)
        .unwrap_or_else(|| panic!("fixture row has no input `{name}`"))
}

fn one(name: &str, r: Result<f64, Error>) -> Called {
    r.map(|v| Outputs::from([(name.to_string(), v)]))
}

fn bundle(r: Result<MoistAir, Error>) -> Called {
    r.map(|s| {
        Outputs::from([
            ("hum_ratio".to_string(), s.hum_ratio),
            ("t_wet_bulb".to_string(), s.t_wet_bulb),
            ("t_dew_point".to_string(), s.t_dew_point),
            ("rel_hum".to_string(), s.rel_hum),
            ("vap_pres".to_string(), s.vap_pres),
            ("moist_air_enthalpy".to_string(), s.moist_air_enthalpy),
            ("moist_air_volume".to_string(), s.moist_air_volume),
            ("degree_of_saturation".to_string(), s.degree_of_saturation),
        ])
    })
}

macro_rules! dispatch {
    ($m:ident, $name:expr, $a:expr) => {{
        let a = $a;
        match $name {
            "calc_from_rel_hum" => bundle($m::calc_from_rel_hum(
                arg(a, "t_dry_bulb"),
                arg(a, "rel_hum"),
                arg(a, "pressure"),
            )),
            "calc_from_t_dew_point" => bundle($m::calc_from_t_dew_point(
                arg(a, "t_dry_bulb"),
                arg(a, "t_dew_point"),
                arg(a, "pressure"),
            )),
            "calc_from_t_wet_bulb" => bundle($m::calc_from_t_wet_bulb(
                arg(a, "t_dry_bulb"),
                arg(a, "t_wet_bulb"),
                arg(a, "pressure"),
            )),
            "degree_of_saturation" => one(
                "degree_of_saturation",
                $m::degree_of_saturation(
                    arg(a, "t_dry_bulb"),
                    arg(a, "hum_ratio"),
                    arg(a, "pressure"),
                ),
            ),
            "dry_air_density" => one(
                "dry_air_density",
                $m::dry_air_density(arg(a, "t_dry_bulb"), arg(a, "pressure")),
            ),
            "dry_air_enthalpy" => one(
                "dry_air_enthalpy",
                $m::dry_air_enthalpy(arg(a, "t_dry_bulb")),
            ),
            "dry_air_volume" => one(
                "dry_air_volume",
                $m::dry_air_volume(arg(a, "t_dry_bulb"), arg(a, "pressure")),
            ),
            "hum_ratio_from_enthalpy_and_t_dry_bulb" => one(
                "hum_ratio",
                $m::hum_ratio_from_enthalpy_and_t_dry_bulb(
                    arg(a, "enthalpy"),
                    arg(a, "t_dry_bulb"),
                ),
            ),
            "hum_ratio_from_rel_hum" => one(
                "hum_ratio",
                $m::hum_ratio_from_rel_hum(
                    arg(a, "t_dry_bulb"),
                    arg(a, "rel_hum"),
                    arg(a, "pressure"),
                ),
            ),
            "hum_ratio_from_specific_hum" => one(
                "hum_ratio",
                $m::hum_ratio_from_specific_hum(arg(a, "specific_hum")),
            ),
            "hum_ratio_from_t_dew_point" => one(
                "hum_ratio",
                $m::hum_ratio_from_t_dew_point(arg(a, "t_dew_point"), arg(a, "pressure")),
            ),
            "hum_ratio_from_t_wet_bulb" => one(
                "hum_ratio",
                $m::hum_ratio_from_t_wet_bulb(
                    arg(a, "t_dry_bulb"),
                    arg(a, "t_wet_bulb"),
                    arg(a, "pressure"),
                ),
            ),
            "hum_ratio_from_vap_pres" => one(
                "hum_ratio",
                $m::hum_ratio_from_vap_pres(arg(a, "vap_pres"), arg(a, "pressure")),
            ),
            "moist_air_density" => one(
                "moist_air_density",
                $m::moist_air_density(
                    arg(a, "t_dry_bulb"),
                    arg(a, "hum_ratio"),
                    arg(a, "pressure"),
                ),
            ),
            "moist_air_enthalpy" => one(
                "moist_air_enthalpy",
                $m::moist_air_enthalpy(arg(a, "t_dry_bulb"), arg(a, "hum_ratio")),
            ),
            "moist_air_volume" => one(
                "moist_air_volume",
                $m::moist_air_volume(
                    arg(a, "t_dry_bulb"),
                    arg(a, "hum_ratio"),
                    arg(a, "pressure"),
                ),
            ),
            "rel_hum_from_hum_ratio" => one(
                "rel_hum",
                $m::rel_hum_from_hum_ratio(
                    arg(a, "t_dry_bulb"),
                    arg(a, "hum_ratio"),
                    arg(a, "pressure"),
                ),
            ),
            "rel_hum_from_t_dew_point" => one(
                "rel_hum",
                $m::rel_hum_from_t_dew_point(arg(a, "t_dry_bulb"), arg(a, "t_dew_point")),
            ),
            "rel_hum_from_t_wet_bulb" => one(
                "rel_hum",
                $m::rel_hum_from_t_wet_bulb(
                    arg(a, "t_dry_bulb"),
                    arg(a, "t_wet_bulb"),
                    arg(a, "pressure"),
                ),
            ),
            "rel_hum_from_vap_pres" => one(
                "rel_hum",
                $m::rel_hum_from_vap_pres(arg(a, "t_dry_bulb"), arg(a, "vap_pres")),
            ),
            "sat_air_enthalpy" => one(
                "sat_air_enthalpy",
                $m::sat_air_enthalpy(arg(a, "t_dry_bulb"), arg(a, "pressure")),
            ),
            "sat_hum_ratio" => one(
                "sat_hum_ratio",
                $m::sat_hum_ratio(arg(a, "t_dry_bulb"), arg(a, "pressure")),
            ),
            "sat_vap_pres" => one("sat_vap_pres", $m::sat_vap_pres(arg(a, "t_dry_bulb"))),
            "sea_level_pressure" => one(
                "sea_level_pressure",
                $m::sea_level_pressure(
                    arg(a, "station_pressure"),
                    arg(a, "altitude"),
                    arg(a, "t_dry_bulb"),
                ),
            ),
            "specific_hum_from_hum_ratio" => one(
                "specific_hum",
                $m::specific_hum_from_hum_ratio(arg(a, "hum_ratio")),
            ),
            "standard_atm_pressure" => one(
                "standard_atm_pressure",
                $m::standard_atm_pressure(arg(a, "altitude")),
            ),
            "standard_atm_temperature" => one(
                "standard_atm_temperature",
                $m::standard_atm_temperature(arg(a, "altitude")),
            ),
            "station_pressure" => one(
                "station_pressure",
                $m::station_pressure(
                    arg(a, "sea_level_pressure"),
                    arg(a, "altitude"),
                    arg(a, "t_dry_bulb"),
                ),
            ),
            "t_dew_point_from_hum_ratio" => one(
                "t_dew_point",
                $m::t_dew_point_from_hum_ratio(
                    arg(a, "t_dry_bulb"),
                    arg(a, "hum_ratio"),
                    arg(a, "pressure"),
                ),
            ),
            "t_dew_point_from_rel_hum" => one(
                "t_dew_point",
                $m::t_dew_point_from_rel_hum(arg(a, "t_dry_bulb"), arg(a, "rel_hum")),
            ),
            "t_dew_point_from_t_wet_bulb" => one(
                "t_dew_point",
                $m::t_dew_point_from_t_wet_bulb(
                    arg(a, "t_dry_bulb"),
                    arg(a, "t_wet_bulb"),
                    arg(a, "pressure"),
                ),
            ),
            "t_dew_point_from_vap_pres" => one(
                "t_dew_point",
                $m::t_dew_point_from_vap_pres(arg(a, "t_dry_bulb"), arg(a, "vap_pres")),
            ),
            "t_dry_bulb_from_enthalpy_and_hum_ratio" => one(
                "t_dry_bulb",
                $m::t_dry_bulb_from_enthalpy_and_hum_ratio(arg(a, "enthalpy"), arg(a, "hum_ratio")),
            ),
            "t_dry_bulb_from_moist_air_volume_and_hum_ratio" => one(
                "t_dry_bulb",
                $m::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
                    arg(a, "volume"),
                    arg(a, "hum_ratio"),
                    arg(a, "pressure"),
                ),
            ),
            "t_wet_bulb_from_hum_ratio" => one(
                "t_wet_bulb",
                $m::t_wet_bulb_from_hum_ratio(
                    arg(a, "t_dry_bulb"),
                    arg(a, "hum_ratio"),
                    arg(a, "pressure"),
                ),
            ),
            "t_wet_bulb_from_rel_hum" => one(
                "t_wet_bulb",
                $m::t_wet_bulb_from_rel_hum(
                    arg(a, "t_dry_bulb"),
                    arg(a, "rel_hum"),
                    arg(a, "pressure"),
                ),
            ),
            "t_wet_bulb_from_t_dew_point" => one(
                "t_wet_bulb",
                $m::t_wet_bulb_from_t_dew_point(
                    arg(a, "t_dry_bulb"),
                    arg(a, "t_dew_point"),
                    arg(a, "pressure"),
                ),
            ),
            "vap_pres_from_hum_ratio" => one(
                "vap_pres",
                $m::vap_pres_from_hum_ratio(arg(a, "hum_ratio"), arg(a, "pressure")),
            ),
            "vap_pres_from_rel_hum" => one(
                "vap_pres",
                $m::vap_pres_from_rel_hum(arg(a, "t_dry_bulb"), arg(a, "rel_hum")),
            ),
            "vap_pres_from_t_dew_point" => one(
                "vap_pres",
                $m::vap_pres_from_t_dew_point(arg(a, "t_dew_point")),
            ),
            "vapor_pressure_deficit" => one(
                "vapor_pressure_deficit",
                $m::vapor_pressure_deficit(
                    arg(a, "t_dry_bulb"),
                    arg(a, "hum_ratio"),
                    arg(a, "pressure"),
                ),
            ),
            _ => return None,
        }
    }};
}

/// Calls the function `name` of the variant `"si"` or `"ip"` with the named inputs.
/// Returns `None` when the variant has no function of that name.
pub fn call(variant: &str, name: &str, args: &Args) -> Option<Called> {
    let a = args;
    Some(match variant {
        "si" => match name {
            "t_kelvin_from_t_celsius" => {
                one("t_kelvin", si::t_kelvin_from_t_celsius(arg(a, "t_celsius")))
            }
            "t_celsius_from_t_kelvin" => {
                one("t_celsius", si::t_celsius_from_t_kelvin(arg(a, "t_kelvin")))
            }
            _ => dispatch!(si, name, a),
        },
        "ip" => match name {
            "t_rankine_from_t_fahrenheit" => one(
                "t_rankine",
                ip::t_rankine_from_t_fahrenheit(arg(a, "t_fahrenheit")),
            ),
            "t_fahrenheit_from_t_rankine" => one(
                "t_fahrenheit",
                ip::t_fahrenheit_from_t_rankine(arg(a, "t_rankine")),
            ),
            _ => dispatch!(ip, name, a),
        },
        _ => return None,
    })
}

// Declared after `dispa
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 8272 bytes)
