//! The specs and fixtures of this repository pass the checker.

use std::path::Path;

#[test]
fn repository_specs_and_fixtures_have_no_problems() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let report = speccheck::check_dir(
        &root.join("spec/psychro"),
        Some(&root.join("tests/fixtures")),
    )
    .expect("spec directory can be read");
    let text: Vec<String> = report.problems.iter().map(ToString::to_string).collect();
    assert!(text.is_empty(), "{}", text.join("\n"));
    assert_eq!(report.specs, 45, "one spec for each of the 45 functions");
}
