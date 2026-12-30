//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_psychro::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! unit_sweeps {
    ($test:ident, $m:ident) => {
        #[test]
        fn $test() {
            use ricemath_psychro::$m::*;
            sweeps! {
                calc_from_rel_hum(t_dry_bulb = $g.t_dry_bulb, rel_hum = $g.rel_hum, pressure = $g.pressure) => calc_from_rel_hum(t_dry_bulb, rel_hum, pressure);
                calc_from_t_dew_point(t_dry_bulb = $g.t_dry_bulb, t_dew_point = $g.t_dew_point, pressure = $g.pressure) => calc_from_t_dew_point(t_dry_bulb, t_dew_point, pressure);
                calc_from_t_wet_bulb(t_dry_bulb = $g.t_dry_bulb, t_wet_bulb = $g.t_wet_bulb, pressure = $g.pressure) => calc_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
                degree_of_saturation(t_dry_bulb = $g.t_dry_bulb, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => degree_of_saturation(t_dry_bulb, hum_ratio, pressure);
                dry_air_density(t_dry_bulb = $g.t_dry_bulb, pressure = $g.pressure) => dry_air_density(t_dry_bulb, pressure);
                dry_air_enthalpy(t_dry_bulb = $g.t_dry_bulb) => dry_air_enthalpy(t_dry_bulb);
                dry_air_volume(t_dry_bulb = $g.t_dry_bulb, pressure = $g.pressure) => dry_air_volume(t_dry_bulb, pressure);
                hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy = $g.enthalpy, t_dry_bulb = $g.t_dry_bulb) => hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, t_dry_bulb);
                hum_ratio_from_rel_hum(t_dry_bulb = $g.t_dry_bulb, rel_hum = $g.rel_hum, pressure = $g.pressure) => hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure);
                hum_ratio_from_specific_hum(specific_hum = $g.specific_hum) => hum_ratio_from_specific_hum(specific_hum);
                hum_ratio_from_t_dew_point(t_dew_point = $g.t_dew_point, pressure = $g.pressure) => hum_ratio_from_t_dew_point(t_dew_point, pressure);
                hum_ratio_from_t_wet_bulb(t_dry_bulb = $g.t_dry_bulb, t_wet_bulb = $g.t_wet_bulb, pressure = $g.pressure) => hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
                hum_ratio_from_vap_pres(vap_pres = $g.vap_pres, pressure = $g.pressure) => hum_ratio_from_vap_pres(vap_pres, pressure);
                moist_air_density(t_dry_bulb = $g.t_dry_bulb, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => moist_air_density(t_dry_bulb, hum_ratio, pressure);
                moist_air_enthalpy(t_dry_bulb = $g.t_dry_bulb, hum_ratio = $g.hum_ratio) => moist_air_enthalpy(t_dry_bulb, hum_ratio);
                moist_air_volume(t_dry_bulb = $g.t_dry_bulb, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => moist_air_volume(t_dry_bulb, hum_ratio, pressure);
                rel_hum_from_hum_ratio(t_dry_bulb = $g.t_dry_bulb, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => rel_hum_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
                rel_hum_from_t_dew_point(t_dry_bulb = $g.t_dry_bulb, t_dew_point = $g.t_dew_point) => rel_hum_from_t_dew_point(t_dry_bulb, t_dew_point);
                rel_hum_from_t_wet_bulb(t_dry_bulb = $g.t_dry_bulb, t_wet_bulb = $g.t_wet_bulb, pressure = $g.pressure) => rel_hum_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
                rel_hum_from_vap_pres(t_dry_bulb = $g.t_dry_bulb, vap_pres = $g.vap_pres) => rel_hum_from_vap_pres(t_dry_bulb, vap_pres);
                sat_air_enthalpy(t_dry_bulb = $g.t_dry_bulb, pressure = $g.pressure) => sat_air_enthalpy(t_dry_bulb, pressure);
                sat_hum_ratio(t_dry_bulb = $g.t_dry_bulb, pressure = $g.pressure) => sat_hum_ratio(t_dry_bulb, pressure);
                sat_vap_pres(t_dry_bulb = $g.t_dry_bulb) => sat_vap_pres(t_dry_bulb);
                sea_level_pressure(station_pressure = $g.station_pressure, altitude = $g.altitude, t_dry_bulb = $g.t_dry_bulb) => sea_level_pressure(station_pressure, altitude, t_dry_bulb);
                specific_hum_from_hum_ratio(hum_ratio = $g.hum_ratio) => specific_hum_from_hum_ratio(hum_ratio);
                standard_atm_pressure(altitude = $g.altitude) => standard_atm_pressure(altitude);
                standard_atm_temperature(altitude = $g.altitude) => standard_atm_temperature(altitude);
                station_pressure(sea_level_pressure = $g.sea_level_pressure, altitude = $g.altitude, t_dry_bulb = $g.t_dry_bulb) => station_pressure(sea_level_pressure, altitude, t_dry_bulb);
                t_celsius_from_t_kelvin(t_kelvin = $g.t_kelvin) => t_celsius_from_t_kelvin(t_kelvin);
                t_dew_point_from_hum_ratio(t_dry_bulb = $g.t_dry_bulb, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => t_dew_point_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
                t_dew_point_from_rel_hum(t_dry_bulb = $g.t_dry_bulb, rel_hum = $g.rel_hum) => t_dew_point_from_rel_hum(t_dry_bulb, rel_hum);
                t_dew_point_from_t_wet_bulb(t_dry_bulb = $g.t_dry_bulb, t_wet_bulb = $g.t_wet_bulb, pressure = $g.pressure) => t_dew_point_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
                t_dew_point_from_vap_pres(t_dry_bulb = $g.t_dry_bulb, vap_pres = $g.vap_pres) => t_dew_point_from_vap_pres(t_dry_bulb, vap_pres);
                t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy = $g.enthalpy, hum_ratio = $g.hum_ratio) => t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio);
                t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume = $g.volume, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, hum_ratio, pressure);
                t_kelvin_from_t_celsius(t_celsius = $g.t_celsius) => t_kelvin_from_t_celsius(t_celsius);
                t_wet_bulb_from_hum_ratio(t_dry_bulb = $g.t_dry_bulb, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => t_wet_bulb_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
                t_wet_bulb_from_rel_hum(t_dry_bulb = $g.t_dry_bulb, rel_hum = $g.rel_hum, pressure = $g.pressure) => t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, pressure);
                t_wet_bulb_from_t_dew_point(t_dry_bulb = $g.t_dry_bulb, t_dew_point = $g.t_dew_point, pressure = $g.pressure) => t_wet_bulb_from_t_dew_point(t_dry_bulb, t_dew_point, pressure);
                vap_pres_from_hum_ratio(hum_ratio = $g.hum_ratio, pressure = $g.pressure) => vap_pres_from_hum_ratio(hum_ratio, pressure);
                vap_pres_from_rel_hum(t_dry_bulb = $g.t_dry_bulb, rel_hum = $g.rel_hum) => vap_pres_from_rel_hum(t_dry_bulb, rel_hum);
                vap_pres_from_t_dew_point(t_dew_point = $g.t_dew_point) => vap_pres_from_t_dew_point(t_dew_point);
                vapor_pressure_deficit(t_dry_bulb = $g.t_dry_bulb, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => vapor_pressure_deficit(t_dry_bulb, hum_ratio, pressure);
            }
        }
    };
}

/// Good values of one unit system.
struct Good {
    t_dry_bulb: f64,
    t_wet_bulb: f64,
    t_dew_point: f64,
    rel_hum: f64,
    hum_ratio: f64,
    pressure: f64,
    vap_pres: f64,
    enthalpy: f64,
    specific_hum: f64,
    volume: f64,
    station_pressure: f64,
    sea_level_pressure: f64,
    altitude: f64,
    t_kelvin: f64,
    t_celsius: f64,
}
