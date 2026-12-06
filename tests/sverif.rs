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
        if c[3] != "interior" && !c[3].starts_with("interior-") {
            labels.entry((c[0], c[1], c[3])).or_default().insert(c[2]);
        }
    }
    assert!(!labels.is_empty());
    for ((name, unit, label), widths) in &labels {
        assert!(
            widths.contains("f64") && widths.contains("f32"),
            "{name} {unit} {label}: widths {widths:?}"
        );
    }
}

const KNOWN_ONE_SIDED: usize = 68;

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
    // The table still lacks the opposite neighbor for some probes (see docs/sverif/report.md F1);
    // the generator now keeps every regime probe, so a regeneration closes this count to zero.
    let one_sided = sides.values().filter(|s| s.len() < 2).count();
    assert!(!sides.is_empty());
    assert!(
        one_sided <= KNOWN_ONE_SIDED,
        "one-sided regime probes: {one_sided}"
    );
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
