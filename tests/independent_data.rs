//! The generated report and function pages distinguish formula checks from code checks.

use std::fs;
use std::path::Path;

use serde_json::Value;

#[test]
fn given_specs_when_report_generated_then_yes_count_matches_independent_routes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report: Value = serde_json::from_str(
        &fs::read_to_string(root.join("validation-report.json")).expect("report"),
    )
    .expect("report JSON");
    let functions = report["functions"].as_object().expect("functions");
    let (mut specs, mut independent_specs) = (0, 0);
    for entry in fs::read_dir(root.join("spec/psychro")).expect("spec directory") {
        let path = entry.expect("spec entry").path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let spec: Value =
            serde_yaml_ng::from_str(&fs::read_to_string(&path).expect("spec")).expect("spec YAML");
        let routes = spec["validation"].as_array().expect("routes");
        let table = routes.iter().any(|route| route["kind"] == "T");
        let model = routes.iter().any(|route| route["kind"] == "M");
        specs += 1;
        independent_specs += usize::from(table || model);
        let expected = match (table, model) {
            (true, _) => "yes (table)",
            (false, true) => "yes (other model)",
            (false, false) => "no",
        };
        let name = path.file_stem().expect("stem").to_str().expect("name");
        assert_eq!(
            functions[name]["formula_checked_against_independent_data"], expected,
            "report for {name}"
        );
        let page = fs::read_to_string(root.join(format!("site/functions/{name}.html")))
            .expect("function page");
        assert!(
            page.contains(&format!(
                "<p>Formula checked against independent data: {expected}</p>"
            )),
            "page for {name}"
        );
    }
    assert_eq!(functions.len(), specs);
    let yes = functions
        .values()
        .filter(|function| {
            function["formula_checked_against_independent_data"]
                .as_str()
                .expect("independent data label")
                .starts_with("yes (")
        })
        .count();
    assert_eq!(yes, independent_specs);
}
