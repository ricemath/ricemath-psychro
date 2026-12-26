//! `rm_psychro_air_state_si` gives the Rust result bit for bit and the encoded errors.
use core::mem::MaybeUninit;
use ricemath_psychro::whole_task::{AirInput, air_state};
use ricemath_psychro_capi::*;

fn call(t: f64, kind: i32, x: f64, p: f64) -> (i32, RmAirState) {
    let mut out = MaybeUninit::<RmAirState>::zeroed();
    // SAFETY: `out` is aligned, writable storage for one record.
    let code = unsafe { rm_psychro_air_state_si(t, kind, x, p, out.as_mut_ptr()) };
    // SAFETY: zeroed memory is a valid record of f64 fields.
    (code, unsafe { out.assume_init() })
}

#[test]
fn examples_match_rust_bits_and_task_values() {
    // Given the two worked examples, when C and Rust run, then the bits agree.
    let cases = [
        (25.0, 0, 0.5, 101_325.0, AirInput::RelativeHumidity(0.5)),
        (30.0, 2, 20.0, 95_000.0, AirInput::WetBulb(20.0)),
        (30.0, 1, 15.0, 95_000.0, AirInput::DewPoint(15.0)),
    ];
    for (t, k, x, p, input) in cases {
        let (code, c) = call(t, k, x, p);
        let r = air_state(t, input, p).unwrap();
        assert_eq!(code, 0);
        for (a, b) in [
            (c.rel_hum, r.rel_hum),
            (c.hum_ratio, r.hum_ratio),
            (c.specific_hum, r.specific_hum),
            (c.t_wet_bulb, r.t_wet_bulb),
            (c.t_dew_point, r.t_dew_point),
            (c.vap_pres, r.vap_pres),
            (c.vapor_pressure_deficit, r.vapor_pressure_deficit),
            (c.enthalpy, r.enthalpy),
            (c.volume, r.volume),
            (c.density, r.density),
            (c.degree_of_saturation, r.degree_of_saturation),
            (c.t_dry_bulb, r.t_dry_bulb),
            (c.pressure, r.pressure),
        ] {
            assert_eq!(a.to_bits(), b.to_bits());
        }
    }
    let (_, c) = call(25.0, 0, 0.5, 101_325.0);
    assert!((c.t_dew_point - 13.863_973_27).abs() <= 1e-9 * 13.863_973_27);
    assert!((c.hum_ratio - 0.009_881_043_69).abs() <= 1e-9 * 0.009_881_043_69);
    let (_, w) = call(30.0, 2, 20.0, 95_000.0);
    assert!((w.rel_hum - 0.406_615_370_4).abs() <= 1e-9 * 0.406_615_370_4);
}

#[test]
fn errors_name_the_argument_and_null_is_refused() {
    // Given bad input, when called, then the code is the one of the neighbours.
    let (code, _) = call(25.0, 0, 50.0, 101_325.0);
    assert_eq!(code & 255, 1);
    assert_eq!(
        code >> 8,
        2,
        "position of rel_hum is the 3rd argument of the core call"
    );
    let (code, _) = call(f64::NAN, 0, 0.5, 101_325.0);
    assert_ne!(code, 0);
    let (code, _) = call(25.0, 9, 0.5, 101_325.0);
    assert_eq!(code, 1 + 256 * 2);
    // SAFETY: a null output is rejected before any write.
    let code = unsafe { rm_psychro_air_state_si(25.0, 0, 0.5, 101_325.0, core::ptr::null_mut()) };
    assert_eq!(code, 5);
}
