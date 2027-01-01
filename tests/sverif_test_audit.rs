//! F1 audit: executable spec-edge coverage, replay bounds and source exclusions.
#![cfg(test)]

#[path = "common/all_used.rs"]
mod all_used;
mod common;

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn source(path: &str) -> Option<String> {
    match fs::read_to_string(root().join(path)) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("audit unavailable in unpacked package: {path}");
            None
        }
        Err(error) => panic!("cannot read {path}: {error}"),
    }
}

fn assertion_source(path: &str, name: &str) {
    let Some(text) = source(path) else { return };
    let start = text
        .find(&format!("fn {name}("))
        .expect("mapped test exists");
    let body = text.get(start..).expect("test body");
    let body = body.split("\n#[test]").next().expect("test section");
    assert!(body.contains("assert"), "{path}::{name}: no assertion");
    assert!(
        !body.contains("#[ignore"),
        "{path}::{name}: ignored evidence"
    );
}

/// Given every included edge, replay its actual rows, rather than accepting a label alone.
#[test]
fn every_spec_edge_has_an_assertion_or_a_stated_exclusion() {
    let files = common::fixture_files();
    let mut checked = 0;
    let mut excluded = 0;
    for name in common::spec_names() {
        let spec = common::load_spec(&name);
        let mut by_edge: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for (_, function, path) in &files {
            if function != &name {
                continue;
            }
            for row in common::read_rows(path) {
                for code in row["edge"].as_array().into_iter().flatten() {
                    by_edge
                        .entry(code.as_str().expect("edge id").to_owned())
                        .or_default()
                        .push(row.clone());
                }
            }
        }
        let exclusions = spec.raw["edge_cases_excluded"]
            .as_object()
            .expect("exclusion map");
        for code in &spec.edge_cases {
            assert!(
                !exclusions.contains_key(code),
                "{name}/{code}: included and excluded"
            );
            match code.as_str() {
                "S12" => assertion_source(
                    "tests/edge_cases.rs",
                    "s12_batch_input_has_one_result_per_element",
                ),
                "S14" => assertion_source(
                    "tests/edge_cases.rs",
                    "s14_results_are_deterministic_and_exact_functions_are_bit_exact",
                ),
                _ => {
                    let rows = by_edge
                        .get(code)
                        .unwrap_or_else(|| panic!("{name}/{code}: no assertion inputs"));
                    let report = common::replay::replay(&spec, rows);
                    assert_eq!(report.rows, rows.len(), "{name}/{code}: replayed rows");
                    assert!(
                        report.failures.is_empty(),
                        "{name}/{code}: {:?}",
                        report.failures
                    );
                    let report32 = common::replay32::replay32(&spec, rows);
                    assert_eq!(
                        report32.rows,
                        rows.len(),
                        "{name}/{code}: f32 replayed rows"
                    );
                    assert!(
                        report32.failures.is_empty(),
                        "{name}/{code}: {:?}",
                        report32.failures
                    );
                }
            }
            checked += 1;
        }
        excluded += check_exclusions(&spec);
        let all: BTreeSet<_> = spec
            .edge_cases
            .iter()
            .chain(exclusions.keys())
            .cloned()
            .collect();
        let expected: BTreeSet<_> = (1..=14).map(|i| format!("S{i:02}")).collect();
        assert_eq!(all, expected, "{name}: all edge ids must be accounted for");
    }
    assert!(checked > 0 && excluded > 0);
    eprintln!(
        "edge audit: {checked} included mappings replayed or linked; {excluded} stated exclusions"
    );
}

fn check_exclusions(spec: &common::Spec) -> usize {
    let name = &spec.name;
    let exclusions = spec.raw["edge_cases_excluded"]
        .as_object()
        .expect("exclusion map");
    for (code, why) in exclusions {
        let why = why.as_str().expect("exclusion reason");
        assert!(
            !spec.edge_cases.contains(code),
            "{name}/{code}: conflicting exclusion"
        );
        let (reason, substitute) = why
            .split_once("substitute coverage:")
            .unwrap_or_else(|| panic!("{name}/{code}: no substitute: {why}"));
        assert!(
            !reason.trim().is_empty() && !substitute.trim().is_empty(),
            "{name}/{code}: {why}"
        );
        assert!(
            !why.contains("an f32 path is not offered"),
            "{name}/{code}: obsolete reason"
        );
    }
    exclusions.len()
}

type Observation = Result<Vec<(String, u64)>, (String, String)>;

fn observation(variant: &str, name: &str, args: &common::Args, single: bool) -> Observation {
    let result = if single {
        common::replay32::call32(variant, name, args)
    } else {
        common::call(variant, name, args)
    }
    .expect("public function");
    result
        .map(|outputs| {
            outputs
                .into_iter()
                .map(|(name, value)| (name, value.to_bits()))
                .collect()
        })
        .map_err(|error| (error.kind().as_str().to_owned(), error.input().to_owned()))
}

/// S12/S14 have no fixture labels: assert their scalar-map and repeatability contracts per API.
#[test]
fn nonfixture_edges_are_asserted_for_every_function_and_precision() {
    for name in common::spec_names() {
        let spec = common::load_spec(&name);
        let rows = common::read_rows(&root().join(format!("tests/fixtures/oracle/{name}.jsonl")));
        for variant in spec.raw["variants"].as_object().expect("variants").keys() {
            let valid = rows
                .iter()
                .find(|row| {
                    row["variant"] == *variant && row["route"] == "O" && row.get("error").is_none()
                })
                .expect("valid input");
            let args = common::args_of(&valid["inputs"]);
            let mut invalid = args.clone();
            *invalid.values_mut().next().expect("input") = f64::NAN;
            for single in [false, true] {
                let call = |a: &common::Args| observation(variant, &name, a, single);
                let empty: Vec<Observation> =
                    core::iter::empty::<&common::Args>().map(call).collect();
                assert!(empty.is_empty(), "{name}/{variant}: S12 empty");
                let first = call(&args);
                assert!(first.is_ok(), "{name}/{variant}: valid input");
                let singleton: Vec<_> = [&args].into_iter().map(call).collect();
                assert_eq!(
                    singleton.as_slice(),
                    core::slice::from_ref(&first),
                    "{name}/{variant}: S12 singleton"
                );
                let mixed: Vec<_> = [&args, &invalid, &args].into_iter().map(call).collect();
                assert_eq!(mixed.len(), 3, "{name}/{variant}: S12 length");
                assert_eq!(mixed.first(), Some(&first));
                assert!(mixed.get(1).expect("invalid element").is_err());
                assert_eq!(
                    mixed.last(),
                    Some(&first),
                    "{name}/{variant}: S12 error isolation"
                );
                for row in rows
                    .iter()
                    .filter(|row| row["variant"] == *variant && row["route"] == "O")
                {
                    let inputs = common::args_of(&row["inputs"]);
                    assert_eq!(
                        call(&inputs),
                        call(&inputs),
                        "{name}/{variant}: S14 output/error bits"
                    );
                }
            }
        }
    }
}

/// Independently encode the quantity floors specified by docs/spec-format.md.
fn floor(quantity: &str) -> f64 {
    match quantity {
        "hum_ratio" | "specific_hum" | "sat_hum_ratio" => 1e-7,
        "vapor_pressure_deficit" => 1e-9,
        "t_dry_bulb"
        | "t_dew_point"
        | "t_wet_bulb"
        | "t_celsius"
        | "t_kelvin"
        | "t_fahrenheit"
        | "t_rankine"
        | "rel_hum"
        | "degree_of_saturation"
        | "sat_air_enthalpy"
        | "dry_air_enthalpy"
        | "moist_air_enthalpy"
        | "enthalpy"
        | "standard_atm_temperature" => 1.0,
        _ => 0.0,
    }
}

fn solver_output(raw: &Value, quantity: &str) -> bool {
    raw["behaviour"].get("solver_tolerance").is_some()
        && matches!(quantity, "t_dew_point" | "t_wet_bulb")
}

/// Given each route and output, compare the loaded policy with raw YAML and independent metrics.
#[test]
fn replay_tolerances_and_normalization_match_each_spec() {
    assert!(
        common::findings::EXCEPTIONS.is_empty(),
        "measured exceptions widen spec bounds"
    );
    for name in common::spec_names() {
        let spec = common::load_spec(&name);
        for route in spec.raw["validation"].as_array().expect("routes") {
            let kind = route["kind"].as_str().expect("kind");
            let Some(bound) = route["tolerance"].as_f64() else {
                continue;
            };
            assert_eq!(spec.tol[kind], bound, "{name}/{kind}: route bound");
            assert_eq!(
                route["f32_tolerance"]["f64_tolerance"].as_f64(),
                Some(bound)
            );
            let ulps = route["f32_tolerance"]["f32_ulps"]
                .as_f64()
                .expect("f32 bound");
            assert_eq!(spec.f32_ulps[kind], ulps, "{name}/{kind}: f32 spacing");
            for (variant, data) in spec.raw["variants"].as_object().expect("variants") {
                for output in data["outputs"].as_array().expect("outputs") {
                    let quantity = output["name"].as_str().expect("output name");
                    for want in [0.0_f64, -1.0, 1.0, 1024.0] {
                        let solver = solver_output(&spec.raw, quantity);
                        let factor = if solver {
                            if variant == "ip" { 5.0 / 9.0 } else { 1.0 }
                        } else {
                            let denominator = want.abs() + floor(quantity);
                            if denominator > 0.0 {
                                1.0 / denominator
                            } else {
                                1.0
                            }
                        };
                        let error = common::measure(&spec, variant, quantity, want + 1.0, want);
                        // Division and multiplication by a reciprocal need not round identically.
                        assert!(
                            (error - factor).abs() <= f64::EPSILON * factor,
                            "{name}/{variant}/{quantity}: metric"
                        );
                        let rounded = common::replay32::round32(want).abs();
                        let bits = rounded.to_bits();
                        let next = f64::from(f32::from_bits(bits + 1));
                        let spacing = next - f64::from(rounded);
                        let expected = bound.max(ulps * spacing * factor);
                        let actual =
                            common::replay32::tol32(&spec, variant, quantity, want, bound, ulps);
                        assert!(
                            (actual - expected).abs() <= f64::EPSILON * expected,
                            "{name}/{kind}/{quantity}: f32 bound"
                        );
                    }
                    assert!(common::measure(&spec, variant, quantity, f64::NAN, 0.0).is_infinite());
                }
            }
        }
    }
}

/// Given an out-of-bound reference, the replay must reject it at that route's own bound.
#[test]
fn replay_rejects_widened_route_bounds() {
    for name in common::spec_names() {
        let spec = common::load_spec(&name);
        let rows = common::read_rows(&root().join(format!("tests/fixtures/oracle/{name}.jsonl")));
        for variant in spec.raw["variants"].as_object().expect("variants").keys() {
            let row = rows
                .iter()
                .find(|r| r["variant"] == *variant && r["route"] == "O" && r.get("error").is_none())
                .expect("successful oracle row");
            let args = common::args_of(&row["inputs"]);
            let got = common::call(variant, &name, &args)
                .expect("function")
                .expect("valid input");
            for kind in ["O", "X", "L", "M"] {
                let Some(bound) = spec.tol.get(kind) else {
                    continue;
                };
                for (quantity, value) in &got {
                    let unit = if solver_output(&spec.raw, quantity) {
                        if variant == "ip" { 9.0 / 5.0 } else { 1.0 }
                    } else {
                        value.abs() + floor(quantity)
                    };
                    let mut bad = row.clone();
                    bad["id"] = "audit-negative-control".into();
                    bad["route"] = kind.into();
                    bad["expected"] = serde_json::to_value(&got).expect("outputs");
                    bad["expected"][quantity] = (value + 4.0 * bound * unit).into();
                    let report = common::replay::replay(&spec, &[bad]);
                    assert_eq!(
                        report.failures.len(),
                        1,
                        "{name}/{variant}/{kind}/{quantity}: accepts widened tolerance"
                    );
                }
            }
        }
    }
}

/// Remove comments and literals before looking for control flow. Preserve source line numbers.
fn code_only(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut pos = 0;
    let mut block = 0;
    let mut quote = false;
    let mut raw_end: Option<Vec<u8>> = None;
    while let Some(&byte) = bytes.get(pos) {
        let tail = bytes.get(pos..).expect("position");
        let mut consumed = 1;
        let mut visible = false;
        if let Some(end) = &raw_end {
            if tail.starts_with(end) {
                consumed = end.len();
                raw_end = None;
            }
        } else if block > 0 {
            if tail.starts_with(b"/*") {
                block += 1;
                consumed = 2;
            } else if tail.starts_with(b"*/") {
                block -= 1;
                consumed = 2;
            }
        } else if quote {
            if byte == b'\\' {
                consumed = 2.min(tail.len());
            } else if byte == b'"' {
                quote = false;
            }
        } else if tail.starts_with(b"//") {
            consumed = tail.iter().position(|b| *b == b'\n').unwrap_or(tail.len());
        } else if tail.starts_with(b"/*") {
            block = 1;
            consumed = 2;
        } else if byte == b'r' && tail.get(1).is_some_and(|b| *b == b'#' || *b == b'"') {
            let hashes = tail.iter().skip(1).take_while(|b| **b == b'#').count();
            if tail.get(1 + hashes) == Some(&b'"') {
                let mut end = vec![b'"'];
                end.extend(core::iter::repeat_n(b'#', hashes));
                raw_end = Some(end);
                consumed = hashes + 2;
            } else {
                visible = true;
            }
        } else if byte == b'"' {
            quote = true;
        } else if byte == b'\'' && tail.get(2) == Some(&b'\'') {
            consumed = 3;
        } else {
            visible = true;
        }
        for &part in tail.iter().take(consumed) {
            out.push(if visible || part == b'\n' { part } else { b' ' });
        }
        pos += consumed;
    }
    String::from_utf8(out).expect("source stays UTF-8")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("test directory") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Conservative inventory: every comparison and tolerance-helper call, every control exclusion.
/// This intentionally overreports structural comparisons rather than certifying numerical ones.
fn sites(text: &str) -> BTreeMap<(String, &'static str), Vec<String>> {
    let code = code_only(text);
    let mut function = "module".to_owned();
    let mut out: BTreeMap<(String, &'static str), Vec<String>> = BTreeMap::new();
    let lines: Vec<_> = code.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("#[ignore") {
            let following = lines
                .iter()
                .skip(index + 1)
                .find(|l| l.contains("fn "))
                .expect("ignored function");
            function = following
                .split("fn ")
                .nth(1)
                .expect("function")
                .split('(')
                .next()
                .expect("name")
                .trim()
                .to_owned();
        }
        let words: Vec<_> = line
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|s| !s.is_empty())
            .collect();
        if let Some(index) = words.iter().position(|word| *word == "fn")
            && let Some(name) = words.get(index + 1)
        {
            function = (*name).to_owned();
        }
        if words
            .iter()
            .any(|w| matches!(*w, "return" | "continue" | "ignore" | "cfg" | "cfg_attr"))
        {
            out.entry((function.clone(), "SKIP"))
                .or_default()
                .push(line.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        if line.contains("<=")
            || line.contains(">=")
            || line.contains(".abs(")
            || words
                .iter()
                .any(|w| matches!(*w, "tol" | "bound" | "tolerance" | "close" | "near" | "abs"))
            || (line.contains('<') && !line.contains("->"))
        {
            out.entry((function.clone(), "BOUND"))
                .or_default()
                .push(line.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    out
}

/// Given source exclusions/comparisons, each is accounted for in the F1 audit findings.
#[test]
fn every_conditional_and_tolerance_site_is_listed() {
    let Some(followups) = source("docs/sverif/followups.md") else {
        return;
    };
    let section = followups
        .split("<!-- F1 TEST AUDIT -->")
        .nth(1)
        .expect("F1 audit section");
    let mut files = Vec::new();
    rust_files(&root().join("tests"), &mut files);
    files.sort();
    let mut actual = BTreeSet::new();
    for path in files {
        let relative = path
            .strip_prefix(root())
            .expect("repository path")
            .to_string_lossy()
            .into_owned();
        if relative == "tests/sverif_test_audit.rs" {
            continue;
        }
        for ((function, kind), expressions) in
            sites(&fs::read_to_string(path).expect("test source"))
        {
            let key = format!(
                "{kind} {relative}::{function} ({}) [{}]",
                expressions.len(),
                expressions.join(" ; ")
            );
            assert!(actual.insert(key.clone()), "duplicate audit key {key}");
        }
    }
    let expected: BTreeSet<_> = section
        .lines()
        .filter_map(|line| line.strip_prefix("- `"))
        .map(|line| {
            let (key, reason) = line.split_once("`: ").expect("audit reason");
            assert!(reason.len() > 20, "{key}: specific reason required");
            key.to_owned()
        })
        .collect();
    let missing: Vec<_> = actual.difference(&expected).collect();
    let stale: Vec<_> = expected.difference(&actual).collect();
    for key in &missing {
        eprintln!("AUDIT-MISSING {key}");
    }
    assert!(
        missing.is_empty() && stale.is_empty(),
        "unlisted sites: {missing:?}; stale sites: {stale:?}"
    );
}

#[test]
fn scanner_ignores_comments_and_literals_but_keeps_real_exclusions() {
    let text = "// return;\n/* nested /* continue */ cfg */\nfn probe() {\nlet s = r##\"return; cfg\"##;\nlet t = \"ignore \\\" return\";\nreturn;\n}\n";
    let found = sites(text);
    assert_eq!(
        found.get(&("probe".to_owned(), "SKIP")).map(Vec::len),
        Some(1)
    );
    assert_eq!(found.len(), 1);
    assert_eq!(code_only(text).lines().count(), text.lines().count());
    let original = sites("fn check() { assert!(error <= 1e-12); }");
    let widened = sites("fn check() { assert!(error <= 1e-6); }");
    assert_ne!(
        original, widened,
        "changing a bound must invalidate the source record"
    );
    let ignored = sites("fn before() {}\n#[ignore = \"defect\"]\nfn after() {}");
    assert!(ignored.contains_key(&("after".to_owned(), "SKIP")));
}
