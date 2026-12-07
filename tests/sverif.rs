//! Independent fresh oracle probes, evaluated at the actual caller inputs.
mod common;
use common::replay32::{tol32, ulps_of};
use common::{Args, load_spec};
use std::io::Write;

const FRESH: &str = include_str!("sverif/generated/fresh_points.tsv");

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
            // Bitwise: a negative zero is a different input from a fixture's positive zero.
            let bits = |a: &Args| {
                a.iter()
                    .map(|(k, v)| (k.clone(), v.to_bits()))
                    .collect::<Vec<_>>()
            };
            assert_ne!(bits(args), bits(&rounded), "fixture overlap: {line}");
        }
    }
}

/// Count a matrix-cell disagreement under its recorded gap, or keep it as a failure.
fn record_gap(
    gaps: &mut std::collections::BTreeMap<&'static str, usize>,
    failures: &mut Vec<String>,
    cells: &[&str],
    message: String,
) {
    let label = cells[3];
    let gap = if label.starts_with("m-cancel-") {
        Some("G1 decimal-constant cancellation")
    } else if label.starts_with("m-edge-vap_pres-") {
        Some("G2 binary neighbor of a decimal range edge")
    } else if label.starts_with("m-extreme-") && message.ends_with("is out of range") {
        Some("G3 library range where the oracle states none")
    } else if label.starts_with("m-extreme-") && cells[2] == "f32" && message.contains("got inf") {
        Some("G4 f32 overflow returned as infinity")
    } else {
        None
    };
    match gap {
        Some(gap) => { if gap.starts_with("G3") { eprintln!("G3CELL {}", cells[..4].join(" ")); } *gaps.entry(gap).or_insert(0) += 1 }
        None => failures.push(message),
    }
}

#[test]
fn fresh_oracle_points() {
    let fixtures = sample_fixtures();
    let mut coverage = std::collections::BTreeSet::new();
    let mut failures = Vec::new();
    let mut gaps = std::collections::BTreeMap::new();
    let mut unavailable = std::collections::BTreeMap::new();
    let mut compared = std::collections::BTreeMap::new();
    let specs: std::collections::BTreeMap<_, _> = common::spec_names()
        .into_iter()
        .map(|name| (name.clone(), load_spec(&name)))
        .collect();
    for line in FRESH.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        let (name, unit, width) = (cells[0], cells[1], cells[2]);
        let args = inputs(&cells);
        reject_fixture_overlap(&fixtures, name, unit, width, &args, line);
        let spec = &specs[name];
        let result = call(&cells, &args);
        coverage.insert((name, unit, width));
        if cells[7] == "!error" {
            // A matrix cell where the oracle rejects the input: the public error must agree.
            let got = result.map_err(|e| format!("{}:{}", e.kind().as_str(), e.input()));
            if got.as_ref().err().map(String::as_str) != Some(cells[8]) {
                let message = format!("{line}: oracle error, library gave {got:?}");
                record_gap(&mut gaps, &mut failures, &cells, message);
            }
            continue;
        }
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
                        let message =
                            format!("{line}: got {got:.17e}, {route} error {error:e} > {bound:e}");
                        record_gap(&mut gaps, &mut failures, &cells, message);
                    }
                }
            }
            Err(error) => {
                let message = format!("{line}: unexpected {error}");
                record_gap(&mut gaps, &mut failures, &cells, message);
            }
        }
    }
    check_inventory(&coverage);
    // The recorded contract gaps of docs/sverif/report.md (F1 matrices). A change in any count
    // means a gap closed or a new disagreement appeared: update the report with the test.
    let expected = std::collections::BTreeMap::from([
        ("G1 decimal-constant cancellation", 6),
        ("G2 binary neighbor of a decimal range edge", 6),
        ("G3 library range where the oracle states none", 38),
        ("G4 f32 overflow returned as infinity", 2),
    ]);
    assert_eq!(gaps, expected, "recorded F1 contract gaps changed");
    eprintln!("fresh references: compared {compared:?}; unavailable {unavailable:?}");
    if FRESH
        .lines()
        .next()
        .expect("header")
        .contains("upstream 3066345dc8cf91bf59134147cf917f982c1fce13")
    {
        assert!(
            compared.get("X").is_some_and(|n| *n > 0),
            "pinned X has no comparisons"
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn nonfinite_arguments_name_the_public_input() {
    let mut seen = std::collections::BTreeSet::new();
    for c in fresh_rows().filter(|c| seen.insert((c[0], c[1], c[2]))) {
        let args = inputs(&c);
        for name in args.keys() {
            for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut probe = args.clone();
                probe.insert(name.clone(), invalid);
                let error = call(&c, &probe).expect_err("nonfinite input rejected");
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

fn table() -> Vec<Vec<&'static str>> {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect()
}

#[test]
fn edge_probes_cover_both_widths_and_neighbors() {
    // Every edge label recorded for a function and unit must appear at both caller widths.
    let mut labels =
        std::collections::BTreeMap::<(&str, &str, &str), std::collections::BTreeSet<&str>>::new();
    for c in table() {
        // Matrix (`m-`) labels carry width-specific extremes; the family check below covers them.
        if c[3] != "interior" && !c[3].starts_with("interior-") && !c[3].starts_with("m-") {
            labels.entry((c[0], c[1], c[3])).or_default().insert(c[2]);
        }
    }
    assert!(!labels.is_empty());
    // Matrix cells: every input of every function, unit and width has a signed-zero and an
    // extreme cell with an oracle result or an oracle error.
    let mut families = std::collections::BTreeSet::new();
    for c in table() {
        if let Some(rest) = c[3].strip_prefix("m-") {
            assert!(
                c[7] == "!error" && c[8].contains(':') || c[8].parse::<f64>().is_ok(),
                "matrix cell without oracle result or error: {}",
                c.join(" ")
            );
            let family = rest.split('-').next().expect("family");
            families.insert((c[0], c[1], c[2], family));
        }
    }
    // Functions and units where a fixture row already holds both a positive and a negative
    // zero input: the generator then has no fresh signed-zero cell to add.
    let mut signs = std::collections::BTreeMap::<(String, String), (bool, bool)>::new();
    for (name, row) in sample_fixtures() {
        let unit = row["variant"].as_str().expect("variant").to_owned();
        for v in common::args_of(&row["inputs"]).into_values() {
            let entry = signs.entry((name.clone(), unit.clone())).or_default();
            if v.to_bits() == 0 {
                entry.0 = true;
            } else if v.to_bits() == (-0.0_f64).to_bits() {
                entry.1 = true;
            }
        }
    }
    let fixture_zeros: std::collections::BTreeSet<_> = signs
        .into_iter()
        .filter(|(_, (pos, neg))| *pos && *neg)
        .map(|(k, _)| k)
        .collect();
    for name in common::spec_names() {
        let spec = load_spec(&name);
        for unit in ["si", "ip"] {
            if spec.raw["variants"].get(unit).is_none() {
                continue;
            }
            for width in ["f64", "f32"] {
                // A signed zero that equals a fixture input is covered by that fixture row.
                let zero = families.contains(&(name.as_str(), unit, width, "zero+"))
                    || families.contains(&(name.as_str(), unit, width, "zero"))
                    || fixture_zeros.contains(&(name.clone(), unit.to_owned()));
                assert!(zero, "{name} {unit} {width}: no signed-zero matrix cell");
                assert!(
                    families.contains(&(name.as_str(), unit, width, "extreme")),
                    "{name} {unit} {width}: no extreme matrix cell"
                );
            }
        }
    }
    for ((name, unit, label), widths) in &labels {
        assert!(
            widths.contains("f64") && widths.contains("f32"),
            "{name} {unit} {label}: widths {widths:?}"
        );
    }
}

#[test]
fn regime_probes_sit_on_both_sides_of_each_threshold() {
    // A freezing or triple-point probe on one side needs its neighbor on the other side.
    let mut sides = std::collections::BTreeMap::<
        (&str, &str, &str, &str),
        std::collections::BTreeSet<&str>,
    >::new();
    for c in table() {
        for t in ["t_freeze", "t_triple"] {
            if let Some(rest) = c[3].strip_prefix(t) {
                sides.entry((c[0], c[1], c[2], t)).or_default().insert(rest);
            }
        }
    }
    // F1 remains open until every recorded regime has its opposite-side neighbor.
    let one_sided = sides.values().filter(|s| s.len() < 2).count();
    assert!(!sides.is_empty());
    assert_eq!(one_sided, 0, "F1: one-sided regime probes");
}

#[test]
fn every_public_item_has_doc_and_f32_functions_have_examples() {
    // Given each public item in the crate sources, when its preceding lines are read, then it has a doc comment.
    let files = [
        ("batch", include_str!("../src/batch.rs")),
        ("error", include_str!("../src/error.rs")),
        (
            "single_precision",
            include_str!("../src/single_precision.rs"),
        ),
        ("system", include_str!("../src/system.rs")),
        ("si", include_str!("../src/si.rs")),
        ("ip", include_str!("../src/ip.rs")),
        ("si32", include_str!("../src/si32.rs")),
        ("ip32", include_str!("../src/ip32.rs")),
    ];
    let mut audited = 0;
    for (file, source) in files {
        let lines: Vec<&str> = source.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let is_item = [
                "pub fn ",
                "pub const ",
                "pub struct ",
                "pub enum ",
                "pub type ",
            ]
            .iter()
            .any(|p| line.starts_with(p));
            if !is_item {
                continue;
            }
            audited += 1;
            let mut j = i;
            while j > 0 && lines[j - 1].starts_with("#[") {
                j -= 1;
            }
            let mut has_doc = false;
            let mut has_example = false;
            while j > 0 && lines[j - 1].starts_with("///") {
                j -= 1;
                has_doc = true;
                has_example |= lines[j].contains("# Examples");
            }
            assert!(has_doc, "{file}:{}: undocumented public item", i + 1);
            if (file == "si32" || file == "ip32") && line.starts_with("pub fn ") {
                assert!(has_example, "{file}:{}: no example", i + 1);
            }
        }
    }
    assert_eq!(audited, 4 + 2 + 1 + 1 + 4 * 43);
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

#[test]
fn bounded_sweep_finds_no_public_convergence_failure() {
    // Reachability of no_convergence through the public API is not shown by any probe;
    // all recorded points converge, so no witness is invented.
    let mut checked = 0;
    for c in table() {
        let args = inputs(&c);
        let r = if c[2] == "f32" {
            common::replay32::call32(c[1], c[0], &args)
        } else {
            common::call(c[1], c[0], &args)
        };
        if let Err(e) = r.expect("public API present") {
            assert_ne!(
                e.kind().as_str(),
                "no_convergence",
                "witness: {}",
                c.join(" ")
            );
        }
        checked += 1;
    }
    assert!(checked > 1000);
}

/// Sampled rows only; the `m-` matrix cells are checked by `fresh_oracle_points`.
fn fresh_rows() -> impl Iterator<Item = Vec<&'static str>> {
    FRESH
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|c| !c[3].starts_with("m-"))
}

/// Status and output bits of one table row, in a form that compares across threads.
fn outcome(c: &[&str]) -> String {
    match call(c, &inputs(c)) {
        Ok(outputs) => outputs
            .iter()
            .map(|(k, v)| format!("{k}={:016x}", v.to_bits()))
            .collect::<Vec<_>>()
            .join(","),
        Err(e) => format!("{}:{}", e.kind().as_str(), e.input()),
    }
}

/// Given fresh SI and IP calls on threads, when they run at the same time, then output bits
/// and error names equal the isolated calls (D1.49).
#[test]
fn concurrent_si_ip_calls_equal_isolated_calls() {
    let rows = table();
    let isolated: Vec<String> = rows.iter().map(|c| outcome(c)).collect();
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..4)
            .map(|t| {
                let (rows, isolated) = (&rows, &isolated);
                scope.spawn(move || {
                    // Threads 0 and 2 run SI rows, 1 and 3 run IP rows, in opposite orders.
                    let unit = if t % 2 == 0 { "si" } else { "ip" };
                    let mut order: Vec<usize> =
                        (0..rows.len()).filter(|&i| rows[i][1] == unit).collect();
                    if t >= 2 {
                        order.reverse();
                    }
                    let mut checked = 0_usize;
                    for i in order {
                        assert_eq!(outcome(&rows[i]), isolated[i], "{}", rows[i].join(" "));
                        checked += 1;
                    }
                    checked
                })
            })
            .collect();
        let total: usize = handles.into_iter().map(|h| h.join().expect("thread")).sum();
        assert_eq!(total, 2 * rows.len());
    });
}

fn call(c: &[&str], args: &Args) -> common::Called {
    if c[2] == "f32" {
        common::replay32::call32(c[1], c[0], args)
    } else {
        common::call(c[1], c[0], args)
    }
    .expect("public API present")
}

fn tolerance(spec: &common::Spec, c: &[&str], route: &str, want: f64) -> f64 {
    if c[2] == "f32" {
        tol32(
            spec,
            c[1],
            c[7],
            want,
            spec.tol[route],
            ulps_of(spec, route),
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
    let mut seen = std::collections::BTreeSet::new();
    for c in fresh_rows() {
        let spec = load_spec(c[0]);
        let base = serde_json::json!({"name":c[0], "unit":c[1], "width":c[2],
            "named_args":inputs(&c), "variant":spec.raw["variants"][c[1]]});
        if seen.insert((c[0], c[1], c[2])) {
            cases.push(base.clone());
        }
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
            case["output"] = c[7].into();
            case["want"] = want.into();
            case["bound"] = (bound * factor).into();
            case["route"] = route.into();
            cases.push(case);
        }
    }
    let mut child = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/fresh_points.py", "--check-bindings"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("consumer runner");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(serde_json::to_string(&cases).expect("cases").as_bytes())
        .expect("write cases");
    drop(child.stdin.take());
    assert!(child.wait().expect("consumers").success());
}

/// Given host and ARM builds, when these records match, then status and output bits agree.
#[test]
fn fresh_architecture_contract() {
    let mut records = std::collections::BTreeSet::new();
    for c in fresh_rows() {
        let args = inputs(&c);
        let got = call(&c, &args).expect("fresh successful input")[c[7]];
        let prefix = format!("ARCH {}", c[..4].join(" "));
        records.insert(format!("{prefix} {} {:016x}", c[7], got.to_bits()));
        for name in args.keys() {
            let mut invalid = args.clone();
            invalid.insert(name.clone(), f64::NAN);
            let error = call(&c, &invalid).expect_err("NaN");
            let (kind, input) = (error.kind().as_str(), error.input());
            records.insert(format!("{prefix} {kind} {input}"));
        }
    }
    for record in records {
        println!("{record}");
    }
}

fn value(c: &[&str], name: &str, args: &Args) -> f64 {
    let mut probe = c.to_vec();
    probe[0] = name;
    call(&probe, args)
        .expect("admissible property input")
        .into_values()
        .next()
        .expect("single output")
}

fn property_bound(c: &[&str], name: &str, want: f64) -> f64 {
    let spec = load_spec(name);
    let mut probe = c.to_vec();
    probe[7] = spec.raw["variants"][c[1]]["outputs"][0]["name"]
        .as_str()
        .expect("output name");
    tolerance(&spec, &probe, "O", want)
}

/// Given fresh states, when density and volume are multiplied, then total mass is conserved.
#[test]
fn fresh_density_volume_conserves_mass_per_dry_air_mass() {
    let mut cells = std::collections::BTreeSet::new();
    for c in fresh_rows().filter(|c| c[0] == "moist_air_density") {
        let args = inputs(&c);
        let spec = load_spec(c[0]);
        let floor = spec.raw["variants"][c[1]]["constants"][0]["value"]
            .as_f64()
            .expect("humidity floor");
        let want = 1.0 + args["hum_ratio"].max(floor);
        let got = value(&c, "moist_air_density", &args) * value(&c, "moist_air_volume", &args);
        let bound = property_bound(&c, "moist_air_density", want)
            + property_bound(&c, "moist_air_volume", want);
        assert!((got - want).abs() / want <= bound, "{}", c.join(" "));
        cells.insert((c[1], c[2]));
    }
    assert_eq!(cells.len(), 4);
}

/// Given fresh mass ratios, when converted to mass fractions, then water plus dry mass is conserved.
#[test]
fn fresh_specific_humidity_conserves_water_mass() {
    let mut cells = std::collections::BTreeSet::new();
    for c in fresh_rows().filter(|c| c[0] == "specific_hum_from_hum_ratio") {
        let args = inputs(&c);
        let spec = load_spec(c[0]);
        let floor = spec.raw["variants"][c[1]]["constants"][0]["value"]
            .as_f64()
            .expect("humidity floor");
        let w = args["hum_ratio"].max(floor);
        let q = value(&c, c[0], &args);
        let want = w / (1.0 + w);
        let bound = property_bound(&c, c[0], want);
        assert!((q * (1.0 + w) - w).abs() / (1.0 + w) <= bound);
        assert!((0.0..1.0).contains(&q));
        cells.insert((c[1], c[2]));
    }
    assert_eq!(cells.len(), 4);
}

/// Given fresh states, when deficit and vapour pressure are summed, then pressure balances.
#[test]
fn fresh_vapor_pressure_deficit_balances_saturation_pressure() {
    let mut cells = std::collections::BTreeSet::new();
    for c in fresh_rows().filter(|c| c[0] == "vapor_pressure_deficit") {
        let args = inputs(&c);
        let t = Args::from([("t_dry_bulb".to_string(), args["t_dry_bulb"])]);
        let want = value(&c, "sat_vap_pres", &t);
        let deficit = value(&c, c[0], &args);
        let vapor = value(&c, "vap_pres_from_hum_ratio", &args);
        let got = deficit + vapor;
        // Sum absolute component bounds: cold supersaturated states can cancel strongly.
        let bound = property_bound(&c, c[0], deficit)
            * (deficit.abs() + common::scale_of("vapor_pressure_deficit"))
            + property_bound(&c, "vap_pres_from_hum_ratio", vapor)
                * (vapor.abs() + common::scale_of("vap_pres"))
            + property_bound(&c, "sat_vap_pres", want)
                * (want.abs() + common::scale_of("sat_vap_pres"));
        assert!((got - want).abs() <= bound, "{}", c.join(" "));
        cells.insert((c[1], c[2]));
    }
    assert_eq!(cells.len(), 4);
}

fn read_pinned_upstream(root: &std::path::Path) -> String {
    let git = |args: &[&str]| {
        std::process::Command::new("/usr/bin/git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git runs")
            .stdout
    };
    let head = String::from_utf8(git(&["rev-parse", "HEAD"])).expect("utf8");
    assert_eq!(head.trim(), "3066345dc8cf91bf59134147cf917f982c1fce13");
    let file = "src/python/psychrolib/__init__.py";
    let committed = git(&["show", &format!("HEAD:{file}")]);
    let disk = std::fs::read(root.join(file)).expect("upstream source");
    assert_eq!(
        disk, committed,
        "upstream source differs from the pinned commit"
    );
    String::from_utf8(disk).expect("utf8 source")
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
    let source = read_pinned_upstream(std::path::Path::new(&root));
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

/// Given the recorded table, when X cells are read, then each is a number or an explicit reason.
#[test]
fn fresh_x_cells_are_numbers_or_explicit_reasons() {
    let known = [
        "unavailable:no-upstream",
        "unavailable:upstream-rejected",
        "unavailable:upstream-nonfinite",
    ];
    let header = FRESH.lines().next().expect("header");
    let pinned = header.contains("upstream 3066345dc8cf91bf59134147cf917f982c1fce13");
    for c in fresh_rows() {
        let x = c[9];
        let ok = x == "-" || known.contains(&x) || x.parse::<f64>().is_ok_and(f64::is_finite);
        assert!(
            ok,
            "X cell is neither a number nor a named reason: {}",
            c.join(" ")
        );
        if !pinned {
            assert!(
                x == "-" || x.starts_with("unavailable:"),
                "X without pin: {}",
                c.join(" ")
            );
        }
    }
}
