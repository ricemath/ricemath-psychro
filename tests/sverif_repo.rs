//! Oracle probe tests that read repository files or start other programs; the package leaves them out.
#![cfg(test)]
mod common;
mod tool_present;
use common::replay32::{tol32, ulps_of};
use common::{Args, load_spec};
use core::fmt::Write as _;
use std::io::Write;
use tool_present::tool_present;

const FRESH: &str = include_str!("sverif/generated/fresh_points.tsv");

type Table = std::collections::BTreeMap<String, Vec<Vec<String>>>;

/// Checks one exclusion against its exclusion map row and returns its substitute text.
fn check_exclusion(
    name: &str,
    spec: &common::Spec,
    code: &str,
    reason_text: &str,
    map: &Table,
) -> String {
    assert!(
        reason_text.contains("substitute coverage:"),
        "{name} {code}: {reason_text}"
    );
    let (why, substitute) = reason_text.split_once("substitute coverage:").unwrap();
    assert!(
        why.trim().trim_end_matches(';').len() > 10,
        "{name} {code}: reason"
    );
    let substitute = substitute.trim();
    let row = map
        .get(code)
        .and_then(|rows| rows.iter().find(|r| r[1] == substitute))
        .unwrap_or_else(|| panic!("{name} {code}: no exclusion map row"));
    for assertion in row[3].split("; ") {
        let (path, test_name) = assertion.split_once("::").unwrap();
        let body =
            std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert!(
            body.contains(&format!("fn {test_name}()")),
            "{code}: {assertion} missing"
        );
    }
    for word in substitute.split_whitespace() {
        let path = word.split("::").next().unwrap();
        if std::path::Path::new(word)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
        {
            assert!(row[3].contains(path), "{code}: {path} not mapped");
        }
    }
    for route in ["O", "X"] {
        if !row[4].contains(&format!("route {route}")) {
            continue;
        }
        let validation = spec.raw["validation"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["kind"] == route)
            .unwrap_or_else(|| panic!("{name} {code}: no route {route}"));
        assert!(
            validation["tolerance"].is_number(),
            "{name} {code}: {route} tolerance"
        );
        assert!(
            validation["f32_tolerance"]["f32_ulps"].is_number(),
            "{name} {code}: {route} f32_ulps"
        );
    }
    assert!(
        !reason_text.contains("an f32 path is not offered"),
        "{name} {code}"
    );
    substitute.to_owned()
}

#[test]
fn generated_exclusions_name_substitute_coverage() {
    // Given the generated specs, when exclusions are read, then each names substitute coverage.
    let map = report_table("## Exclusion map (R3-3)");
    let mut counts = std::collections::BTreeMap::<(String, String), usize>::new();
    for name in common::spec_names() {
        let spec = load_spec(&name);
        let exclusions = spec.raw["edge_cases_excluded"].as_object().unwrap();
        for (code, reason) in exclusions {
            let substitute = check_exclusion(&name, &spec, code, reason.as_str().unwrap(), &map);
            *counts.entry((code.clone(), substitute)).or_default() += 1;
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
    let rows: usize = map.values().map(Vec::len).sum::<usize>() - 1;
    assert_eq!(rows, counts.len(), "one exclusion map row for each pair");
    for ((code, substitute), count) in counts {
        let row = map[code.as_str()]
            .iter()
            .find(|r| r[1] == substitute)
            .unwrap();
        assert_eq!(row[2], count.to_string(), "{code}: spec count");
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
    if !tool_present("python3", "--version") {
        return;
    }
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/oracle/specgen.py", "--check-exclusions"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let result = match result {
        Ok(result) => result,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

/// Rows of the markdown table that follows `heading` in docs/sverif/report.md, keyed by first cell.
fn report_table(heading: &str) -> std::collections::BTreeMap<String, Vec<Vec<String>>> {
    let report = include_str!("../docs/sverif/report.md");
    let section = report.split(heading).nth(1).expect(heading);
    let mut rows = std::collections::BTreeMap::<String, Vec<Vec<String>>>::new();
    for line in section.lines().skip_while(|l| !l.starts_with('|')) {
        if !line.starts_with('|') {
            break;
        }
        if !line.starts_with("| ") {
            continue;
        }
        let cells: Vec<String> = line
            .trim_matches('|')
            .split(" | ")
            .map(|c| c.trim().to_owned())
            .collect();
        rows.entry(cells[0].clone()).or_default().push(cells);
    }
    rows
}

fn without_ticks(text: &str) -> String {
    text.replace('`', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn doc_comment_items(file: &str, source: &str) -> Vec<(String, String, String)> {
    let lines: Vec<&str> = source.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("pub ") else {
            continue;
        };
        let mut words = rest.split(|c: char| !(c.is_alphanumeric() || c == '_'));
        let kind = words.next().unwrap();
        if !["fn", "const", "struct", "enum", "type"].contains(&kind) {
            continue;
        }
        let name = words.find(|w| !w.is_empty()).unwrap();
        let mut j = i;
        while j > 0 && lines[j - 1].starts_with("#[") {
            j -= 1;
        }
        let mut k = j;
        while k > 0 && lines[k - 1].starts_with("///") {
            k -= 1;
        }
        let first = without_ticks(lines[k].trim_start_matches("///"));
        found.push((format!("{file}::{name}"), kind.to_owned(), first));
    }
    found
}

type ErrorSets = std::collections::BTreeMap<String, std::collections::BTreeSet<String>>;

/// Checks that each documented input of one function names its unit and its range.
fn check_doc_inputs(unit: &str, name: &str, docs: &str, spec: &common::Spec) {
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
        if input["range"].is_object() {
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
        docs.contains("# Sources") && docs.contains("3066345dc8cf91bf59134147cf917f982c1fce13"),
        "{unit} {name}: citation"
    );
    assert!(docs.contains("# Examples") && docs.contains("```"));
}

/// Returns the "name unit range" list that the report gives for the inputs of one variant.
fn expected_inputs(unit: &str, spec: &common::Spec) -> Vec<String> {
    spec.raw["variants"][unit]["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|input| {
            let range = if input["range"].is_object() {
                "range"
            } else {
                "no range"
            };
            format!(
                "{} {} {range}",
                input["name"].as_str().unwrap(),
                input["unit"].as_str().unwrap()
            )
        })
        .collect()
}

/// Checks that the report row and the docs name the same source locators.
fn check_row_sources(unit: &str, name: &str, docs: &str, spec: &common::Spec, row: &[String]) {
    let sources = without_ticks(docs.split("# Sources").nth(1).unwrap());
    let upstream = spec.raw["upstream"]["name"].as_str().unwrap();
    assert!(
        row[4].starts_with(&format!("{upstream}: ")),
        "{name}: upstream"
    );
    for citation in spec.raw["citations"].as_array().unwrap() {
        let locator = without_ticks(citation["locator"].as_str().unwrap());
        let read = citation["read"].as_str().unwrap();
        assert!(
            row[4].contains(&format!("{locator} (read: {read})")),
            "{name}: {locator}"
        );
        if locator != "missing" {
            assert!(
                sources.contains(&locator),
                "{unit} {name}: doc locator {locator}"
            );
        }
    }
}

/// Checks the item-specific report evidence for one function: units, ranges, errors and locators.
fn check_report_row(unit: &str, name: &str, docs: &str, audit: &Table, errors: &mut ErrorSets) {
    let spec = load_spec(name);
    check_doc_inputs(unit, name, docs, &spec);
    let row = &audit
        .get(name)
        .unwrap_or_else(|| panic!("{name}: no audit row"))[0];
    let inputs = row[1]
        .split(" / ")
        .find_map(|v| v.strip_prefix(&format!("{unit}: ")))
        .unwrap_or_else(|| panic!("{unit} {name}: no input cell"));
    let expected = expected_inputs(unit, &spec);
    assert_eq!(inputs, expected.join(", "), "{unit} {name}: report inputs");
    let kinds = docs
        .split("# Errors")
        .nth(1)
        .unwrap_or_else(|| panic!("{unit} {name}: no Errors section"))
        .split("# Examples")
        .next()
        .unwrap();
    let set = errors.entry(name.to_owned()).or_default();
    for item in kinds.split("* `").skip(1) {
        set.insert(item.split('`').next().unwrap().to_owned());
    }
    assert!(set.contains("non_finite"), "{unit} {name}: non_finite");
    if expected
        .iter()
        .any(|e| e.ends_with(" range") && !e.ends_with("no range"))
    {
        assert!(set.contains("out_of_range"), "{unit} {name}: out_of_range");
    }
    check_row_sources(unit, name, docs, &spec, row);
}

/// Checks every public numeric function of the si and ip modules and returns its error kinds.
fn audit_numeric_functions(audit: &Table) -> ErrorSets {
    let mut errors = ErrorSets::new();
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
                check_report_row(unit, name, &docs, audit, &mut errors);
                docs.clear();
            } else if !line.trim().is_empty() && !line.starts_with("#[") {
                docs.clear();
            }
        }
    }
    errors
}

/// Checks the report rows for the public items that are not numeric functions; returns the count.
fn audit_other_items() -> usize {
    let other = report_table("The eight other public items");
    let mut items = 0;
    for (file, source) in [
        ("batch", include_str!("../src/batch.rs")),
        ("error", include_str!("../src/error.rs")),
        (
            "single_precision",
            include_str!("../src/single_precision.rs"),
        ),
        ("system", include_str!("../src/system.rs")),
    ] {
        for (item, kind, first) in doc_comment_items(file, source) {
            let row = &other
                .get(&item)
                .unwrap_or_else(|| panic!("{item}: no audit row"))[0];
            assert_eq!((&row[1], &row[2]), (&kind, &first), "{item}");
            items += 1;
        }
    }
    assert_eq!(other.len() - 1, items, "one audit row for each other item");
    items
}

#[test]
fn public_numeric_docs_name_units_ranges_and_sources() {
    // Given every numeric signature, when docs are checked against its spec, then inputs have units and ranges.
    let audit = report_table("## Public item audit (R3-3)");
    let errors = audit_numeric_functions(&audit);
    let modules = [
        ("si", include_str!("../src/si.rs")),
        ("ip", include_str!("../src/ip.rs")),
        ("si32", include_str!("../src/si32.rs")),
        ("ip32", include_str!("../src/ip32.rs")),
    ];
    let names = common::spec_names();
    for name in &names {
        let row = &audit[name.as_str()][0];
        let kinds: Vec<&str> = errors[name.as_str()].iter().map(String::as_str).collect();
        assert_eq!(row[2], kinds.join(", "), "{name}: report errors");
        let exported: Vec<&str> = modules
            .iter()
            .filter(|(_, source)| source.contains(&format!("\npub fn {name}(")))
            .map(|(module, _)| *module)
            .collect();
        assert_eq!(row[3], exported.join(", "), "{name}: report modules");
    }
    assert!(audit_other_items() > 0, "other public items are audited");
    assert_eq!(
        audit.len() - 1,
        names.len(),
        "one audit row for each function"
    );
}

fn read_pinned_upstream(root: &std::path::Path) -> Option<String> {
    if !tool_present("git", "--version") {
        return None;
    }
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .map_err(|error| eprintln!("SKIP: git cannot start: {error}"))
            .ok()
            .map(|output| {
                assert!(
                    output.status.success(),
                    "git failed: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                output.stdout
            })
    };
    let head = String::from_utf8(git(&["rev-parse", "HEAD"])?).expect("utf8");
    assert_eq!(head.trim(), "3066345dc8cf91bf59134147cf917f982c1fce13");
    let file = "src/python/psychrolib/__init__.py";
    let committed = git(&["show", &format!("HEAD:{file}")])?;
    let disk = std::fs::read(root.join(file)).expect("upstream source");
    assert_eq!(
        disk, committed,
        "upstream source differs from the pinned commit"
    );
    Some(String::from_utf8(disk).expect("utf8 source"))
}

/// Given the pinned upstream checkout (`RICEMATH_PSYCHROLIB_SRC`), when public upstream
/// functions are compared with the spec mappings, then the set difference is complete.
#[test]
fn upstream_inventory_set_difference() {
    let Some(root) = std::env::var_os("RICEMATH_PSYCHROLIB_SRC") else {
        eprintln!(
            "upstream inventory unavailable: set RICEMATH_PSYCHROLIB_SRC to the pinned checkout"
        );
        return;
    };
    let Some(source) = read_pinned_upstream(std::path::Path::new(&root)) else {
        return;
    };
    let upstream: std::collections::BTreeSet<String> = source
        .lines()
        .filter_map(|l| l.strip_prefix("def "))
        .filter_map(|l| l.split('(').next())
        .filter(|n| !n.starts_with('_'))
        .map(str::to_string)
        .collect();
    let mapped: std::collections::BTreeSet<String> = common::spec_names()
        .into_iter()
        .map(|n| {
            load_spec(&n).raw["upstream"]["name"]
                .as_str()
                .expect("upstream name")
                .to_string()
        })
        .collect();
    let missing: Vec<_> = mapped.difference(&upstream).collect();
    assert!(
        missing.is_empty(),
        "mapped names absent upstream: {missing:?}"
    );
    let excluded: Vec<_> = upstream.difference(&mapped).collect();
    eprintln!("upstream public functions not mapped to a spec: {excluded:?}");
}


#[path = "../wasm/src/table.rs"]
mod table;

/// The status code of the C ABI (`capi/src`) for a core error of the entry `e`.
fn c_status(e: &table::Entry, error: &ricemath_psychro::Error) -> usize {
    use ricemath_psychro::ErrorKind;
    let kind = match error.kind() {
        ErrorKind::OutOfRange => 1,
        ErrorKind::InconsistentInputs => 2,
        ErrorKind::NoConvergence => 3,
        _ => 4,
    };
    let position = e.inputs.iter().position(|n| *n == error.input());
    kind + position.map_or(0, |k| 256 * (k + 1))
}

/// One `V` or `E` line of `capi/tests/replay.c`, expecting the bits of the Rust API.
fn c_replay_line(
    e: &table::Entry,
    outs: &[String],
    id: &str,
    unit: &str,
    f32w: bool,
    a: &[f64],
) -> String {
    let at = |q: &str| e.outputs.iter().position(|n| *n == q).expect("output");
    let (width, text, result) = if f32w {
        let a32: Vec<f32> = a.iter().map(|x| common::replay32::round32(*x)).collect();
        let run = if unit == "si" { e.si32 } else { e.ip32 };
        let r = run.expect("f32 runner")(&a32).map(|(o, _)| o.map(|x| format!("{x:.8e}")));
        (
            "f32",
            a32.iter().map(|x| format!("{x:.8e}")).collect::<Vec<_>>(),
            r,
        )
    } else {
        let run = if unit == "si" { e.si } else { e.ip };
        let r = run.expect("f64 runner")(a).map(|(o, _)| o.map(|x| format!("{x:.16e}")));
        ("f64", a.iter().map(|x| format!("{x:.16e}")).collect(), r)
    };
    let head = format!("{id} {} {unit} {width} {}", e.name, text.join(" "));
    match result {
        Err(error) => format!("E {head} {}", c_status(e, &error)),
        Ok(out) => {
            let mut l = format!("V {head} 0 {}", outs.len());
            for (k, q) in outs.iter().enumerate() {
                let _ = write!(l, " {k} {} 0 1", out[at(q)]);
            }
            l
        }
    }
}

/// Given the C consumer, when the f32 replay runs, then every f32 fixture row is compared.
/// Every fixture row is called at both widths through `capi/tests/replay.c`; the C results must
/// equal the bits (or the error status) of the Rust API for the same arguments.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c_replay_compares_every_fixture_row_at_f32() {
    if std::env::var_os("RICEMATH_SVERIF_C_REPLAY").is_none() {
        eprintln!("C replay unavailable: set RICEMATH_SVERIF_C_REPLAY=1 after the C API build");
        return;
    }
    let (mut lines, mut rows) = (Vec::new(), 0_usize);
    for (_, name, path) in common::fixture_files() {
        let e = table::TABLE.iter().find(|e| e.name == name).expect("entry");
        let spec = load_spec(&name);
        let outs = |unit: &str| -> Vec<String> {
            spec.raw["variants"][unit]["outputs"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|o| o["name"].as_str().expect("name").to_string())
                .collect()
        };
        let (si, ip) = (outs("si"), outs("ip"));
        for row in common::read_rows(&path) {
            let unit = row["variant"].as_str().expect("variant");
            let a = common::args_of(&row["inputs"]);
            let a: Vec<f64> = e.inputs.iter().map(|n| a[*n]).collect();
            let id = row["id"].as_str().expect("id");
            for f32w in [false, true] {
                let outs = if unit == "si" { &si } else { &ip };
                lines.push(c_replay_line(e, outs, id, unit, f32w, &a));
            }
            rows += 1;
        }
    }
    let dir = std::path::Path::new("target/sverif-c-replay");
    std::fs::create_dir_all(dir).expect("output dir");
    std::fs::write(dir.join("table.txt"), lines.join("\n") + "\n").expect("table");
    if !tool_present("cc", "--version") {
        return;
    }
    let built = std::process::Command::new("cc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
            "capi/generated",
        ])
        .args([
            "capi/tests/replay.c",
            "target/release/libricemath_psychro_capi.a",
        ])
        .args([
            "-ldl",
            "-lpthread",
            "-lm",
            "-o",
            "target/sverif-c-replay/replay",
        ])
        .status()
        .expect("cc runs");
    assert!(built.success(), "C replay build failed");
    let run = std::process::Command::new("target/sverif-c-replay/replay")
        .arg("target/sverif-c-replay/table.txt")
        .output()
        .expect("C replay runs");
    let stdout = String::from_utf8(run.stdout).expect("utf8");
    let total = stdout
        .lines()
        .find(|l| l.starts_with("total: "))
        .expect("total");
    eprintln!("C replay of every fixture row: {total}");
    assert!(run.status.success(), "{stdout}");
    let want = format!("total: {rows} f64 rows, {rows} f32 rows, 0 failed,");
    assert!(total.starts_with(&want), "{total}");
    let want = std::fs::read_to_string(common::fixture_dir().join("measurements.json"))
        .expect("measurements");
    let want: serde_json::Value = serde_json::from_str(&want).expect("json");
    assert_eq!(want["totals"]["rows"].as_u64(), u64::try_from(rows).ok());
}
