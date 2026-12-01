//! Edge cases S01 to S14 of the plan.
//!
//! S01 to S04, S08, S10 and S11 are fixture rows (field `edge`); `fixtures_replay.rs` replays
//! them, and the first test below checks that each spec's list of codes has rows. S03 and S11
//! are also tested directly for every function, S12 and S14 are tests of the implementation.

#![expect(
    trivial_casts,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;

use common::{Args, args_of, call, load_spec, parse_f64, read_rows};
use ricemath_psychro::{ErrorKind, si};
use std::collections::BTreeSet;

fn oracle_path(name: &str) -> std::path::PathBuf {
    common::fixture_dir()
        .join("oracle")
        .join(format!("{name}.jsonl"))
}

#[test]
fn every_edge_case_code_of_a_spec_has_fixture_rows_or_a_direct_test() {
    let mut codes_seen = BTreeSet::new();
    for name in common::spec_names() {
        let spec = load_spec(&name);
        let mut present = BTreeSet::new();
        for row in read_rows(&oracle_path(&name)) {
            for c in row["edge"].as_array().into_iter().flatten() {
                present.insert(c.as_str().expect("code").to_string());
            }
        }
        for code in &spec.edge_cases {
            codes_seen.insert(code.clone());
            if code == "S12" || code == "S14" {
                continue; // direct tests below
            }
            // The other routes may carry the rows of a code (L, I, U files), so look in all files.
            let mut found = present.contains(code);
            if !found {
                for (_, f, path) in common::fixture_files() {
                    if f == name {
                        for row in read_rows(&path) {
                            found |= row["edge"]
                                .as_array()
                                .is_some_and(|a| a.iter().any(|c| c == code.as_str()));
                        }
                    }
                }
            }
            assert!(
                found,
                "{name}: edge case {code} is listed but has no fixture row"
            );
        }
    }
    for n in 1..=14 {
        if n == 13 {
            continue;
        }
        assert!(
            codes_seen.contains(&format!("S{n:02}")),
            "S{n:02} is in no spec"
        );
    }
}

/// Names of the inputs of each function, from its first oracle row.
fn input_names(name: &str) -> Vec<String> {
    let rows = read_rows(&oracle_path(name));
    let row = rows
        .iter()
        .find(|r| r.get("inputs").is_some())
        .expect("a row");
    let mut v: Vec<String> = row["inputs"]
        .as_object()
        .expect("inputs")
        .keys()
        .cloned()
        .collect();
    v.sort();
    v
}

fn has_variant(name: &str, variant: &str) -> bool {
    read_rows(&oracle_path(name))
        .iter()
        .any(|r| r["variant"] == variant)
}

/// A valid state for each input name, so that one input at a time can be replaced.
fn base_row(name: &str, variant: &str) -> Args {
    for row in read_rows(&oracle_path(name)) {
        if row["variant"] == variant && row.get("error").is_none() && row.get("inputs").is_some() {
            return args_of(&row["inputs"]);
        }
    }
    panic!("no valid row for {name}/{variant}")
}

/// S03: NaN, +Inf and -Inf in each input give an error (kind `non_finite`, naming the input),
/// never a panic and never a number.
#[test]
fn s03_non_finite_inputs_are_errors_naming_the_input() {
    let mut checked = 0;
    for name in common::spec_names() {
        for variant in ["si", "ip"] {
            if !has_variant(&name, variant) {
                continue;
            }
            let base = base_row(&name, variant);
            for input in input_names(&name) {
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let mut a = base.clone();
                    a.insert(input.clone(), bad);
                    let r = call(variant, &name, &a).expect("function exists");
                    let e =
                        r.expect_err(&format!("{name}/{variant} {input}={bad} must be an error"));
                    assert_eq!(
                        e.kind(),
                        ErrorKind::NonFinite,
                        "{name}/{variant} {input}={bad}"
                    );
                    assert_eq!(e.input(), input, "{name}/{variant}");
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 500, "{checked}");
}

/// S11: negative zero is the same as zero, wherever zero is a valid input.
#[test]
fn s11_negative_zero_equals_zero() {
    let mut checked = 0;
    for name in common::spec_names() {
        for variant in ["si", "ip"] {
            if !has_variant(&name, variant) {
                continue;
            }
            let base = base_row(&name, variant);
            for input in input_names(&name) {
                let mut plus = base.clone();
                plus.insert(input.clone(), 0.0);
                let mut minus = base.clone();
                minus.insert(input.clone(), -0.0);
                let (a, b) = (
                    call(variant, &name, &plus).unwrap(),
                    call(variant, &name, &minus).unwrap(),
                );
                match (a, b) {
                    (Ok(a), Ok(b)) => {
                        for (k, v) in &a {
                            assert!(
                                (v - b[k]).abs() <= 1e-300 + 1e-15 * v.abs(),
                                "{name}/{variant} {input}: {k} {v} vs {}",
                                b[k]
                            );
                        }
                        checked += 1;
                    }
                    (Err(a), Err(b)) => assert_eq!((a.kind(), a.input()), (b.kind(), b.input())),
                    (a, b) => panic!("{name}/{variant} {input}: {a:?} vs {b:?}"),
                }
            }
        }
    }
    assert!(checked > 20, "{checked}");
}

/// S12: a batch is a slice of inputs mapped one by one. The rule for errors in a batch: each
/// element has its own result, an error in one element does not change any other element, and
/// an empty batch is an empty result. The crate has no array API; the rule is that of `map`.
#[test]
fn s12_batch_input_has_one_result_per_element() {
    let empty: Vec<Result<f64, _>> = Vec::<f64>::new()
        .into_iter()
        .map(si::sat_vap_pres)
        .collect();
    assert_eq!(empty, [] as [Result<f64, ricemath_psychro::Error>; 0]);

    let one = [si::sat_vap_pres(25.0)];
    assert_eq!(one[0].as_ref().ok().copied(), si::sat_vap_pres(25.0).ok());

    let batch = [25.0, f64::NAN, -500.0, 0.0, 1000.0, 90.0];
    let results: Vec<_> = batch.iter().map(|&t| si::sat_vap_pres(t)).collect();
    assert_eq!(results.len(), batch.len());
    for (t, r) in batch.iter().zip(&results) {
        let alone = si::sat_vap_pres(*t);
        match (r, &alone) {
            (Ok(a), Ok(b)) => assert_eq!(a.to_bits(), b.to_bits()),
            (Err(a), Err(b)) => assert_eq!((a.kind(), a.input()), (b.kind(), b.input())),
            _ => panic!("batch and single result differ for {t}"),
        }
    }
    assert!(results[0].is_ok() && results[3].is_ok() && results[5].is_ok());
    assert_eq!(
        results[1].as_ref().unwrap_err().kind(),
        ErrorKind::NonFinite
    );
    assert_eq!(
        results[2].as_ref().unwrap_err().kind(),
        ErrorKind::OutOfRange
    );
    assert_eq!(
        results[4].as_ref().unwrap_err().kind(),
        ErrorKind::OutOfRange
    );

    // A batch of a solver with mixed valid and invalid elements, collected as a whole.
    let tw = [(25.0, 20.0), (25.0, 30.0), (f64::NAN, 20.0)];
    let r: Vec<_> = tw
        .iter()
        .map(|&(t, w)| si::t_dew_point_from_t_wet_bulb(t, w, 101_325.0))
        .collect();
    assert!(r[0].is_ok());
    assert_eq!(
        r[1].as_ref().unwrap_err().kind(),
        ErrorKind::InconsistentInputs
    );
    assert_eq!(r[2].as_ref().unwrap_err().kind(), ErrorKind::NonFinite);
    let all: Result<Vec<f64>, _> = tw
        .iter()
        .map(|&(t, w)| si::t_dew_point_from_t_wet_bulb(t, w, 101_325.0))
        .collect();
    assert!(
        all.is_err(),
        "collecting into Result stops at the first error, as documented for map"
    );
}

/// S14: the same bits everywhere. Two things are testable on one machine. First, the result is a
/// pure function of the inputs: repeated calls give the same bits, in debug and in release
/// (the gate runs this test in the default profile; run `cargo test --release` for the other).
/// Second, the `exact` functions (only +, -, *, / and comparisons, which IEEE 754 defines to the
/// bit) equal the oracle after the same rounding on every platform: they are pinned to the
/// fixture value bit for bit. Functions that call `exp`, `ln` or `powf` depend on the libm of
/// the platform; for them the spec states a bound, which `fixtures_replay.rs` checks.
#[test]
fn s14_results_are_deterministic_and_exact_functions_are_bit_exact() {
    for name in common::spec_names() {
        for row in read_rows(&oracle_path(&name)) {
            if row["route"] != "O" || row.get("error").is_some() {
                continue;
            }
            let variant = row["variant"].as_str().unwrap();
            let a = args_of(&row["inputs"]);
            let first = call(variant, &name, &a).unwrap().unwrap();
            let second = call(variant, &name, &a).unwrap().unwrap();
            for (k, v) in &first {
                assert_eq!(
                    v.to_bits(),
                    second[k].to_bits(),
                    "{name} {k} not repeatable"
                );
            }
        }
    }
    // Pinned bits of arithmetic-only results (no libm call): enthalpy of dry air and conversions.
    assert_eq!(
        si::dry_air_enthalpy(25.0).unwrap().to_bits(),
        (1.006e3_f64 * 25.0).to_bits()
    );
    assert_eq!(
        si::t_kelvin_from_t_celsius(25.0).unwrap().to_bits(),
        (25.0_f64 + 273.15).to_bits()
    );
    let row = read_rows(&oracle_path("dry_air_enthalpy"))
        .into_iter()
        .find(|r| r["variant"] == "si" && r.get("error").is_none() && r["route"] == "O")
        .unwrap();
    let a = args_of(&row["inputs"]);
    let want = parse_f64(&row["expected_f64"]["dry_air_enthalpy"]);
    assert_eq!(
        call("si", "dry_air_enthalpy", &a).unwrap().unwrap()["dry_air_enthalpy"].to_bits(),
        want.to_bits()
    );
}

/// The error type: names of the kinds, messages that name the input, and `std::error::Error`.
#[test]
fn error_type_names_kind_and_input() {
    assert_eq!(ErrorKind::OutOfRange.as_str(), "out_of_range");
    assert_eq!(
        ErrorKind::InconsistentInputs.as_str(),
        "inconsistent_inputs"
    );
    assert_eq!(ErrorKind::NoConvergence.as_str(), "no_convergence");
    assert_eq!(ErrorKind::NonFinite.as_str(), "non_finite");
    assert_eq!(ErrorKind::NonFinite.to_string(), "non_finite");
    let e = si::sat_vap_pres(1.0e6).unwrap_err();
    assert_eq!((e.kind(), e.input()), (ErrorKind::OutOfRange, "t_dry_bulb"));
    assert!(e.to_string().contains("t_dry_bulb") && e.to_string().contains("out of range"));
    #[cfg(feature = "std")]
    {
        let boxed: Box<dyn core::error::Error> = Box::new(e);
        assert!(boxed.to_string().contains("t_dry_bulb"));
    }
    let e = si::t_dew_point_from_t_wet_bulb(25.0, 30.0, 101_325.0).unwrap_err();
    assert!(e.to_string().contains("inconsistent"));
}
