//! Replays every fixture file against the implementation, with the
//! tolerance that the spec of the function gives for the route of each row.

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
