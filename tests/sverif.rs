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
fn reject_fixture_overlap(
    fixtures: &[(String, serde_json::Value)],
    name: &str,
    unit: &str,
    width: &str,
    args: &Args,
    line: &str,
) {
    for (f, row) in fixtures {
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
            assert_ne!(*args, rounded, "fixture overlap: {line}");
        }
    }
}

#[test]
fn fresh_oracle_points() {
    let fixtures = sample_fixtures();
    let mut coverage = std::collections::BTreeSet::new();
    let mut failures = Vec::new();
    let mut unavailable = std::collections::BTreeMap::new();
    let mut compared = std::collections::BTreeMap::new();
    let specs: std::collections::BTreeMap<_, _> = common::spec_names()
        .into_iter()
        .map(|name| (name.clone(), load_spec(&name)))
        .collect();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(1)
    {
        let cells: Vec<_> = line.split('\t').collect();
        let (name, unit, width) = (cells[0], cells[1], cells[2]);
        let args = inputs(&cells);
        reject_fixture_overlap(&fixtures, name, unit, width, &args, line);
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
                    if text == "-" || text.starts_with("unavailable:") {
                        assert_eq!(route, "X", "oracle reference must be present");
                        let reason = if text == "-" {
                            "legacy:no-upstream"
                        } else {
                            text
                        };
                        *unavailable.entry(reason).or_insert(0_usize) += 1;
                        continue;
                    }
                    *compared.entry(route).or_insert(0_usize) += 1;
                    let want = text.parse().expect("reference float");
                    let got = outputs[cells[7]];
                    let bound = tolerance(spec, &cells, route, want);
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
    eprintln!("fresh references: compared {compared:?}; unavailable {unavailable:?}");
    if include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .next()
        .expect("header")
        .contains("upstream 3066345dc8cf91bf59134147cf917f982c1fce13")
    {
        assert!(
            compared.get("X").copied().unwrap_or(0) > 0,
            "pinned X has no comparisons"
        );
    }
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

fn fresh_rows() -> impl Iterator<Item = Vec<&'static str>> {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect())
}

fn call(c: &[&str], args: &Args) -> common::Called {
    if c[2] == "f32" {
        common::replay32::call32(c[1], c[0], args)
    } else {
        common::call(c[1], c[0], args)
    }
    .expect("public API present")
}

fn consumer_case(name: &str, unit: &str, width: &str, args: &Args) -> serde_json::Value {
    let spec = load_spec(name);
    let names = |field: &str| -> Vec<String> {
        spec.raw["variants"][unit][field]
            .as_array()
            .expect("fields")
            .iter()
            .map(|v| v["name"].as_str().expect("name").to_owned())
            .collect()
    };
    let inputs = names("inputs");
    let ordered: Vec<_> = inputs.iter().map(|n| args[n].to_string()).collect();
    serde_json::json!({"name":name, "unit":unit, "width":width,
        "inputs":inputs, "args":ordered, "outputs":names("outputs")})
}

fn tolerance(spec: &common::Spec, c: &[&str], route: &str, want: f64) -> f64 {
    if c[2] == "f32" {
        common::replay32::tol32(
            spec,
            c[1],
            c[7],
            want,
            spec.tol[route],
            common::replay32::ulps_of(spec, route),
        )
    } else {
        spec.tol[route]
    }
}

/// Given fresh O/X references, when binding consumers execute, then spec bounds apply.
#[test]
fn fresh_binding_consumers() {
    if std::env::var_os("RICEMATH_SVERIF_BINDINGS").is_none() {
        eprintln!("binding consumers unavailable: set RICEMATH_SVERIF_BINDINGS=1 after builds");
        return;
    }
    let mut cases = Vec::new();
    for c in fresh_rows() {
        let spec = load_spec(c[0]);
        let base = consumer_case(c[0], c[1], c[2], &inputs(&c));
        for (route, text) in [("O", c[8]), ("X", c[9])] {
            if text == "-" || text.starts_with("unavailable:") {
                continue;
            }
            let want: f64 = text.parse().expect("reference");
            let bound = tolerance(&spec, &c, route, want);
            // Convert the spec's metric into an absolute bound for external consumers.
            let factor = if common::is_solver_output(&spec, c[7]) {
                if c[1] == "ip" { 1.8 } else { 1.0 }
            } else {
                let d = want.abs() + common::scale_of(c[7]);
                if d > 0.0 { d } else { 1.0 }
            };
            let mut case = base.clone();
            case.as_object_mut().expect("case").extend(
                serde_json::json!({"output":c[7], "want":want, "bound":bound * factor,
                    "route":route})
                .as_object()
                .expect("reference")
                .clone(),
            );
            cases.push(case);
        }
    }
    append_error_contracts(&mut cases);
    append_fresh_error_contracts(&mut cases);
    let mut child = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/fresh_points.py", "--check-bindings"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("consumer runner");
    {
        use std::io::Write;
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(serde_json::to_string(&cases).expect("cases").as_bytes())
            .expect("write cases");
    }
    assert!(child.wait().expect("consumers").success());
}

/// Given host and ARM builds, when these records match, then status and output bits agree.
#[test]
fn fresh_architecture_contract() {
    let mut records = Vec::new();
    for c in fresh_rows() {
        let args = inputs(&c);
        let got = call(&c, &args).expect("fresh successful input")[c[7]];
        records.push(format!(
            "ARCH {} {} {} {} {} {:016x}",
            c[0],
            c[1],
            c[2],
            c[3],
            c[7],
            got.to_bits()
        ));
        for name in args.keys() {
            let mut invalid = args.clone();
            invalid.insert(name.clone(), f64::NAN);
            let error = call(&c, &invalid).expect_err("NaN");
            assert_eq!(error.kind().as_str(), "non_finite");
            assert_eq!(error.input(), name);
            records.push(format!(
                "ARCH {} {} {} {} {} {}",
                c[0],
                c[1],
                c[2],
                c[3],
                error.kind().as_str(),
                error.input()
            ));
        }
    }
    records.sort();
    records.dedup();
    for record in records {
        println!("{record}");
    }
}

fn append_error_contracts(cases: &mut Vec<serde_json::Value>) {
    // Fixture errors are independent oracle contracts, including every reachable kind.
    // They supplement fresh numerical inputs without pretending to be fresh X evidence.
    for (_, name, path) in common::fixture_files() {
        if path.parent().expect("parent").file_name().expect("route") != "oracle" {
            continue;
        }
        for row in common::read_rows(&path) {
            if row.get("error").is_none() {
                continue;
            }
            let unit = row["variant"].as_str().expect("unit");
            let args = common::args_of(&row["inputs"]);
            // Only exactly representable f32 inputs retain the independent error reference.
            for width in ["f64", "f32"] {
                if width == "f32"
                    && args.values().any(|v| {
                        v.is_finite()
                            && f64::from(common::replay32::round32(*v)).to_bits() != v.to_bits()
                    })
                {
                    continue;
                }
                let mut case = consumer_case(&name, unit, width, &args);
                case["error"] = row["error"].clone();
                cases.push(case);
            }
        }
    }
}

fn append_fresh_error_contracts(cases: &mut Vec<serde_json::Value>) {
    let mut seen = std::collections::BTreeSet::new();
    for c in fresh_rows() {
        if !seen.insert((c[0], c[1], c[2])) {
            continue;
        }
        let spec = load_spec(c[0]);
        let variant = &spec.raw["variants"][c[1]];
        let definitions = variant["inputs"].as_array().expect("inputs");
        let args = inputs(&c);
        let base = consumer_case(c[0], c[1], c[2], &args);
        for definition in definitions {
            let name = definition["name"].as_str().expect("input");
            let mut probes = vec![
                (f64::NAN, "non_finite"),
                (f64::INFINITY, "non_finite"),
                (f64::NEG_INFINITY, "non_finite"),
            ];
            for (side, direction) in [("min", -1.0), ("max", 1.0)] {
                if let Some(edge) = definition["range"][side].as_f64() {
                    probes.push((
                        edge + direction * edge.abs().max(1.0) * 0.125,
                        "out_of_range",
                    ));
                }
            }
            if name == "pressure" {
                probes.extend([(0.0, "out_of_range"), (-1.25, "out_of_range")]);
            }
            if matches!(name, "t_wet_bulb" | "t_dew_point") {
                if let Some(dry) = args.get("t_dry_bulb") {
                    probes.push((dry + 3.125, "inconsistent_inputs"));
                }
            }
            if name == "vap_pres" {
                if let Some(pressure) = args.get("pressure") {
                    probes.push((pressure + 0.125, "inconsistent_inputs"));
                }
            }
            for (value, kind) in probes {
                // Preserve temperature ordering when probing a range guard alone.
                if kind == "out_of_range" && violates_temperature_order(&args, name, value) {
                    continue;
                }
                let mut probe = args.clone();
                probe.insert(name.to_owned(), value);
                let mut case = base.clone();
                case["args"] = consumer_case(c[0], c[1], c[2], &probe)["args"].clone();
                let input = if kind == "inconsistent_inputs" && name == "vap_pres" {
                    "pressure"
                } else {
                    name
                };
                case["error"] = serde_json::json!({"kind":kind, "input":input});
                case["fresh_error"] = true.into();
                cases.push(case);
            }
        }
    }
}

fn violates_temperature_order(args: &Args, name: &str, value: f64) -> bool {
    let value_of = |n: &str| {
        if n == name {
            Some(value)
        } else {
            args.get(n).copied()
        }
    };
    let Some(dry) = value_of("t_dry_bulb") else {
        return false;
    };
    ["t_wet_bulb", "t_dew_point"]
        .iter()
        .any(|n| value_of(n).is_some_and(|moisture| moisture > dry))
}
