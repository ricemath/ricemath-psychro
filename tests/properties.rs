//! Property tests of row PSY-6 (route P of the spec format): round trips over the full stated
//! ranges, monotonic behaviour, and SI against IP for random inputs.
//!
//! The random numbers come from a fixed generator, so every run sees the same cases. The bounds
//! in this file are bounds of a property (a rounding bound, written next to the test); a bound
//! that a spec states (route U) is read from the spec.

#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;

use common::{Args, Dim, call, dim_of, load_spec, si_to_ip};
use ricemath_psychro::si;
use std::collections::BTreeMap;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        // The top 53 bits are below 2^53, so the two 32-bit halves convert and join exactly.
        let bits = self.0 >> 11;
        let high = f64::from(u32::try_from(bits >> 32).expect("21 bits"));
        let low = f64::from(u32::try_from(bits & 0xffff_ffff).expect("32 bits"));
        (high * 4_294_967_296.0 + low) / 9_007_199_254_740_992.0
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    /// Uniform in the logarithm: for a pressure, whose range spans three decades.
    fn log_range(&mut self, lo: f64, hi: f64) -> f64 {
        (lo.ln() + (hi.ln() - lo.ln()) * self.next()).exp()
    }
}

/// What one unit system needs to know: its stated temperature range, its tested pressure range
/// and the size of one kelvin in its temperature unit.
macro_rules! variant_properties {
    ($name:ident, $m:ident, $t_min:expr, $t_max:expr, $p_lo:expr, $p_hi:expr, $per_kelvin:expr, $alt:expr, $freeze:expr) => {
        mod $name {
            use super::*;
            use ricemath_psychro::$m;

            const T_MIN: f64 = $t_min;
            const T_MAX: f64 = $t_max;
            const P_LO: f64 = $p_lo;
            const P_HI: f64 = $p_hi;
            /// One kelvin in the temperature unit of this system.
            const K: f64 = $per_kelvin;
            /// Largest altitude of the tests, in the length unit of this system.
            const ALT: f64 = $alt;
            /// The freezing point of water, where the wet-bulb equation changes.
            const FREEZE: f64 = $freeze;

            // ---- round trips over the full stated ranges ------------------------------------

            /// Saturation pressure of a dew point and back: the inverse is the bisection to 1e-14,
            /// so the error is far below the 1e-9 K of the solver tolerance in the spec.
            #[test]
            fn dew_point_vap_pres_round_trip_over_the_whole_range() {
                let mut rng = Lcg(11);
                let mut worst = 0.0_f64;
                for i in 0..4000 {
                    let t = match i {
                        0 => T_MIN,
                        1 => T_MAX,
                        _ => rng.range(T_MIN, T_MAX),
                    };
                    let pw = $m::vap_pres_from_t_dew_point(t).unwrap();
                    let back = $m::t_dew_point_from_vap_pres(T_MAX, pw).unwrap();
                    worst = worst.max((back - t).abs() / K);
                }
                assert!(worst <= 1e-9, "worst {worst:e} K");
            }

            /// Relative humidity and dew point are inverse for every dry bulb in the range.
            #[test]
            fn dew_point_rel_hum_round_trip() {
                let mut rng = Lcg(12);
                let mut done = 0;
                for _ in 0..4000 {
                    let t = rng.range(T_MIN, T_MAX);
                    let rh = rng.range(0.0, 1.0);
                    let Ok(dew) = $m::t_dew_point_from_rel_hum(t, rh) else {
                        continue; // the vapour pressure is below the lowest saturation pressure
                    };
                    let back = $m::rel_hum_from_t_dew_point(t, dew).unwrap();
                    // A dew point cut to the dry bulb (rh = 1) or a solver step of 1e-14 gives
                    // a relative error of at most 0.07/K * 1e-9 K.
                    assert!(
                        (back - rh).abs() <= 1e-9 * rh,
                        "t {t} rh {rh}: dew {dew}, back {back}"
                    );
                    done += 1;
                }
                assert!(done > 1000, "{done}");
            }

            #[test]
            fn hum_ratio_round_trips() {
                let mut rng = Lcg(13);
                let mut done = 0;
                for _ in 0..6000 {
                    let t = rng.range(T_MIN, T_MAX);
                    let rh = rng.range(0.0, 1.0);
                    let p = rng.log_range(P_LO, P_HI);
                    let Ok(w) = $m::hum_ratio_from_rel_hum(t, rh, p) else {
                        continue;
                    };
                    if w <= 1e-7 {
                        continue; // the floor of the humidity ratio is not invertible
                    }
                    let back = $m::rel_hum_from_hum_ratio(t, w, p).unwrap();
                    assert!(
                        (back - rh).abs() <= 1e-12 * rh.max(1e-3),
                        "t {t} rh {rh} p {p}"
                    );
                    let pw = $m::vap_pres_from_hum_ratio(w, p).unwrap();
                    let again = $m::hum_ratio_from_vap_pres(pw, p).unwrap();
                    assert!((again - w).abs() <= 1e-12 * w, "w {w}: {again}");
                    done += 1;
                }
                assert!(done > 1500, "{done}");
            }

            #[test]
            fn specific_hum_round_trip() {
                let mut rng = Lcg(14);
                for _ in 0..3000 {
                    let w = rng.log_range(1e-7, 1e3);
                    let q = $m::specific_hum_from_hum_ratio(w).unwrap();
                    let back = $m::hum_ratio_from_specific_hum(q).unwrap();
                    // 1 - q loses the digits of q when q is near 1: the error grows with w.
                    assert!((back - w).abs() <= 1e-15 * w * (1.0 + w), "w {w}: {back}");
                }
            }

            #[test]
            fn enthalpy_round_trips() {
                let mut rng = Lcg(15);
                for _ in 0..4000 {
                    let t = rng.range(T_MIN, T_MAX);
                    let w = rng.log_range(1e-6, 1.0);
                    let h = $m::moist_air_enthalpy(t, w).unwrap();
                    let t_back = $m::t_dry_bulb_from_enthalpy_and_hum_ratio(h, w).unwrap();
                    // The enthalpy is the sum of terms of up to 4 times |t|; the loss is a few ulps.
                    assert!(
                        (t_back - t).abs() <= 1e-12 * (1.0 + t.abs()) * (1.0 + 2500.0 * w),
                        "t {t} w {w}: {t_back}"
                    );
                    let w_back = $m::hum_ratio_from_enthalpy_and_t_dry_bulb(h, t).unwrap();
                    // Absolute: for w near the floor the cancellation of h - cp t dominates.
                    assert!(
                        (w_back - w).abs()
                            <= 1e-12 * (1.0 + t.abs() / 1000.0).max(1.0) * 1e-3 + 1e-12 * w,
                        "t {t} w {w}: {w_back}"
                    );
                }
            }

            #[test]
            fn volume_round_trip() {
                let mut rng = Lcg(16);
                for _ in 0..3000 {
                    let t = rng.range(T_MIN, T_MAX);
                    let w = rng.log_range(1e-6, 1.0);
                    let p = rng.log_range(P_LO, P_HI);
                    let v = $m::moist_air_volume(t, w, p).unwrap();
                    let back = $m::t_dry_bulb_from_moist_air_volume_and_hum_ratio(v, w, p).unwrap();
                    assert!((back - t).abs() <= 1e-12 * (K * 400.0), "t {t}: {back}");
                    let d = $m::moist_air_density(t, w, p).unwrap();
                    assert!(
                        (d * v - (1.0 + w)).abs() <= 1e-14 * (1.0 + w),
                        "density times volume"
                    );
                }
            }

            #[test]
            fn station_and_sea_level_pressure_are_inverse() {
                let mut rng = Lcg(17);
                let mut done = 0;
                for _ in 0..3000 {
                    let alt = rng.range(-ALT / 10.0, ALT);
                    let t = rng.range(T_MIN / 2.0, T_MAX / 3.0);
                    let p = rng.log_range(P_LO, P_HI);
                    let Ok(slp) = $m::sea_level_pressure(p, alt, t) else {
                        continue;
                    };
                    let back = $m::station_pressure(slp, alt, t).unwrap();
                    assert!(
                        (back - p).abs() <= 1e-13 * p,
                        "alt {alt} t {t}: {back} vs {p}"
                    );
                    done += 1;
                }
                // Finding J6 of docs/psy-8-review.md: without a count, the test passed when
                // every state was skipped.
                assert!(done > 2000, "{done}");
            }

            /// Wet bulb from the humidity ratio and back. The wet-bulb equation has a jump where it
            /// switches at the freezing point, so a state whose root lies at the jump is skipped.
            #[test]
            fn wet_bulb_round_trips() {
                let mut rng = Lcg(18);
                let (mut done, mut skipped) = (0, 0);
                for _ in 0..3000 {
                    let t = rng.range(T_MIN * 0.5, T_MAX * 0.5);
                    let rh = rng.range(0.05, 1.0);
                    let p = rng.log_range(P_LO, P_HI);
                    let Ok(w) = $m::hum_ratio_from_rel_hum(t, rh, p) else {
                        continue;
                    };
                    let Ok(wet) = $m::t_wet_bulb_from_hum_ratio(t, w, p) else {
                        continue;
                    };
                    if (wet - FREEZE).abs() < 1e-6 || w <= 1e-7 {
                        skipped += 1;
                        continue;
                    }
                    // Hot, humid states (finding H9, `docs/psy-7-decisions.md`): where the wet bulb
                    // is above the boiling point at this pressure, the solver follows PsychroLib
                    // and gives a wet bulb near the dry bulb. The saturated humidity ratio there is
                    // not defined, so the public function refuses it and no round trip exists.
                    if $m::sat_vap_pres(wet).unwrap() >= p {
                        skipped += 1;
                        continue;
                    }
                    let w_back = $m::hum_ratio_from_t_wet_bulb(t, wet, p).unwrap();
                    // dW/dT_wb is at least 1e-6 per kelvin of the humidity ratio in these states;
                    // the root is found to 1e-14, so the humidity ratio agrees to 1e-9 relative.
                    assert!(
                        (w_back - w).abs() <= 1e-9 * w + 1e-14,
                        "t {t} rh {rh} p {p}: w {w}, wet {wet}, back {w_back}"
                    );
                    done += 1;
                }
                assert!(done > 800, "{done} done, {skipped} skipped");
            }

            /// Dew point to wet bulb and back, and both from the humidity ratio, agree.
            #[test]
            fn dew_point_wet_bulb_round_trip() {
                let mut rng = Lcg(19);
                let mut done = 0;
                for _ in 0..3000 {
                    let t = rng.range(T_MIN * 0.3, T_MAX * 0.5);
                    let p = rng.log_range(P_LO, P_HI);
                    let dew = t - rng.range(0.5, 25.0);
                    let Ok(wet) = $m::t_wet_bulb_from_t_dew_point(t, dew, p) else {
                        continue;
                    };
                    if (wet - FREEZE).abs() < 1e-6 {
                        continue;
                    }
                    let Ok(back) = $m::t_dew_point_from_t_wet_bulb(t, wet, p) else {
                        continue;
                    };
                    // The humidity ratio is floored at 1e-7: below the floor the dew point is not
                    // recoverable, so only states above the floor are compared.
                    let w = $m::hum_ratio_from_t_dew_point(dew, p).unwrap();
                    if w <= 1e-6 {
                        continue;
                    }
                    assert!(
                        (back - dew).abs() / K <= 1e-6,
                        "t {t} dew {dew} p {p}: wet {wet}, back {back}"
                    );
                    done += 1;
                }
                assert!(done > 300, "{done}");
            }

            // ---- monotonic behaviour --------------------------------------------------------

            /// `f` rises (`sign` = 1.0) or falls (`sign` = -1.0) with its argument `x`, for 3000
            /// random states: `state` gives the argument and `value` the result.
            fn monotonic<S, G>(seed: u64, sign: f64, strict: bool, mut state: S, value: G)
            where
                S: FnMut(&mut Lcg) -> (f64, f64),
                G: Fn(f64) -> Option<f64>,
            {
                let mut rng = Lcg(seed);
                let mut done = 0;
                for _ in 0..3000 {
                    let (x1, x2) = state(&mut rng);
                    let (Some(a), Some(b)) = (value(x1), value(x2)) else {
                        continue;
                    };
                    let step = sign * (b - a);
                    let slack = 1e-12 * (a.abs() + b.abs());
                    assert!(
                        if strict { step > 0.0 } else { step >= -slack },
                        "not monotonic between {x1} and {x2}: {a} then {b}"
                    );
                    done += 1;
                }
                assert!(done > 500, "{done}");
            }

            /// Two increasing values with a gap that is large against rounding.
            fn pair(rng: &mut Lcg, lo: f64, hi: f64) -> (f64, f64) {
                let a = rng.range(lo, hi);
                let b = a + (hi - a) * rng.range(0.01, 1.0);
                (a, b)
            }

            #[test]
            fn saturated_air_rises_with_temperature_and_falls_with_pressure() {
                let p0 = (P_LO * P_HI).sqrt();
                monotonic(
                    21,
                    1.0,
                    true,
                    |r| pair(r, T_MIN, T_MAX / 2.0),
                    |t| Some($m::sat_hum_ratio(t, p0 * 3.0).ok()?).filter(|w| *w > 1e-7),
                );
                monotonic(
                    22,
                    1.0,
                    true,
                    |r| pair(r, T_MIN, T_MAX / 2.0),
                    |t| $m::sat_air_enthalpy(t, p0 * 3.0).ok(),
                );
                monotonic(
                    23,
                    -1.0,
                    true,
                    |r| pair(r, P_LO * 30.0, P_HI),
                    |p| {
                        $m::sat_hum_ratio(T_MIN / 2.0 + T_MAX / 8.0, p)
                            .ok()
                            .filter(|w| *w > 1e-7)
                    },
                );
            }

            #[test]
            fn moist_air_state_functions_are_monotonic() {
                let p0 = (P_LO * P_HI).sqrt();
                // enthalpy rises with the dry bulb and with the humidity ratio
                monotonic(
                    24,
                    1.0,
                    true,
                    |r| pair(r, T_MIN, T_MAX),
                    |t| $m::moist_air_enthalpy(t, 0.01).ok(),
                );
                monotonic(
                    25,
                    1.0,
                    true,
                    |r| pair(r, 1e-6, 1.0),
                    |w| $m::moist_air_enthalpy((T_MIN + T_MAX) / 3.0, w).ok(),
                );
                // volume rises with the dry bulb and the humidity ratio, falls with pressure
                monotonic(
                    26,
                    1.0,
                    true,
                    |r| pair(r, T_MIN, T_MAX),
                    |t| $m::moist_air_volume(t, 0.01, p0).ok(),
                );
                monotonic(
                    27,
                    1.0,
                    true,
                    |r| pair(r, 1e-6, 1.0),
                    |w| $m::moist_air_volume(T_MAX / 4.0, w, p0).ok(),
                );
                monotonic(
                    28,
                    -1.0,
                    true,
                    |r| pair(r, P_LO, P_HI),
                    |p| $m::moist_air_volume(T_MAX / 4.0, 0.01, p).ok(),
                );
                // density falls with the dry bulb and the humidity ratio, rises with pressure
                monotonic(
                    29,
                    -1.0,
                    true,
                    |r| pair(r, T_MIN, T_MAX),
                    |t| $m::moist_air_density(t, 0.01, p0).ok(),
                );
                monotonic(
                    30,
                    -1.0,
                    true,
                    |r| pair(r, 1e-6, 1.0),
                    |w| $m::moist_air_density(T_MAX / 4.0, w, p0).ok(),
                );
                monotonic(
                    31,
                    1.0,
                    true,
                    |r| pair(r, P_LO, P_HI),
                    |p| $m::moist_air_density(T_MAX / 4.0, 0.01, p).ok(),
                );
                monotonic(
                    32,
                    -1.0,
                    true,
                    |r| pair(r, T_MIN, T_MAX),
                    |t| $m::dry_air_density(t, p0).ok(),
                );
                monotonic(
                    33,
                    1.0,
                    true,
                    |r| pair(r, T_MIN, T_MAX),
                    |t| $m::dry_air_volume(t, p0).ok(),
                );
                monotonic(
                    34,
                    1.0,
                    true,
                    |r| pair(r, T_MIN, T_MAX),
                    |t| $m::dry_air_enthalpy(t).ok(),
                );
            }

            #[test]
            fn humidity_functions_are_monotonic() {
                let p0 = (P_LO * P_HI).sqrt() * 2.0;
                // relative humidity rises with the humidity ratio and falls with the dry bulb
                monotonic(
                    41,
                    1.0,
                    true,
                    |r| pair(r, 1e-4, 0.02),
                    |w| $m::rel_hum_from_hum_ratio(T_MAX / 6.0, w, p0).ok(),
                );
                monotonic(
                    42,
                    -1.0,
                    true,
                    |r| pair(r, T_MIN / 2.0, T_MAX / 4.0),
                    |t| $m::rel_hum_from_hum_ratio(t, 1e-3, p0).ok(),
                );
                // degree of saturation rises with the humidity ratio and falls with the dry bulb
                monotonic(
                    43,
                    1.0,
                    true,
                    |r| pair(r, 1e-4, 0.02),
                    |w| $m::degree_of_saturation(T_MAX / 6.0, w, p0).ok(),
                );
                monotonic(
                    44,
                    -1.0,
                    true,
                    |r| pair(r, T_MIN / 2.0, T_MAX / 4.0),
                    |t| $m::degree_of_saturation(t, 1e-3, p0).ok(),
                );
                // the vapour pressure deficit falls with the humidity ratio
                monotonic(
                    45,
                    -1.0,
                    true,
                    |r| pair(r, 1e-4, 0.02),
                    |w| $m::vapor_pressure_deficit(T_MAX / 6.0, w, p0).ok(),
                );
                // the humidity ratio rises with the vapour pressure and falls with the pressure
                monotonic(
                    46,
                    1.0,
                    true,
                    |r| pair(r, 10.0 * P_LO / 1000.0, P_LO * 3.0),
                    |pw| $m::hum_ratio_from_vap_pres(pw, p0).ok(),
                );
                monotonic(
                    47,
                    -1.0,
                    true,
                    |r| pair(r, P_LO * 10.0, P_HI),
                    |p| $m::hum_ratio_from_vap_pres(P_LO * 2.0, p).ok(),
                );
                monotonic(
                    48,
                    1.0,
                    true,
                    |r| pair(r, 1e-6, 0.99),
                    |q| $m::hum_ratio_from_specific_hum(q).ok(),
                );
            }

            #[test]
            fn dew_point_and_wet_bulb_are_monotonic() {
                let p0 = (P_LO * P_HI).sqrt() * 2.0;
                let t0 = (T_MIN + T_MAX) / 8.0;
                // dew point rises with relative humidity and with the dry bulb at fixed rel. hum.
                monotonic(
                    51,
                    1.0,
                    true,
                    |r| pair(r, 0.05, 1.0),
                    |rh| $m::t_dew_point_from_rel_hum(t0, rh).ok(),
                );
                monotonic(
                    52,
                    1.0,
                    true,
                    |r| pair(r, T_MIN / 2.0, T_MAX / 3.0),
                    |t| $m::t_dew_point_from_rel_hum(t, 0.5).ok(),
                );
                // wet bulb rises with relative humidity, with the dry bulb and with the humidity ratio
                monotonic(
                    53,
                    1.0,
                    false,
                    |r| pair(r, 0.05, 1.0),
                    |rh| $m::t_wet_bulb_from_rel_hum(t0, rh, p0).ok(),
                );
                monotonic(
                    54,
                    1.0,
                    false,
                    |r| pair(r, T_MIN / 2.0, T_MAX / 3.0),
                    |t| $m::t_wet_bulb_from_rel_hum(t, 0.5, p0).ok(),
                );
                monotonic(
                    55,
                    1.0,
                    false,
                    |r| pair(r, 1e-4, 0.02),
                    |w| $m::t_wet_bulb_from_hum_ratio(t0, w, p0).ok(),
                );
                // the humidity ratio of the wet-bulb equation rises with the wet bulb (within one
                // side of the freezing point) and falls with the dry bulb
                let dry_bulb = FREEZE + 50.0 * K;
                monotonic(
                    56,
                    1.0,
                    true,
                    |r| pair(r, FREEZE + 30.0 * K, dry_bulb - 1.0 * K),
                    |wet| {
                        $m::hum_ratio_from_t_wet_bulb(dry_bulb, wet, p0)
                            .ok()
                            .filter(|w| *w > 1e-7)
                    },
                );
                let wet_bulb = FREEZE + 20.0 * K;
                monotonic(
                    57,
                    -1.0,
                    true,
                    |r| pair(r, wet_bulb + 1.0 * K, wet_bulb + 30.0 * K),
                    |dry| {
                        $m::hum_ratio_from_t_wet_bulb(dry, wet_bulb, p0)
                            .ok()
                            .filter(|w| *w > 1e-7)
                    },
                );
            }

            #[test]
            fn standard_atmosphere_falls_with_altitude() {
                monotonic(
                    61,
                    -1.0,
                    true,
                    |r| pair(r, -ALT / 10.0, ALT),
                    |a| $m::standard_atm_pressure(a).ok(),
                );
                monotonic(
                    62,
                    -1.0,
                    true,
                    |r| pair(r, -ALT / 10.0, ALT),
                    |a| $m::standard_atm_temperature(a).ok(),
                );
            }
        }
    };
}

variant_properties!(
    si_props,
    si,
    -100.0,
    200.0,
    1000.0,
    1_000_000.0,
    1.0,
    10_000.0,
    0.0
);
variant_properties!(
    ip_props, ip, -148.0, 392.0, 0.145, 145.0, 1.8, 33_000.0, 32.0
);

// ---- SI against IP for random inputs (route U as a property) -----------------------------------

const FOOT: f64 = 0.3048;

/// A random state of moist air in SI units, with a value for every input name that a function
/// of the spec set uses. All values lie inside the range that both unit systems share.
fn si_universe(rng: &mut Lcg) -> Option<BTreeMap<&'static str, f64>> {
    let t = rng.range(2.0, 45.0);
    let rh = rng.range(0.1, 0.9);
    let p = rng.range(70_000.0, 105_000.0);
    let w = si::hum_ratio_from_rel_hum(t, rh, p).ok()?;
    let altitude = rng.range(0.0, 3000.0);
    let mut u = BTreeMap::new();
    u.insert("t_dry_bulb", t);
    u.insert("rel_hum", rh);
    u.insert("pressure", p);
    u.insert("hum_ratio", w);
    u.insert("t_dew_point", si::t_dew_point_from_rel_hum(t, rh).ok()?);
    let wet = si::t_wet_bulb_from_rel_hum(t, rh, p).ok()?;
    // The wet-bulb equation changes at the freezing point and the two sides do not agree
    // (finding F9): SI and IP can land on different sides, so states near it are left out.
    if wet.abs() < 1.0 {
        return None;
    }
    u.insert("t_wet_bulb", wet);
    u.insert("vap_pres", si::vap_pres_from_rel_hum(t, rh).ok()?);
    u.insert("specific_hum", si::specific_hum_from_hum_ratio(w).ok()?);
    u.insert("enthalpy", si::moist_air_enthalpy(t, w).ok()?);
    u.insert("volume", si::moist_air_volume(t, w, p).ok()?);
    u.insert("altitude", altitude);
    u.insert(
        "station_pressure",
        si::standard_atm_pressure(altitude).ok()?,
    );
    u.insert("sea_level_pressure", rng.range(98_000.0, 104_000.0));
    Some(u)
}

/// An SI input value in IP units. The altitude is the only length: metres to feet.
fn input_to_ip(name: &str, v: f64) -> f64 {
    if name == "altitude" {
        v / FOOT
    } else {
        si_to_ip(name, v)
    }
}

/// An SI output in IP units; the standard-atmosphere outputs are the same kinds as the inputs.
fn output_to_ip(name: &str, v: f64) -> f64 {
    si_to_ip(name, v)
}

#[test]
fn si_and_ip_agree_for_random_inputs_inside_the_common_range() {
    let mut rng = Lcg(71);
    let mut functions_tested = 0;
    let mut rows = 0;
    for name in common::spec_names() {
        let spec = load_spec(&name);
        let Some(&tol) = spec.tol.get("U") else {
            continue; // no route U in this spec (enthalpy functions, one-variant functions)
        };
        // The inputs of the IP call are converted here, and each conversion rounds once (1.1e-16
        // relative). A spec bound below a few ulps (3e-16 for some functions) holds for the
        // fixture inputs, which the generator converts exactly; it cannot hold for converted random
        // inputs, so a bound of 1e-13 is the least that this test asks (finding H6).
        let tol = tol.max(1e-13);
        let names: Vec<String> = spec.raw["variants"]["si"]["inputs"]
            .as_array()
            .expect("si inputs")
            .iter()
            .map(|i| i["name"].as_str().expect("name").to_string())
            .collect();
        let mut tested = false;
        for _ in 0..300 {
            let Some(u) = si_universe(&mut rng) else {
                continue;
            };
            let Some(si_args) = names
                .iter()
                .map(|n| u.get(n.as_str()).map(|v| (n.clone(), *v)))
                .collect::<Option<Args>>()
            else {
                break; // an input name the universe does not know
            };
            let ip_args: Args = si_args
                .iter()
                .map(|(n, v)| (n.clone(), input_to_ip(n, *v)))
                .collect();
            let (Ok(a), Ok(b)) = (
                call("si", &name, &si_args).expect("si"),
                call("ip", &name, &ip_args).expect("ip"),
            ) else {
                continue;
            };
            for (out, ip_value) in &b {
                let converted = output_to_ip(out, a[out]);
                let d = (converted - ip_value).abs();
                let e = if dim_of(out) == Dim::Temperature {
                    d * 5.0 / 9.0
                } else if converted != 0.0 {
                    d / converted.abs()
                } else {
                    d
                };
                assert!(
                    e <= tol,
                    "{name} `{out}`: SI {converted:e} in IP units, IP {ip_value:e}, error {e:e} above {tol:e} for {si_args:?}"
                );
                rows += 1;
            }
            tested = true;
        }
        if tested {
            functions_tested += 1;
        }
    }
    assert!(functions_tested >= 30, "{functions_tested} functions");
    assert!(rows > 9000, "{rows} values");
}
