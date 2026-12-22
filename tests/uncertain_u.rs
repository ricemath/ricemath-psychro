//! Numbers with an uncertainty: the `_u` and `_propagate` functions.
//!
//! Given/When/Then checks of the rules of the row: bits of the value, exact input, corners and
//! jumps at the seams, `near_limit`, bad standard deviations and correlation matrices, `f32`.
//! The Monte Carlo runs use a fixed seed and the plain functions.
use ricemath_psychro::{Measured, UncertainError, ip, ip32, si, si32};

type Fallible<T = ()> = Result<T, String>;

/// A small fixed-seed generator of normal numbers (xorshift and Box-Muller).
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(1)) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

fn mc_std(n: usize, mut sample: impl FnMut(&mut Rng) -> Option<f64>) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut s, mut s2, mut k) = (0.0, 0.0, 0.0);
    for _ in 0..n {
        if let Some(y) = sample(&mut rng) {
            s += y;
            s2 += y * y;
            k += 1.0;
        }
    }
    let mean = s / k;
    (s2 / k - mean * mean).max(0.0).sqrt()
}

#[test]
fn value_bits_equal_the_plain_result_and_exact_inputs_give_zero() -> Fallible {
    let t = Measured::new(25.0, 0.2).map_err(|e| e.to_string())?;
    let rh = Measured::new(0.5, 0.02).map_err(|e| e.to_string())?;
    let p = Measured::new(101_325.0, 100.0).map_err(|e| e.to_string())?;
    let u = si::t_wet_bulb_from_rel_hum_u(t, rh, p).map_err(|e| e.to_string())?;
    assert_eq!(
        u.value.to_bits(),
        si::t_wet_bulb_from_rel_hum(25.0, 0.5, 101_325.0)
            .map_err(|e| e.to_string())?
            .to_bits()
    );
    assert!(u.std_dev > 0.0 && u.warning.is_none());
    let e = si::t_wet_bulb_from_rel_hum_u(
        Measured::exact(25.0),
        Measured::exact(0.5),
        Measured::exact(101_325.0),
    )
    .map_err(|e| e.to_string())?;
    assert_eq!(e.std_dev, 0.0);
    let st = ip::moist_air_enthalpy_u(Measured::exact(77.0), Measured::exact(0.01))
        .map_err(|e| e.to_string())?;
    assert_eq!(
        (st.std_dev, st.value.to_bits()),
        (
            0.0,
            ip::moist_air_enthalpy(77.0, 0.01)
                .map_err(|e| e.to_string())?
                .to_bits()
        )
    );
    Ok(())
}

#[test]
fn f32_forms_round_once_and_keep_the_plain_bits() -> Fallible {
    let t = Measured::new(25.0_f32, 0.2).map_err(|e| e.to_string())?;
    let u = si32::sat_vap_pres_u(t).map_err(|e| e.to_string())?;
    assert_eq!(
        u.value.to_bits(),
        si32::sat_vap_pres(25.0)
            .map_err(|e| e.to_string())?
            .to_bits()
    );
    let d = si::sat_vap_pres_u(
        Measured::new(f64::from(25.0_f32), f64::from(0.2_f32)).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    assert_eq!(
        u.std_dev,
        <f32 as ricemath_psychro::Real>::from_f64(d.std_dev)
    );
    let w = ip32::sat_hum_ratio_u(
        Measured::new(77.0, 0.5).map_err(|e| e.to_string())?,
        Measured::exact(14.696),
    )
    .map_err(|e| e.to_string())?;
    assert!(w.std_dev > 0.0);
    Ok(())
}

#[test]
fn a_bad_std_dev_gives_an_error_that_names_std_dev() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let e = Measured::new(1.0, bad).unwrap_err();
        assert!(e.to_string().contains("std_dev"), "{e}");
    }
    let e = si::sat_vap_pres_propagate(&[25.0], &[f64::NAN], None).unwrap_err();
    assert!(matches!(
        e,
        UncertainError::BadStdDev {
            input: "t_dry_bulb"
        }
    ));
    assert!(e.to_string().contains("std_dev"));
}

#[test]
fn a_bad_correlation_matrix_is_refused() {
    let v = [25.0, 0.5];
    let s = [0.2, 0.02];
    let ok = [[1.0, 0.5], [0.5, 1.0]];
    assert!(si::vap_pres_from_rel_hum_propagate(&v, &s, Some(&ok)).is_ok());
    for bad in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[1.0, 0.0], [0.0, 2.0]],
        [[1.0, 1.5], [1.5, 1.0]],
        [[1.0, f64::NAN], [0.5, 1.0]],
        [[1.0, 0.5], [f64::NAN, 1.0]],
    ] {
        let e = si::vap_pres_from_rel_hum_propagate(&v, &s, Some(&bad)).unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }), "{e}");
    }
    let v3 = [25.0, 0.5, 101_325.0];
    let s3 = [0.2, 0.02, 10.0];
    let not_psd = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    assert!(si::hum_ratio_from_rel_hum_propagate(&v3, &s3, Some(&not_psd)).is_err());
}

#[test]
fn the_variance_uses_the_correlation_matrix() -> Fallible {
    // vap_pres = rh * pws(t): the gradient is (rh pws', pws).
    let (v, s) = ([25.0, 0.5], [0.2, 0.02]);
    let a = si::vap_pres_from_rel_hum_propagate(&v, &s, None).map_err(|e| e.to_string())?;
    let r = [[1.0, 1.0], [1.0, 1.0]];
    let b = si::vap_pres_from_rel_hum_propagate(&v, &s, Some(&r)).map_err(|e| e.to_string())?;
    let g = a.gradient;
    let var_a = (g[0] * s[0]).powi(2) + (g[1] * s[1]).powi(2);
    let var_b = (g[0] * s[0] + g[1] * s[1]).powi(2);
    assert!((a.output.std_dev - var_a.sqrt()).abs() < 1e-12 * var_a.sqrt());
    assert!((b.output.std_dev - var_b.sqrt()).abs() < 1e-12 * var_b.sqrt());
    Ok(())
}

#[test]
fn derivatives_agree_with_a_central_difference() -> Fallible {
    let v = [30.0, 0.4, 101_325.0];
    let p = si::t_wet_bulb_from_rel_hum_propagate(&v, &[0.1, 0.01, 10.0], None)
        .map_err(|e| e.to_string())?;
    for i in 0..3 {
        let h = [1e-5, 1e-7, 1e-2][i];
        let (mut up, mut dn) = (v, v);
        up[i] += h;
        dn[i] -= h;
        let fd = (si::t_wet_bulb_from_rel_hum(up[0], up[1], up[2]).map_err(|e| e.to_string())?
            - si::t_wet_bulb_from_rel_hum(dn[0], dn[1], dn[2]).map_err(|e| e.to_string())?)
            / (2.0 * h);
        assert!(
            (p.gradient[i] - fd).abs() <= 1e-5 * fd.abs().max(1e-9),
            "{i}: {} {fd}",
            p.gradient[i]
        );
    }
    Ok(())
}

#[test]
fn corner_at_the_triple_point_is_not_below_the_monte_carlo_result() -> Fallible {
    for (nominal, sd) in [(0.0, 0.05), (0.01, 0.05), (0.02, 0.03), (-0.04, 0.03)] {
        let u = si::sat_vap_pres_u(Measured::new(nominal, sd).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let mc = mc_std(200_000, |r| {
            si::sat_vap_pres(nominal + sd * r.normal()).ok()
        });
        assert!(u.std_dev >= 0.99 * mc, "{nominal}: {} < {mc}", u.std_dev);
        assert_eq!(
            u.warning.map(|w| w.kind),
            Some(ricemath_psychro::WarningKind::NearLimit)
        );
    }
    // IP: the same seam.
    let u = ip::sat_vap_pres_u(Measured::new(32.018, 0.1).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let mc = mc_std(200_000, |r| {
        ip::sat_vap_pres(32.018 + 0.1 * r.normal()).ok()
    });
    assert!(u.std_dev >= 0.99 * mc && u.warning.is_some());
    // Far from the seam there is no warning.
    assert!(
        si::sat_vap_pres_u(Measured::new(20.0, 0.05).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?
            .warning
            .is_none()
    );
    Ok(())
}

#[test]
fn corner_with_linked_inputs_never_mixes_slopes() -> Fallible {
    // rel_hum_from_t_dew_point at the triple point, dew point and dry bulb linked.
    let (v, s) = ([0.01, 0.01], [0.04, 0.04]);
    let r = [[1.0, 0.9], [0.9, 1.0]];
    let u = si::rel_hum_from_t_dew_point_propagate(&v, &s, Some(&r))
        .map_err(|e| e.to_string())?
        .output;
    let mc = mc_std(200_000, |g| {
        let (a, b) = (g.normal(), g.normal());
        let (x, y) = (a, 0.9 * a + (1.0 - 0.81_f64).sqrt() * b);
        si::rel_hum_from_t_dew_point(0.01 + 0.04 * x, 0.01 + 0.04 * y).ok()
    });
    assert!(u.std_dev >= 0.99 * mc, "{} < {mc}", u.std_dev);
    Ok(())
}

#[test]
fn dew_point_limited_to_the_dry_bulb_is_a_corner_with_a_warning() -> Fallible {
    let u = si::t_dew_point_from_rel_hum_u(
        Measured::new(20.0, 0.1).map_err(|e| e.to_string())?,
        Measured::new(1.0, 0.01).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mc = mc_std(100_000, |r| {
        si::t_dew_point_from_rel_hum(20.0 + 0.1 * r.normal(), (1.0 + 0.01 * r.normal()).min(1.0))
            .ok()
    });
    assert!(u.std_dev >= 0.99 * mc, "{} < {mc}", u.std_dev);
    assert!(u.warning.is_some());
    Ok(())
}

#[test]
fn humidity_ratio_floor_keeps_the_slope_without_the_floor() -> Fallible {
    let u =
        si::specific_hum_from_hum_ratio_u(Measured::new(1e-7, 2e-8).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    assert!(u.std_dev > 0.0 && u.warning.is_some());
    let below =
        si::specific_hum_from_hum_ratio_u(Measured::new(0.0, 2e-8).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    assert!(below.std_dev > 0.0);
    Ok(())
}

#[test]
fn wet_bulb_equation_at_freezing_is_a_jump() -> Fallible {
    // One output: an error.
    let e = si::hum_ratio_from_t_wet_bulb_u(
        Measured::new(2.0, 0.1).map_err(|e| e.to_string())?,
        Measured::new(0.05, 0.1).map_err(|e| e.to_string())?,
        Measured::exact(101_325.0),
    );
    assert!(
        matches!(e, Err(UncertainError::Unavailable(_))),
        "{e:.map_err(|e| e.to_string())?}"
    );
    // Far from freezing: fine.
    assert!(
        si::hum_ratio_from_t_wet_bulb_u(
            Measured::new(20.0, 0.1).map_err(|e| e.to_string())?,
            Measured::new(10.0, 0.1).map_err(|e| e.to_string())?,
            Measured::exact(101_325.0)
        )
        .is_ok()
    );
    // Linked inputs, several inputs uncertain.
    let r = [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let e =
        si::hum_ratio_from_t_wet_bulb_propagate(&[2.0, 0.0, 101_325.0], &[0.1, 0.1, 5.0], Some(&r));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    Ok(())
}

#[test]
fn humidity_ratio_in_the_two_wet_bulb_band_loses_only_the_wet_bulb() -> Fallible {
    // At 2 degC and 101325 Pa the band is 0.002965 to 0.003059; rel_hum 0.69 gives about 0.0030.
    for (rh, sd) in [(0.69, 0.01), (0.69, 0.001)] {
        let s = si::calc_from_rel_hum_u(
            Measured::new(2.0, 0.05).map_err(|e| e.to_string())?,
            Measured::new(rh, sd).map_err(|e| e.to_string())?,
            Measured::exact(101_325.0),
        )
        .map_err(|e| e.to_string())?;
        let plain = si::calc_from_rel_hum(2.0, rh, 101_325.0).map_err(|e| e.to_string())?;
        assert!(s.t_wet_bulb.is_err());
        for f in [
            s.hum_ratio,
            s.t_dew_point,
            s.rel_hum,
            s.vap_pres,
            s.moist_air_enthalpy,
        ] {
            assert!(f.is_ok());
        }
        assert_eq!(
            s.hum_ratio.map_err(|e| e.to_string())?.value.to_bits(),
            plain.hum_ratio.to_bits()
        );
    }
    let one = si::t_wet_bulb_from_rel_hum_u(
        Measured::new(2.0, 0.05).map_err(|e| e.to_string())?,
        Measured::new(0.69, 0.01).map_err(|e| e.to_string())?,
        Measured::exact(101_325.0),
    );
    assert!(matches!(one, Err(UncertainError::Unavailable(_))));
    // Outside the band by more than 2 standard deviations the wet bulb is available.
    let ok = si::calc_from_rel_hum_u(
        Measured::new(2.0, 0.05).map_err(|e| e.to_string())?,
        Measured::new(0.5, 0.005).map_err(|e| e.to_string())?,
        Measured::exact(101_325.0),
    )
    .map_err(|e| e.to_string())?;
    assert!(ok.t_wet_bulb.is_ok());
    // The same for the dew point input.
    let d = si::calc_from_t_dew_point_u(
        Measured::new(2.0, 0.05).map_err(|e| e.to_string())?,
        Measured::new(
            si::t_dew_point_from_hum_ratio(2.0, 0.003, 101_325.0).map_err(|e| e.to_string())?,
            0.1,
        )
        .map_err(|e| e.to_string())?,
        Measured::exact(101_325.0),
    )
    .map_err(|e| e.to_string())?;
    assert!(d.t_wet_bulb.is_err() && d.rel_hum.is_ok());
    Ok(())
}

#[test]
fn near_limit_names_the_input_for_each_input_with_a_range() -> Fallible {
    let w = si::sat_vap_pres_u(Measured::new(199.0, 0.6).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?
        .warning;
    assert_eq!(w.map(|w| w.input), Some("t_dry_bulb"));
    let w = si::vap_pres_from_rel_hum_u(
        Measured::new(20.0, 0.1).map_err(|e| e.to_string())?,
        Measured::new(0.99, 0.01).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?
    .warning;
    assert_eq!(w.map(|w| w.input), Some("rel_hum"));
    let w = si::dry_air_density_u(
        Measured::new(20.0, 0.1).map_err(|e| e.to_string())?,
        Measured::new(101_325.0, 60_000.0).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?
    .warning;
    assert_eq!(w.map(|w| w.input), Some("pressure"));
    let w = si::moist_air_enthalpy_u(
        Measured::new(20.0, 0.1).map_err(|e| e.to_string())?,
        Measured::new(0.001, 0.0006).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?
    .warning;
    assert_eq!(w.map(|w| w.input), Some("hum_ratio"));
    let w = si::vap_pres_from_t_dew_point_u(Measured::new(-99.0, 0.6).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?
        .warning;
    assert_eq!(w.map(|w| w.input), Some("t_dew_point"));
    let shown = si::sat_vap_pres_u(Measured::new(199.0, 0.6).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?
        .to_string();
    assert!(
        shown.contains("near_limit") && shown.contains("t_dry_bulb"),
        "{shown}"
    );
    // A nominal value outside the range is an error, as in the plain call.
    let e = si::vap_pres_from_rel_hum_u(
        Measured::new(20.0, 0.1).map_err(|e| e.to_string())?,
        Measured::new(1.5, 0.1).map_err(|e| e.to_string())?,
    );
    assert!(matches!(e, Err(UncertainError::Plain(_))));
    assert_eq!(
        si::vap_pres_from_rel_hum(20.0, 1.5)
            .unwrap_err()
            .to_string(),
        match e {
            Err(UncertainError::Plain(p)) => p.to_string(),
            _ => String::new(),
        }
    );
    Ok(())
}

#[test]
fn monte_carlo_agrees_for_five_functions_one_with_linked_inputs() -> Fallible {
    let n = 200_000;
    // 1: moist air enthalpy (t, w)
    let u = si::moist_air_enthalpy_u(
        Measured::new(25.0, 0.5).map_err(|e| e.to_string())?,
        Measured::new(0.01, 0.001).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mc = mc_std(n, |r| {
        si::moist_air_enthalpy(25.0 + 0.5 * r.normal(), 0.01 + 0.001 * r.normal()).ok()
    });
    assert!((u.std_dev / mc - 1.0).abs() < 0.02, "{} {mc}", u.std_dev);
    // 2: relative humidity from the humidity ratio
    let u = si::rel_hum_from_hum_ratio_u(
        Measured::new(25.0, 0.5).map_err(|e| e.to_string())?,
        Measured::new(0.01, 0.0005).map_err(|e| e.to_string())?,
        Measured::new(101_325.0, 200.0).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mc = mc_std(n, |r| {
        si::rel_hum_from_hum_ratio(
            25.0 + 0.5 * r.normal(),
            0.01 + 0.0005 * r.normal(),
            101_325.0 + 200.0 * r.normal(),
        )
        .ok()
    });
    assert!((u.std_dev / mc - 1.0).abs() < 0.02, "{} {mc}", u.std_dev);
    // 3: dew point from relative humidity (a solver)
    let u = si::t_dew_point_from_rel_hum_u(
        Measured::new(25.0, 0.5).map_err(|e| e.to_string())?,
        Measured::new(0.5, 0.02).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mc = mc_std(n, |r| {
        si::t_dew_point_from_rel_hum(25.0 + 0.5 * r.normal(), 0.5 + 0.02 * r.normal()).ok()
    });
    assert!((u.std_dev / mc - 1.0).abs() < 0.02, "{} {mc}", u.std_dev);
    // 4: wet bulb from relative humidity (a solver)
    let u = si::t_wet_bulb_from_rel_hum_u(
        Measured::new(25.0, 0.5).map_err(|e| e.to_string())?,
        Measured::new(0.5, 0.02).map_err(|e| e.to_string())?,
        Measured::exact(101_325.0),
    )
    .map_err(|e| e.to_string())?;
    let mc = mc_std(n, |r| {
        si::t_wet_bulb_from_rel_hum(25.0 + 0.5 * r.normal(), 0.5 + 0.02 * r.normal(), 101_325.0)
            .ok()
    });
    assert!((u.std_dev / mc - 1.0).abs() < 0.02, "{} {mc}", u.std_dev);
    // 5: vapour pressure with linked temperature and relative humidity (correlation 0.8)
    let rho = 0.8_f64;
    let c = [[1.0, rho], [rho, 1.0]];
    let u = si::vap_pres_from_rel_hum_propagate(&[25.0, 0.5], &[0.5, 0.03], Some(&c))
        .map_err(|e| e.to_string())?
        .output;
    let mc = mc_std(n, |r| {
        let (a, b) = (r.normal(), r.normal());
        let y = rho * a + (1.0 - rho * rho).sqrt() * b;
        si::vap_pres_from_rel_hum(25.0 + 0.5 * a, 0.5 + 0.03 * y).ok()
    });
    assert!((u.std_dev / mc - 1.0).abs() < 0.02, "{} {mc}", u.std_dev);
    Ok(())
}
