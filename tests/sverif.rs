//! Independent fresh oracle probes, evaluated at the actual caller inputs.
mod common;
mod tool_present;
use common::replay32::{tol32, ulps_of};
use common::{Args, load_spec};
use std::io::Write;
use tool_present::tool_present;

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
    let gap = if label.starts_with("m-format-") {
        Some("F8 format limits: overflow policy and finite-result disagreements")
    } else if label.starts_with("m-pressure-") {
        Some("F9 total-pressure saturation threshold")
    } else if label.starts_with("m-guard-") {
        Some("F11 rounded guarded denominators")
    } else if label.starts_with("m-power-") {
        Some("F12 rounded atmosphere power base")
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
        Some(gap) => *gaps.entry(gap).or_insert(0) += 1,
        None => failures.push(message),
    }
}

#[test]
fn fresh_oracle_points() {
    let fixtures = sample_fixtures();
    let mut coverage = std::collections::BTreeSet::new();
    let mut failures = Vec::new();
    // F7 is repaired: retain its counter and require zero disagreements.
    let mut gaps =
        std::collections::BTreeMap::from([("G2 binary neighbor of a decimal range edge", 0)]);
    let mut unavailable = std::collections::BTreeMap::new();
    let mut compared = std::collections::BTreeMap::new();
    let specs: std::collections::BTreeMap<_, _> = common::spec_names()
        .into_iter()
        .map(|name| (name.clone(), load_spec(&name)))
        .collect();
    for cells in table() {
        let line = cells.join("\t");
        let (name, unit, width) = (cells[0], cells[1], cells[2]);
        let args = inputs(&cells);
        reject_fixture_overlap(&fixtures, name, unit, width, &args, &line);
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
<<<<<<< HEAD
    // means a gap closed or a new disagreement appeared: update the report with the test.
    let expected = std::collections::BTreeMap::from([
        ("G2 binary neighbor of a decimal range edge", 0),
        ("G3 library range where the oracle states none", 38),
        ("G4 f32 overflow returned as infinity", 2),
    ]);
=======
    // means a gap closed or a new disagreement appeared: update its followup with the test.
    let expected = recorded_boundary_gaps();
>>>>>>> 6e03d76d3008ab8101304ec031ec5b4221a488f5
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

fn recorded_boundary_gaps() -> std::collections::BTreeMap<&'static str, usize> {
    std::collections::BTreeMap::from([
        (
            "F8 format limits: overflow policy and finite-result disagreements",
            86,
        ),
        ("F9 total-pressure saturation threshold", 65),
        ("F11 rounded guarded denominators", 23),
        ("F12 rounded atmosphere power base", 5),
        ("G2 binary neighbor of a decimal range edge", 6),
        ("G3 library range where the oracle states none", 38),
        ("G4 f32 overflow returned as infinity", 2),
    ])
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

fn table() -> Vec<Vec<&'static str>> {
    FRESH
        .lines()
        .skip(1)
        .flat_map(|line| {
            let vectors: Vec<Vec<_>> = line
                .split('\t')
                .map(|field| field.split('|').collect())
                .collect();
            let count = vectors.iter().map(Vec::len).max().expect("columns");
            assert!(vectors.iter().all(|v| v.len() == 1 || v.len() == count));
            (0..count).flat_map(move |index| {
                let cells: Vec<_> = vectors
                    .iter()
                    .map(|v| v[if v.len() == 1 { 0 } else { index }])
                    .collect();
                let names: Vec<_> = cells[7].split(',').collect();
                let values: Vec<_> = cells[8].split(',').collect();
                assert_eq!(names.len(), values.len(), "bundle outputs");
                names.into_iter().zip(values).map(move |(name, value)| {
                    let mut c = cells.clone();
                    c[7] = name;
                    c[8] = value;
                    c
                })
            })
        })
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
    assert_eq!(audited, 4 + 2 + 1 + 1 + 1 + 4 * 43);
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
    let mut args = args.clone();
    let mut first = c.to_vec();
    if let Some(index) = c[3].strip_prefix("m-project-floor-") {
        let w = [0.0, 1e-7 / 2.0, 1e-7 * 2.0][index.parse::<usize>().expect("projection index")];
        first[0] = "specific_hum_from_hum_ratio";
        let out = direct_call(&first, &Args::from([("hum_ratio".to_owned(), w)]))?;
        args.insert("specific_hum".to_owned(), out["specific_hum"]);
    } else if c[3] == "m-project-cap" {
        first[0] = "t_dew_point_from_vap_pres";
        let pw: f64 = c[8].parse().expect("independent saturation pressure");
        let out = direct_call(
            &first,
            &Args::from([
                ("t_dry_bulb".to_owned(), args["t_dew_point"]),
                ("vap_pres".to_owned(), pw * 1.25),
            ]),
        )?;
        args.insert("t_dew_point".to_owned(), out["t_dew_point"]);
    }
    direct_call(c, &args)
}

fn direct_call(c: &[&str], args: &Args) -> common::Called {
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
    if !tool_present("python3", "--version") {
        return;
    }
    let child = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/fresh_points.py", "--check-bindings"])
        .stdin(std::process::Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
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

/// The cells of one matrix family where the library disagrees with the oracle result or error.
fn matrix_disagreements(family: &str) -> Vec<(Vec<&'static str>, common::Called)> {
    let mut found = Vec::new();
    for c in table().into_iter().filter(|c| c[3].starts_with(family)) {
        let spec = load_spec(c[0]);
        let result = call(&c, &inputs(&c));
        let agrees = match &result {
            Err(e) => c[7] == "!error" && c[8] == format!("{}:{}", e.kind().as_str(), e.input()),
            Ok(out) if c[7] != "!error" => {
                let want = c[8].parse().expect("reference float");
                let error = common::measure(&spec, c[1], c[7], out[c[7]], want);
                error.is_finite() && error <= tolerance(&spec, &c, "O", want)
            }
            Ok(_) => false,
        };
        if !agrees {
            found.push((c, result));
        }
    }
    found
}

/// Given the zero of each temperature conversion, when its neighbors run, then O bounds hold.
#[test]
fn conversion_cancellation_meets_oracle_bounds() {
    let found = matrix_disagreements("m-cancel-");
    assert!(found.is_empty(), "F6: {} cells {found:?}", found.len());
}

/// Given the vapor pressure range ends, when their neighbors run, then the inclusion agrees.
#[test]
fn vap_pres_range_ends_agree_with_the_oracle() {
    let found = matrix_disagreements("m-edge-vap_pres-");
    assert!(found.is_empty(), "F7: {} cells {found:?}", found.len());
}

/// Given an extreme the oracle accepts, when the library rejects it, then a declared guard
/// or the overflow policy applies.
#[test]
fn extreme_rejections_follow_a_declared_guard_or_overflow() {
    let (mut guarded, mut overflow) = (0, 0);
    for (c, result) in matrix_disagreements("m-extreme-") {
        let Err(error) = result else { continue };
        let want: f64 = c[8].parse().expect("oracle value");
        if want.is_infinite() {
            overflow += 1;
        } else {
            let spec = load_spec(c[0]);
            let guard = spec.raw["behaviour"]["additional_guard"].as_str();
            assert!(guard.is_some_and(|g| g.contains("t_dry_bulb")), "{c:?}");
            assert_eq!(error.input(), "t_dry_bulb", "{c:?}");
            let args = inputs(&c);
            let low = ["t_dry_bulb", "altitude"];
            assert!(
                low.iter().any(|n| args.get(*n).is_some_and(|v| *v < -1e29)),
                "{c:?}"
            );
            guarded += 1;
        }
        assert_eq!(error.kind().as_str(), "out_of_range", "{c:?}");
    }
    assert_eq!(
        guarded + overflow,
        38,
        "{guarded} guarded, {overflow} overflow"
    );
    eprintln!("G3: {guarded} declared guard, {overflow} overflow");
}

/// Given an f64 result above the f32 range, when the f32 call runs, then it returns the
/// documented infinity.
#[test]
fn f32_overflow_is_the_documented_infinity() {
    for docs in [
        include_str!("../src/si32.rs"),
        include_str!("../src/ip32.rs"),
    ] {
        assert!(docs.contains("outside the f32 range rounds to infinity"));
    }
    let mut count = 0;
    for (c, result) in matrix_disagreements("m-extreme-") {
        let Ok(out) = result else { continue };
        let want: f64 = c[8].parse().expect("oracle value");
        assert!(c[2] == "f32" && want > f64::from(f32::MAX), "{c:?}");
        assert!(out[c[7]].is_infinite() && out[c[7]] > 0.0, "{c:?}");
        count += 1;
    }
    assert_eq!(count, 2);
}

/// Given every argument, when the table and fixtures are read, then both signed zeros, a
/// negative value and the specific humidity ends are present at both widths.
#[test]
fn signed_zero_negative_and_specific_hum_ends_are_present() {
    let mut seen = std::collections::BTreeMap::<String, Vec<f64>>::new();
    for c in table() {
        for (n, v) in inputs(&c) {
            let key = format!("{} {} {} {n}", c[0], c[1], c[2]);
            seen.entry(key).or_default().push(v);
        }
    }
    for (name, row) in sample_fixtures() {
        let unit = row["variant"].as_str().expect("variant");
        for (n, v) in common::args_of(&row["inputs"]) {
            let narrow = f64::from(common::replay32::round32(v));
            for (width, v) in [("f64", v), ("f32", narrow)] {
                let key = format!("{name} {unit} {width} {n}");
                seen.entry(key).or_default().push(v);
            }
        }
    }
    let mut missing = Vec::new();
    for (key, values) in &seen {
        let has = |want: f64| values.iter().any(|v| v.to_bits() == want.to_bits());
        let mut ok = has(0.0) && has(-0.0) && values.iter().any(|v| *v < 0.0);
        if key.ends_with(" specific_hum") {
            let (below, above) = if key.contains(" f32 ") {
                let one = |v: f32| f64::from(v);
                (one(1.0_f32.next_down()), one(1.0_f32.next_up()))
            } else {
                (1.0_f64.next_down(), 1.0_f64.next_up())
            };
            ok = ok && has(below) && has(1.0) && has(above);
        }
        if !ok {
            missing.push(key.clone());
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// Given format limits for every input, when evaluated, then the spec oracle agrees.
#[test]
#[ignore = "F8 format limits: overflow policy and finite-result disagreements; docs/sverif/followups.md"]
fn core_format_limits_agree_with_oracle() {
    let found = matrix_disagreements("m-format-");
    assert!(
        found.is_empty(),
        "F8 format: {} cells; first {:?}",
        found.len(),
        &found[..found.len().min(3)]
    );
}

/// Given total-pressure saturation neighbors, when evaluated, then conflicts agree.
#[test]
#[ignore = "F9 saturation thresholds: binary evaluation and exact oracle differ; docs/sverif/followups.md"]
fn core_saturation_pressure_neighbors_agree_with_oracle() {
    let found = matrix_disagreements("m-pressure-");
    assert!(
        found.is_empty(),
        "F9 saturation: {} cells; first {:?}",
        found.len(),
        &found[..found.len().min(3)]
    );
}

/// Given triple-point inverse-gap pressures, when evaluated, then the generalized inverse agrees.
#[test]
fn core_triple_point_gap_agrees_with_oracle() {
    let found = matrix_disagreements("m-gap-");
    assert!(
        found.is_empty(),
        "F10 gap: {} cells; first {:?}",
        found.len(),
        &found[..found.len().min(3)]
    );
}

/// Given each guarded denominator's neighbors, when evaluated, then errors and values agree.
#[test]
#[ignore = "F11 guards: rounded denominators differ from exact decimal formulas; docs/sverif/followups.md"]
fn core_guarded_denominators_agree_with_oracle() {
    let found = matrix_disagreements("m-guard-");
    assert!(
        found.is_empty(),
        "F11 guards: {} cells; first {:?}",
        found.len(),
        &found[..found.len().min(3)]
    );
}

/// Given the standard-atmosphere power root, when neighbors run, then values and errors agree.
#[test]
#[ignore = "F12 power base: rounded root changes value or range inclusion; docs/sverif/followups.md"]
fn core_power_base_zero_agrees_with_oracle() {
    let found = matrix_disagreements("m-power-");
    assert!(
        found.is_empty(),
        "F12 power: {} cells; first {:?}",
        found.len(),
        &found[..found.len().min(3)]
    );
}

/// Given information-losing inverses, when round trips run, then oracle projections agree.
#[test]
fn core_round_trip_projections_agree_with_oracle() {
    let found = matrix_disagreements("m-project-");
    assert!(
        found.is_empty(),
        "F13 projections: {} cells; first {:?}",
        found.len(),
        &found[..found.len().min(3)]
    );
}

/// Given every float input, when format probes and existing fixtures are combined,
/// then both signs of the smallest subnormal, smallest normal and largest finite exist.
#[test]
fn core_format_limits_cover_every_input() {
    let mut seen = std::collections::BTreeMap::<(String, String, String, String), Vec<f64>>::new();
    for c in table()
        .into_iter()
        .filter(|c| c[3].starts_with("m-format-"))
    {
        for (n, v) in inputs(&c) {
            seen.entry((c[0].to_owned(), c[1].to_owned(), c[2].to_owned(), n))
                .or_default()
                .push(v);
        }
    }
    for (name, row) in sample_fixtures() {
        for (n, v) in common::args_of(&row["inputs"]) {
            for (width, value) in [("f64", v), ("f32", f64::from(common::replay32::round32(v)))] {
                seen.entry((
                    name.clone(),
                    row["variant"].as_str().expect("unit").to_owned(),
                    width.to_owned(),
                    n.clone(),
                ))
                .or_default()
                .push(value);
            }
        }
    }
    for name in common::spec_names() {
        let spec = load_spec(&name);
        for unit in ["si", "ip"] {
            let Some(variant) = spec.raw["variants"].get(unit) else {
                continue;
            };
            for input in variant["inputs"].as_array().expect("inputs") {
                let input = input["name"].as_str().expect("input");
                for width in ["f64", "f32"] {
                    let limits = if width == "f64" {
                        [f64::from_bits(1), f64::MIN_POSITIVE, f64::MAX]
                    } else {
                        [
                            f64::from(f32::from_bits(1)),
                            f64::from(f32::MIN_POSITIVE),
                            f64::from(f32::MAX),
                        ]
                    };
                    let key = (
                        name.clone(),
                        unit.to_owned(),
                        width.to_owned(),
                        input.to_owned(),
                    );
                    let values = &seen[&key];
                    for value in limits {
                        for signed in [value, -value] {
                            assert!(
                                values.iter().any(|v| v.to_bits() == signed.to_bits()),
                                "{key:?}: missing {signed:e}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Given each dedicated boundary family, when the table is read, then both widths
/// and all three adjacent-neighbor positions are present in both unit systems.
#[test]
fn core_boundary_families_cover_both_widths() {
    let rows = table();
    for unit in ["si", "ip"] {
        for width in ["f64", "f32"] {
            for prefix in ["m-pressure-", "m-gap-", "m-guard-", "m-power-"] {
                for side in ["below", "at", "above"] {
                    assert!(
                        rows.iter().any(|c| c[1] == unit
                            && c[2] == width
                            && c[3].starts_with(prefix)
                            && c[3].ends_with(side)),
                        "{unit} {width} {prefix} {side}"
                    );
                }
            }
            require_core_neighbor_cells(&rows, unit, width);
            for label in [
                "m-project-floor-0",
                "m-project-floor-1",
                "m-project-floor-2",
                "m-project-cap",
            ] {
                assert!(
                    rows.iter()
                        .any(|c| c[1] == unit && c[2] == width && c[3] == label)
                );
            }
        }
    }
}

/// Given a public saturation result, when used as total pressure at saturation,
/// then the exact equality is rejected by every direct saturation-dependent contract.
#[test]
fn core_public_saturation_equality_rejects_conflicts() {
    let mut seen = std::collections::BTreeSet::new();
    for c in fresh_rows().filter(|c| {
        c[2] == "f64"
            && matches!(
                c[0],
                "sat_hum_ratio"
                    | "sat_air_enthalpy"
                    | "degree_of_saturation"
                    | "hum_ratio_from_rel_hum"
                    | "hum_ratio_from_t_dew_point"
            )
    }) {
        if !seen.insert((c[0], c[1])) {
            continue;
        }
        let mut args = inputs(&c);
        let temp = args
            .get("t_dew_point")
            .copied()
            .unwrap_or(args.get("t_dry_bulb").copied().unwrap_or(0.0));
        let mut sat = c.clone();
        sat[0] = "sat_vap_pres";
        let pressure = direct_call(&sat, &Args::from([("t_dry_bulb".to_owned(), temp)]))
            .expect("saturation pressure")["sat_vap_pres"];
        args.insert("pressure".to_owned(), pressure);
        if args.contains_key("rel_hum") {
            args.insert("rel_hum".to_owned(), 1.0);
        }
        let error = direct_call(&c, &args).expect_err("equality rejected");
        assert_eq!(
            (error.kind().as_str(), error.input()),
            ("inconsistent_inputs", "pressure")
        );
    }
    assert_eq!(seen.len(), 10);
}

fn require_core_neighbor_cells(rows: &[Vec<&str>], unit: &str, width: &str) {
    for (name, prefix) in [
        ("dry_air_density", "m-guard-absolute"),
        ("dry_air_volume", "m-guard-absolute"),
        ("moist_air_density", "m-guard-absolute"),
        ("moist_air_volume", "m-guard-absolute"),
        ("hum_ratio_from_enthalpy_and_t_dry_bulb", "m-guard-enthalpy"),
        ("sea_level_pressure", "m-guard-absolute"),
        ("sea_level_pressure", "m-guard-column"),
        ("station_pressure", "m-guard-absolute"),
        ("station_pressure", "m-guard-column"),
        ("standard_atm_pressure", "m-power-zero"),
        ("sat_hum_ratio", "m-pressure-saturation-rhNone"),
        ("sat_air_enthalpy", "m-pressure-saturation-rhNone"),
        ("degree_of_saturation", "m-pressure-saturation-rhNone"),
        ("hum_ratio_from_rel_hum", "m-pressure-saturation-rh0.0"),
        ("hum_ratio_from_rel_hum", "m-pressure-saturation-rh1.0"),
    ] {
        for side in ["below", "at", "above"] {
            let label = format!("{prefix}-{side}");
            assert!(
                rows.iter()
                    .any(|c| c[0] == name && c[1] == unit && c[2] == width && c[3] == label),
                "{name} {unit} {width} {label}"
            );
        }
    }
    for name in [
        "t_dew_point_from_vap_pres",
        "t_dew_point_from_rel_hum",
        "t_dew_point_from_hum_ratio",
    ] {
        for edge in ["ice", "middle", "water"] {
            for side in ["below", "at", "above"] {
                for suffix in ["", "-cap"] {
                    let label = format!("m-gap-{edge}-{side}{suffix}");
                    assert!(
                        rows.iter().any(|c| c[0] == name
                            && c[1] == unit
                            && c[2] == width
                            && c[3] == label),
                        "{name} {unit} {width} {label}"
                    );
                }
            }
        }
    }
}
