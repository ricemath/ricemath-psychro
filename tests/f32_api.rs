//! Contracts for the f32 surface: exact final rounding and unchanged f64 errors.
#[path = "common/all_used.rs"]
mod all_used;
mod common;

use common::replay32::round32;
use common::{Args, call};
use ricemath_psychro::{Error, MoistAir32, ip, ip32, si32};
use std::collections::BTreeSet;

/// The values of one f32 result, in the order of the f64 dispatcher.
trait Values {
    fn values(self) -> Vec<f32>;
}

impl Values for f32 {
    fn values(self) -> Vec<f32> {
        vec![self]
    }
}

impl Values for MoistAir32 {
    fn values(self) -> Vec<f32> {
        vec![
            self.degree_of_saturation,
            self.hum_ratio,
            self.moist_air_enthalpy,
            self.moist_air_volume,
            self.rel_hum,
            self.t_dew_point,
            self.t_wet_bulb,
            self.vap_pres,
        ]
    }
}

/// A dispatcher by function name for one unit system; each line names a function and its inputs.
macro_rules! dispatcher {
    ($dispatch:ident, $unit:ident; $($function:ident($($input:ident),+);)+) => {
        fn $dispatch(name: &str, args: &Args) -> Option<Result<Vec<f32>, Error>> {
            let a = |name: &str| round32(args[name]);
            $(
                if name == stringify!($function) {
                    return Some($unit::$function($(a(stringify!($input))),+).map(Values::values));
                }
            )+
            None
        }
    };
}

dispatcher! { call_si, si32;
    calc_from_rel_hum(t_dry_bulb, rel_hum, pressure);
    calc_from_t_dew_point(t_dry_bulb, t_dew_point, pressure);
    calc_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
    degree_of_saturation(t_dry_bulb, hum_ratio, pressure);
    dry_air_density(t_dry_bulb, pressure);
    dry_air_enthalpy(t_dry_bulb);
    dry_air_volume(t_dry_bulb, pressure);
    hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, t_dry_bulb);
    hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure);
    hum_ratio_from_specific_hum(specific_hum);
    hum_ratio_from_t_dew_point(t_dew_point, pressure);
    hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
    hum_ratio_from_vap_pres(vap_pres, pressure);
    moist_air_density(t_dry_bulb, hum_ratio, pressure);
    moist_air_enthalpy(t_dry_bulb, hum_ratio);
    moist_air_volume(t_dry_bulb, hum_ratio, pressure);
    rel_hum_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
    rel_hum_from_t_dew_point(t_dry_bulb, t_dew_point);
    rel_hum_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
    rel_hum_from_vap_pres(t_dry_bulb, vap_pres);
    sat_air_enthalpy(t_dry_bulb, pressure);
    sat_hum_ratio(t_dry_bulb, pressure);
    sat_vap_pres(t_dry_bulb);
    sea_level_pressure(station_pressure, altitude, t_dry_bulb);
    specific_hum_from_hum_ratio(hum_ratio);
    standard_atm_pressure(altitude);
    standard_atm_temperature(altitude);
    station_pressure(sea_level_pressure, altitude, t_dry_bulb);
    t_celsius_from_t_kelvin(t_kelvin);
    t_dew_point_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
    t_dew_point_from_rel_hum(t_dry_bulb, rel_hum);
    t_dew_point_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
    t_dew_point_from_vap_pres(t_dry_bulb, vap_pres);
    t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio);
    t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, hum_ratio, pressure);
    t_kelvin_from_t_celsius(t_celsius);
    t_wet_bulb_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
    t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, pressure);
    t_wet_bulb_from_t_dew_point(t_dry_bulb, t_dew_point, pressure);
    vap_pres_from_hum_ratio(hum_ratio, pressure);
    vap_pres_from_rel_hum(t_dry_bulb, rel_hum);
    vap_pres_from_t_dew_point(t_dew_point);
    vapor_pressure_deficit(t_dry_bulb, hum_ratio, pressure);
}

dispatcher! { call_ip, ip32;
    calc_from_rel_hum(t_dry_bulb, rel_hum, pressure);
    calc_from_t_dew_point(t_dry_bulb, t_dew_point, pressure);
    calc_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
    degree_of_saturation(t_dry_bulb, hum_ratio, pressure);
    dry_air_density(t_dry_bulb, pressure);
    dry_air_enthalpy(t_dry_bulb);
    dry_air_volume(t_dry_bulb, pressure);
    hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, t_dry_bulb);
    hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure);
    hum_ratio_from_specific_hum(specific_hum);
    hum_ratio_from_t_dew_point(t_dew_point, pressure);
    hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
    hum_ratio_from_vap_pres(vap_pres, pressure);
    moist_air_density(t_dry_bulb, hum_ratio, pressure);
    moist_air_enthalpy(t_dry_bulb, hum_ratio);
    moist_air_volume(t_dry_bulb, hum_ratio, pressure);
    rel_hum_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
    rel_hum_from_t_dew_point(t_dry_bulb, t_dew_point);
    rel_hum_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
    rel_hum_from_vap_pres(t_dry_bulb, vap_pres);
    sat_air_enthalpy(t_dry_bulb, pressure);
    sat_hum_ratio(t_dry_bulb, pressure);
    sat_vap_pres(t_dry_bulb);
    sea_level_pressure(station_pressure, altitude, t_dry_bulb);
    specific_hum_from_hum_ratio(hum_ratio);
    standard_atm_pressure(altitude);
    standard_atm_temperature(altitude);
    station_pressure(sea_level_pressure, altitude, t_dry_bulb);
    t_dew_point_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
    t_dew_point_from_rel_hum(t_dry_bulb, rel_hum);
    t_dew_point_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
    t_dew_point_from_vap_pres(t_dry_bulb, vap_pres);
    t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio);
    t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, hum_ratio, pressure);
    t_fahrenheit_from_t_rankine(t_rankine);
    t_rankine_from_t_fahrenheit(t_fahrenheit);
    t_wet_bulb_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
    t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, pressure);
    t_wet_bulb_from_t_dew_point(t_dry_bulb, t_dew_point, pressure);
    vap_pres_from_hum_ratio(hum_ratio, pressure);
    vap_pres_from_rel_hum(t_dry_bulb, rel_hum);
    vap_pres_from_t_dew_point(t_dew_point);
    vapor_pressure_deficit(t_dry_bulb, hum_ratio, pressure);
}

fn call32(unit: &str, name: &str, args: &Args) -> Result<Vec<f32>, Error> {
    let found = match unit {
        "si" => call_si(name, args),
        "ip" => call_ip(name, args),
        _ => None,
    };
    found.unwrap_or_else(|| panic!("missing f32 function {unit}::{name}"))
}

fn widened(args: &Args) -> Args {
    args.iter()
        .map(|(k, v)| (k.clone(), f64::from(round32(*v))))
        .collect()
}

fn assert_same(unit: &str, name: &str, args: &Args) -> bool {
    let args = widened(args);
    let actual = call32(unit, name, &args);
    let expected = call(unit, name, &args).expect("existing f64 function");
    match (actual, expected) {
        (Ok(actual), Ok(expected)) => {
            let expected: Vec<_> = expected.values().map(|v| round32(*v).to_bits()).collect();
            assert_eq!(
                actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                expected,
                "{unit}::{name} on {args:?}"
            );
            true
        }
        (Err(actual), Err(expected)) => {
            assert_eq!(actual, expected, "{unit}::{name} on {args:?}");
            false
        }
        (actual, expected) => panic!("{unit}::{name} on {args:?}: {actual:?} vs {expected:?}"),
    }
}

#[test]
fn public_inventory() {
    let mut seen = BTreeSet::new();
    for (_, name, path) in common::fixture_files() {
        for row in common::read_rows(&path) {
            let unit = row["variant"].as_str().unwrap();
            let args = common::args_of(&row["inputs"]);
            // Calling every dispatcher arm compiles and exercises f32 inputs/outputs and Error.
            let _ = call32(unit, &name, &args);
            seen.insert((unit.to_owned(), name.clone()));
        }
    }
    let specs: BTreeSet<_> = std::fs::read_dir(common::spec_dir())
        .unwrap()
        .map(|entry| {
            entry
                .unwrap()
                .path()
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(specs.len(), 45);
    assert_eq!(
        seen.iter()
            .map(|(_, name)| name.clone())
            .collect::<BTreeSet<_>>(),
        specs
    );
    for (unit, source) in [
        ("si", include_str!("../src/si.rs")),
        ("ip", include_str!("../src/ip.rs")),
    ] {
        let names: BTreeSet<_> = source
            .split("pub fn ")
            .skip(1)
            .map(|part| part.split('(').next().unwrap().to_owned())
            .collect();
        let actual: BTreeSet<_> = seen
            .iter()
            .filter(|(u, _)| u == unit)
            .map(|(_, n)| n.clone())
            .collect();
        assert_eq!(actual, names, "{unit} inventory differs");
    }
}

#[test]
fn round_once() {
    let mut successful = BTreeSet::new();
    for (_, name, path) in common::fixture_files() {
        for row in common::read_rows(&path) {
            let unit = row["variant"].as_str().unwrap();
            if assert_same(unit, &name, &common::args_of(&row["inputs"])) {
                successful.insert((unit.to_owned(), name.clone()));
            }
        }
    }
    assert_eq!(successful.len(), 86);

    // The IP coefficient is inexact in f32: this case detects intermediate f32 arithmetic.
    let t = 1.5_f32;
    let expected = round32(ip::dry_air_enthalpy(f64::from(t)).unwrap());
    assert_ne!(expected.to_bits(), (0.240_f32 * t).to_bits());
    assert_eq!(
        ip32::dry_air_enthalpy(t).unwrap().to_bits(),
        expected.to_bits()
    );

    // Cover conversion overflow, underflow, and the sign of zero without tolerance comparisons.
    assert!(si32::dry_air_enthalpy(f32::MAX).unwrap().is_infinite());
    let tiny = f32::from_bits(1);
    assert_eq!(
        ip32::dry_air_enthalpy(tiny).unwrap().to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(
        ip32::dry_air_enthalpy(-tiny).unwrap().to_bits(),
        (-0.0_f32).to_bits()
    );
}

#[test]
fn domain_errors() {
    let mut errors = BTreeSet::new();
    let mut checked = BTreeSet::new();
    for (_, name, path) in common::fixture_files() {
        for row in common::read_rows(&path) {
            let unit = row["variant"].as_str().unwrap();
            let args = common::args_of(&row["inputs"]);
            if !assert_same(unit, &name, &args) {
                errors.insert((unit.to_owned(), name.clone()));
            }
            if checked.insert((unit.to_owned(), name.clone())) {
                for key in args.keys() {
                    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                        let mut bad_args = args.clone();
                        bad_args.insert(key.clone(), f64::from(bad));
                        assert!(!assert_same(unit, &name, &bad_args));
                    }
                }
            }
        }
    }
    assert!(!errors.is_empty());
    // Consecutive f32 values on both sides of each temperature range endpoint.
    for (unit, low, high) in [("si", -100.0_f32, 200.0_f32), ("ip", -148.0, 392.0)] {
        for (endpoint, outside, inside) in [
            (
                low,
                f32::from_bits(low.to_bits() + 1),
                f32::from_bits(low.to_bits() - 1),
            ),
            (
                high,
                f32::from_bits(high.to_bits() + 1),
                f32::from_bits(high.to_bits() - 1),
            ),
        ] {
            for (value, valid) in [(endpoint, true), (inside, true), (outside, false)] {
                let args = Args::from([("t_dry_bulb".to_owned(), f64::from(value))]);
                assert_eq!(assert_same(unit, "sat_vap_pres", &args), valid);
            }
        }
        for rh in [
            -f32::from_bits(1),
            0.0,
            f32::from_bits(1),
            f32::from_bits(1.0_f32.to_bits() - 1),
            1.0,
            f32::from_bits(1.0_f32.to_bits() + 1),
        ] {
            let args = Args::from([
                ("t_dry_bulb".to_owned(), 25.0),
                ("rel_hum".to_owned(), f64::from(rh)),
            ]);
            assert_eq!(
                assert_same(unit, "vap_pres_from_rel_hum", &args),
                (0.0..=1.0).contains(&rh)
            );
        }
        for pressure in [-f32::from_bits(1), -0.0, 0.0, f32::from_bits(1)] {
            let args = Args::from([
                ("t_dry_bulb".to_owned(), 25.0),
                ("pressure".to_owned(), f64::from(pressure)),
            ]);
            assert_eq!(assert_same(unit, "dry_air_density", &args), pressure > 0.0);
        }
    }
}

#[test]
fn documented_contract() {
    let plan = include_str!("../PLAN.md");
    let format = include_str!("../docs/spec-format.md");
    assert!(plan.contains("f32 (S13): **yes**"));
    assert!(plan.contains("`si32` and"));
    assert!(plan.contains("`ip32`"));
    assert!(plan.contains("without shadowing"));
    assert!(format.contains("Unless a function's spec explicitly states a precision exception"));
    assert!(format.contains("widen each f32 input exactly"));
    assert!(format.contains("round each successful numeric result to f32 once at the end"));
    assert!(format.contains("errors pass through unchanged"));
    let dod = include_str!("../docs/sverif/dod.md");
    let policy = dod
        .lines()
        .find(|line| line.starts_with("| D6.4 |"))
        .unwrap();
    for family in [
        "exact conversions",
        "closed formulas",
        "iterative solvers",
        "composites",
        "bundles",
    ] {
        assert!(policy.contains(family), "D45 omits {family}");
    }
    assert!(policy.contains("compute in f64"));
    assert!(policy.contains("once to f32"));
    assert!(!policy.contains("general algorithms/types use the caller number type"));
}

#[test]
fn every_f32_function_documents_round_once() {
    // Given the f32 inventory, when rustdoc is read, then every function states its precision.
    for source in [
        include_str!("../src/si32.rs"),
        include_str!("../src/ip32.rs"),
    ] {
        let mut docs = String::new();
        let mut count = 0;
        for line in source.lines() {
            if let Some(doc) = line.strip_prefix("///") {
                docs.push_str(doc);
                docs.push('\n');
            } else if line.starts_with("pub fn ") {
                assert!(
                    docs.contains("f64") && docs.contains("round") && docs.contains("once"),
                    "{line}"
                );
                assert!(docs.contains("Single-precision version of"), "{line}");
                count += 1;
                docs.clear();
            } else if !line.trim().is_empty() && !line.starts_with("#[") {
                docs.clear();
            }
        }
        assert_eq!(count, 43);
    }
}

#[test]
fn round32_rounds_to_the_nearest_binary32_value_with_ties_to_even() {
    // Given binary64 values at and beside binary32 halfway points, the ends and zero.
    let step = f64::from(f32::EPSILON);
    let cases = [
        (1.0 + step / 2.0, 1.0_f32),
        (1.0 + step * 1.5, 1.0 + 2.0 * f32::EPSILON),
        (
            f64::from_bits((1.0 + step / 2.0).to_bits() + 1),
            1.0 + f32::EPSILON,
        ),
        (-0.0, -0.0),
        (f64::from(f32::MAX), f32::MAX),
        (f64::MAX, f32::INFINITY),
        (f64::MIN, f32::NEG_INFINITY),
        (f64::from_bits(1), 0.0),
    ];
    // When each is rounded, then the bits are those of the nearest binary32 value.
    for (value, want) in cases {
        assert_eq!(round32(value).to_bits(), want.to_bits(), "{value:e}");
    }
    assert!(round32(f64::NAN).is_nan());
}
