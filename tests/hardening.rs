//! Hardening tests of row PSY-6: properties that the tests of rows PSY-2 to PSY-5 do not state.
//!
//! No external random crate: the same generator as `routes.rs` gives the same numbers on every run.
//! Tolerances come from the specs through `common`, or are written next to the test with the
//! reason (they are bounds of a property, not fixture values).

#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;

use common::{Args, Called, args_of, call, read_rows};
use ricemath_psychro::ErrorKind;
use std::collections::{BTreeMap, BTreeSet};

struct Lcg(u64);
impl Lcg {
    #[expect(
        clippy::cast_precision_loss,
        reason = "the value is below 2^53, and 2^53 is a power of two: both conversions are exact"
    )]
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "the product is in [0, len) and len is small: the index and the length convert exactly"
    )]
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let i = (self.next() * items.len() as f64) as usize;
        &items[i.min(items.len() - 1)]
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

fn oracle_path(name: &str) -> std::path::PathBuf {
    common::fixture_dir()
        .join("oracle")
        .join(format!("{name}.jsonl"))
}

fn input_names(name: &str) -> Vec<String> {
    let rows = read_rows(&oracle_path(name));
    let row = rows
        .iter()
        .find(|r| r.get("inputs").is_some())
        .expect("a row");
    row["inputs"]
        .as_object()
        .expect("inputs")
        .keys()
        .cloned()
        .collect()
}

fn has_variant(name: &str, variant: &str) -> bool {
    read_rows(&oracle_path(name))
        .iter()
        .any(|r| r["variant"] == variant)
}

fn base_row(name: &str, variant: &str) -> Args {
    for row in read_rows(&oracle_path(name)) {
        if row["variant"] == variant && row.get("error").is_none() && row.get("inputs").is_some() {
            return args_of(&row["inputs"]);
        }
    }
    panic!("no valid row for {name}/{variant}")
}

fn functions() -> Vec<(String, &'static str)> {
    let mut v = Vec::new();
    for name in common::spec_names() {
        for variant in ["si", "ip"] {
            if has_variant(&name, variant) {
                v.push((name.clone(), variant));
            }
        }
    }
    v
}

const EXTREMES: [f64; 14] = [
    0.0,
    -0.0,
    1.0,
    -1.0,
    1e-300,
    -1e-300,
    5e-324,
    1e300,
    -1e300,
    f64::MAX,
    f64::MIN,
    f64::MIN_POSITIVE,
    1e15,
    -1e15,
];

fn check_called(
    name: &str,
    variant: &str,
    a: &Args,
    r: &Called,
    names: &BTreeSet<String>,
    report_names: bool,
    seen: &mut BTreeMap<String, String>,
) {
    let mut note = |category: String| {
        seen.entry(format!("{name}/{variant}: {category}"))
            .or_insert_with(|| format!("{a:?}"));
    };
    match r {
        Ok(out) => {
            for (k, v) in out {
                if !v.is_finite() {
                    note(format!("Ok with non-finite output {k}"));
                }
            }
        }
        Err(e) => {
            if report_names && !names.contains(e.input()) {
                note(format!("error names `{}`, which is no input", e.input()));
            }
            if e.kind() == ErrorKind::NoConvergence {
                note("no_convergence".to_string());
            }
            if e.kind() == ErrorKind::NonFinite {
                note("non_finite for finite inputs".to_string());
            }
        }
    }
}

/// Extreme finite inputs: no panic, no endless loop, no `Ok` with a NaN or infinite number, no
/// `no_convergence`, and an error always names one of the inputs.
#[test]
fn extreme_finite_inputs_give_finite_results_or_a_named_error() {
    extreme_inputs(false);
}

/// Finding H1 (`docs/psy-6-review.md`, fixed in PSY-7): an error of a composite or a bundle names
/// one of its own inputs, never a value between two inner steps. This is the same extreme-input
/// run as above, with the check of the names switched on.
#[test]
fn h1_every_error_names_an_input_of_the_function() {
    extreme_inputs(true);
}

fn extreme_inputs(report_names: bool) {
    let mut rng = Lcg(2026);
    let mut total = 0;
    let mut seen = BTreeMap::new();
    for (name, variant) in functions() {
        let inputs = input_names(&name);
        let names: BTreeSet<String> = inputs.iter().cloned().collect();
        let base = base_row(&name, variant);
        for _ in 0..600 {
            let mut a = base.clone();
            for input in &inputs {
                let roll = rng.next();
                let v = if roll < 0.35 {
                    *rng.pick(&EXTREMES)
                } else if roll < 0.55 {
                    base[input] * *rng.pick(&[0.5, 2.0, 10.0, 1e3, 1e-3, -1.0, 1e6])
                } else if roll < 0.8 {
                    base[input]
                } else {
                    rng.range(-1e4, 1e6)
                };
                a.insert(input.clone(), v);
            }
            let r = call(variant, &name, &a).expect("function exists");
            check_called(&name, variant, &a, &r, &names, report_names, &mut seen);
            total += 1;
        }
    }
    assert!(total > 50_000, "{total}");
    let report: Vec<String> = seen.iter().map(|(k, v)| format!("{k}  e.g. {v}")).collect();
    assert!(
        report.is_empty(),
        "{} problems:\n{}",
        report.len(),
        report.join("\n")
    );
}

// ---- documented error paths, driven by the spec ------------------------------------------------

/// The range `{min, max}` of an input in the spec of a variant, if the source states one.
fn stated_range(name: &str, variant: &str, input: &str) -> Option<(Option<f64>, Option<f64>)> {
    let spec = common::load_spec(name);
    let inputs = spec.raw["variants"][variant]["inputs"].as_array()?;
    let item = inputs.iter().find(|i| i["name"] == input)?;
    let r = item["range"].as_object()?;
    let num = |k: &str| r.get(k).and_then(serde_json::Value::as_f64);
    Some((num("min"), num("max")))
}

/// The limits of this input are saturation pressures that the spec writes rounded (finding H3 in
/// `docs/psy-6-review.md`), so only the exact test below can look at the edge.
fn rounded_limit(name: &str, input: &str) -> bool {
    name == "t_dew_point_from_vap_pres" && input == "vap_pres"
}

fn is_temperature(input: &str) -> bool {
    matches!(input, "t_dry_bulb" | "t_dew_point" | "t_wet_bulb")
}

/// A value outside the stated range of one input gives an error that names that input. The kind is
/// `out_of_range`; it is `inconsistent_inputs` only where a wet-bulb or dew-point temperature
/// above the (valid) dry-bulb temperature comes first, as in `PsychroLib`.
#[test]
fn a_value_outside_a_stated_range_names_that_input() {
    let mut checked = 0;
    for (name, variant) in functions() {
        let base = base_row(&name, variant);
        for input in input_names(&name) {
            let Some((min, max)) = stated_range(&name, variant, &input) else {
                continue;
            };
            let mut cases = Vec::new();
            if let Some(min) = min {
                cases.push((min - 1.0, "below"));
                if !rounded_limit(&name, &input) {
                    cases.push((min - 1e-9 * (1.0 + min.abs()), "just below"));
                }
            }
            if let Some(max) = max {
                cases.push((max + 1.0, "above"));
                if !rounded_limit(&name, &input) {
                    cases.push((max + 1e-9 * (1.0 + max.abs()), "just above"));
                }
                if input == "specific_hum" {
                    cases.push((max, "at the open end"));
                }
            }
            for (value, how) in cases {
                // A dry bulb below a valid wet bulb or dew point is an ordering error first.
                let others_above = ["t_wet_bulb", "t_dew_point"].iter().any(|o| {
                    base.get(*o)
                        .is_some_and(|b| input == "t_dry_bulb" && value < *b)
                });
                if others_above {
                    continue;
                }
                let mut a = base.clone();
                a.insert(input.clone(), value);
                let r = call(variant, &name, &a).expect("function exists");
                let e = r.expect_err(&format!("{name}/{variant} {input}={value} ({how})"));
                assert_eq!(e.input(), input, "{name}/{variant} {input}={value} ({how})");
                let ordering = is_temperature(&input) && value > 0.0 && how != "below";
                if ordering {
                    assert!(
                        matches!(
                            e.kind(),
                            ErrorKind::OutOfRange | ErrorKind::InconsistentInputs
                        ),
                        "{name}/{variant} {input}={value}: {:?}",
                        e.kind()
                    );
                } else {
                    assert_eq!(
                        e.kind(),
                        ErrorKind::OutOfRange,
                        "{name}/{variant} {input}={value} ({how})"
                    );
                }
                checked += 1;
            }
        }
    }
    assert!(checked > 150, "{checked}");
}

/// A pressure at or below zero is `out_of_range` naming `pressure`, in every function that has
/// a pressure input (the one addition of this crate to the checks of `PsychroLib`).
#[test]
fn pressure_at_or_below_zero_is_out_of_range() {
    let mut checked = 0;
    for (name, variant) in functions() {
        if !input_names(&name).iter().any(|i| i == "pressure") {
            continue;
        }
        let base = base_row(&name, variant);
        for bad in [0.0, -0.0, -1.0, -1e-300, f64::MIN] {
            let mut a = base.clone();
            a.insert("pressure".to_string(), bad);
            let e = call(variant, &name, &a)
                .expect("function exists")
                .expect_err(&format!("{name}/{variant} pressure={bad}"));
            assert_eq!(e.kind(), ErrorKind::OutOfRange, "{name}/{variant} {bad}");
            assert_eq!(e.input(), "pressure", "{name}/{variant} {bad}");
            checked += 1;
        }
    }
    assert!(checked > 100, "{checked}");
}

/// Wet bulb or dew point above the dry bulb is `inconsistent_inputs`, naming the wet bulb or
/// the dew point.
#[test]
fn wet_bulb_or_dew_point_above_dry_bulb_is_inconsistent() {
    let mut checked = 0;
    for (name, variant) in functions() {
        let inputs = input_names(&name);
        let base = base_row(&name, variant);
        for upper in ["t_wet_bulb", "t_dew_point"] {
            if !(inputs.iter().any(|i| i == upper) && inputs.iter().any(|i| i == "t_dry_bulb")) {
                continue;
            }
            let mut a = base.clone();
            a.insert("t_dry_bulb".to_string(), base[upper]);
            a.insert(upper.to_string(), base[upper] + 0.5);
            let e = call(variant, &name, &a)
                .expect("function exists")
                .expect_err(&format!("{name}/{variant} {upper} above dry bulb"));
            assert_eq!(e.kind(), ErrorKind::InconsistentInputs, "{name}/{variant}");
            assert_eq!(e.input(), upper, "{name}/{variant}");
            checked += 1;
        }
    }
    assert_eq!(checked, 14);
}

/// A vapour pressure that reaches the total pressure cannot be in moist air: `inconsistent_inputs`
/// naming `pressure`.
#[test]
fn vapour_pressure_not_below_total_pressure_is_inconsistent() {
    for variant in ["si", "ip"] {
        let call_it = |name: &str, pairs: &[(&str, f64)]| {
            let a: Args = pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect();
            call(variant, name, &a).expect("function exists")
        };
        // hum_ratio_from_vap_pres: vap_pres equal to and above pressure.
        for vap_pres in [100.0, 150.0, 1e9] {
            let e = call_it(
                "hum_ratio_from_vap_pres",
                &[("vap_pres", vap_pres), ("pressure", 100.0)],
            )
            .expect_err("vap_pres not below pressure");
            assert_eq!(e.kind(), ErrorKind::InconsistentInputs);
            assert_eq!(e.input(), "pressure");
        }
        // sat_hum_ratio at a pressure at or below the saturation pressure.
        let (t, p) = if variant == "si" {
            (150.0, 1000.0)
        } else {
            (302.0, 0.145)
        };
        let e = call_it("sat_hum_ratio", &[("t_dry_bulb", t), ("pressure", p)])
            .expect_err("saturation pressure above total pressure");
        assert_eq!(e.kind(), ErrorKind::InconsistentInputs);
        assert_eq!(e.input(), "pressure");
    }
}

/// The vapour-pressure limits of the dew point are the saturation pressures at the two ends of
/// the temperature range: the limits themselves are valid, a hair beyond them is `out_of_range`.
#[test]
fn dew_point_from_vap_pres_accepts_exactly_the_saturation_pressures_of_the_ends() {
    use ricemath_psychro::{ip, si};
    type Pws = fn(f64) -> Result<f64, ricemath_psychro::Error>;
    type Dew = fn(f64, f64) -> Result<f64, ricemath_psychro::Error>;
    let cases: [(Pws, Dew, f64, f64); 2] = [
        (
            si::sat_vap_pres,
            si::t_dew_point_from_vap_pres,
            -100.0,
            200.0,
        ),
        (
            ip::sat_vap_pres,
            ip::t_dew_point_from_vap_pres,
            -148.0,
            392.0,
        ),
    ];
    for (pws, dew, t_min, t_max) in cases {
        let low = pws(t_min).expect("pws");
        let high = pws(t_max).expect("pws");
        assert!((dew(t_max, low).expect("lowest valid") - t_min).abs() < 1e-9);
        assert!((dew(t_max, high).expect("highest valid") - t_max).abs() < 1e-9);
        let below = dew(t_max, low * (1.0 - 1e-12)).expect_err("below the lowest");
        let above = dew(t_max, high * (1.0 + 1e-12)).expect_err("above the highest");
        for e in [below, above] {
            assert_eq!(e.kind(), ErrorKind::OutOfRange);
            assert_eq!(e.input(), "vap_pres");
        }
    }
}

// ---- defects found by the extreme-input test (findings H4 and H5) ------------------------------

/// H4: with a dry bulb at the end of the float range the midpoint `0.5 * (lo + hi)` of the
/// solver overflowed and the wet bulb came back as minus infinity. Finding J1 of
/// `docs/psy-8-review.md` changed the answer: a dry bulb outside the temperature range is an
/// `out_of_range` error naming `t_dry_bulb`, as `PsychroLib` raises (its Newton start value is the
/// dry bulb). The test now keeps the point of H4: no panic, no infinity, a named error.
#[test]
fn h4_wet_bulb_at_the_end_of_the_float_range_is_finite() {
    for (variant, pressure) in [("si", 101_325.0), ("ip", 14.696)] {
        for t_dry_bulb in [-f64::MAX, -1e308, -1e300] {
            let a: Args = [
                ("t_dry_bulb".to_string(), t_dry_bulb),
                ("hum_ratio".to_string(), 0.001),
                ("pressure".to_string(), pressure),
            ]
            .into_iter()
            .collect();
            let e = call(variant, "t_wet_bulb_from_hum_ratio", &a)
                .expect("function exists")
                .expect_err("a dry bulb outside the range is an error");
            assert_eq!(
                (e.kind(), e.input()),
                (ErrorKind::OutOfRange, "t_dry_bulb"),
                "{variant} {t_dry_bulb}"
            );
        }
    }
}

/// H5: a result that does not fit in a float is `out_of_range`, never `Ok(inf)` (decision F6 of
/// `docs/psy-2-spec-findings.md`); and a result that does fit is not lost to an overflow of an
/// intermediate product (`pressure * hum_ratio`).
#[test]
fn h5_overflow_is_an_error_and_a_representable_result_is_kept() {
    use ricemath_psychro::{ip, si};
    // The vapour pressure of a huge humidity ratio is the total pressure (a number that fits).
    for w in [1e305, 1e308, f64::MAX] {
        let pw = si::vap_pres_from_hum_ratio(w, 8.7).expect("fits");
        assert!((pw - 8.7).abs() <= 1e-12, "{w}: {pw}");
        let pw = ip::vap_pres_from_hum_ratio(w, 8.7).expect("fits");
        assert!((pw - 8.7).abs() <= 1e-12, "{w}: {pw}");
    }
    let pw = si::vap_pres_from_hum_ratio(10.0, f64::MAX).expect("fits");
    assert!(pw.is_finite() && pw > 0.9 * f64::MAX);
    // Results that cannot fit are errors that name an input.
    let cases: [(&str, ricemath_psychro::Error); 4] = [
        (
            "rel_hum_from_vap_pres",
            si::rel_hum_from_vap_pres(-100.0, f64::MAX).expect_err("overflow"),
        ),
        (
            "rel_hum_from_hum_ratio",
            si::rel_hum_from_hum_ratio(-100.0, 1e300, f64::MAX).expect_err("overflow"),
        ),
        (
            "degree_of_saturation",
            si::degree_of_saturation(0.0, f64::MAX, 60000.0).expect_err("overflow"),
        ),
        (
            "vapor_pressure_deficit",
            si::vapor_pressure_deficit(-100.0, 441_586.0, f64::MAX).expect_err("overflow"),
        ),
    ];
    for (name, e) in cases {
        assert_eq!(e.kind(), ErrorKind::OutOfRange, "{name}");
    }
    assert!(ip::rel_hum_from_vap_pres(-76.0, f64::MAX).is_err());
}
