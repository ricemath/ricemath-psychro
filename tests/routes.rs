//! Validation routes C (composition), L (limit) and P (property), as direct tests.
//!
//! Routes O, X, T, M, I and U are replayed from the fixture files in `fixtures_replay.rs`. The
//! tolerances of routes C and L come from the spec of each function (`validation`); the specs
//! define no property route, so the tolerances of the property tests below are the ones of the
//! physical statement itself (an ordering has no tolerance).

#[path = "common/all_used.rs"]
mod all_used;
mod common;

use common::{Args, args_of, call, load_spec, measure, read_rows};
use ricemath_psychro::{ip, si};
use std::path::PathBuf;

/// One output of a function, from a list of named inputs.
fn val(variant: &str, function: &str, inputs: &[(&str, f64)], output: &str) -> Option<f64> {
    let args: Args = inputs.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    call(variant, function, &args)?.ok()?.get(output).copied()
}

fn get(a: &Args, name: &str) -> f64 {
    a[name]
}

/// Named outputs that a composition gives.
type Parts = Vec<(String, f64)>;

/// The composition that a spec names for `function`: `(output name, value)` pairs, built from
/// other public functions only. `None` when a part returns an error.
fn composed(variant: &str, function: &str, a: &Args) -> Option<Parts> {
    match function {
        "calc_from_rel_hum" | "calc_from_t_dew_point" | "calc_from_t_wet_bulb" => {
            composed_bundle(variant, function, a)
        }
        _ => composed_saturation(variant, function, a)
            .or_else(|| composed_moisture(variant, function, a))
            .or_else(|| composed_dew_point(variant, function, a))
            .or_else(|| composed_wet_bulb(variant, function, a)),
    }
}

fn composed_saturation(variant: &str, function: &str, a: &Args) -> Option<Parts> {
    let t = a.get("t_dry_bulb").copied();
    let p = a.get("pressure").copied();
    let w = a.get("hum_ratio").copied();
    let one = |name: &str, x: Option<f64>| x.map(|x| vec![(name.to_string(), x)]);
    let tp = |t: f64, p: f64| [("t_dry_bulb", t), ("pressure", p)];
    let v = |f: &str, i: &[(&str, f64)], o: &str| val(variant, f, i, o);
    match function {
        "degree_of_saturation" => {
            let ws = v("sat_hum_ratio", &tp(t?, p?), "sat_hum_ratio")?;
            one(function, Some(w?.max(1e-7) / ws))
        }
        "moist_air_density" => {
            let wf = w?.max(1e-7);
            let vol = v(
                "moist_air_volume",
                &[("t_dry_bulb", t?), ("hum_ratio", wf), ("pressure", p?)],
                "moist_air_volume",
            )?;
            one(function, Some((1.0 + wf) / vol))
        }
        "sat_air_enthalpy" => {
            let ws = v("sat_hum_ratio", &tp(t?, p?), "sat_hum_ratio")?;
            one(
                function,
                v(
                    "moist_air_enthalpy",
                    &[("t_dry_bulb", t?), ("hum_ratio", ws)],
                    "moist_air_enthalpy",
                ),
            )
        }
        "sat_hum_ratio" => {
            let pws = v("sat_vap_pres", &[("t_dry_bulb", t?)], "sat_vap_pres")?;
            one(
                function,
                v(
                    "hum_ratio_from_vap_pres",
                    &[("vap_pres", pws), ("pressure", p?)],
                    "hum_ratio",
                ),
            )
        }
        "vapor_pressure_deficit" => {
            let pws = v("sat_vap_pres", &[("t_dry_bulb", t?)], "sat_vap_pres")?;
            let pw = v(
                "vap_pres_from_hum_ratio",
                &[("hum_ratio", w?), ("pressure", p?)],
                "vap_pres",
            )?;
            one(function, Some(pws - pw))
        }
        _ => None,
    }
}

fn composed_moisture(variant: &str, function: &str, a: &Args) -> Option<Parts> {
    let t = a.get("t_dry_bulb").copied();
    let p = a.get("pressure").copied();
    let w = a.get("hum_ratio").copied();
    let one = |name: &str, x: Option<f64>| x.map(|x| vec![(name.to_string(), x)]);
    let v = |f: &str, i: &[(&str, f64)], o: &str| val(variant, f, i, o);
    match function {
        "hum_ratio_from_rel_hum" => {
            let pw = v(
                "vap_pres_from_rel_hum",
                &[("t_dry_bulb", t?), ("rel_hum", get(a, "rel_hum"))],
                "vap_pres",
            )?;
            one(
                "hum_ratio",
                v(
                    "hum_ratio_from_vap_pres",
                    &[("vap_pres", pw), ("pressure", p?)],
                    "hum_ratio",
                ),
            )
        }
        "hum_ratio_from_t_dew_point" => {
            let pw = v(
                "sat_vap_pres",
                &[("t_dry_bulb", get(a, "t_dew_point"))],
                "sat_vap_pres",
            )?;
            one(
                "hum_ratio",
                v(
                    "hum_ratio_from_vap_pres",
                    &[("vap_pres", pw), ("pressure", p?)],
                    "hum_ratio",
                ),
            )
        }
        "rel_hum_from_hum_ratio" => {
            let pw = v(
                "vap_pres_from_hum_ratio",
                &[("hum_ratio", w?), ("pressure", p?)],
                "vap_pres",
            )?;
            one(
                "rel_hum",
                v(
                    "rel_hum_from_vap_pres",
                    &[("t_dry_bulb", t?), ("vap_pres", pw)],
                    "rel_hum",
                ),
            )
        }
        "rel_hum_from_t_wet_bulb" => {
            let w = v(
                "hum_ratio_from_t_wet_bulb",
                &[
                    ("t_dry_bulb", t?),
                    ("t_wet_bulb", get(a, "t_wet_bulb")),
                    ("pressure", p?),
                ],
                "hum_ratio",
            )?;
            one(
                "rel_hum",
                v(
                    "rel_hum_from_hum_ratio",
                    &[("t_dry_bulb", t?), ("hum_ratio", w), ("pressure", p?)],
                    "rel_hum",
                ),
            )
        }
        "vap_pres_from_t_dew_point" => one(
            "vap_pres",
            v(
                "sat_vap_pres",
                &[("t_dry_bulb", get(a, "t_dew_point"))],
                "sat_vap_pres",
            ),
        ),
        _ => None,
    }
}

fn composed_dew_point(variant: &str, function: &str, a: &Args) -> Option<Parts> {
    let t = a.get("t_dry_bulb").copied();
    let p = a.get("pressure").copied();
    let w = a.get("hum_ratio").copied();
    let one = |name: &str, x: Option<f64>| x.map(|x| vec![(name.to_string(), x)]);
    let v = |f: &str, i: &[(&str, f64)], o: &str| val(variant, f, i, o);
    match function {
        "t_dew_point_from_hum_ratio" => {
            let pw = v(
                "vap_pres_from_hum_ratio",
                &[("hum_ratio", w?), ("pressure", p?)],
                "vap_pres",
            )?;
            one(
                "t_dew_point",
                v(
                    "t_dew_point_from_vap_pres",
                    &[("t_dry_bulb", t?), ("vap_pres", pw)],
                    "t_dew_point",
                ),
            )
        }
        "t_dew_point_from_rel_hum" => {
            let pw = v(
                "vap_pres_from_rel_hum",
                &[("t_dry_bulb", t?), ("rel_hum", get(a, "rel_hum"))],
                "vap_pres",
            )?;
            one(
                "t_dew_point",
                v(
                    "t_dew_point_from_vap_pres",
                    &[("t_dry_bulb", t?), ("vap_pres", pw)],
                    "t_dew_point",
                ),
            )
        }
        "t_dew_point_from_t_wet_bulb" => {
            let w = v(
                "hum_ratio_from_t_wet_bulb",
                &[
                    ("t_dry_bulb", t?),
                    ("t_wet_bulb", get(a, "t_wet_bulb")),
                    ("pressure", p?),
                ],
                "hum_ratio",
            )?;
            one(
                "t_dew_point",
                v(
                    "t_dew_point_from_hum_ratio",
                    &[("t_dry_bulb", t?), ("hum_ratio", w), ("pressure", p?)],
                    "t_dew_point",
                ),
            )
        }
        _ => None,
    }
}

fn composed_wet_bulb(variant: &str, function: &str, a: &Args) -> Option<Parts> {
    let t = a.get("t_dry_bulb").copied();
    let p = a.get("pressure").copied();
    let one = |name: &str, x: Option<f64>| x.map(|x| vec![(name.to_string(), x)]);
    let v = |f: &str, i: &[(&str, f64)], o: &str| val(variant, f, i, o);
    match function {
        "t_wet_bulb_from_rel_hum" => {
            let w = v(
                "hum_ratio_from_rel_hum",
                &[
                    ("t_dry_bulb", t?),
                    ("rel_hum", get(a, "rel_hum")),
                    ("pressure", p?),
                ],
                "hum_ratio",
            )?;
            one(
                "t_wet_bulb",
                v(
                    "t_wet_bulb_from_hum_ratio",
                    &[("t_dry_bulb", t?), ("hum_ratio", w), ("pressure", p?)],
                    "t_wet_bulb",
                ),
            )
        }
        "t_wet_bulb_from_t_dew_point" => {
            let w = v(
                "hum_ratio_from_t_dew_point",
                &[("t_dew_point", get(a, "t_dew_point")), ("pressure", p?)],
                "hum_ratio",
            )?;
            one(
                "t_wet_bulb",
                v(
                    "t_wet_bulb_from_hum_ratio",
                    &[("t_dry_bulb", t?), ("hum_ratio", w), ("pressure", p?)],
                    "t_wet_bulb",
                ),
            )
        }
        _ => None,
    }
}

/// The humidity ratio from the moisture input of a bundle.
fn bundle_hum_ratio(variant: &str, function: &str, a: &Args, t: f64, p: f64) -> Option<f64> {
    let v = |f: &str, i: &[(&str, f64)], o: &str| val(variant, f, i, o);
    let w = match function {
        "calc_from_rel_hum" => v(
            "hum_ratio_from_rel_hum",
            &[
                ("t_dry_bulb", t),
                ("rel_hum", get(a, "rel_hum")),
                ("pressure", p),
            ],
            "hum_ratio",
        )?,
        "calc_from_t_dew_point" => v(
            "hum_ratio_from_t_dew_point",
            &[("t_dew_point", get(a, "t_dew_point")), ("pressure", p)],
            "hum_ratio",
        )?,
        _ => v(
            "hum_ratio_from_t_wet_bulb",
            &[
                ("t_dry_bulb", t),
                ("t_wet_bulb", get(a, "t_wet_bulb")),
                ("pressure", p),
            ],
            "hum_ratio",
        )?,
    };
    Some(w)
}

/// The solver outputs of a bundle: those that are not its moisture input.
fn bundle_solved(variant: &str, function: &str, twp: &[(&str, f64)]) -> Option<Parts> {
    let v = |f: &str, i: &[(&str, f64)], o: &str| val(variant, f, i, o);
    let mut out = Vec::new();
    if function != "calc_from_t_wet_bulb" {
        out.push((
            "t_wet_bulb".to_string(),
            v("t_wet_bulb_from_hum_ratio", twp, "t_wet_bulb")?,
        ));
    }
    if function != "calc_from_t_dew_point" {
        out.push((
            "t_dew_point".to_string(),
            v("t_dew_point_from_hum_ratio", twp, "t_dew_point")?,
        ));
    }
    if function != "calc_from_rel_hum" {
        out.push((
            "rel_hum".to_string(),
            v("rel_hum_from_hum_ratio", twp, "rel_hum")?,
        ));
    }
    Some(out)
}

fn composed_bundle(variant: &str, function: &str, a: &Args) -> Option<Parts> {
    let t = a.get("t_dry_bulb").copied()?;
    let p = a.get("pressure").copied()?;
    let v = |f: &str, i: &[(&str, f64)], o: &str| val(variant, f, i, o);
    let w = bundle_hum_ratio(variant, function, a, t, p)?;
    let twp = [("t_dry_bulb", t), ("hum_ratio", w), ("pressure", p)];
    let mut out = vec![
        ("hum_ratio".to_string(), w),
        (
            "vap_pres".to_string(),
            v(
                "vap_pres_from_hum_ratio",
                &[("hum_ratio", w), ("pressure", p)],
                "vap_pres",
            )?,
        ),
        (
            "moist_air_enthalpy".to_string(),
            v(
                "moist_air_enthalpy",
                &[("t_dry_bulb", t), ("hum_ratio", w)],
                "moist_air_enthalpy",
            )?,
        ),
        (
            "moist_air_volume".to_string(),
            v("moist_air_volume", &twp, "moist_air_volume")?,
        ),
        (
            "degree_of_saturation".to_string(),
            v("degree_of_saturation", &twp, "degree_of_saturation")?,
        ),
    ];
    out.extend(bundle_solved(variant, function, &twp)?);
    Some(out)
}

fn oracle_rows(function: &str) -> Vec<serde_json::Value> {
    let path: PathBuf = common::fixture_dir()
        .join("oracle")
        .join(format!("{function}.jsonl"));
    read_rows(&path)
}

#[test]
fn route_c_composites_equal_the_combination_of_their_parts() {
    let mut functions = 0;
    let mut compared = 0;
    for name in common::spec_names() {
        let spec = load_spec(&name);
        let Some(&tol) = spec.tol.get("C") else {
            continue;
        };
        functions += 1;
        for row in oracle_rows(&name) {
            if row["route"] != "O" || row.get("error").is_some() {
                continue;
            }
            let variant = row["variant"].as_str().expect("variant");
            let args = args_of(&row["inputs"]);
            let got = call(variant, &name, &args)
                .expect("function")
                .expect("fixture row without error");
            let parts = composed(variant, &name, &args)
                .unwrap_or_else(|| panic!("{}: no composition for {name}", row["id"]));
            let none: [(String, f64); 0] = [];
            assert_ne!(parts, none);
            for (output, want) in parts {
                let have = got[&output];
                let e = measure(&spec, variant, &output, have, want);
                assert!(
                    e <= tol,
                    "{}: `{output}` is {have:e}, composition gives {want:e}, error {e:e} above {tol:e}",
                    row["id"]
                );
                compared += 1;
            }
        }
    }
    // 3 bundles and 15 composites or closed functions that name route C.
    assert_eq!(functions, 18, "the specs that name route C");
    assert!(compared > 1500, "only {compared} values compared");
}

/// One state of route L, and the check of one limit there.
struct Limit {
    variant: &'static str,
    t: f64,
    p: f64,
}

#[test]
fn limit_assertions_reject_wrong_quantity_floors_and_solver_scaling() {
    for variant in ["si", "ip"] {
        let limit = Limit {
            variant,
            t: 25.0,
            p: 101_325.0,
        };
        for (function, want, factor) in [
            ("vap_pres_from_rel_hum", 1e-6, 0.5),
            ("hum_ratio_from_t_wet_bulb", 0.0, 0.5),
            ("t_dew_point_from_vap_pres", 100.0, 4.0),
        ] {
            let tol = load_spec(function).tol["L"];
            assert!(
                std::panic::catch_unwind(|| {
                    limit.near(
                        function,
                        want + factor * tol,
                        want,
                        "audit negative control",
                    );
                })
                .is_err(),
                "{variant}/{function}: accepts error outside route L"
            );
        }
    }
}

impl Limit {
    /// The value of `function` for these inputs; the state must have one.
    fn value(&self, function: &str, inputs: &[(&str, f64)], output: &str) -> f64 {
        val(self.variant, function, inputs, output).unwrap()
    }

    /// `got` equals `want` within the route L tolerance of `function`.
    fn near(&self, function: &str, got: f64, want: f64, what: &str) {
        let spec = load_spec(function);
        let tol = spec.tol["L"];
        let Limit { variant, t, p } = self;
        let output = spec.raw["variants"][variant]["outputs"][0]["name"]
            .as_str()
            .expect("scalar output");
        let error = measure(&spec, variant, output, got, want);
        assert!(
            error <= tol,
            "{variant} t={t} p={p}: {what}: {got:e} vs {want:e}"
        );
    }

    /// Relative humidity 1 gives the saturation pressure; 0 gives 0.
    fn vapour_pressure(&self, pws: f64) {
        let f = "vap_pres_from_rel_hum";
        let pw = self.value(f, &[("t_dry_bulb", self.t), ("rel_hum", 1.0)], "vap_pres");
        self.near(f, pw, pws, "vap_pres at rel_hum 1");
        let pw0 = self.value(f, &[("t_dry_bulb", self.t), ("rel_hum", 0.0)], "vap_pres");
        assert_eq!(pw0, 0.0);
    }

    /// The limits of saturated air. `liquid`: the state is at or above freezing.
    fn saturated_air(&self, ws: f64, pws: f64, liquid: bool) {
        let (t, p) = (self.t, self.p);
        let saturated = [("t_dry_bulb", t), ("hum_ratio", ws), ("pressure", p)];
        // Equation 35 (below freezing) is not exact at wet bulb = dry bulb: liquid-water states only.
        if liquid {
            // Wet bulb equal to dry bulb is saturated air; the dew point of saturated air is the dry bulb.
            let f = "hum_ratio_from_t_wet_bulb";
            let inputs = [("t_dry_bulb", t), ("t_wet_bulb", t), ("pressure", p)];
            let w = self.value(f, &inputs, "hum_ratio");
            self.near(f, w, ws, "hum_ratio at wet bulb = dry bulb");
        }
        let f = "rel_hum_from_t_dew_point";
        let rh = self.value(f, &[("t_dry_bulb", t), ("t_dew_point", t)], "rel_hum");
        self.near(f, rh, 1.0, "rel_hum at dew point = dry bulb");
        let f = "degree_of_saturation";
        let mu = self.value(f, &saturated, "degree_of_saturation");
        self.near(f, mu, 1.0, "degree of saturation of saturated air");
        if liquid {
            // A solver at the limit: the wet bulb of saturated air is the dry bulb.
            let f = "t_wet_bulb_from_hum_ratio";
            let tw = self.value(f, &saturated, "t_wet_bulb");
            self.near(f, tw, t, "wet bulb of saturated air");
        }
        let f = "t_dew_point_from_vap_pres";
        let td = self.value(f, &[("t_dry_bulb", t), ("vap_pres", pws)], "t_dew_point");
        self.near(f, td, t, "dew point of saturated air");
    }
}

/// The limits that the specs name, as direct statements (tolerance of route L from the spec).
#[test]
fn route_l_known_limits() {
    for variant in ["si", "ip"] {
        let (t_values, p_values): (&[f64], &[f64]) = if variant == "si" {
            (
                &[-60.0, -20.0, 0.0, 5.0, 25.0, 60.0, 90.0],
                &[60_000.0, 101_325.0, 120_000.0],
            )
        } else {
            (
                &[-70.0, -4.0, 32.0, 41.0, 77.0, 140.0, 190.0],
                &[8.7, 14.696, 17.4],
            )
        };
        let freezing = if variant == "si" { 0.0 } else { 32.0 };
        for &t in t_values {
            for &p in p_values {
                let state = Limit { variant, t, p };
                let ws = val(
                    variant,
                    "sat_hum_ratio",
                    &[("t_dry_bulb", t), ("pressure", p)],
                    "sat_hum_ratio",
                );
                let Some(ws) = ws else { continue };
                let pws = state.value("sat_vap_pres", &[("t_dry_bulb", t)], "sat_vap_pres");
                state.vapour_pressure(pws);
                state.saturated_air(ws, pws, t >= freezing);
            }
        }
    }
}

// ---- route P: property tests ---------------------------------------------------------------------

/// A deterministic sequence in [0, 1): no external random crate, same numbers on every run.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let bits = self.0 >> 11;
        // Both 32-bit halves convert exactly, and their sum is below 2^53: no rounding.
        let high = u32::try_from(bits >> 32).unwrap_or(0);
        let low = u32::try_from(bits & 0xffff_ffff).unwrap_or(0);
        (f64::from(high) * 4_294_967_296.0 + f64::from(low)) / 9_007_199_254_740_992.0
    }
}

#[test]
fn route_p_dew_point_wet_bulb_dry_bulb_are_ordered() {
    let mut rng = Lcg(1);
    let mut checked = 0;
    for _ in 0..400 {
        let t = -50.0 + 130.0 * rng.next();
        let rh = rng.next();
        let p = 60_000.0 + 60_000.0 * rng.next();
        let dew = si::t_dew_point_from_rel_hum(t, rh);
        let wet = si::t_wet_bulb_from_rel_hum(t, rh, p);
        if let (Ok(dew), Ok(wet)) = (dew, wet) {
            assert!(
                dew <= wet + 1e-9 && wet <= t + 1e-9,
                "t={t} rh={rh} p={p}: dew {dew}, wet {wet}"
            );
            checked += 1;
        }
    }
    assert!(checked > 300);
}

#[test]
fn route_p_saturation_pressure_rises_with_temperature_across_the_triple_point() {
    type Pressure = fn(f64) -> Result<f64, ricemath_psychro::Error>;
    let cases: [(f64, f64, f64, Pressure); 2] = [
        (-100.0, 200.0, 0.01, si::sat_vap_pres),
        (-148.0, 392.0, 0.02, ip::sat_vap_pres),
    ];
    for (lo, hi, step, f) in cases {
        let mut previous = 0.0;
        let mut t = lo;
        while t <= hi {
            let p = f(t).expect("in range");
            assert!(p > previous, "not rising at {t}: {p} after {previous}");
            previous = p;
            t += step;
        }
    }
}

#[test]
fn route_p_humidity_ratio_rises_with_relative_humidity_and_pressure_lowers_it() {
    let mut last = 0.0;
    for k in 0..=100 {
        let w = si::hum_ratio_from_rel_hum(25.0, f64::from(k) / 100.0, 101_325.0).unwrap();
        assert!(w >= last);
        last = w;
    }
    let low = si::hum_ratio_from_rel_hum(25.0, 0.5, 80_000.0).unwrap();
    let high = si::hum_ratio_from_rel_hum(25.0, 0.5, 120_000.0).unwrap();
    assert!(low > high);
}

#[test]
fn route_p_outputs_are_bounded_and_physical() {
    let mut rng = Lcg(7);
    for _ in 0..500 {
        let t = -60.0 + 150.0 * rng.next();
        let rh = rng.next();
        let p = 50_000.0 + 70_000.0 * rng.next();
        let Ok(state) = si::calc_from_rel_hum(t, rh, p) else {
            continue;
        };
        assert!(state.hum_ratio >= 1e-7);
        assert!((0.0..=1.0 + 1e-12).contains(&state.degree_of_saturation));
        assert!(state.vap_pres >= 0.0 && state.vap_pres < p);
        assert!(state.moist_air_volume > 0.0);
        assert!((state.rel_hum - rh).abs() < 1e-15);
        // Moist air is lighter than dry air at the same pressure and temperature.
        let dry = si::dry_air_density(t, p).unwrap();
        let moist_per_dry = si::moist_air_density(t, state.hum_ratio, p).unwrap();
        assert!(moist_per_dry / (1.0 + state.hum_ratio) <= dry * (1.0 + 1e-12));
    }
}
