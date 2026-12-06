use super::common::*;

// Each integration target compiles its own helper module; verify its spec and replay contract.
#[test]
fn spec_metadata_and_replay_counts_agree() {
    let name = "sat_vap_pres";
    assert!(spec_names().iter().any(|n| n == name));
    let spec = load_spec(name);
    assert_eq!(spec.name, name);
    assert_eq!(
        spec.edge_cases,
        spec.raw["edge_cases"]
            .as_array()
            .expect("edge cases")
            .iter()
            .map(|v| v.as_str().expect("edge code").to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        spec.solver,
        spec.raw["behaviour"].get("solver_tolerance").is_some()
    );
    assert_eq!(
        spec.solver_tolerance,
        spec.raw["behaviour"]["solver_tolerance"]
            .as_f64()
            .unwrap_or(0.0)
    );
    let path = fixture_files()
        .into_iter()
        .find(|(kind, function, _)| kind == "oracle" && function == name)
        .expect("oracle fixture")
        .2;
    let rows = read_rows(&path);
    let report = replay::replay(&spec, &rows);
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    assert_eq!(report.rows, rows.len());
    assert_eq!(report.routes.values().sum::<usize>(), rows.len());
    assert_eq!(
        report.by_route.values().map(|c| c.rows).sum::<usize>(),
        rows.len()
    );
    assert!(report.by_route.values().all(|c| c.failed == 0));
    let report32 = replay32::replay32(&spec, &rows);
    assert!(report32.failures.is_empty(), "{:?}", report32.failures);
    assert_eq!(report32.rows, rows.len());
    assert_eq!(report32.exact + report32.rebased, rows.len());
    assert_eq!(report32.routes.values().sum::<usize>(), rows.len());
    assert_eq!(
        report32.errors_checked,
        rows.iter().filter(|r| r.get("error").is_some()).count()
    );
}
