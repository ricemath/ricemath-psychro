//! Tests that kill the mutants that the first `cargo mutants` run left alive (row PSY-6; the table is
//! in `docs/psy-6-review.md`). Each test says which mutant it is for.

use ricemath_psychro::{ErrorKind, ip, si};

/// Mutants `> -> >=` at the end of the vapour-pressure range (`dew_point_from_pw)`: the saturation
/// pressure at the upper end of the temperature range is itself a valid vapour pressure.
/// (`dew_point_from_vap_pres_accepts_exactly_the_saturation_pressures_of_the_ends` in `hardening.rs`
/// is the same test for the dew point; this one goes through the composites that call it.)
#[test]
fn the_saturation_pressure_of_the_hottest_temperature_is_a_valid_vapour_pressure() {
    let high = si::sat_vap_pres(200.0).unwrap();
    let dew = si::t_dew_point_from_vap_pres(200.0, high).unwrap();
    assert!((dew - 200.0).abs() < 1e-9, "{dew}");
    let high = ip::sat_vap_pres(392.0).unwrap();
    let dew = ip::t_dew_point_from_vap_pres(392.0, high).unwrap();
    assert!((dew - 392.0).abs() < 1e-9, "{dew}");
}

/// Mutants `> -> >=` in `t_wet_bulb_from_t_dew_point` and `calc_from_t_dew_point`: a dew point
/// equal to the dry bulb is saturated air, not an inconsistent state. The wet bulb is then the
/// dry bulb.
#[test]
fn dew_point_equal_to_dry_bulb_is_saturated_air() {
    for (t, p) in [(20.0, 101_325.0), (-30.0, 80_000.0), (60.0, 120_000.0)] {
        let wet = si::t_wet_bulb_from_t_dew_point(t, t, p).unwrap();
        assert!((wet - t).abs() < 1e-6, "{t}: {wet}");
        let state = si::calc_from_t_dew_point(t, t, p).unwrap();
        assert!(
            (state.t_wet_bulb - t).abs() < 1e-6,
            "{t}: {}",
            state.t_wet_bulb
        );
        assert!(
            (state.rel_hum - 1.0).abs() < 1e-12,
            "{t}: {}",
            state.rel_hum
        );
        assert!((state.t_dew_point - t).abs() < 1e-12);
    }
    for (t, p) in [(68.0, 14.696), (-20.0, 11.6), (140.0, 17.4)] {
        let wet = ip::t_wet_bulb_from_t_dew_point(t, t, p).unwrap();
        assert!((wet - t).abs() < 1e-6, "{t}: {wet}");
        let state = ip::calc_from_t_dew_point(t, t, p).unwrap();
        assert!((state.rel_hum - 1.0).abs() < 1e-12);
    }
}

/// Mutants `> -> >=` and `> -> ==` in `t_dew_point_from_t_wet_bulb`: a wet bulb equal to the dry
/// bulb is valid (the dew point is then the dry bulb), and a wet bulb above the dry bulb is
/// reported before a bad pressure is, as `PsychroLib` checks the order of the temperatures first.
#[test]
fn wet_bulb_equal_to_dry_bulb_is_valid_and_wet_above_dry_is_reported_first() {
    let dew = si::t_dew_point_from_t_wet_bulb(20.0, 20.0, 101_325.0).unwrap();
    assert!((dew - 20.0).abs() < 1e-6, "{dew}");
    let dew = ip::t_dew_point_from_t_wet_bulb(68.0, 68.0, 14.696).unwrap();
    assert!((dew - 68.0).abs() < 1e-6, "{dew}");
    // Two faults: wet bulb above dry bulb, and a pressure of zero. The wet bulb is named.
    for (name, e) in [
        (
            "t_dew_point_from_t_wet_bulb",
            si::t_dew_point_from_t_wet_bulb(20.0, 21.0, 0.0).unwrap_err(),
        ),
        (
            "rel_hum_from_t_wet_bulb",
            si::rel_hum_from_t_wet_bulb(20.0, 21.0, 0.0).unwrap_err(),
        ),
        (
            "ip t_dew_point_from_t_wet_bulb",
            ip::t_dew_point_from_t_wet_bulb(68.0, 69.0, 0.0).unwrap_err(),
        ),
    ] {
        assert_eq!(e.kind(), ErrorKind::InconsistentInputs, "{name}");
        assert_eq!(e.input(), "t_wet_bulb", "{name}");
    }
    // The same for a dew point above the dry bulb.
    for (name, e) in [
        (
            "t_wet_bulb_from_t_dew_point",
            si::t_wet_bulb_from_t_dew_point(20.0, 21.0, 0.0).unwrap_err(),
        ),
        (
            "calc_from_t_dew_point",
            si::calc_from_t_dew_point(20.0, 21.0, 0.0).unwrap_err(),
        ),
        (
            "ip t_wet_bulb_from_t_dew_point",
            ip::t_wet_bulb_from_t_dew_point(68.0, 69.0, 0.0).unwrap_err(),
        ),
    ] {
        assert_eq!(e.kind(), ErrorKind::InconsistentInputs, "{name}");
        assert_eq!(e.input(), "t_dew_point", "{name}");
    }
}
