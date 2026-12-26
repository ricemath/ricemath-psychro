//! The f32 contract text in the plan and the spec format; it reads repository files that the package leaves out.
#![cfg(test)]

#[test]
fn documented_contract() {
    let plan = include_str!("../PLAN.md");
    let format = include_str!("../docs/spec-format.md");
    assert!(plan.contains("f32 (S13): **yes**"));
    assert!(plan.contains("`si32` and"));
    assert!(plan.contains("`ip32`"));
    assert!(plan.contains("without shadowing"));
    assert!(format.contains("Unless a function's spec explicitly states a precision exception"));
    assert!(format.contains("widen each f32 input exactly"));
    assert!(format.contains("round each successful numeric result to f32 once at the end"));
    assert!(format.contains("errors pass through unchanged"));
    let dod = include_str!("../docs/sverif/dod.md");
    let policy = dod
        .lines()
        .find(|line| line.starts_with("| D6.4 |"))
        .unwrap();
    for family in [
        "exact conversions",
        "closed formulas",
        "iterative solvers",
        "composites",
        "bundles",
    ] {
        assert!(policy.contains(family), "D45 omits {family}");
    }
    assert!(policy.contains("compute in f64"));
    assert!(policy.contains("once to f32"));
    assert!(!policy.contains("general algorithms/types use the caller number type"));
}
