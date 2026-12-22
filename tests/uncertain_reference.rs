//! Replay of `tests/data/uncertain_reference.tsv`: the gradients and the standard deviations of
//! the `_propagate` functions agree with the 50-digit reference of
//! `tools/oracle/uncertain_reference.py`. The tolerance is a relative 1e-9 for the f64 forms (the
//! reference error is about 1e-20; the exact derivatives of the crate are evaluated in f64, so
//! 1e-9 is a safe margin for the ill-conditioned partial derivatives of the wet bulb and the dew
//! point, which are implicit derivatives).
use ricemath_psychro::{ip, si};

const TOL: f64 = 1e-9;

macro_rules! runner {
    ($fname:ident, $m:ident, [$(($prop:ident, $n:literal)),* $(,)?]) => {
        fn $fname(name: &str, v: &[f64], sd: &[f64]) -> Option<(f64, Vec<f64>)> {
            match name {
                $(n if n == stringify!($prop).trim_end_matches("_propagate") => {
                    let v: [f64; $n] = v.try_into().ok()?;
                    let s: [f64; $n] = sd.try_into().ok()?;
                    let p = $m::$prop(&v, &s, None).ok()?;
                    Some((p.output.std_dev, p.gradient.to_vec()))
                })*
                _ => None,
            }
        }
    };
}

runner!(
    run_si,
    si,
    [
        (degree_of_saturation_propagate, 3),
        (dry_air_density_propagate, 2),
        (dry_air_enthalpy_propagate, 1),
        (dry_air_volume_propagate, 2),
        (hum_ratio_from_enthalpy_and_t_dry_bulb_propagate, 2),
        (hum_ratio_from_rel_hum_propagate, 3),
        (hum_ratio_from_specific_hum_propagate, 1),
        (hum_ratio_from_t_dew_point_propagate, 2),
        (hum_ratio_from_t_wet_bulb_propagate, 3),
        (hum_ratio_from_vap_pres_propagate, 2),
        (moist_air_density_propagate, 3),
        (moist_air_enthalpy_propagate, 2),
        (moist_air_volume_propagate, 3),
        (rel_hum_from_hum_ratio_propagate, 3),
        (rel_hum_from_t_dew_point_propagate, 2),
        (rel_hum_from_t_wet_bulb_propagate, 3),
        (rel_hum_from_vap_pres_propagate, 2),
        (sat_air_enthalpy_propagate, 2),
        (sat_hum_ratio_propagate, 2),
        (sat_vap_pres_propagate, 1),
        (sea_level_pressure_propagate, 3),
        (specific_hum_from_hum_ratio_propagate, 1),
        (standard_atm_pressure_propagate, 1),
        (standard_atm_temperature_propagate, 1),
        (station_pressure_propagate, 3),
        (t_dew_point_from_hum_ratio_propagate, 3),
        (t_dew_point_from_rel_hum_propagate, 2),
        (t_dew_point_from_t_wet_bulb_propagate, 3),
        (t_dew_point_from_vap_pres_propagate, 2),
        (t_dry_bulb_from_enthalpy_and_hum_ratio_propagate, 2),
        (t_dry_bulb_from_moist_air_volume_and_hum_ratio_propagate, 3),
        (t_wet_bulb_from_hum_ratio_propagate, 3),
        (t_wet_bulb_from_rel_hum_propagate, 3),
        (t_wet_bulb_from_t_dew_point_propagate, 3),
        (vap_pres_from_hum_ratio_propagate, 2),
        (vap_pres_from_rel_hum_propagate, 2),
        (vap_pres_from_t_dew_point_propagate, 1),
        (vapor_pressure_deficit_propagate, 3),
        (t_celsius_from_t_kelvin_propagate, 1),
        (t_kelvin_from_t_celsius_propagate, 1),
    ]
);
runner!(
    run_ip,
    ip,
    [
        (degree_of_saturation_propagate, 3),
        (dry_air_density_propagate, 2),
        (dry_air_enthalpy_propagate, 1),
        (dry_air_volume_propagate, 2),
        (hum_ratio_from_enthalpy_and_t_dry_bulb_propagate, 2),
        (hum_ratio_from_rel_hum_propagate, 3),
        (hum_ratio_from_specific_hum_propagate, 1),
        (hum_ratio_from_t_dew_point_propagate, 2),
        (hum_ratio_from_t_wet_bulb_propagate, 3),
        (hum_ratio_from_vap_pres_propagate, 2),
        (moist_air_density_propagate, 3),
        (moist_air_enthalpy_propagate, 2),
        (moist_air_volume_propagate, 3),
        (rel_hum_from_hum_ratio_propagate, 3),
        (rel_hum_from_t_dew_point_propagate, 2),
        (rel_hum_from_t_wet_bulb_propagate, 3),
        (rel_hum_from_vap_pres_propagate, 2),
        (sat_air_enthalpy_propagate, 2),
        (sat_hum_ratio_propagate, 2),
        (sat_vap_pres_propagate, 1),
        (sea_level_pressure_propagate, 3),
        (specific_hum_from_hum_ratio_propagate, 1),
        (standard_atm_pressure_propagate, 1),
        (standard_atm_temperature_propagate, 1),
        (station_pressure_propagate, 3),
        (t_dew_point_from_hum_ratio_propagate, 3),
        (t_dew_point_from_rel_hum_propagate, 2),
        (t_dew_point_from_t_wet_bulb_propagate, 3),
        (t_dew_point_from_vap_pres_propagate, 2),
        (t_dry_bulb_from_enthalpy_and_hum_ratio_propagate, 2),
        (t_dry_bulb_from_moist_air_volume_and_hum_ratio_propagate, 3),
        (t_wet_bulb_from_hum_ratio_propagate, 3),
        (t_wet_bulb_from_rel_hum_propagate, 3),
        (t_wet_bulb_from_t_dew_point_propagate, 3),
        (vap_pres_from_hum_ratio_propagate, 2),
        (vap_pres_from_rel_hum_propagate, 2),
        (vap_pres_from_t_dew_point_propagate, 1),
        (vapor_pressure_deficit_propagate, 3),
        (t_fahrenheit_from_t_rankine_propagate, 1),
        (t_rankine_from_t_fahrenheit_propagate, 1),
    ]
);

macro_rules! calc_runner {
    ($fname:ident, $m:ident) => {
        fn $fname(name: &str, field: &str, v: &[f64], sd: &[f64]) -> Option<(f64, Vec<f64>)> {
            let v: [f64; 3] = v.try_into().ok()?;
            let s: [f64; 3] = sd.try_into().ok()?;
            let p = match name {
                "calc_from_rel_hum" => $m::calc_from_rel_hum_propagate(&v, &s, None),
                "calc_from_t_dew_point" => $m::calc_from_t_dew_point_propagate(&v, &s, None),
                _ => $m::calc_from_t_wet_bulb_propagate(&v, &s, None),
            }
            .ok()?;
            let st = &p.state;
            let (k, f) = match field {
                "hum_ratio" => (0, st.hum_ratio),
                "t_wet_bulb" => (1, st.t_wet_bulb),
                "t_dew_point" => (2, st.t_dew_point),
                "rel_hum" => (3, st.rel_hum),
                "vap_pres" => (4, st.vap_pres),
                "moist_air_enthalpy" => (5, st.moist_air_enthalpy),
                "moist_air_volume" => (6, st.moist_air_volume),
                _ => (7, st.degree_of_saturation),
            };
            Some((f.ok()?.std_dev, p.gradient[k].to_vec()))
        }
    };
}
calc_runner!(calc_si, si);
calc_runner!(calc_ip, ip);

#[test]
fn replay_matches_the_mpmath_reference() {
    let text = include_str!("data/uncertain_reference.tsv");
    let (mut rows, mut worst) = (0, 0.0_f64);
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let c: Vec<&str> = line.split('\t').collect();
        let x: Vec<f64> = c[3].split(',').map(|t| t.parse().unwrap()).collect();
        let g: Vec<f64> = c[4].split(',').map(|t| t.parse().unwrap()).collect();
        let sd: Vec<f64> = x
            .iter()
            .map(|v| if *v == 0.0 { 1e-4 } else { 1e-4 * v.abs() })
            .collect();
        let want_std = g
            .iter()
            .zip(&sd)
            .map(|(g, u)| (g * u).powi(2))
            .sum::<f64>()
            .sqrt();
        let got = if c[1].starts_with("calc_from_") {
            if c[0] == "si" {
                calc_si(c[1], c[2], &x, &sd)
            } else {
                calc_ip(c[1], c[2], &x, &sd)
            }
        } else if c[0] == "si" {
            run_si(c[1], &x, &sd)
        } else {
            run_ip(c[1], &x, &sd)
        };
        let (std, grad) = got.unwrap_or_else(|| panic!("no result for {line}"));
        // A derivative counts by its share of the standard deviation: a component with a share
        // of less than 1e-6 is compared to that share only (it may be an exact 0 in the
        // reference and a rounding error of 1e-16 in the result).
        for (i, (a, b)) in grad.iter().zip(&g).enumerate() {
            let share = (b * sd[i]).abs() / want_std.max(1e-300);
            let err = if share >= 1e-6 {
                (a - b).abs() / b.abs()
            } else {
                (a - b).abs() * sd[i] / want_std.max(1e-300)
            };
            worst = worst.max(err);
            assert!(err <= TOL, "{line}: d[{i}] = {a}, reference {b}");
        }
        let err = (std - want_std).abs() / want_std.max(1e-300);
        assert!(
            err <= TOL || want_std == 0.0,
            "{line}: std_dev {std}, reference {want_std}"
        );
        rows += 1;
    }
    assert!(rows > 300, "rows: {rows}");
    eprintln!("rows {rows}, worst relative error {worst:e}");
}
