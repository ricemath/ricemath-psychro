use super::*;

#[test]
fn given_specs_when_pages_render_then_g1_to_g7_are_fixed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ctx = load(&root).expect("repository documentation sources");
    assert_eq!(ctx.specs.len(), 45);
    for (name, spec) in &ctx.specs {
        let html = function_page(&ctx, name, spec);
        assert!(!text(spec, "formula_tex").is_empty(), "{name}: G1");
        assert!(html.contains("<h2>Formula</h2>"), "{name}: G1");
        assert!(
            text(&spec["accuracy"]["numerical"], "basis").contains("validation-report.json"),
            "{name}: G2"
        );
        for route in spec["validation"].as_array().expect("routes") {
            assert!(!text(route, "tolerance_unit").is_empty(), "{name}: G3");
            assert!(
                html.contains(&esc(text(route, "tolerance_unit"))),
                "{name}: G3"
            );
        }
        assert!(!html.contains("Description missing"), "{name}: G4");
        for code in spec["edge_cases"].as_array().expect("edge codes") {
            let code = code.as_str().expect("code");
            assert!(
                html.contains(&format!(
                    "<code>{code}</code>: {}",
                    esc(edge_description(code))
                )),
                "{name}: G4"
            );
        }
        for (code, reason) in spec["edge_cases_excluded"].as_object().expect("exclusions") {
            assert!(
                html.contains(&format!(
                    "<dt><code>{code}</code></dt><dd>{} Excluded: {}</dd>",
                    esc(edge_description(code)),
                    esc(reason.as_str().expect("exclusion reason"))
                )),
                "{name}: G4 excluded {code}"
            );
        }
        if text(&spec["accuracy"]["model"], "statement") == "not stated" {
            assert!(
                html.contains("Model accuracy is not established"),
                "{name}: G5"
            );
        }
        assert!(html.contains("Largest absolute error"), "{name}: G7");
        assert!(
            html.contains("relative error depends on the scale zero"),
            "{name}: G7"
        );
    }
}

#[test]
fn given_findings_when_scoped_then_f1_and_fixed_markers_are_correct() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ctx = load(&root).expect("repository documentation sources");
    assert!(
        ctx.findings_for("dry_air_enthalpy")
            .iter()
            .all(|f| f.id != "F1")
    );
    assert!(
        ctx.findings_for("sat_vap_pres")
            .iter()
            .any(|f| f.id == "F1")
    );
    assert!(
        ctx.findings_for("t_dew_point_from_rel_hum")
            .iter()
            .any(|f| f.id == "F1")
    );
    let findings = std::fs::read_to_string(root.join("docs/psy-4-findings.md")).expect("findings");
    for line in findings.lines().filter(|l| l.starts_with("| G")) {
        assert!(line.contains("fixed 2026-12"));
    }
}

#[test]
fn given_edge_table_when_codes_render_then_all_have_descriptions() {
    for code in speccheck_codes() {
        assert_ne!(edge_description(&code), "Description missing");
    }
    assert_eq!(edge_description("unknown"), "Description missing");
}

fn speccheck_codes() -> impl Iterator<Item = String> {
    (1..=14).map(|i| format!("S{i:02}"))
}
