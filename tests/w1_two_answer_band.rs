//! Recorded W1 grid for `t_wet_bulb_from_hum_ratio` (SI versus IP).
//!
//! Pressures: 70000, 80000, 90000, 101325 Pa, in that order. Dry bulb:
//! T = i / 4 degC for i = 1..=80 (0.25 through 20.00 degC, inclusive).
//! For each (P, T), `W_sat = si::sat_hum_ratio(T, P)` and
//! `W = 1e-6 + (W_sat - 1e-6) * j / 200` for `j = 0..=200`: 200 equal
//! intervals, with both endpoints included (201 samples per pair).
//!
//! Band rule: retain only `W_liquid < W < W_ice`, where `W_ice` and `W_liquid`
//! are `si::hum_ratio_from_t_wet_bulb(T, -0.001, P)` and the same function
//! at +0.001 degC, respectively. This detects the downward jump between
//! the ice and liquid equations, retaining states with roots on both sides
//! beyond the probes; it excludes the thin strips within 0.001 degC of zero.
//! Compare SI and converted IP wet bulbs with a strict difference > 0.04 K.
//! The largest state is identified by (pressure in Pa, i, j); ties retain
//! the first state in the traversal above. These are regression measurements,
//! not an independent validation of either wet-bulb equation.

use core::time::Duration;
use ricemath_psychro::{ip, si};
use std::time::Instant;

#[test]
fn recorded_w1_band_si_ip_count() {
    // Exact route-U conversion factors and arithmetic from tests/common/mod.rs.
    // Keep this small test independent of that module's fixture/replay machinery.
    let pa_per_psi = 0.453_592_37 * 9.806_65 / (0.0254 * 0.0254);
    let started = Instant::now();
    let mut kept = 0;
    let mut differing = 0;
    let mut largest = 0.0;
    let mut largest_state = (0, 0, 0);
    let mut largest_w = 0.0;

    for pressure in [70_000, 80_000, 90_000, 101_325] {
        let p = f64::from(pressure);
        for i in 1..=80 {
            let t = f64::from(i) / 4.0;
            let w_sat = si::sat_hum_ratio(t, p).unwrap();
            let w_ice = si::hum_ratio_from_t_wet_bulb(t, -0.001, p).unwrap();
            let w_liquid = si::hum_ratio_from_t_wet_bulb(t, 0.001, p).unwrap();
            for j in 0..=200 {
                let w = 1e-6 + (w_sat - 1e-6) * f64::from(j) / 200.0;
                if !(w_liquid < w && w < w_ice) {
                    continue;
                }
                kept += 1;
                let wet_si = si::t_wet_bulb_from_hum_ratio(t, w, p).unwrap();
                let wet_ip = ip::t_wet_bulb_from_hum_ratio(
                    t * 9.0 / 5.0 + 32.0,
                    w, // kg/kg and lb/lb have the same numerical value
                    p / pa_per_psi,
                )
                .unwrap();
                let wet_ip_c = (wet_ip - 32.0) * 5.0 / 9.0;
                let difference = (wet_si - wet_ip_c).abs();
                assert!(difference.is_finite());
                if difference > 0.04 {
                    differing += 1;
                }
                if difference > largest {
                    largest = difference;
                    largest_state = (pressure, i, j);
                    largest_w = w;
                }
            }
        }
    }

    let (pressure, dry_step, _) = largest_state;
    let dry_bulb = f64::from(dry_step) / 4.0;
    println!(
        "W1 band: kept {kept} states, {differing} differ by more than 0.04 K, \
         largest {largest:.15} K at {pressure} Pa, dry bulb {dry_bulb} degC, W {largest_w:.17e}"
    );
    assert_eq!(kept, 1361);
    assert_eq!(differing, 27);
    assert_eq!(largest_state, (70_000, 58, 0));
    // A picokelvin rounding margin on the recorded maximum, not a model tolerance.
    assert!((largest - 0.861_701_220_142_986).abs() < 1e-12);
    assert!(started.elapsed() < Duration::from_secs(60));
}
