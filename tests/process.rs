//! Tests of `ricemath_psychro::process`: reference values from `tools/oracle/gen_process.py`
//! (fixture `tests/fixtures/process/si_process.jsonl`), property checks and invalid inputs.

use ricemath_psychro::{ErrorKind, Measured, process, si};
use serde_json::Value;

const P: f64 = 101_325.0;
/// Tolerance stated in the documentation of the functions: 1e-9 relative (1e-9 absolute near 0).
const TOL: f64 = 1.0e-9;

fn close(a: f64, b: f64, what: &str) {
    let scale = a.abs().max(b.abs()).max(1.0);
    assert!((a - b).abs() <= TOL * scale, "{what}: {a} vs {b}");
}

fn num(v: &Value, k: &str) -> f64 {
    v[k].as_f64()
        .unwrap_or_else(|| panic!("missing number {k}"))
}

/// The fixture rows of the named functions (the header line is checked and left out).
fn fixture_rows(names: &[&str]) -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/process/si_process.jsonl"
    );
    let text = std::fs::read_to_string(path).expect("fixture");
    let mut lines = text.lines();
    assert!(lines.next().expect("header").contains("\"header\""));
    lines
        .map(|l| serde_json::from_str::<Value>(l).expect("row"))
        .filter(|r| names.contains(&r["function"].as_str().expect("function")))
        .collect()
}

#[test]
fn reference_values_mixing_fractions_heat_and_coil() {
    let rows = fixture_rows(&[
        "mix_streams",
        "mix_fraction_for_humidity",
        "mix_fraction_for_temperature",
        "sensible_heat",
        "coil_loads",
    ]);
    let mut fog_seen = false;
    for r in &rows {
        let (i, e) = (&r["inputs"], &r["expected"]);
        let id = r["id"].as_str().expect("id");
        match r["function"].as_str().expect("function") {
            "mix_streams" => {
                let g = process::mix_streams(
                    num(i, "m1"),
                    num(i, "t1"),
                    num(i, "w1"),
                    num(i, "m2"),
                    num(i, "t2"),
                    num(i, "w2"),
                    num(i, "pressure"),
                )
                .expect(id);
                close(g.dry_air_flow, num(e, "dry_air_flow"), id);
                close(g.t_dry_bulb, num(e, "t_dry_bulb"), id);
                close(g.hum_ratio, num(e, "hum_ratio"), id);
                close(g.enthalpy, num(e, "enthalpy"), id);
                close(g.rel_hum, num(e, "rel_hum"), id);
                assert_eq!(g.fog, e["fog"].as_bool().expect("fog"), "{id}");
                fog_seen |= g.fog;
            }
            "mix_fraction_for_humidity" => close(
                process::mix_fraction_for_humidity(num(i, "w1"), num(i, "w2"), num(i, "w_target"))
                    .expect(id),
                num(e, "fraction"),
                id,
            ),
            "mix_fraction_for_temperature" => close(
                process::mix_fraction_for_temperature(
                    num(i, "t1"),
                    num(i, "w1"),
                    num(i, "t2"),
                    num(i, "w2"),
                    num(i, "t_target"),
                    num(i, "pressure"),
                )
                .expect(id),
                num(e, "fraction"),
                id,
            ),
            "sensible_heat" => close(
                process::sensible_heat(
                    num(i, "m"),
                    num(i, "t_in"),
                    num(i, "t_out"),
                    num(i, "w"),
                    num(i, "pressure"),
                )
                .expect(id),
                num(e, "q"),
                id,
            ),
            "coil_loads" => {
                let c = process::coil_loads(
                    num(i, "m"),
                    num(i, "t_in"),
                    num(i, "w_in"),
                    num(i, "t_out"),
                    num(i, "w_out"),
                    num(i, "t_condensate"),
                )
                .expect(id);
                close(c.condensate_flow, num(e, "condensate_flow"), id);
                close(c.total, num(e, "total"), id);
                close(c.sensible, num(e, "sensible"), id);
                close(c.latent, num(e, "latent"), id);
                close(c.sensible_heat_ratio, num(e, "sensible_heat_ratio"), id);
            }
            other => panic!("unknown function {other}"),
        }
    }
    assert!(rows.len() >= 35, "only {} cases", rows.len());
    assert!(fog_seen, "no fog case in the fixture");
}

#[test]
fn reference_values_humidifiers_bypass_and_flow() {
    let rows = fixture_rows(&[
        "humidify_steam",
        "humidify_adiabatic",
        "coil_bypass",
        "bypass_factor_of",
        "dry_air_mass_flow",
    ]);
    for r in &rows {
        let (i, e) = (&r["inputs"], &r["expected"]);
        let id = r["id"].as_str().expect("id");
        match r["function"].as_str().expect("function") {
            f @ ("humidify_steam" | "humidify_adiabatic" | "coil_bypass") => {
                let s = match f {
                    "humidify_steam" => process::humidify_steam(
                        num(i, "m"),
                        num(i, "t_in"),
                        num(i, "w_in"),
                        num(i, "steam_flow"),
                        num(i, "steam_enthalpy"),
                        num(i, "pressure"),
                    ),
                    "humidify_adiabatic" => process::humidify_adiabatic(
                        num(i, "t_in"),
                        num(i, "w_in"),
                        num(i, "effectiveness"),
                        num(i, "pressure"),
                    ),
                    _ => process::coil_bypass(
                        num(i, "t_in"),
                        num(i, "w_in"),
                        num(i, "t_apparatus_dew_point"),
                        num(i, "bypass_factor"),
                        num(i, "pressure"),
                    ),
                }
                .expect(id);
                close(s.t_dry_bulb, num(e, "t_dry_bulb"), id);
                close(s.hum_ratio, num(e, "hum_ratio"), id);
                close(s.enthalpy, num(e, "enthalpy"), id);
                close(s.rel_hum, num(e, "rel_hum"), id);
            }
            "bypass_factor_of" => close(
                process::bypass_factor_of(num(i, "h_in"), num(i, "h_out"), num(i, "h_adp"))
                    .expect(id),
                num(e, "factor"),
                id,
            ),
            "dry_air_mass_flow" => close(
                process::dry_air_mass_flow(
                    num(i, "volume_flow"),
                    num(i, "t"),
                    num(i, "w"),
                    num(i, "pressure"),
                )
                .expect(id),
                num(e, "mass_flow"),
                id,
            ),
            other => panic!("unknown function {other}"),
        }
    }
    assert!(rows.len() >= 25, "only {} cases", rows.len());
}

#[test]
fn mixing_conserves_dry_air_water_and_energy() {
    for (m1, t1, w1, m2, t2, w2) in [
        (1.0, -5.0, 0.002, 3.0, 24.0, 0.009),
        (0.2, 35.0, 0.020, 5.0, 12.0, 0.004),
        (2.0, 0.0, 0.0015, 1.0, 40.0, 0.0480),
    ] {
        let r = process::mix_streams(m1, t1, w1, m2, t2, w2, P).expect("mix");
        let before_w = m1 * w1 + m2 * w2;
        let before_h = m1 * si::moist_air_enthalpy(t1, w1).expect("h1")
            + m2 * si::moist_air_enthalpy(t2, w2).expect("h2");
        assert_eq!(r.dry_air_flow, m1 + m2);
        assert!((r.dry_air_flow * r.hum_ratio - before_w).abs() <= 1e-12 * before_w);
        assert!((r.dry_air_flow * r.enthalpy - before_h).abs() <= 1e-12 * before_h.abs());
    }
}

#[test]
fn mixing_is_symmetric_and_a_vanishing_stream_changes_nothing() {
    let a = process::mix_streams(1.5, 3.0, 0.003, 0.5, 27.0, 0.012, P).expect("a");
    let b = process::mix_streams(0.5, 27.0, 0.012, 1.5, 3.0, 0.003, P).expect("b");
    assert_eq!(a, b);
    let tiny = process::mix_streams(1.0, 10.0, 0.005, 1e-14, 30.0, 0.02, P).expect("tiny");
    close(tiny.t_dry_bulb, 10.0, "t");
    close(tiny.hum_ratio, 0.005, "w");
}

#[test]
fn fog_is_flagged_for_cold_dry_air_and_warm_saturated_air() {
    let w_hot = si::sat_hum_ratio(35.0, P).expect("ws");
    let r = process::mix_streams(1.0, -5.0, 0.001, 1.0, 35.0, w_hot, P).expect("fog");
    assert!(r.fog && r.rel_hum > 1.0);
    assert!(
        !process::mix_streams(1.0, 20.0, 0.006, 1.0, 22.0, 0.008, P)
            .expect("dry")
            .fog
    );
}

#[test]
fn bypass_factor_one_returns_inlet_and_zero_the_saturated_state() {
    let one = process::coil_bypass(28.0, 0.012, 8.0, 1.0, P).expect("one");
    close(one.t_dry_bulb, 28.0, "t");
    close(one.hum_ratio, 0.012, "w");
    let zero = process::coil_bypass(28.0, 0.012, 8.0, 0.0, P).expect("zero");
    close(zero.t_dry_bulb, 8.0, "t");
    close(zero.hum_ratio, si::sat_hum_ratio(8.0, P).expect("ws"), "w");
    close(zero.rel_hum, 1.0, "rh");
}

#[test]
fn hand_case_fraction_for_humidity_is_two_thirds() {
    let f = process::mix_fraction_for_humidity(0.010, 0.004, 0.008).expect("f");
    assert!((f - 2.0 / 3.0).abs() < 1e-15, "{f}");
}

#[test]
fn fraction_for_temperature_round_trips_through_mixing() {
    let f = process::mix_fraction_for_temperature(30.0, 0.012, 10.0, 0.004, 22.0, P).expect("f");
    let r = process::mix_streams(f, 30.0, 0.012, 1.0 - f, 10.0, 0.004, P).expect("mix");
    close(r.t_dry_bulb, 22.0, "t");
    assert_eq!(
        process::mix_fraction_for_temperature(30.0, 0.012, 10.0, 0.004, 30.0, P).expect("end"),
        1.0
    );
}

fn kind<T: core::fmt::Debug>(r: Result<T, ricemath_psychro::Error>, k: ErrorKind, input: &str) {
    let e = r.expect_err("must fail");
    assert_eq!((e.kind(), e.input()), (k, input));
}

#[test]
fn invalid_mixing_arguments_give_errors() {
    use ErrorKind::{NonFinite, OutOfRange as Oor};
    kind(
        process::mix_streams(0.0, 5.0, 0.004, 1.0, 25.0, 0.01, P),
        Oor,
        "m1",
    );
    kind(
        process::mix_streams(1.0, 5.0, 0.004, -1.0, 25.0, 0.01, P),
        Oor,
        "m2",
    );
    kind(
        process::mix_streams(1.0, 5.0, -0.1, 1.0, 25.0, 0.01, P),
        Oor,
        "w1",
    );
    kind(
        process::mix_streams(1.0, 5.0, 0.004, 1.0, 25.0, -0.01, P),
        Oor,
        "w2",
    );
    kind(
        process::mix_streams(1.0, 5.0, 0.004, 1.0, 25.0, 0.01, 0.0),
        Oor,
        "pressure",
    );
    kind(
        process::mix_streams(1.0, f64::NAN, 0.004, 1.0, 25.0, 0.01, P),
        NonFinite,
        "t1",
    );
}

#[test]
fn invalid_fraction_arguments_give_errors() {
    use ErrorKind::{InconsistentInputs as Inc, OutOfRange as Oor};
    kind(
        process::mix_fraction_for_humidity(0.010, 0.004, 0.02),
        Oor,
        "w_target",
    );
    kind(
        process::mix_fraction_for_humidity(0.010, 0.010, 0.010),
        Inc,
        "w2",
    );
    kind(
        process::mix_fraction_for_humidity(0.010, 0.004, -0.001),
        Oor,
        "w_target",
    );
    kind(
        process::mix_fraction_for_temperature(30.0, 0.012, 10.0, 0.004, 35.0, P),
        Oor,
        "t_target",
    );
    kind(
        process::mix_fraction_for_temperature(30.0, 0.012, 10.0, 0.004, 5.0, P),
        Oor,
        "t_target",
    );
    kind(
        process::mix_fraction_for_temperature(30.0, 0.012, 30.0, 0.004, 30.0, P),
        Inc,
        "t2",
    );
}

#[test]
fn invalid_heat_and_coil_arguments_give_errors() {
    use ErrorKind::{InconsistentInputs as Inc, OutOfRange as Oor};
    kind(process::sensible_heat(1.0, 10.0, 20.0, -0.1, P), Oor, "w");
    kind(
        process::sensible_heat(1.0, 10.0, 20.0, 0.005, -1.0),
        Oor,
        "pressure",
    );
    kind(
        process::coil_loads(0.0, 30.0, 0.014, 12.0, 0.0085, 12.0),
        Oor,
        "m",
    );
    kind(
        process::coil_loads(1.0, 30.0, 0.008, 12.0, 0.014, 12.0),
        Inc,
        "w_out",
    );
    kind(
        process::coil_loads(1.0, 30.0, -0.008, 12.0, 0.004, 12.0),
        Oor,
        "w_in",
    );
}

#[test]
fn invalid_humidifier_bypass_and_flow_arguments_give_errors() {
    use ErrorKind::{InconsistentInputs as Inc, NonFinite, OutOfRange as Oor};
    kind(
        process::humidify_steam(-1.0, 20.0, 0.005, 0.001, 2.6e6, P),
        Oor,
        "m",
    );
    kind(
        process::humidify_steam(1.0, 20.0, 0.005, -0.001, 2.6e6, P),
        Oor,
        "steam_flow",
    );
    kind(
        process::humidify_steam(1.0, 20.0, 0.005, 0.001, f64::INFINITY, P),
        NonFinite,
        "steam_enthalpy",
    );
    kind(
        process::humidify_adiabatic(30.0, 0.01, 1.1, P),
        Oor,
        "effectiveness",
    );
    kind(
        process::humidify_adiabatic(30.0, 0.01, -0.1, P),
        Oor,
        "effectiveness",
    );
    kind(
        process::humidify_adiabatic(30.0, -0.01, 0.5, P),
        Oor,
        "w_in",
    );
    kind(
        process::coil_bypass(28.0, 0.012, 8.0, 1.5, P),
        Oor,
        "bypass_factor",
    );
    kind(
        process::coil_bypass(28.0, 0.012, 8.0, -0.5, P),
        Oor,
        "bypass_factor",
    );
    kind(
        process::bypass_factor_of(30_000.0, 40_000.0, 30_000.0),
        Inc,
        "h_adp",
    );
    kind(
        process::dry_air_mass_flow(0.0, 20.0, 0.005, P),
        Oor,
        "volume_flow",
    );
    kind(
        process::dry_air_mass_flow(1.0, 20.0, 0.005, 0.0),
        Oor,
        "pressure",
    );
}

#[test]
fn coil_split_adds_up_and_cooling_without_condensate_is_sensible() {
    let c = process::coil_loads(1.0, 30.0, 0.0140, 12.0, 0.0085, 12.0).expect("coil");
    close(c.sensible + c.latent, c.total, "sum");
    close(c.sensible_heat_ratio, c.sensible / c.total, "shr");
    let dry = process::coil_loads(1.0, 24.0, 0.009, 14.0, 0.009, 14.0).expect("dry");
    assert_eq!(dry.condensate_flow, 0.0);
    close(dry.sensible_heat_ratio, 1.0, "shr");
}

#[test]
fn adiabatic_humidifier_keeps_the_wet_bulb_and_effectiveness_zero_changes_nothing() {
    let none = process::humidify_adiabatic(35.0, 0.010, 0.0, P).expect("0");
    close(none.t_dry_bulb, 35.0, "t");
    close(none.hum_ratio, 0.010, "w");
    let full = process::humidify_adiabatic(35.0, 0.010, 1.0, P).expect("1");
    close(full.rel_hum, 1.0, "rh");
    let wb_in = si::t_wet_bulb_from_hum_ratio(35.0, 0.010, P).expect("wb");
    close(full.t_dry_bulb, wb_in, "t_wb");
}

#[test]
fn ip_forms_agree_with_si_after_unit_conversion() {
    let si_r = process::mix_streams(1.0, 5.0, 0.004, 1.0, 25.0, 0.010, P).expect("si");
    let ip_r = process::ip::mix_streams(1.0, 41.0, 0.004, 1.0, 77.0, 0.010, 14.696_0).expect("ip");
    close(ip_r.hum_ratio, si_r.hum_ratio, "w");
    assert!((((ip_r.t_dry_bulb - 32.0) / 1.8) - si_r.t_dry_bulb).abs() < 0.1);
}

#[test]
fn uncertain_forms_have_plain_values_and_positive_deviations() {
    let m = |v: f64, s: f64| Measured::new(v, s).expect("measured");
    let plain = process::mix_streams(1.0, 5.0, 0.004, 2.0, 25.0, 0.010, P).expect("plain");
    let u = process::mix_streams_u(
        m(1.0, 0.01),
        m(5.0, 0.2),
        m(0.004, 0.0002),
        m(2.0, 0.01),
        m(25.0, 0.2),
        m(0.010, 0.0002),
        P,
    )
    .expect("u");
    assert_eq!(u.t_dry_bulb.value, plain.t_dry_bulb);
    assert!(u.t_dry_bulb.std_dev > 0.0 && u.hum_ratio.std_dev > 0.0 && u.enthalpy.std_dev > 0.0);
    // dry-air flow: sqrt(0.01^2 + 0.01^2)
    close(u.dry_air_flow.std_dev, 0.01_f64.hypot(0.01), "flow sd");
    let exact = process::mix_streams_u(
        Measured::exact(1.0),
        Measured::exact(5.0),
        Measured::exact(0.004),
        Measured::exact(2.0),
        Measured::exact(25.0),
        Measured::exact(0.010),
        P,
    )
    .expect("exact");
    assert_eq!(exact.t_dry_bulb.std_dev, 0.0);
    let c = process::coil_loads_u(
        m(1.0, 0.01),
        m(30.0, 0.2),
        m(0.014, 0.0002),
        m(12.0, 0.2),
        m(0.0085, 0.0002),
        m(12.0, 0.5),
    )
    .expect("coil");
    assert!(c.total.std_dev > 0.0 && c.condensate_flow.std_dev > 0.0);
    assert!(
        process::coil_loads_u(
            m(0.0, 0.0),
            m(30.0, 0.2),
            m(0.014, 0.0002),
            m(12.0, 0.2),
            m(0.0085, 0.0002),
            m(12.0, 0.5),
        )
        .is_err()
    );
}
