//! Tests of row PSY-7: the open findings of the hardening review (`docs/psy-6-review.md`).
//! The decisions are in `docs/psy-7-decisions.md`. Each test says which finding it is for.
//!
//! The reference values in the H9 test are the results of `PsychroLib` 2.5.0 (commit in
//! `PROVENANCE.md`) for the same inputs, from a run of its Python source without pytest. They are
//! only the check of a few states by hand; the fixture rows for the same region (made by the
//! generator in `tools/oracle`) are checked by `fixtures_replay.rs`.

#[path = "common/all_used.rs"]
mod all_used;
mod common;

use ricemath_psychro::{Error, ErrorKind, ip, si};

fn err<T: core::fmt::Debug>(r: Result<T, Error>) -> Error {
    r.expect_err("the call should fail")
}

// ---- H9: wet bulb for hot and humid states -----------------------------------------------------

/// The bisection probes wet bulbs whose saturation pressure is not below the total pressure. The
/// humidity ratio of saturated air there is not defined (`PsychroLib` divides by a negative number
/// and floors the result), and the old code stopped with `inconsistent_inputs` for `pressure`.
/// `PsychroLib` goes on, and the answer is the one it gives. (The tolerance is the route X
/// tolerance of the spec, 0.002 K, which allows for the 0.001 K stop of `PsychroLib`.)
#[test]
fn h9_wet_bulb_from_hum_ratio_works_for_hot_humid_states() {
    // (dry bulb, humidity ratio, pressure, PsychroLib result)
    let si_cases = [
        (200.0, 0.2, 101_325.0, 199.999_741_850_103_73),
        (85.0, 0.004, 1000.0, 84.999_500_229_812_47),
        (150.0, 0.2, 101_325.0, 149.999_674_435_070_74),
        (100.0, 0.05, 101_325.0, 47.326_124_881_720_11),
    ];
    for (t, w, p, want) in si_cases {
        let got =
            si::t_wet_bulb_from_hum_ratio(t, w, p).unwrap_or_else(|e| panic!("{t} {w} {p}: {e}"));
        assert!(
            (got - want).abs() < 0.002,
            "{t} {w} {p}: {got} against {want}"
        );
    }
    let ip_cases = [
        (392.0, 0.2, 14.696, 391.999_535_330_490_4),
        (185.0, 0.004, 0.145, 184.999_100_398_725_83),
    ];
    for (t, w, p, want) in ip_cases {
        let got =
            ip::t_wet_bulb_from_hum_ratio(t, w, p).unwrap_or_else(|e| panic!("{t} {w} {p}: {e}"));
        assert!(
            (got - want).abs() < 0.004,
            "{t} {w} {p}: {got} against {want}"
        );
    }
}

/// The functions that call the solver follow it.
#[test]
fn h9_the_functions_that_use_the_wet_bulb_solver_follow() {
    let by_rel_hum = si::t_wet_bulb_from_rel_hum(200.0, 0.01, 101_325.0).unwrap();
    assert!(
        (by_rel_hum - 199.999_722_903_587_27).abs() < 0.002,
        "{by_rel_hum}"
    );
    let by_dew = si::t_wet_bulb_from_t_dew_point(200.0, 60.0, 101_325.0).unwrap();
    assert!((by_dew - 199.999_732_971_191_4).abs() < 0.002, "{by_dew}");
    // The bundles also compute the saturated humidity ratio at the dry bulb, which is not defined
    // there (the pressure guard of the public functions), so they stay an error in this region.
    let e = err(si::calc_from_rel_hum(200.0, 0.01, 101_325.0));
    assert_eq!(
        (e.kind(), e.input()),
        (ErrorKind::InconsistentInputs, "pressure")
    );
}

/// The guard stays where a pressure is an input of the function itself: the humidity ratio of a
/// state whose vapour pressure is not below the total pressure is an error (an addition of
/// ricemath; `PsychroLib` returns the floor or divides by zero).
#[test]
fn h9_the_public_humidity_ratio_functions_keep_the_pressure_guard() {
    let e = err(si::hum_ratio_from_t_wet_bulb(150.0, 120.0, 101_325.0));
    assert_eq!(
        (e.kind(), e.input()),
        (ErrorKind::InconsistentInputs, "pressure")
    );
    let e = err(si::hum_ratio_from_vap_pres(120_000.0, 101_325.0));
    assert_eq!(
        (e.kind(), e.input()),
        (ErrorKind::InconsistentInputs, "pressure")
    );
}

// ---- H1: a composite names one of its own inputs -----------------------------------------------

/// The rule: an error that comes from the humidity ratio between two steps names the input that
/// carried the moisture (`rel_hum`, `t_dew_point` or `t_wet_bulb`); an error of the temperature
/// bracket of the wet-bulb solver names `t_dry_bulb`. One case for each public function that
/// composes others. (When the pressure is also extreme, the moisture input is still the one
/// named; `docs/psy-7-decisions.md`.)
#[test]
fn h1_each_composite_and_bundle_names_one_of_its_own_inputs() {
    h1_bundles();
    h1_temperature_from_temperature();
    h1_wet_bulb_from_moisture();
}

/// The kind and the named input of an error.
fn hr(e: Error) -> (ErrorKind, &'static str) {
    (e.kind(), e.input())
}

fn h1_bundles() {
    let oor = ErrorKind::OutOfRange;
    assert_eq!(
        hr(err(si::calc_from_rel_hum(-60.0, 5e-324, 1e300))),
        (oor, "rel_hum")
    );
    assert_eq!(
        hr(err(ip::calc_from_rel_hum(-76.0, 0.05, 1e15))),
        (oor, "rel_hum")
    );
    assert_eq!(
        hr(err(si::calc_from_t_dew_point(-60.0, -70.0, f64::MAX))),
        (oor, "t_dew_point")
    );
    assert_eq!(
        hr(err(ip::calc_from_t_dew_point(76.0, -94.0, 1e300))),
        (oor, "t_dew_point")
    );
    assert_eq!(
        hr(err(si::calc_from_t_dew_point(
            688_356.032_025_192_4,
            5e-324,
            6e10
        ))),
        (oor, "t_dry_bulb")
    );
    assert_eq!(
        hr(err(si::calc_from_t_wet_bulb(1e-300, -65.0, f64::MAX))),
        (oor, "t_wet_bulb")
    );
    assert_eq!(
        hr(err(ip::calc_from_t_wet_bulb(1e300, 5e-324, 1.0))),
        (oor, "t_wet_bulb")
    );
}

/// Dew point and wet bulb from the other temperature.
fn h1_temperature_from_temperature() {
    let oor = ErrorKind::OutOfRange;
    assert_eq!(
        hr(err(si::t_dew_point_from_t_wet_bulb(-60.0, -65.0, 1e300))),
        (oor, "t_wet_bulb")
    );
    assert_eq!(
        hr(err(ip::t_dew_point_from_t_wet_bulb(-0.0, -85.0, f64::MAX))),
        (oor, "t_wet_bulb")
    );
    assert_eq!(
        hr(err(si::t_wet_bulb_from_t_dew_point(-60.0, -70.0, f64::MAX))),
        (oor, "t_dew_point")
    );
    assert_eq!(
        hr(err(ip::t_wet_bulb_from_t_dew_point(-76.0, -94.0, f64::MAX))),
        (oor, "t_dew_point")
    );
    assert_eq!(
        hr(err(si::t_wet_bulb_from_t_dew_point(
            219_227.629_593_325_34,
            -0.0,
            600_000.0
        ))),
        (oor, "t_dry_bulb")
    );
    assert_eq!(
        hr(err(ip::t_wet_bulb_from_t_dew_point(
            565_761.801_827_460_1,
            2.225_073_858_507_201_4e-308,
            167_219.735_812_788_74
        ))),
        (oor, "t_dry_bulb")
    );
}

/// Wet bulb from relative humidity and from the humidity ratio.
fn h1_wet_bulb_from_moisture() {
    let oor = ErrorKind::OutOfRange;
    assert_eq!(
        hr(err(si::t_wet_bulb_from_rel_hum(-60.0, 0.05, 1e300))),
        (oor, "rel_hum")
    );
    assert_eq!(
        hr(err(ip::t_wet_bulb_from_rel_hum(-76.0, -0.0, 0.0087))),
        (oor, "rel_hum")
    );
    assert_eq!(
        hr(err(si::t_wet_bulb_from_hum_ratio(
            471_466.369_282_351_6,
            0.01,
            600_000.0
        ))),
        (oor, "t_dry_bulb")
    );
    assert_eq!(
        hr(err(ip::t_wet_bulb_from_hum_ratio(f64::MAX, 1.0, 8.7))),
        (oor, "t_dry_bulb")
    );
}

// ---- H7: standard pressure where the base is exactly zero --------------------------------------

/// `PsychroLib`: `101325 * (1 - 2.25577e-5 * altitude) ** 5.2559` is 0.0 where the base is 0.
/// The spec states no range for the altitude, so nothing excludes that altitude.
#[test]
fn h7_standard_atm_pressure_is_zero_where_the_base_is_zero() {
    // The altitude (in the unit of the variant) at which 1 - k * altitude is exactly 0.0 in
    // binary64, found by stepping from 1/k.
    let zero_altitude = |k: f64| {
        let mut a = 1.0 / k;
        for _ in 0..8 {
            if 1.0 - k * a == 0.0 {
                return a;
            }
            a = f64::from_bits(a.to_bits() + 1);
        }
        panic!("no float with a zero base near {}", 1.0 / k);
    };
    let a = zero_altitude(2.25577e-05);
    assert_eq!(si::standard_atm_pressure(a).unwrap(), 0.0);
    let e = err(si::standard_atm_pressure(a * 1.000_001));
    assert_eq!((e.kind(), e.input()), (ErrorKind::OutOfRange, "altitude"));
    let a = zero_altitude(6.8754e-06);
    assert_eq!(ip::standard_atm_pressure(a).unwrap(), 0.0);
    let e = err(ip::standard_atm_pressure(a * 1.000_001));
    assert_eq!((e.kind(), e.input()), (ErrorKind::OutOfRange, "altitude"));
}

// ---- H2 and H3: the wording of the spec --------------------------------------------------------

fn input_note(function: &str, variant: &str, input: &str) -> String {
    let spec = common::load_spec(function);
    let items = spec.raw["variants"][variant]["inputs"].as_array().unwrap();
    let item = items.iter().find(|i| i["name"] == input).unwrap();
    item["note"].as_str().unwrap_or("").to_string()
}

/// H2: relative humidity 0 is inside the stated range 0 to 1, but the dew point of a vapour
/// pressure below the saturation pressure at the lowest temperature is not defined. `PsychroLib`
/// raises its range error for the vapour pressure; ricemath gives `out_of_range` for the input
/// that the caller gave. The spec says so in the note of the input.
#[test]
fn h2_the_dew_point_limits_are_in_the_spec_and_the_code_agrees() {
    for variant in ["si", "ip"] {
        for (function, input) in [
            ("t_dew_point_from_rel_hum", "rel_hum"),
            ("t_dew_point_from_hum_ratio", "hum_ratio"),
        ] {
            let note = input_note(function, variant, input);
            assert!(
                note.contains("dew point is not defined"),
                "{function}/{variant}/{input}: `{note}`"
            );
        }
    }
    let e = err(si::t_dew_point_from_rel_hum(20.0, 0.0));
    assert_eq!((e.kind(), e.input()), (ErrorKind::OutOfRange, "rel_hum"));
    let e = err(ip::t_dew_point_from_rel_hum(68.0, 0.0));
    assert_eq!((e.kind(), e.input()), (ErrorKind::OutOfRange, "rel_hum"));
}

/// H3: the ends of the vapour-pressure range are the saturation pressures at the two ends of the
/// temperature range. The spec writes them rounded and says so in the note.
#[test]
fn h3_the_rounded_ends_of_the_vapour_pressure_range_are_explained() {
    for variant in ["si", "ip"] {
        let note = input_note("t_dew_point_from_vap_pres", variant, "vap_pres");
        assert!(note.contains("rounded"), "{variant}: `{note}`");
        assert!(note.contains("sat_vap_pres"), "{variant}: `{note}`");
    }
}
