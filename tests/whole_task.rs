//! Tests of `whole_task::air_state` and `air_state_u`.
//!
//! The reference numbers of the two worked examples come from the task text (calculated apart
//! from this crate); no number here is made by the code under test.

use ricemath_psychro::whole_task::{AirInput, AirInputU, air_state, air_state_u};
use ricemath_psychro::{Measured, si};

fn near(got: f64, want: f64, rel: f64, what: &str) {
    assert!(
        (got - want).abs() <= rel * want.abs(),
        "{what}: got {got}, want {want}"
    );
}

#[test]
fn example_rel_hum() {
    let s = air_state(25.0, AirInput::RelativeHumidity(0.5), 101_325.0).unwrap();
    near(s.hum_ratio, 0.00988104369, 1e-9, "hum_ratio");
    near(s.t_wet_bulb, 17.88934225, 1e-9, "t_wet_bulb");
    near(s.t_dew_point, 13.86397327, 1e-9, "t_dew_point");
    near(s.vap_pres, 1584.608235, 1e-9, "vap_pres");
    near(s.enthalpy, 50321.9588, 1e-9, "enthalpy");
    near(s.volume, 0.858043264, 1e-9, "volume");
    near(s.degree_of_saturation, 0.492056336, 1e-9, "degree_of_saturation");
    near(s.density, 1.176958186, 1e-9, "density");
    near(s.specific_hum, 0.009784363963, 1e-8, "specific_hum");
    near(s.vapor_pressure_deficit, 1584.608235, 1e-8, "vpd");
    assert_eq!(s.rel_hum.to_bits(), 0.5_f64.to_bits());
}

#[test]
fn example_wet_bulb() {
    let s = air_state(30.0, AirInput::WetBulb(20.0), 95_000.0).unwrap();
    near(s.rel_hum, 0.4066153704, 1e-9, "rel_hum");
    near(s.hum_ratio, 0.01151225994, 1e-9, "hum_ratio");
    near(s.t_dew_point, 15.19064996, 1e-9, "t_dew_point");
    near(s.enthalpy, 59614.54621, 1e-9, "enthalpy");
    near(s.volume, 0.932920735, 1e-9, "volume");
    near(s.density, 1.084242446, 1e-9, "density");
    near(s.vapor_pressure_deficit, 2519.529083, 1e-9, "vpd");
}

#[test]
fn fields_equal_direct_calls() {
    let inputs = [
        AirInput::RelativeHumidity(0.5),
        AirInput::DewPoint(10.0),
        AirInput::WetBulb(18.0),
    ];
    for second in inputs {
        let (t, p) = (25.0, 101_325.0);
        let s = air_state(t, second, p).unwrap();
        let m = match second {
            AirInput::RelativeHumidity(x) => si::calc_from_rel_hum(t, x, p),
            AirInput::DewPoint(x) => si::calc_from_t_dew_point(t, x, p),
            AirInput::WetBulb(x) => si::calc_from_t_wet_bulb(t, x, p),
        }
        .unwrap();
        let same = |a: f64, b: f64| assert_eq!(a.to_bits(), b.to_bits());
        same(s.hum_ratio, m.hum_ratio);
        same(s.rel_hum, m.rel_hum);
        same(s.t_wet_bulb, m.t_wet_bulb);
        same(s.t_dew_point, m.t_dew_point);
        same(s.vap_pres, m.vap_pres);
        same(s.enthalpy, m.moist_air_enthalpy);
        same(s.volume, m.moist_air_volume);
        same(s.degree_of_saturation, m.degree_of_saturation);
        same(s.specific_hum, si::specific_hum_from_hum_ratio(m.hum_ratio).unwrap());
        same(
            s.vapor_pressure_deficit,
            si::vapor_pressure_deficit(t, m.hum_ratio, p).unwrap(),
        );
        same(s.density, si::moist_air_density(t, m.hum_ratio, p).unwrap());
        same(s.t_dry_bulb, t);
        same(s.pressure, p);
    }
}

#[test]
fn bad_inputs_error_and_name_the_argument() {
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let ok = AirInput::RelativeHumidity(0.5);
    for x in bad {
        assert!(air_state(x, ok, 101_325.0).is_err());
        assert!(air_state(25.0, ok, x).is_err());
        for second in [
            AirInput::RelativeHumidity(x),
            AirInput::DewPoint(x),
            AirInput::WetBulb(x),
        ] {
            assert!(air_state(25.0, second, 101_325.0).is_err());
        }
    }
    // The two common mistakes.
    let e = air_state(25.0, AirInput::RelativeHumidity(50.0), 101_325.0).unwrap_err();
    assert_eq!(e.input(), "rel_hum");
    let e = air_state(25.0, ok, 101.325).map(|_| ());
    // kPa in place of Pa: the pressure is below the vapour pressure; it must error, not panic.
    assert!(e.is_err());
    let e = air_state(25.0, ok, 0.0).unwrap_err();
    assert_eq!(e.input(), "pressure");
    let e = air_state(1000.0, ok, 101_325.0).unwrap_err();
    assert_eq!(e.input(), "t_dry_bulb");
    let e = air_state(25.0, AirInput::DewPoint(30.0), 101_325.0).unwrap_err();
    assert_eq!(e.input(), "t_dew_point");
    let e = air_state(25.0, AirInput::WetBulb(1000.0), 101_325.0).unwrap_err();
    assert_eq!(e.input(), "t_wet_bulb");
}

#[test]
fn uncertain_values_match_plain_and_std_dev_matches_finite_difference() {
    let (t, rh, p) = (25.0, 0.5, 101_325.0);
    let (ut, urh, up) = (0.2, 0.02, 100.0);
    let m = |v, s| Measured::new(v, s).unwrap();
    let u = air_state_u(m(t, ut), AirInputU::RelativeHumidity(m(rh, urh)), m(p, up)).unwrap();
    let plain = air_state(t, AirInput::RelativeHumidity(rh), p).unwrap();
    let got = |f: &Result<ricemath_psychro::Uncertain<f64>, _>| f.as_ref().ok().copied().unwrap();
    assert_eq!(got(&u.density).value.to_bits(), plain.density.to_bits());
    assert_eq!(got(&u.specific_hum).value.to_bits(), plain.specific_hum.to_bits());
    assert_eq!(
        got(&u.vapor_pressure_deficit).value.to_bits(),
        plain.vapor_pressure_deficit.to_bits()
    );
    assert_eq!(got(&u.hum_ratio).value.to_bits(), plain.hum_ratio.to_bits());
    // Central differences (a check of the derivative engine, not a fixture).
    let h = [1e-4, 1e-6, 1e-2];
    let sd = [ut, urh, up];
    let x = [t, rh, p];
    let f = |x: [f64; 3]| air_state(x[0], AirInput::RelativeHumidity(x[1]), x[2]).unwrap();
    let mut var = [0.0_f64; 3];
    for i in 0..3 {
        let (mut a, mut b) = (x, x);
        a[i] += h[i];
        b[i] -= h[i];
        let (fa, fb) = (f(a), f(b));
        let d = [
            (fa.specific_hum - fb.specific_hum) / (2.0 * h[i]),
            (fa.vapor_pressure_deficit - fb.vapor_pressure_deficit) / (2.0 * h[i]),
            (fa.density - fb.density) / (2.0 * h[i]),
        ];
        for k in 0..3 {
            if i == 0 {
                var[k] = 0.0;
            }
            let _ = d[k];
        }
        let _ = sd[i];
        let _ = &mut var;
    }
    // Per-field variance from independent inputs.
    let mut want = [0.0_f64; 3];
    for i in 0..3 {
        let (mut a, mut b) = (x, x);
        a[i] += h[i];
        b[i] -= h[i];
        let (fa, fb) = (f(a), f(b));
        let d = [
            (fa.specific_hum - fb.specific_hum) / (2.0 * h[i]),
            (fa.vapor_pressure_deficit - fb.vapor_pressure_deficit) / (2.0 * h[i]),
            (fa.density - fb.density) / (2.0 * h[i]),
        ];
        for k in 0..3 {
            want[k] += (d[k] * sd[i]).powi(2);
        }
    }
    let have = [
        got(&u.specific_hum).std_dev,
        got(&u.vapor_pressure_deficit).std_dev,
        got(&u.density).std_dev,
    ];
    for k in 0..3 {
        near(have[k], want[k].sqrt(), 1e-5, "std_dev");
    }
}

#[test]
fn uncertain_other_inputs_and_errors() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let p = m(95_000.0, 50.0);
    let a = air_state_u(m(30.0, 0.1), AirInputU::DewPoint(m(15.0, 0.1)), p).unwrap();
    let b = air_state_u(m(30.0, 0.1), AirInputU::WetBulb(m(20.0, 0.1)), p).unwrap();
    assert!(a.density.is_ok() && b.density.is_ok());
    assert!(b.vapor_pressure_deficit.is_ok());
    let e = air_state_u(m(30.0, 0.1), AirInputU::RelativeHumidity(m(50.0, 0.1)), p);
    assert!(e.is_err());
}
