//! Contracts for the f32 surface: exact final rounding and unchanged f64 errors.
#![expect(
    clippy::too_many_lines,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;

use common::replay32::round32;
use common::{Args, call};
use ricemath_psychro::{Error, ip, ip32, si32};
use std::collections::BTreeSet;

fn call32(unit: &str, name: &str, args: &Args) -> Result<Vec<f32>, Error> {
    let a = |name: &str| round32(args[name]);
    match (unit, name) {
        ("si", "calc_from_rel_hum") => {
            si32::calc_from_rel_hum(a("t_dry_bulb"), a("rel_hum"), a("pressure")).map(|value| {
                vec![
                    value.degree_of_saturation,
                    value.hum_ratio,
                    value.moist_air_enthalpy,
                    value.moist_air_volume,
                    value.rel_hum,
                    value.t_dew_point,
                    value.t_wet_bulb,
                    value.vap_pres,
                ]
            })
        }
        ("si", "calc_from_t_dew_point") => {
            si32::calc_from_t_dew_point(a("t_dry_bulb"), a("t_dew_point"), a("pressure")).map(
                |value| {
                    vec![
                        value.degree_of_saturation,
                        value.hum_ratio,
                        value.moist_air_enthalpy,
                        value.moist_air_volume,
                        value.rel_hum,
                        value.t_dew_point,
                        value.t_wet_bulb,
                        value.vap_pres,
                    ]
                },
            )
        }
        ("si", "calc_from_t_wet_bulb") => {
            si32::calc_from_t_wet_bulb(a("t_dry_bulb"), a("t_wet_bulb"), a("pressure")).map(
                |value| {
                    vec![
                        value.degree_of_saturation,
                        value.hum_ratio,
                        value.moist_air_enthalpy,
                        value.moist_air_volume,
                        value.rel_hum,
                        value.t_dew_point,
                        value.t_wet_bulb,
                        value.vap_pres,
                    ]
                },
            )
        }
        ("si", "degree_of_saturation") => {
            si32::degree_of_saturation(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "dry_air_density") => {
            si32::dry_air_density(a("t_dry_bulb"), a("pressure")).map(|value| vec![value])
        }
        ("si", "dry_air_enthalpy") => {
            si32::dry_air_enthalpy(a("t_dry_bulb")).map(|value| vec![value])
        }
        ("si", "dry_air_volume") => {
            si32::dry_air_volume(a("t_dry_bulb"), a("pressure")).map(|value| vec![value])
        }
        ("si", "hum_ratio_from_enthalpy_and_t_dry_bulb") => {
            si32::hum_ratio_from_enthalpy_and_t_dry_bulb(a("enthalpy"), a("t_dry_bulb"))
                .map(|value| vec![value])
        }
        ("si", "hum_ratio_from_rel_hum") => {
            si32::hum_ratio_from_rel_hum(a("t_dry_bulb"), a("rel_hum"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "hum_ratio_from_specific_hum") => {
            si32::hum_ratio_from_specific_hum(a("specific_hum")).map(|value| vec![value])
        }
        ("si", "hum_ratio_from_t_dew_point") => {
            si32::hum_ratio_from_t_dew_point(a("t_dew_point"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "hum_ratio_from_t_wet_bulb") => {
            si32::hum_ratio_from_t_wet_bulb(a("t_dry_bulb"), a("t_wet_bulb"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "hum_ratio_from_vap_pres") => {
            si32::hum_ratio_from_vap_pres(a("vap_pres"), a("pressure")).map(|value| vec![value])
        }
        ("si", "moist_air_density") => {
            si32::moist_air_density(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "moist_air_enthalpy") => {
            si32::moist_air_enthalpy(a("t_dry_bulb"), a("hum_ratio")).map(|value| vec![value])
        }
        ("si", "moist_air_volume") => {
            si32::moist_air_volume(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "rel_hum_from_hum_ratio") => {
            si32::rel_hum_from_hum_ratio(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "rel_hum_from_t_dew_point") => {
            si32::rel_hum_from_t_dew_point(a("t_dry_bulb"), a("t_dew_point"))
                .map(|value| vec![value])
        }
        ("si", "rel_hum_from_t_wet_bulb") => {
            si32::rel_hum_from_t_wet_bulb(a("t_dry_bulb"), a("t_wet_bulb"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "rel_hum_from_vap_pres") => {
            si32::rel_hum_from_vap_pres(a("t_dry_bulb"), a("vap_pres")).map(|value| vec![value])
        }
        ("si", "sat_air_enthalpy") => {
            si32::sat_air_enthalpy(a("t_dry_bulb"), a("pressure")).map(|value| vec![value])
        }
        ("si", "sat_hum_ratio") => {
            si32::sat_hum_ratio(a("t_dry_bulb"), a("pressure")).map(|value| vec![value])
        }
        ("si", "sat_vap_pres") => si32::sat_vap_pres(a("t_dry_bulb")).map(|value| vec![value]),
        ("si", "sea_level_pressure") => {
            si32::sea_level_pressure(a("station_pressure"), a("altitude"), a("t_dry_bulb"))
                .map(|value| vec![value])
        }
        ("si", "specific_hum_from_hum_ratio") => {
            si32::specific_hum_from_hum_ratio(a("hum_ratio")).map(|value| vec![value])
        }
        ("si", "standard_atm_pressure") => {
            si32::standard_atm_pressure(a("altitude")).map(|value| vec![value])
        }
        ("si", "standard_atm_temperature") => {
            si32::standard_atm_temperature(a("altitude")).map(|value| vec![value])
        }
        ("si", "station_pressure") => {
            si32::station_pressure(a("sea_level_pressure"), a("altitude"), a("t_dry_bulb"))
                .map(|value| vec![value])
        }
        ("si", "t_celsius_from_t_kelvin") => {
            si32::t_celsius_from_t_kelvin(a("t_kelvin")).map(|value| vec![value])
        }
        ("si", "t_dew_point_from_hum_ratio") => {
            si32::t_dew_point_from_hum_ratio(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "t_dew_point_from_rel_hum") => {
            si32::t_dew_point_from_rel_hum(a("t_dry_bulb"), a("rel_hum")).map(|value| vec![value])
        }
        ("si", "t_dew_point_from_t_wet_bulb") => {
            si32::t_dew_point_from_t_wet_bulb(a("t_dry_bulb"), a("t_wet_bulb"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "t_dew_point_from_vap_pres") => {
            si32::t_dew_point_from_vap_pres(a("t_dry_bulb"), a("vap_pres")).map(|value| vec![value])
        }
        ("si", "t_dry_bulb_from_enthalpy_and_hum_ratio") => {
            si32::t_dry_bulb_from_enthalpy_and_hum_ratio(a("enthalpy"), a("hum_ratio"))
                .map(|value| vec![value])
        }
        ("si", "t_dry_bulb_from_moist_air_volume_and_hum_ratio") => {
            si32::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
                a("volume"),
                a("hum_ratio"),
                a("pressure"),
            )
            .map(|value| vec![value])
        }
        ("si", "t_kelvin_from_t_celsius") => {
            si32::t_kelvin_from_t_celsius(a("t_celsius")).map(|value| vec![value])
        }
        ("si", "t_wet_bulb_from_hum_ratio") => {
            si32::t_wet_bulb_from_hum_ratio(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "t_wet_bulb_from_rel_hum") => {
            si32::t_wet_bulb_from_rel_hum(a("t_dry_bulb"), a("rel_hum"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "t_wet_bulb_from_t_dew_point") => {
            si32::t_wet_bulb_from_t_dew_point(a("t_dry_bulb"), a("t_dew_point"), a("pressure"))
                .map(|value| vec![value])
        }
        ("si", "vap_pres_from_hum_ratio") => {
            si32::vap_pres_from_hum_ratio(a("hum_ratio"), a("pressure")).map(|value| vec![value])
        }
        ("si", "vap_pres_from_rel_hum") => {
            si32::vap_pres_from_rel_hum(a("t_dry_bulb"), a("rel_hum")).map(|value| vec![value])
        }
        ("si", "vap_pres_from_t_dew_point") => {
            si32::vap_pres_from_t_dew_point(a("t_dew_point")).map(|value| vec![value])
        }
        ("si", "vapor_pressure_deficit") => {
            si32::vapor_pressure_deficit(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "calc_from_rel_hum") => {
            ip32::calc_from_rel_hum(a("t_dry_bulb"), a("rel_hum"), a("pressure")).map(|value| {
                vec![
                    value.degree_of_saturation,
                    value.hum_ratio,
                    value.moist_air_enthalpy,
                    value.moist_air_volume,
                    value.rel_hum,
                    value.t_dew_point,
                    value.t_wet_bulb,
                    value.vap_pres,
                ]
            })
        }
        ("ip", "calc_from_t_dew_point") => {
            ip32::calc_from_t_dew_point(a("t_dry_bulb"), a("t_dew_point"), a("pressure")).map(
                |value| {
                    vec![
                        value.degree_of_saturation,
                        value.hum_ratio,
                        value.moist_air_enthalpy,
                        value.moist_air_volume,
                        value.rel_hum,
                        value.t_dew_point,
                        value.t_wet_bulb,
                        value.vap_pres,
                    ]
                },
            )
        }
        ("ip", "calc_from_t_wet_bulb") => {
            ip32::calc_from_t_wet_bulb(a("t_dry_bulb"), a("t_wet_bulb"), a("pressure")).map(
                |value| {
                    vec![
                        value.degree_of_saturation,
                        value.hum_ratio,
                        value.moist_air_enthalpy,
                        value.moist_air_volume,
                        value.rel_hum,
                        value.t_dew_point,
                        value.t_wet_bulb,
                        value.vap_pres,
                    ]
                },
            )
        }
        ("ip", "degree_of_saturation") => {
            ip32::degree_of_saturation(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "dry_air_density") => {
            ip32::dry_air_density(a("t_dry_bulb"), a("pressure")).map(|value| vec![value])
        }
        ("ip", "dry_air_enthalpy") => {
            ip32::dry_air_enthalpy(a("t_dry_bulb")).map(|value| vec![value])
        }
        ("ip", "dry_air_volume") => {
            ip32::dry_air_volume(a("t_dry_bulb"), a("pressure")).map(|value| vec![value])
        }
        ("ip", "hum_ratio_from_enthalpy_and_t_dry_bulb") => {
            ip32::hum_ratio_from_enthalpy_and_t_dry_bulb(a("enthalpy"), a("t_dry_bulb"))
                .map(|value| vec![value])
        }
        ("ip", "hum_ratio_from_rel_hum") => {
            ip32::hum_ratio_from_rel_hum(a("t_dry_bulb"), a("rel_hum"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "hum_ratio_from_specific_hum") => {
            ip32::hum_ratio_from_specific_hum(a("specific_hum")).map(|value| vec![value])
        }
        ("ip", "hum_ratio_from_t_dew_point") => {
            ip32::hum_ratio_from_t_dew_point(a("t_dew_point"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "hum_ratio_from_t_wet_bulb") => {
            ip32::hum_ratio_from_t_wet_bulb(a("t_dry_bulb"), a("t_wet_bulb"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "hum_ratio_from_vap_pres") => {
            ip32::hum_ratio_from_vap_pres(a("vap_pres"), a("pressure")).map(|value| vec![value])
        }
        ("ip", "moist_air_density") => {
            ip32::moist_air_density(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "moist_air_enthalpy") => {
            ip32::moist_air_enthalpy(a("t_dry_bulb"), a("hum_ratio")).map(|value| vec![value])
        }
        ("ip", "moist_air_volume") => {
            ip32::moist_air_volume(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "rel_hum_from_hum_ratio") => {
            ip32::rel_hum_from_hum_ratio(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "rel_hum_from_t_dew_point") => {
            ip32::rel_hum_from_t_dew_point(a("t_dry_bulb"), a("t_dew_point"))
                .map(|value| vec![value])
        }
        ("ip", "rel_hum_from_t_wet_bulb") => {
            ip32::rel_hum_from_t_wet_bulb(a("t_dry_bulb"), a("t_wet_bulb"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "rel_hum_from_vap_pres") => {
            ip32::rel_hum_from_vap_pres(a("t_dry_bulb"), a("vap_pres")).map(|value| vec![value])
        }
        ("ip", "sat_air_enthalpy") => {
            ip32::sat_air_enthalpy(a("t_dry_bulb"), a("pressure")).map(|value| vec![value])
        }
        ("ip", "sat_hum_ratio") => {
            ip32::sat_hum_ratio(a("t_dry_bulb"), a("pressure")).map(|value| vec![value])
        }
        ("ip", "sat_vap_pres") => ip32::sat_vap_pres(a("t_dry_bulb")).map(|value| vec![value]),
        ("ip", "sea_level_pressure") => {
            ip32::sea_level_pressure(a("station_pressure"), a("altitude"), a("t_dry_bulb"))
                .map(|value| vec![value])
        }
        ("ip", "specific_hum_from_hum_ratio") => {
            ip32::specific_hum_from_hum_ratio(a("hum_ratio")).map(|value| vec![value])
        }
        ("ip", "standard_atm_pressure") => {
            ip32::standard_atm_pressure(a("altitude")).map(|value| vec![value])
        }
        ("ip", "standard_atm_temperature") => {
            ip32::standard_atm_temperature(a("altitude")).map(|value| vec![value])
        }
        ("ip", "station_pressure") => {
            ip32::station_pressure(a("sea_level_pressure"), a("altitude"), a("t_dry_bulb"))
                .map(|value| vec![value])
        }
        ("ip", "t_dew_point_from_hum_ratio") => {
            ip32::t_dew_point_from_hum_ratio(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "t_dew_point_from_rel_hum") => {
            ip32::t_dew_point_from_rel_hum(a("t_dry_bulb"), a("rel_hum")).map(|value| vec![value])
        }
        ("ip", "t_dew_point_from_t_wet_bulb") => {
            ip32::t_dew_point_from_t_wet_bulb(a("t_dry_bulb"), a("t_wet_bulb"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "t_dew_point_from_vap_pres") => {
            ip32::t_dew_point_from_vap_pres(a("t_dry_bulb"), a("vap_pres")).map(|value| vec![value])
        }
        ("ip", "t_dry_bulb_from_enthalpy_and_hum_ratio") => {
            ip32::t_dry_bulb_from_enthalpy_and_hum_ratio(a("enthalpy"), a("hum_ratio"))
                .map(|value| vec![value])
        }
        ("ip", "t_dry_bulb_from_moist_air_volume_and_hum_ratio") => {
            ip32::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
                a("volume"),
                a("hum_ratio"),
                a("pressure"),
            )
            .map(|value| vec![value])
        }
        ("ip", "t_fahrenheit_from_t_rankine") => {
            ip32::t_fahrenheit_from_t_rankine(a("t_rankine")).map(|value| vec![value])
        }
        ("ip", "t_rankine_from_t_fahrenheit") => {
            ip32::t_rankine_from_t_fahrenheit(a("t_fahrenheit")).map(|value| vec![value])
        }
        ("ip", "t_wet_bulb_from_hum_ratio") => {
            ip32::t_wet_bulb_from_hum_ratio(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "t_wet_bulb_from_rel_hum") => {
            ip32::t_wet_bulb_from_rel_hum(a("t_dry_bulb"), a("rel_hum"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "t_wet_bulb_from_t_dew_point") => {
            ip32::t_wet_bulb_from_t_dew_point(a("t_dry_bulb"), a("t_dew_point"), a("pressure"))
                .map(|value| vec![value])
        }
        ("ip", "vap_pres_from_hum_ratio") => {
            ip32::vap_pres_from_hum_ratio(a("hum_ratio"), a("pressure")).map(|value| vec![value])
        }
        ("ip", "vap_pres_from_rel_hum") => {
            ip32::vap_pres_from_rel_hum(a("t_dry_bulb"), a("rel_hum")).map(|value| vec![value])
        }
        ("ip", "vap_pres_from_t_dew_point") => {
            ip32::vap_pres_from_t_dew_point(a("t_dew_point")).map(|value| vec![value])
        }
        ("ip", "vapor_pressure_deficit") => {
            ip32::vapor_pressure_deficit(a("t_dry_bulb"), a("hum_ratio"), a("pressure"))
                .map(|value| vec![value])
        }
        _ => panic!("missing f32 function {unit}::{name}"),
    }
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
