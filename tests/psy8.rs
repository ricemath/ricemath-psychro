//! Tests of row PSY-8: the second review round (`docs/psy-8-review.md`). Each test says which
//! finding it is for.
//!
//! The statements about `PsychroLib` in the comments come from a run of its Python source
//! (commit in `PROVENANCE.md`), without pytest, on the same inputs.

#![expect(
    clippy::unnecessary_wraps,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;

use common::{Args, call, load_spec, spec_names};
use ricemath_psychro::{ErrorKind, ip, si};
use serde_json::{Value, json};

fn next_up(x: f64) -> f64 {
    if x == 0.0 {
        return f64::from_bits(1);
    }
    f64::from_bits(if x > 0.0 {
        x.to_bits() + 1
    } else {
        x.to_bits() - 1
    })
}

fn next_down(x: f64) -> f64 {
    -next_up(-x)
}

// ---- J1: the dry bulb of the dew-point and wet-bulb functions has a range ----------------------

/// The functions whose dry bulb is checked by `PsychroLib` through the dew point: its Newton start
/// value is the dry bulb, and `GetSatVapPres` raises `ValueError` for a temperature outside
/// -100 to 200 degC (-148 to 392 degF). The six functions below took any dry bulb.
#[test]
fn j1_dry_bulb_outside_the_range_is_out_of_range_for_the_dew_point_chain() {
    for (name, variant, lo, hi) in [("si", "si", -100.0, 200.0), ("ip", "ip", -148.0, 392.0)] {
        let _ = name;
        let (p, vp, w) = if variant == "si" {
            (101_325.0, 1000.0, 0.005)
        } else {
            (14.696, 0.15, 0.005)
        };
        for outside in [next_up(hi), hi + 50.0, next_down(lo), lo - 50.0] {
            let calls: Vec<(&str, Option<Args>)> = vec![
                (
                    "t_dew_point_from_vap_pres",
                    args(&[("t_dry_bulb", outside), ("vap_pres", vp)]),
                ),
                (
                    "t_dew_point_from_hum_ratio",
                    args(&[("t_dry_bulb", outside), ("hum_ratio", w), ("pressure", p)]),
                ),
                (
                    "t_wet_bulb_from_hum_ratio",
                    args(&[("t_dry_bulb", outside), ("hum_ratio", w), ("pressure", p)]),
                ),
                (
                    "t_wet_bulb_from_t_dew_point",
                    args(&[
                        ("t_dry_bulb", outside),
                        ("t_dew_point", lo),
                        ("pressure", p),
                    ]),
                ),
                (
                    "t_dew_point_from_t_wet_bulb",
                    args(&[("t_dry_bulb", outside), ("t_wet_bulb", lo), ("pressure", p)]),
                ),
                (
                    "calc_from_t_wet_bulb",
                    args(&[("t_dry_bulb", outside), ("t_wet_bulb", lo), ("pressure", p)]),
                ),
            ];
            for (f, a) in calls {
                // Below the range the dew point or wet bulb that goes with the dry bulb is below
                // it too, and the first error is about that input, as in PsychroLib.
                let below = outside < 0.0
                    && !f.contains("_from_hum_ratio")
                    && f != "t_dew_point_from_vap_pres";
                if below {
                    continue;
                }
                let a = a.expect("arguments");
                let got = call(variant, f, &a).expect("function exists");
                match got {
                    Err(e) => {
                        assert_eq!(
                            (e.kind(), e.input()),
                            (ErrorKind::OutOfRange, "t_dry_bulb"),
                            "{variant} {f} dry bulb {outside}"
                        );
                    }
                    Ok(v) => {
                        panic!("{variant} {f} dry bulb {outside}: gave {v:?}, PsychroLib raises")
                    }
                }
            }
        }
    }
}

/// The ends themselves are inside the range.
#[test]
fn j1_the_ends_of_the_dry_bulb_range_are_accepted() {
    assert!(si::t_dew_point_from_vap_pres(200.0, 1000.0).is_ok());
    assert!(
        si::t_dew_point_from_vap_pres(-100.0, 1.0e-3).is_ok() || {
            // 1e-3 Pa is below the saturation pressure at -100 degC: the error is about vap_pres.
            si::t_dew_point_from_vap_pres(-100.0, 1.0e-3)
                .unwrap_err()
                .input()
                == "vap_pres"
        }
    );
    assert!(ip::t_wet_bulb_from_hum_ratio(392.0, 0.005, 14.696).is_ok());
    assert!(si::t_wet_bulb_from_hum_ratio(200.0, 0.005, 101_325.0).is_ok());
}

/// The spec says it: the dry bulb of these six functions has the stated range, with the source.
#[test]
fn j1_the_specs_state_the_dry_bulb_range_of_the_dew_point_chain() {
    for name in [
        "t_dew_point_from_vap_pres",
        "t_dew_point_from_hum_ratio",
        "t_wet_bulb_from_hum_ratio",
        "t_wet_bulb_from_t_dew_point",
        "t_dew_point_from_t_wet_bulb",
        "calc_from_t_wet_bulb",
    ] {
        let spec = load_spec(name);
        for (variant, lo, hi) in [("si", -100.0, 200.0), ("ip", -148.0, 392.0)] {
            let input = &spec.raw["variants"][variant]["inputs"][0];
            assert_eq!(input["name"], "t_dry_bulb", "{name}");
            assert_eq!(input["range"]["min"].as_f64(), Some(lo), "{name} {variant}");
            assert_eq!(input["range"]["max"].as_f64(), Some(hi), "{name} {variant}");
        }
    }
}

// ---- J2: the specs say when `inconsistent_inputs` is returned -------------------------------

/// Candidate values of an input, in the unit system of the variant. The pool is small and holds
/// hot states, low pressures and dew or wet bulbs above the dry bulb.
fn pool(variant: &str, input: &str) -> Vec<f64> {
    let si = variant == "si";
    let t: Vec<f64> = if si {
        vec![-100.0, -20.0, 25.0, 100.0, 200.0]
    } else {
        vec![-148.0, -4.0, 77.0, 212.0, 392.0]
    };
    match input {
        "t_dry_bulb" | "t_dew_point" | "t_wet_bulb" => t,
        "rel_hum" => vec![0.0, 0.5, 1.0],
        "hum_ratio" => vec![0.0, 0.01],
        "specific_hum" => vec![0.0, 0.5],
        "vap_pres" => {
            if si {
                vec![0.0, 100.0, 3000.0, 200_000.0, 1.0e6]
            } else {
                vec![0.0, 0.1, 1.0, 30.0, 140.0]
            }
        }
        "pressure" | "station_pressure" | "sea_level_pressure" => {
            if si {
                vec![1000.0, 101_325.0]
            } else {
                vec![0.145, 14.696]
            }
        }
        "enthalpy" => vec![0.0, if si { 50_000.0 } else { 20.0 }],
        "volume" => vec![if si { 0.9 } else { 14.0 }],
        "altitude" => vec![0.0, if si { 500.0 } else { 1000.0 }],
        "t_celsius" | "t_kelvin" | "t_fahrenheit" | "t_rankine" => vec![300.0],
        other => panic!("no pool for {other}"),
    }
}

fn args(pairs: &[(&str, f64)]) -> Option<Args> {
    Some(pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect())
}

/// True if some input of the pool makes the function return `inconsistent_inputs`.
fn can_be_inconsistent(name: &str, variant: &str, inputs: &[String]) -> bool {
    let pools: Vec<Vec<f64>> = inputs.iter().map(|n| pool(variant, n)).collect();
    let mut idx = vec![0usize; inputs.len()];
    loop {
        let a: Args = inputs
            .iter()
            .zip(&idx)
            .enumerate()
            .map(|(k, (n, i))| (n.clone(), pools[k][*i]))
            .collect();
        if let Some(Err(e)) = call(variant, name, &a) {
            if e.kind() == ErrorKind::InconsistentInputs {
                return true;
            }
        }
        let mut k = 0;
        loop {
            if k == idx.len() {
                return false;
            }
            idx[k] += 1;
            if idx[k] < pools[k].len() {
                break;
            }
            idx[k] = 0;
            k += 1;
        }
    }
}

/// A function that can return `inconsistent_inputs` says when, in `behaviour.inconsistent_inputs`
/// (finding J2: no spec said it; 14 functions have the pressure guard that `PsychroLib` lacks, and
/// 3 more the wet-bulb or dew-point check). A function that cannot return it has no such text.
#[test]
fn j2_the_specs_state_exactly_where_inconsistent_inputs_can_occur() {
    let mut wrong = Vec::new();
    for name in spec_names() {
        let spec = load_spec(&name);
        let stated = spec.raw["behaviour"]["inconsistent_inputs"].is_string();
        for variant in ["si", "ip"] {
            let Some(v) = spec.raw["variants"].get(variant) else {
                continue;
            };
            let inputs: Vec<String> = v["inputs"]
                .as_array()
                .expect("inputs")
                .iter()
                .map(|i| i["name"].as_str().expect("name").to_string())
                .collect();
            let can = can_be_inconsistent(&name, variant, &inputs);
            if can != stated {
                wrong.push(format!(
                    "{name} {variant}: the function {} return inconsistent_inputs, the spec {}",
                    if can { "can" } else { "cannot" },
                    if stated {
                        "states it"
                    } else {
                        "does not state it"
                    }
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---- J3: no name of a function that PsychroLib does not have in the spec texts ----------------

#[test]
fn j3_the_specs_name_no_function_that_psychrolib_lacks() {
    // `CheckTRange` was written in 21 specs as the check of PsychroLib. PsychroLib 2.5.0 has no
    // function of that name: the range is checked inside `GetSatVapPres`.
    for name in spec_names() {
        let text =
            std::fs::read_to_string(common::spec_dir().join(format!("{name}.yaml"))).expect("spec");
        assert!(!text.contains("CheckTRange"), "{name} names CheckTRange");
    }
}

// ---- J4: an exception row of findings.rs must be needed -------------------------------------

/// A row with a measured bound (findings.rs) is named by its id. Ids count the rows of a file, so
/// they move when rows are added before them, and the bound would then cover another row. The
/// replay now fails a row whose exception it did not need.
#[test]
fn j4_an_exception_that_the_row_does_not_need_fails_the_replay() {
    let spec = load_spec("t_celsius_from_t_kelvin");
    let want = si::t_celsius_from_t_kelvin(300.0).expect("value");
    let row: Value = json!({
        "id": "thermo.psychro.t_celsius_from_t_kelvin/si/O/0001",
        "route": "O",
        "variant": "si",
        "edge": [],
        "inputs": {"t_kelvin": "300.0"},
        "expected": {"t_celsius": format!("{want:?}")},
    });
    let report = common::replay::replay(&spec, &[row]);
    assert_eq!(report.failures.len(), 1, "{:?}", report.failures);
    assert!(
        report.failures[0].contains("not needed"),
        "{:?}",
        report.failures
    );
}
