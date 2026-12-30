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

/// Functions whose documentation says that NaN is a permitted input with a plain answer.
/// `heat_index_in_fitted_range`: "A NaN gives `false`". `humidex_band`: "A NaN gives `Under20`".
const NAN_PERMITTED: [&str; 2] = ["heat_index_in_fitted_range", "humidex_band"];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let nan_permitted = NAN_PERMITTED.contains(&name);
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            nan_permitted || !a.iter().any(|x| x.is_nan()),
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
}

const SI_GOOD: Good = Good {
    t_dry_bulb: 25.0,
    t_wet_bulb: 20.0,
    t_dew_point: 15.0,
    rel_hum: 0.5,
    hum_ratio: 0.01,
    pressure: 101_325.0,
    vap_pres: 1500.0,
    enthalpy: 50_000.0,
    specific_hum: 0.01,
    volume: 0.85,
    station_pressure: 100_000.0,
    sea_level_pressure: 101_325.0,
    altitude: 100.0,
};

const IP_GOOD: Good = Good {
    t_dry_bulb: 77.0,
    t_wet_bulb: 68.0,
    t_dew_point: 59.0,
    rel_hum: 0.5,
    hum_ratio: 0.01,
    pressure: 14.7,
    vap_pres: 0.2,
    enthalpy: 30.0,
    specific_hum: 0.01,
    volume: 13.8,
    station_pressure: 14.5,
    sea_level_pressure: 14.7,
    altitude: 300.0,
};

macro_rules! unit_sweeps {
    ($test:ident, $m:ident, $g:expr) => {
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
                t_dew_point_from_hum_ratio(t_dry_bulb = $g.t_dry_bulb, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => t_dew_point_from_hum_ratio(t_dry_bulb, hum_ratio, pressure);
                t_dew_point_from_rel_hum(t_dry_bulb = $g.t_dry_bulb, rel_hum = $g.rel_hum) => t_dew_point_from_rel_hum(t_dry_bulb, rel_hum);
                t_dew_point_from_t_wet_bulb(t_dry_bulb = $g.t_dry_bulb, t_wet_bulb = $g.t_wet_bulb, pressure = $g.pressure) => t_dew_point_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure);
                t_dew_point_from_vap_pres(t_dry_bulb = $g.t_dry_bulb, vap_pres = $g.vap_pres) => t_dew_point_from_vap_pres(t_dry_bulb, vap_pres);
                t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy = $g.enthalpy, hum_ratio = $g.hum_ratio) => t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio);
                t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume = $g.volume, hum_ratio = $g.hum_ratio, pressure = $g.pressure) => t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, hum_ratio, pressure);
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

unit_sweeps!(si_functions, si, SI_GOOD);
unit_sweeps!(ip_functions, ip, IP_GOOD);

#[test]
fn one_system_functions() {
    sweeps! {
        t_celsius_from_t_kelvin(k = 300.0) => si::t_celsius_from_t_kelvin(k);
        t_kelvin_from_t_celsius(c = 20.0) => si::t_kelvin_from_t_celsius(c);
        t_fahrenheit_from_t_rankine(r = 530.0) => ip::t_fahrenheit_from_t_rankine(r);
        t_rankine_from_t_fahrenheit(f = 70.0) => ip::t_rankine_from_t_fahrenheit(f);
    }
}

#[test]
fn comfort_functions() {
    use ricemath_psychro::comfort::*;
    sweeps! {
        heat_index_f(t = 90.0, h = 0.5) => heat_index_f(t, h);
        heat_index_c(t = 32.0, h = 0.5) => heat_index_c(t, h);
        heat_index_f_or_air(t = 90.0, h = 0.5) => heat_index_f_or_air(t, h);
        heat_index_c_or_air(t = 32.0, h = 0.5) => heat_index_c_or_air(t, h);
        heat_index_in_fitted_range(t = 90.0, h = 0.5) => Ok::<_, ()>(heat_index_in_fitted_range(t, h));
        wind_chill_f(t = 20.0, v = 10.0) => wind_chill_f(t, v);
        wind_chill_f_or_air(t = 20.0, v = 10.0) => wind_chill_f_or_air(t, v);
        wind_chill_c(t = -5.0, v = 20.0) => wind_chill_c(t, v);
        wind_chill_c_or_air(t = -5.0, v = 20.0) => wind_chill_c_or_air(t, v);
        humidex(t = 30.0, d = 20.0) => humidex(t, d);
        humidex_from_rh(t = 30.0, h = 0.5) => humidex_from_rh(t, h);
        humidex_band(h = 30.0) => Ok::<_, ()>(humidex_band(h));
    }
}

#[test]
fn process_functions() {
    use ricemath_psychro::process::*;
    sweeps! {
        mix_streams(m1 = 1.0, t1 = 25.0, w1 = 0.01, m2 = 2.0, t2 = 15.0, w2 = 0.008, p = 101_325.0)
            => mix_streams(m1, t1, w1, m2, t2, w2, p);
        mix_fraction_for_temperature(t1 = 25.0, w1 = 0.01, t2 = 15.0, w2 = 0.008, tt = 20.0, p = 101_325.0)
            => mix_fraction_for_temperature(t1, w1, t2, w2, tt, p);
        mix_fraction_for_humidity(w1 = 0.01, w2 = 0.008, wt = 0.009) => mix_fraction_for_humidity(w1, w2, wt);
        sensible_heat(m = 1.0, ti = 25.0, to = 15.0, w = 0.01, p = 101_325.0) => sensible_heat(m, ti, to, w, p);
        coil_loads(m = 1.0, ti = 28.0, wi = 0.012, to = 14.0, wo = 0.009, tc = 12.0)
            => coil_loads(m, ti, wi, to, wo, tc);
        humidify_steam(m = 1.0, ti = 20.0, wi = 0.005, s = 0.001, h = 2.7e6, p = 101_325.0)
            => humidify_steam(m, ti, wi, s, h, p);
        humidify_adiabatic(ti = 25.0, wi = 0.005, e = 0.8, p = 101_325.0) => humidify_adiabatic(ti, wi, e, p);
        coil_bypass(ti = 28.0, wi = 0.012, ta = 8.0, bf = 0.2, p = 101_325.0) => coil_bypass(ti, wi, ta, bf, p);
        bypass_factor_of(hi = 60_000.0, ho = 40_000.0, ha = 20_000.0) => bypass_factor_of(hi, ho, ha);
        dry_air_mass_flow(v = 1.0, t = 25.0, w = 0.01, p = 101_325.0) => dry_air_mass_flow(v, t, w, p);
    }
}

#[test]
fn whole_task_functions() {
    use ricemath_psychro::whole_task::{AirInput, air_state};
    let forms: [fn(f64) -> AirInput; 3] = [
        AirInput::RelativeHumidity,
        AirInput::DewPoint,
        AirInput::WetBulb,
    ];
    let seconds = [0.5, 15.0, 20.0];
    for (form, second) in forms.into_iter().zip(seconds) {
        sweep("air_state", [25.0, second, 101_325.0], |[t, s, p]| {
            air_state(t, form(s), p)
        });
    }
}

// not here: batch_kernel: takes no argument and gives a name text.
// not here: as_str: a method of ErrorKind with no number argument.
// not here: Error, ErrorKind: types with no number argument.

#[test]
fn lists_of_wrong_length_give_an_error() {
    use ricemath_psychro::batch::{Units, hum_ratio_from_vap_pres};
    let mut none: [Result<f64, Error>; 0] = [];
    let empty = catch_unwind(AssertUnwindSafe(|| {
        hum_ratio_from_vap_pres(Units::Si, &[], &[], &mut none)
    }))
    .expect("panic on empty lists");
    assert!(empty.is_ok(), "empty lists fail");
    let mut out = [Ok(0.0); 2];
    let r = catch_unwind(AssertUnwindSafe(|| {
        hum_ratio_from_vap_pres(
            Units::Si,
            &[1500.0, 1600.0, 1700.0],
            &[101_325.0, 101_325.0],
            &mut out,
        )
    }))
    .expect("panic on lists of wrong length");
    assert!(r.is_err(), "a list of wrong length was accepted");
}
