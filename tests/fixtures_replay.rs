//! Replays every fixture file against the implementation, with the
//! tolerance that the spec of the function gives for the route of each row.

#![expect(
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;

use common::{fixture_files, load_spec, read_rows};

/// The number of files and rows that the generator wrote (`totals` of `measurements.json`). The
/// counts are not typed by hand (finding J8 of `docs/psy-8-review.md`): the replay must find
/// exactly what the generator made, so a lost file or row fails.
fn written_totals() -> (usize, usize) {
    let text = std::fs::read_to_string(common::fixture_dir().join("measurements.json"))
        .expect("measurements.json");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    let n = |k: &str| v["totals"][k].as_u64().expect("total") as usize;
    (n("files"), n("rows"))
}

#[test]
fn every_fixture_row_passes_at_the_spec_tolerance() {
    let files = fixture_files();
    let (want_files, want_rows) = written_totals();
    assert_eq!(files.len(), want_files, "files written by the generator");
    let mut rows = 0;
    let mut failures = Vec::new();
    let mut routes = std::collections::BTreeMap::<String, usize>::new();
    for (kind, function, path) in &files {
        let spec = load_spec(function);
        let report = common::replay::replay(&spec, &read_rows(path));
        rows += report.rows;
        for (route, n) in &report.routes {
            *routes.entry(route.clone()).or_default() += n;
        }
        failures.extend(
            report
                .failures
                .iter()
                .map(|f| format!("{kind}/{function}: {f}")),
        );
    }
    for route in ["O", "X", "T", "M", "I", "L", "U"] {
        assert!(
            routes.get(route).is_some_and(|n| *n > 0),
            "no row of route {route} was replayed"
        );
    }
    println!("rows replayed by route: {routes:?}");
    assert_eq!(rows, want_rows, "rows written by the generator");
    assert!(
        failures.is_empty(),
        "{} of {rows} rows failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// ---- f32 replay (row PSYCHRO-F32-API-FOR-THE-45-FUNCTIONS-2) ------------------------------------

/// Every row of every fixture file through the f32 API (`si32`, `ip32`), at the f32 tolerance of
/// the spec (`f32_tolerance` of the route). Rows whose inputs are binary32 values meet the row's
/// own expectation; the others meet the f64 API at the f32-rounded inputs (see `replay32.rs`).
#[test]
fn every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance() {
    let files = fixture_files();
    let (want_files, want_rows) = written_totals();
    assert_eq!(files.len(), want_files, "files written by the generator");
    let (mut rows, mut exact, mut rebased, mut errors) = (0, 0, 0, 0);
    let mut routes = std::collections::BTreeMap::<String, usize>::new();
    let mut failures = Vec::new();
    for (kind, function, path) in &files {
        let spec = load_spec(function);
        let report = common::replay32::replay32(&spec, &read_rows(path));
        rows += report.rows;
        exact += report.exact;
        rebased += report.rebased;
        errors += report.errors_checked;
        for (route, n) in &report.routes {
            *routes.entry(route.clone()).or_default() += n;
        }
        failures.extend(
            report
                .failures
                .iter()
                .map(|f| format!("{kind}/{function}: {f}")),
        );
    }
    for route in ["O", "X", "T", "M", "I", "L", "U"] {
        assert!(
            routes.get(route).is_some_and(|n| *n > 0),
            "no row of route {route} was replayed in f32"
        );
    }
    println!(
        "f32 rows replayed: {rows} ({exact} at their own expectation, {errors} of them expected errors; {rebased} against the f64 API at f32-rounded inputs); by route: {routes:?}"
    );
    assert_eq!(rows, want_rows, "rows written by the generator");
    assert_eq!(exact + rebased, rows);
    assert!(
        exact > 0 && errors > 0,
        "no row checked at its own expectation"
    );
    assert!(
        failures.is_empty(),
        "{} of {rows} rows failed in f32:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The first row of the oracle files that `pick` accepts and whose inputs are binary32 values.
fn first_f32_row(pick: impl Fn(&serde_json::Value) -> bool) -> (common::Spec, serde_json::Value) {
    for (kind, function, path) in fixture_files() {
        if kind != "oracle" {
            continue;
        }
        if let Some(row) = read_rows(&path)
            .into_iter()
            .find(|r| pick(r) && common::replay32::is_f32(&common::args_of(&r["inputs"])))
        {
            return (load_spec(&function), row);
        }
    }
    panic!("no such fixture row");
}

/// A valid row whose expected value is moved beyond its f32 tolerance fails the f32 replay.
#[test]
fn f32_replay_reports_a_row_beyond_its_f32_tolerance() {
    let (spec, mut row) = first_f32_row(|r| r["route"] == "O" && r.get("error").is_none());
    let clean = common::replay32::replay32(&spec, core::slice::from_ref(&row));
    assert!(clean.failures.is_empty(), "{:?}", clean.failures);
    let variant = row["variant"].as_str().expect("variant").to_string();
    let (name, want) = common::outputs_of(&row["expected"])
        .into_iter()
        .next()
        .expect("an expected value");
    let ulps = common::replay32::ulps_of(&spec, "O");
    let tol = common::replay32::tol32(&spec, &variant, &name, want, spec.tol["O"], ulps);
    // Four times the f32 tolerance away, in the unit of the tolerance (relative with the floor,
    // or K for a solver output).
    let step = if common::is_solver_output(&spec, &name) {
        4.0 * tol * if variant == "ip" { 9.0 / 5.0 } else { 1.0 }
    } else {
        4.0 * tol * (want.abs() + common::scale_of(&name))
    };
    row["expected"][name.as_str()] = serde_json::Value::String(format!("{:e}", want + step));
    let report = common::replay32::replay32(&spec, core::slice::from_ref(&row));
    assert_eq!(report.failures.len(), 1, "{:?}", report.failures);
    assert!(report.failures[0].contains("above the f32 tolerance"));
}

/// A row with an expected error is checked against that error in f32: the fixture error passes,
/// another error kind fails.
#[test]
fn f32_replay_checks_expected_errors() {
    let (spec, mut row) = first_f32_row(|r| r.get("error").is_some());
    let report = common::replay32::replay32(&spec, core::slice::from_ref(&row));
    assert_eq!(report.errors_checked, 1);
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    let other = if row["error"]["kind"] == "non_finite" {
        "out_of_range"
    } else {
        "non_finite"
    };
    row["error"]["kind"] = serde_json::Value::String(other.to_string());
    let report = common::replay32::replay32(&spec, core::slice::from_ref(&row));
    assert_eq!(report.errors_checked, 1);
    assert_eq!(report.failures.len(), 1, "{:?}", report.failures);
}
