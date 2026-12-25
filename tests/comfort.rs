//! Tests of src/comfort.rs against tests/fixtures/comfort/comfort.tsv (made by
//! `tools/oracle/gen_comfort.py`, which shares no code with the crate).
//! Given a fixture row, when the function runs, then it agrees to 1e-9 relative.

use ricemath_psychro::comfort::{self, HumidexBand, single};
use ricemath_psychro::{ErrorKind, Measured, si};

const FIXTURE: &str = include_str!("fixtures/comfort/comfort.tsv");

fn rows(name: &str) -> Vec<Vec<f64>> {
    FIXTURE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut it = l.split('\t');
            (it.next() == Some(name)).then(|| it.map(|x| x.parse::<f64>().unwrap()).collect())
        })
        .collect()
}

fn close(got: f64, want: f64, rel: f64) -> bool {
    (got - want).abs() <= rel * want.abs().max(1e-3)
}

#[test]
fn plain_functions_match_the_oracle() {
    type F2 = fn(f64, f64) -> Result<f64, ricemath_psychro::Error>;
    let table: [(&str, F2); 5] = [
        ("heat_index_f", comfort::heat_index_f),
        ("heat_index_c", comfort::heat_index_c),
        ("wind_chill_f", comfort::wind_chill_f),
        ("wind_chill_c", comfort::wind_chill_c),
        ("humidex", comfort::humidex),
    ];
    for (name, f) in table {
        let r = rows(name);
        assert!(r.len() >= 200, "{name}: {} rows", r.len());
        for row in r {
            let got = f(row[0], row[1]).unwrap();
            assert!(close(got, row[2], 1e-9), "{name}{row:?}: {got}");
        }
    }
}

#[test]
fn uncertainty_forms_match_the_oracle() {
    for row in rows("heat_index_f_u") {
        let r = comfort::heat_index_f_u(
            Measured::new(row[0], row[2]).unwrap(),
            Measured::new(row[1], row[3]).unwrap(),
            row[4],
        )
        .unwrap();
        assert!(close(r.std_dev, row[5], 1e-8), "{row:?}: {}", r.std_dev);
    }
    for row in rows("wind_chill_f_u") {
        let r = comfort::wind_chill_f_u(
            Measured::new(row[0], row[2]).unwrap(),
            Measured::new(row[1], row[3]).unwrap(),
            row[4],
        )
        .unwrap();
        assert!(close(r.std_dev, row[5], 1e-8), "{row:?}");
    }
    for row in rows("wind_chill_c_u") {
        let r = comfort::wind_chill_c_u(
            Measured::new(row[0], row[2]).unwrap(),
            Measured::new(row[1], row[3]).unwrap(),
            row[4],
        )
        .unwrap();
        assert!(close(r.std_dev, row[5], 1e-8), "{row:?}");
    }
    for row in rows("humidex_u") {
        let r = comfort::humidex_u(
            Measured::new(row[0], row[2]).unwrap(),
            Measured::new(row[1], row[3]).unwrap(),
            row[4],
        )
        .unwrap();
        assert!(close(r.std_dev, row[5], 1e-8), "{row:?}");
    }
}

#[test]
fn celsius_and_fahrenheit_heat_index_agree() {
    for i in 0..40 {
        for j in 0..20 {
            let t_c = 26.7 + f64::from(i) * 0.6;
            let rh = 0.4 + f64::from(j) * 0.03;
            let c = comfort::heat_index_c(t_c, rh).unwrap();
            let f = comfort::heat_index_f(t_c * 1.8 + 32.0, rh).unwrap();
            assert!(
                (f - 32.0) / 1.8 - c < 1e-6 && c - (f - 32.0) / 1.8 < 1e-6,
                "{t_c} {rh}"
            );
        }
    }
}

#[test]
fn invalid_inputs_give_errors() {
    use ErrorKind::{InconsistentInputs, NonFinite, OutOfRange};
    let kind = |r: Result<f64, ricemath_psychro::Error>| r.unwrap_err().kind();
    assert_eq!(kind(comfort::heat_index_f(79.0, 0.5)), OutOfRange);
    assert_eq!(comfort::heat_index_f(79.0, 0.5).unwrap_err().input(), "t_f");
    assert_eq!(
        comfort::heat_index_f(90.0, 0.39).unwrap_err().input(),
        "rel_hum"
    );
    assert_eq!(kind(comfort::heat_index_f(90.0, 1.5)), OutOfRange);
    assert_eq!(kind(comfort::heat_index_f(f64::NAN, 0.5)), NonFinite);
    assert_eq!(kind(comfort::heat_index_c(26.0, 0.5)), OutOfRange);
    assert_eq!(kind(comfort::heat_index_c(30.0, 0.3)), OutOfRange);
    assert_eq!(kind(comfort::heat_index_c(30.0, f64::INFINITY)), NonFinite);
    assert_eq!(
        comfort::wind_chill_f(50.1, 10.0).unwrap_err().input(),
        "t_f"
    );
    assert_eq!(
        comfort::wind_chill_f(40.0, 3.0).unwrap_err().input(),
        "v_mph"
    );
    assert_eq!(kind(comfort::wind_chill_f(40.0, f64::NAN)), NonFinite);
    assert_eq!(
        comfort::wind_chill_c(10.1, 30.0).unwrap_err().input(),
        "t_c"
    );
    assert_eq!(
        comfort::wind_chill_c(0.0, 4.8).unwrap_err().input(),
        "v_kmh"
    );
    assert_eq!(kind(comfort::humidex(10.0, 15.0)), InconsistentInputs);
    assert_eq!(kind(comfort::humidex(10.0, -280.0)), OutOfRange);
    assert_eq!(kind(comfort::humidex(f64::NAN, 5.0)), NonFinite);
    assert!(comfort::humidex_from_rh(30.0, 1.5).is_err());
    assert!(
        comfort::heat_index_f_u(
            Measured::new(90.0, 1.0).unwrap(),
            Measured::new(0.5, 0.01).unwrap(),
            -1.0
        )
        .is_err()
    );
}

#[test]
fn or_air_forms_return_the_air_temperature_outside_the_range() {
    assert_eq!(comfort::heat_index_f_or_air(70.0, 0.9).unwrap(), 70.0);
    assert_eq!(comfort::heat_index_c_or_air(20.0, 0.9).unwrap(), 20.0);
    assert_eq!(comfort::wind_chill_f_or_air(60.0, 10.0).unwrap(), 60.0);
    assert_eq!(comfort::wind_chill_c_or_air(20.0, 10.0).unwrap(), 20.0);
    assert_eq!(comfort::wind_chill_c_or_air(0.0, 1.0).unwrap(), 0.0);
    assert_eq!(
        comfort::heat_index_f_or_air(90.0, 0.85).unwrap(),
        comfort::heat_index_f(90.0, 0.85).unwrap()
    );
    assert!(comfort::heat_index_f_or_air(f64::NAN, 0.5).is_err());
    assert!(comfort::heat_index_in_fitted_range(80.0, 0.4));
    assert!(!comfort::heat_index_in_fitted_range(80.0, 0.39));
    assert!(!comfort::heat_index_in_fitted_range(f64::NAN, 0.5));
}

#[test]
fn humidex_bands_and_rh_form() {
    assert_eq!(comfort::humidex_band(19.9), HumidexBand::Under20);
    assert_eq!(comfort::humidex_band(20.0), HumidexBand::From20To29);
    assert_eq!(comfort::humidex_band(29.5), HumidexBand::From20To29);
    assert_eq!(comfort::humidex_band(30.0), HumidexBand::From30To39);
    assert_eq!(comfort::humidex_band(40.0), HumidexBand::From40To45);
    assert_eq!(comfort::humidex_band(45.0), HumidexBand::From40To45);
    assert_eq!(comfort::humidex_band(45.1), HumidexBand::Over45);
    assert_eq!(comfort::humidex_band(f64::NAN), HumidexBand::Under20);
    let dew = si::t_dew_point_from_rel_hum(30.0, 0.6).unwrap();
    assert_eq!(
        comfort::humidex_from_rh(30.0, 0.6).unwrap(),
        comfort::humidex(30.0, dew).unwrap()
    );
    // rh = 1: the dew point may round above the air temperature; no error
    assert!(comfort::humidex_from_rh(30.0, 1.0).is_ok());
}

#[test]
fn humidex_from_rh_u_matches_finite_differences() {
    let (t, h) = (28.0, 0.55);
    let r = comfort::humidex_from_rh_u(
        Measured::new(t, 0.7).unwrap(),
        Measured::new(h, 0.04).unwrap(),
        0.0,
    )
    .unwrap();
    let f = |t: f64, h: f64| comfort::humidex_from_rh(t, h).unwrap();
    let (dt, dh) = (1e-4, 1e-6);
    let gt = (f(t + dt, h) - f(t - dt, h)) / (2.0 * dt);
    let gh = (f(t, h + dh) - f(t, h - dh)) / (2.0 * dh);
    let want = ((gt * 0.7).powi(2) + (gh * 0.04).powi(2)).sqrt();
    assert!(close(r.std_dev, want, 1e-5), "{} {want}", r.std_dev);
    assert_eq!(r.value, f(t, h));
}

#[test]
fn fit_uncertainty_adds_in_quadrature() {
    let m = |v, u| Measured::new(v, u).unwrap();
    let a = comfort::heat_index_c_u(m(35.0, 0.5), m(0.6, 0.02), 0.0).unwrap();
    let b = comfort::heat_index_c_u(m(35.0, 0.5), m(0.6, 0.02), 1.3).unwrap();
    assert!(close(b.std_dev, (a.std_dev.powi(2) + 1.69).sqrt(), 1e-12));
    let z = comfort::heat_index_c_u(m(35.0, 0.0), m(0.6, 0.0), 0.0).unwrap();
    assert_eq!(z.std_dev, 0.0);
    // f32 inputs are accepted by the generic form
    let s = comfort::wind_chill_f_u(
        Measured::new(0.0_f32, 1.0).unwrap(),
        Measured::new(15.0_f32, 2.0).unwrap(),
        0.0,
    )
    .unwrap();
    assert!(s.std_dev > 0.0);
}

#[test]
fn single_precision_forms_round_the_f64_result_once() {
    let hi = f64::from(single::heat_index_f(90.0, 0.85).unwrap());
    let want = comfort::heat_index_f(90.0, f64::from(0.85_f32)).unwrap();
    assert!((hi - want).abs() <= want.abs() * f64::from(f32::EPSILON));
    let hx = f64::from(single::humidex(30.0, 15.0).unwrap());
    let want = comfort::humidex(30.0, 15.0).unwrap();
    assert!((hx - want).abs() <= want.abs() * f64::from(f32::EPSILON));
    assert!(single::heat_index_f(70.0, 0.85).is_err());
    assert!(single::wind_chill_c(-10.0, 30.0).is_ok());
    assert_eq!(single::humidex_band(33.0), HumidexBand::From30To39);
    assert!(single::heat_index_in_fitted_range(90.0, 0.5));
}
