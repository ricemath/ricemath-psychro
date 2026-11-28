//! Replays every fixture file (103 files, 10354 rows) against the implementation, with the
//! tolerance that the spec of the function gives for the route of each row.

mod common;

use common::{fixture_files, load_spec, read_rows};

#[test]
fn every_fixture_row_passes_at_the_spec_tolerance() {
    let files = fixture_files();
    assert_eq!(files.len(), 103, "the fixture set has 103 files");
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
    assert_eq!(rows, 10354, "the fixture set has 10354 rows");
    assert!(
        failures.is_empty(),
        "{} of {rows} rows failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
