//! Independent fresh oracle probes, evaluated at the actual caller inputs.
mod common;
use common::{Args, load_spec};

fn inputs(c: &[&str]) -> Args {
    c[4..7]
        .iter()
        .filter(|s| **s != "-")
        .map(|s| {
            let (k, v) = s.split_once('=').expect("named input");
            (k.to_string(), v.parse().expect("float input"))
        })
        .collect()
}

fn check_inventory(coverage: &std::collections::BTreeSet<(&str, &str, &str)>) {
    for name in common::spec_names() {
        let spec = load_spec(&name);
        assert!(!spec.numerical.is_empty() && !spec.edge_cases.is_empty());
        assert_eq!(
            spec.edge_cases,
            common::replay::strings(&spec.raw["edge_cases"])
        );
        assert!(spec.solver_tolerance >= 0.0);
        for unit in ["si", "ip"] {
            if spec.raw["variants"].get(unit).is_some() {
                for width in ["f64", "f32"] {
                    assert!(
                        coverage.contains(&(name.as_str(), unit, width)),
                        "missing {name} {unit} {width}"
                    );
                }
            }
        }
    }
}
fn sample_fixtures() -> Vec<(String, serde_json::Value)> {
    common::fixture_files()
        .into_iter()
        .flat_map(|(_, name, path)| {
            {
                let rows = common::read_rows(&path);
                let spec = load_spec(&name);
                let sample = &rows[..1];
                assert_eq!(common::replay::replay(&spec, sample).failures.len(), 0);
                assert_eq!(common::replay32::replay32(&spec, sample).failures.len(), 0);
                rows
            }
            .into_iter()
            .map(move |row| (name.clone(), row))
        })
        .collect()
}
#[test]
fn fresh_oracle_points() {
    let fixtures = sample_fixtures();
    let mut coverage = std::collections::BTreeSet::new();
    let mut failures = Vec::new();
    let specs: std::collections::BTreeMap<_, _> = common::spec_names()
        .into_iter()
        .map(|name| {
            let spec = load_spec(&name);
            (name, spec)
        })
        .collect();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(1)
    {
        let cells: Vec<_> = line.split('\t').collect();
        let (name, unit, width) = (cells[0], cells[1], cells[2]);
        let args = inputs(&cells);
        for (f, row) in &fixtures {
            if f == name && row["variant"] == unit {
                let old = common::args_of(&row["inputs"]);
                let rounded = if width == "f32" {
                    old.into_iter()
                        .map(|(k, v)| {
                            (
                                k,
                                f64::from(v.to_string().parse::<f32>().expect("rounded fixture")),
                            )
                        })
                        .collect()
                } else {
                    old
                };
                assert_ne!(args, rounded, "fixture overlap: {line}");
            }
        }
        let spec = &specs[name];
        let result = if width == "f32" {
            common::replay32::call32(unit, name, &args)
        } else {
            common::call(unit, name, &args)
        }
        .expect("public API present");
        coverage.insert((name, unit, width));
        match result {
            Ok(outputs) => {
                for (route, text) in [("O", cells[8]), ("X", cells[9])] {
                    if text == "-" {
                        continue;
                    }
                    let want = text.parse().expect("reference float");
                    let got = outputs[cells[7]];
                    let bound = if width == "f32" {
                        common::replay32::tol32(
                            spec,
                            unit,
                            cells[7],
                            want,
                            spec.tol[route],
                            common::replay32::ulps_of(spec, route),
                        )
                    } else {
                        spec.tol[route]
                    };
                    let error = common::measure(spec, unit, cells[7], got, want);
                    if error > bound || !error.is_finite() {
                        failures.push(format!(
                            "{line}: got {got:.17e}, {route} error {error:e} > {bound:e}"
                        ));
                    }
                }
            }
            Err(error) => failures.push(format!("{line}: unexpected {error}")),
        }
    }
    check_inventory(&coverage);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn nonfinite_arguments_name_the_public_input() {
    let mut seen = std::collections::BTreeSet::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        if !seen.insert((c[0], c[1], c[2])) {
            continue;
        }
        let args = inputs(&c);
        for name in args.keys() {
            for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut probe = args.clone();
                probe.insert(name.clone(), invalid);
                let result = if c[2] == "f32" {
                    common::replay32::call32(c[1], c[0], &probe)
                } else {
                    common::call(c[1], c[0], &probe)
                };
                let error = result
                    .expect("function")
                    .expect_err("nonfinite input rejected");
                assert_eq!(error.kind().as_str(), "non_finite", "{}", c[0]);
                assert_eq!(error.input(), name, "{}", c[0]);
            }
        }
    }
}

#[test]
fn generated_exclusions_name_substitute_coverage() {
    // Given the generated specs, when exclusions are read, then each names substitute coverage.
    for name in common::spec_names() {
        let spec = load_spec(&name);
        let exclusions = spec.raw["edge_cases_excluded"].as_object().unwrap();
        for (code, reason) in exclusions {
            let text = reason.as_str().unwrap();
            assert!(
                text.contains("substitute coverage:"),
                "{name} {code}: {text}"
            );
            assert!(
                !text.contains("an f32 path is not offered"),
                "{name} {code}"
            );
        }
        let s13 = exclusions["S13"].as_str().unwrap();
        assert!(s13.contains("tests/f32_api.rs") && s13.contains("tests/fixtures_replay.rs"));
        if spec.raw["depends_on"].as_array().is_some_and(|deps| {
            deps.iter()
                .any(|dep| load_spec(dep.as_str().unwrap()).solver_tolerance > 0.0)
        }) && let Some(reason) = exclusions.get("S07")
        {
            assert!(
                !reason.as_str().unwrap().contains("has no solver"),
                "{name}"
            );
        }
    }
}

#[test]
fn documentation_describes_present_bindings() {
    // Given current bindings, when scope docs are read, then both Python implementations are named.
    let plan = include_str!("../PLAN.md");
    assert!(plan.contains("ctypes (`python/`) and pyo3 (`python/pyo3/`)"));
    assert!(!plan.contains("The Python package is in the repository ricemath-thermo-python."));
    let generator = include_str!("../tools/oracle/specgen.py");
    assert!(!generator.contains("an f32 path is not offered"));
}

#[test]
fn generated_exclusion_documentation_is_current() {
    // Given spec prose, when checked through its generator, then it is current without numeric edits.
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/oracle/specgen.py", "--check-exclusions"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn public_numeric_docs_name_units_ranges_and_sources() {
    // Given every numeric signature, when docs are checked against its spec, then inputs have units and ranges.
    for (unit, source) in [
        ("si", include_str!("../src/si.rs")),
        ("ip", include_str!("../src/ip.rs")),
    ] {
        let mut docs = String::new();
        for line in source.lines() {
            if let Some(doc) = line.strip_prefix("///") {
                docs.push_str(doc.trim());
                docs.push(' ');
            } else if let Some(signature) = line.strip_prefix("pub fn ") {
                let name = signature.split('(').next().unwrap();
                let spec = load_spec(name);
                let arguments = docs
                    .split("# Arguments")
                    .nth(1)
                    .unwrap()
                    .split("# Returns")
                    .next()
                    .unwrap();
                for input in spec.raw["variants"][unit]["inputs"].as_array().unwrap() {
                    let arg = input["name"].as_str().unwrap();
                    let entry = arguments
                        .split(&format!("* `{arg}`:"))
                        .nth(1)
                        .unwrap()
                        .split("* `")
                        .next()
                        .unwrap();
                    assert!(
                        entry.contains(input["unit"].as_str().unwrap()),
                        "{unit} {name} {arg}: units"
                    );
                    let range = &input["range"];
                    if range.is_object() {
                        assert!(
                            entry.contains("Valid") || entry.contains("exact ends"),
                            "{unit} {name} {arg}: range"
                        );
                    } else {
                        assert!(
                            entry.contains("no range"),
                            "{unit} {name} {arg}: unstated range"
                        );
                    }
                }
                assert!(
                    docs.contains("# Sources")
                        && docs.contains("3066345dc8cf91bf59134147cf917f982c1fce13"),
                    "{unit} {name}: citation"
                );
                assert!(docs.contains("# Examples") && docs.contains("```"));
                docs.clear();
            } else if !line.trim().is_empty() && !line.starts_with("#[") {
                docs.clear();
            }
        }
    }
}
