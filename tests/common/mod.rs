//! Helpers shared by the integration tests: fixture and spec reading, a dispatcher that calls a
//! function by name, and the error measures that the specifications name.
//!
//! Tolerances are never written here: they come from `spec/psychro/<function>.yaml` (fixture rule 5
//! of AGENTS.md). The only numbers in this file are the unit conversion factors of route U and
//! the floors (scales) that the fixture generator uses to form a relative difference.
#![cfg_attr(
    not(test),
    expect(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        reason = "lint standard v1 baseline: refactory clears it"
    )
)]
// `!(e <= tol)` is deliberate: a NaN error must fail, which `e > tol` would not do.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ricemath_psychro::{Error, MoistAir, ip, si};
use serde_json::Value;

pub(crate) mod findings;
pub(crate) mod replay;

pub(crate) type Args = BTreeMap<String, f64>;
pub(crate) type Outputs = BTreeMap<String, f64>;
pub(crate) type Called = Result<Outputs, Error>;

pub(crate) const ROOT: &str = env!("CARGO_MANIFEST_DIR");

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
pub(crate) fn call(variant: &str, name: &str, args: &Args) -> Option<Called> {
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

// Declared after `dispatch!` so that the f32 replay calls the same function list.
pub(crate) mod replay32;

// ---- reading files -----------------------------------------------------------------------------

pub(crate) fn spec_dir() -> PathBuf {
    Path::new(ROOT).join("spec").join("psychro")
}

pub(crate) fn fixture_dir() -> PathBuf {
    Path::new(ROOT).join("tests").join("fixtures")
}

/// The fixture directories, in the order of the routes they hold.
pub(crate) const FIXTURE_KINDS: [&str; 4] = ["oracle", "psychrolib", "table", "coolprop"];

/// Every `<kind>/<function>.jsonl` file of the fixtures, sorted.
pub(crate) fn fixture_files() -> Vec<(String, String, PathBuf)> {
    let mut out = Vec::new();
    for kind in FIXTURE_KINDS {
        let dir = fixture_dir().join(kind);
        let mut names: Vec<PathBuf> = fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
            .map(|e| e.expect("directory entry").path())
            .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
            .collect();
        names.sort();
        for p in names {
            let function = p
                .file_stem()
                .expect("file name")
                .to_string_lossy()
                .to_string();
            out.push((kind.to_string(), function, p));
        }
    }
    out
}

/// The rows of a fixture file (the header line is checked and left out).
pub(crate) fn read_rows(path: &Path) -> Vec<Value> {
    let text =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut lines = text.lines();
    let header: Value =
        serde_json::from_str(lines.next().expect("header line")).expect("header json");
    assert!(
        header.get("header").is_some(),
        "{}: first line is not a header",
        path.display()
    );
    lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("row json"))
        .collect()
}

pub(crate) fn parse_f64(v: &Value) -> f64 {
    match v {
        Value::String(s) => s.parse().unwrap_or_else(|_| panic!("not a number: {s}")),
        Value::Number(n) => n.as_f64().expect("number"),
        other => panic!("not a number: {other}"),
    }
}

pub(crate) fn args_of(v: &Value) -> Args {
    v.as_object()
        .expect("inputs object")
        .iter()
        .map(|(k, x)| (k.clone(), parse_f64(x)))
        .collect()
}

pub(crate) fn outputs_of(v: &Value) -> Outputs {
    args_of(v)
}

// ---- the spec ------------------------------------------------------------------------------------

pub(crate) struct Spec {
    pub name: String,
    /// The function has a solver (it has `solver_tolerance`): its temperature outputs are in K.
    pub solver: bool,
    pub solver_tolerance: f64,
    /// Tolerance of each route that has a number (O, X, M, I, L, U, C).
    pub tol: BTreeMap<String, f64>,
    /// `f32_tolerance.f32_ulps` of each route: the f32 tolerance of a reference value is the
    /// greater of the route tolerance and this many binary32 ULPs of the value.
    pub f32_ulps: BTreeMap<String, f64>,
    /// Numerical accuracy bounds per variant: (rel, abs).
    pub numerical: BTreeMap<String, (f64, f64)>,
    pub edge_cases: Vec<String>,
    pub raw: Value,
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

pub(crate) fn load_spec(name: &str) -> Spec {
    let path = spec_dir().join(format!("{name}.yaml"));
    let text =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let raw: Value =
        serde_yaml_ng::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut tol = BTreeMap::new();
    let mut f32_ulps = BTreeMap::new();
    for r in raw["validation"].as_array().expect("validation list") {
        if let (Some(kind), Some(t)) = (r["kind"].as_str(), number(&r["tolerance"])) {
            tol.insert(kind.to_string(), t);
        }
        if let (Some(kind), Some(u)) = (r["kind"].as_str(), number(&r["f32_tolerance"]["f32_ulps"]))
        {
            f32_ulps.insert(kind.to_string(), u);
        }
    }
    let mut numerical = BTreeMap::new();
    for variant in ["si", "ip"] {
        let n = &raw["accuracy"]["numerical"][variant];
        if let (Some(rel), Some(abs)) = (number(&n["rel"]), number(&n["abs"])) {
            numerical.insert(variant.to_string(), (rel, abs));
        }
    }
    let solver_tolerance = number(&raw["behaviour"]["solver_tolerance"]);
    Spec {
        name: name.to_string(),
        solver: solver_tolerance.is_some(),
        solver_tolerance: solver_tolerance.unwrap_or(0.0),
        tol,
        f32_ulps,
        numerical,
        edge_cases: raw["edge_cases"]
            .as_array()
            .expect("edge_cases")
            .iter()
            .filter_map(|c| c.as_str().map(str::to_string))
            .collect(),
        raw,
    }
}

pub(crate) fn spec_names() -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(spec_dir())
        .expect("spec dir")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .map(|p| p.file_stem().expect("stem").to_string_lossy().to_string())
        .collect();
    v.sort();
    v
}

// ---- error measures ------------------------------------------------------------------------------

/// The floor that the fixture generator adds to |value| when it forms a relative difference
/// (`QTY` in `tools/oracle/functions.py`): it keeps a value near zero from turning noise into a
/// large ratio. Quantities not listed have no floor.
pub(crate) fn scale_of(quantity: &str) -> f64 {
    match quantity {
        "hum_ratio" | "specific_hum" | "sat_hum_ratio" => 1e-7,
        "vapor_pressure_deficit" => 1e-9,
        "t_dry_bulb"
        | "t_dew_point"
        | "t_wet_bulb"
        | "t_celsius"
        | "t_kelvin"
        | "t_fahrenheit"
        | "t_rankine"
        | "rel_hum"
        | "degree_of_saturation"
        | "sat_air_enthalpy"
        | "dry_air_enthalpy"
        | "moist_air_enthalpy"
        | "enthalpy"
        | "standard_atm_temperature" => 1.0,
        _ => 0.0,
    }
}

pub(crate) fn is_solver_output(spec: &Spec, quantity: &str) -> bool {
    spec.solver && matches!(quantity, "t_dew_point" | "t_wet_bulb")
}

/// The difference of two values in the unit that the spec's tolerance for the quantity uses: K
/// for the output of a solver (degF are multiplied by 5/9), otherwise relative with the floor.
pub(crate) fn measure(spec: &Spec, variant: &str, quantity: &str, got: f64, want: f64) -> f64 {
    let d = (got - want).abs();
    if d.is_nan() {
        return f64::INFINITY;
    }
    if is_solver_output(spec, quantity) {
        return if variant == "ip" { d * 5.0 / 9.0 } else { d };
    }
    let den = want.abs() + scale_of(quantity);
    if den > 0.0 { d / den } else { d }
}

// ---- unit conversion of route U --------------------------------------------------------------------

const POUND: f64 = 0.453_592_37; // kg per lb, exact
const FOOT: f64 = 0.3048; // m per ft, exact
const INCH: f64 = 0.0254; // m per inch, exact
const G0: f64 = 9.806_65; // m s^-2, exact

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Dim {
    Temperature,
    Pressure,
    Volume,
    Density,
    Same,
}

pub(crate) fn dim_of(quantity: &str) -> Dim {
    match quantity {
        "t_dry_bulb" | "t_dew_point" | "t_wet_bulb" | "standard_atm_temperature" => {
            Dim::Temperature
        }
        "vap_pres"
        | "sat_vap_pres"
        | "pressure"
        | "vapor_pressure_deficit"
        | "station_pressure"
        | "sea_level_pressure"
        | "standard_atm_pressure" => Dim::Pressure,
        "dry_air_volume" | "moist_air_volume" | "volume" => Dim::Volume,
        "dry_air_density" | "moist_air_density" => Dim::Density,
        _ => Dim::Same,
    }
}

/// An SI value in IP units.
pub(crate) fn si_to_ip(quantity: &str, v: f64) -> f64 {
    let pa_per_psi = POUND * G0 / (INCH * INCH);
    match dim_of(quantity) {
        Dim::Temperature => v * 9.0 / 5.0 + 32.0,
        Dim::Pressure => v / pa_per_psi,
        Dim::Volume => v * POUND / FOOT.powi(3),
        Dim::Density => v * FOOT.powi(3) / POUND,
        Dim::Same => v,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each integration target compiles its own helper module; verify its spec and replay contract.
    #[test]
    fn spec_metadata_and_replay_counts_agree() {
        let name = "sat_vap_pres";
        assert!(spec_names().iter().any(|n| n == name));
        let spec = load_spec(name);
        assert_eq!(spec.name, name);
        assert_eq!(
            spec.edge_cases,
            spec.raw["edge_cases"]
                .as_array()
                .expect("edge cases")
                .iter()
                .map(|v| v.as_str().expect("edge code").to_string())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            spec.solver,
            spec.raw["behaviour"].get("solver_tolerance").is_some()
        );
        assert_eq!(
            spec.solver_tolerance,
            number(&spec.raw["behaviour"]["solver_tolerance"]).unwrap_or(0.0)
        );
        let rows = read_rows(&fixture_dir().join("oracle").join(format!("{name}.jsonl")));
        let report = replay::replay(&spec, &rows);
        assert!(report.failures.is_empty(), "{:?}", report.failures);
        assert_eq!(report.rows, rows.len());
        assert_eq!(report.routes.values().sum::<usize>(), rows.len());
        assert_eq!(
            report.by_route.values().map(|c| c.rows).sum::<usize>(),
            rows.len()
        );
        assert!(report.by_route.values().all(|c| c.failed == 0));
        let report32 = replay32::replay32(&spec, &rows);
        assert!(report32.failures.is_empty(), "{:?}", report32.failures);
        assert_eq!(report32.rows, rows.len());
        assert_eq!(report32.exact + report32.rebased, rows.len());
        assert_eq!(report32.routes.values().sum::<usize>(), rows.len());
        assert_eq!(
            report32.errors_checked,
            rows.iter().filter(|r| r.get("error").is_some()).count()
        );
    }
}
