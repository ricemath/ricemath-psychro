//! Replays every fixture file against the implementation (the same replay as
//! `tests/fixtures_replay.rs`) and writes two JSON files:
//!
//! ```text
//! cargo run --offline --release --example validation_report -- validation-report.json wasm/replay-config.json
//! ```
//!
//! * `validation-report.json`: for each function and unit system, the rows replayed and passed
//!   per route, the numerical accuracy (largest error against the 50-digit oracle, route O), the
//!   deviation from the table values (route T) and from `CoolProp` (route M), the findings of
//!   `docs/psy-2-spec-findings.md` that apply, and the commit and date of the run. The docs
//!   pages show these values and nothing else: no number is typed by hand.
//! * `wasm/replay-config.json`: the tolerances that the specs give (and the measured bounds of
//!   the findings), for the Node replay of the wasm module. Same source as the Rust tests.
//!
//! The process exits with 1 when a fixture row fails (the files are written first).

#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stderr,
    clippy::print_stdout,
    clippy::too_many_lines,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[path = "../tests/common/mod.rs"]
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;

use std::collections::BTreeMap;
use std::process::{Command, exit};

use common::replay::{Count, Dev, Report, Stat, replay};
use common::{findings, load_spec, read_rows};
use serde_json::{Map, Value, json};

/// Civil date (UTC) of today, from the system clock.
fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after 1970")
        .as_secs();
    let z = i64::try_from(secs / 86_400).expect("days") + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn git(args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .current_dir(common::ROOT)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

/// Every function's merged results over its fixture files.
#[derive(Default)]
struct PerFunction {
    by_route: BTreeMap<String, Count>,
    dev: BTreeMap<String, Dev>,
    stats: BTreeMap<String, Stat>,
}

fn merge(into: &mut PerFunction, r: Report) {
    for (k, c) in r.by_route {
        let e = into.by_route.entry(k).or_default();
        e.rows += c.rows;
        e.failed += c.failed;
    }
    into.dev.extend(r.dev);
    into.stats.extend(r.stats);
}

fn num(x: f64) -> Value {
    json!(x)
}

/// Table coverage takes precedence when both independent routes are present.
fn independent_data(spec: &common::Spec) -> &'static str {
    let has_route = |kind| {
        spec.raw["validation"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|route| route["kind"] == kind)
    };
    if has_route("T") {
        "yes (table)"
    } else if has_route("M") {
        "yes (other model)"
    } else {
        "no"
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: validation_report <validation-report.json> <replay-config.json>");
        exit(2);
    }
    let mut per: BTreeMap<String, PerFunction> = BTreeMap::new();
    let mut failures = Vec::new();
    let mut files = 0;
    for (kind, function, path) in common::fixture_files() {
        let spec = load_spec(&function);
        let report = replay(&spec, &read_rows(&path));
        files += 1;
        failures.extend(
            report
                .failures
                .iter()
                .map(|f| format!("{kind}/{function}: {f}")),
        );
        merge(per.entry(function).or_default(), report);
    }

    let mut functions = Map::new();
    let mut config = Map::new();
    let mut totals_route: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (name, p) in &per {
        let spec = load_spec(name);
        let mut variants = Map::new();
        for variant in ["si", "ip"] {
            let prefix = format!("{variant}/");
            let mut routes = Map::new();
            for (k, c) in &p.by_route {
                if let Some(route) = k.strip_prefix(&prefix) {
                    routes.insert(
                        route.to_string(),
                        json!({"rows": c.rows, "passed": c.rows - c.failed}),
                    );
                    let t = totals_route.entry(route.to_string()).or_default();
                    t.0 += c.rows;
                    t.1 += c.rows - c.failed;
                }
            }
            if routes.is_empty() {
                continue;
            }
            let mut numerical = Map::new();
            for (k, s) in &p.stats {
                if let Some(output) = k.strip_prefix(&prefix) {
                    let (b_rel, b_abs) = spec.numerical.get(variant).copied().unwrap_or((0.0, 0.0));
                    numerical.insert(
                        output.to_string(),
                        json!({
                            "rows": s.rows, "max_abs": num(s.max_abs), "max_rel": num(s.max_rel),
                            "bound_rel": num(b_rel), "bound_abs": num(b_abs),
                            "within_bound": s.over_bound.is_empty(),
                        }),
                    );
                }
            }
            let dev_of = |route: &str| {
                let mut out = Map::new();
                let pre = format!("{variant}/{route}/");
                for (k, d) in &p.dev {
                    if let Some(output) = k.strip_prefix(&pre) {
                        out.insert(
                            output.to_string(),
                            json!({"rows": d.rows, "max_abs": num(d.max_abs), "max_rel": num(d.max_rel)}),
                        );
                    }
                }
                Value::Object(out)
            };
            variants.insert(
                variant.to_string(),
                json!({
                    "routes": routes,
                    "numerical": numerical,
                    "model": {"table": dev_of("T"), "coolprop": dev_of("M")},
                    "cross_implementation": dev_of("X"),
                }),
            );
        }
        let exceptions: Vec<Value> = findings::EXCEPTIONS
            .iter()
            .filter(|e| e.row.split('/').next() == Some(name.as_str()))
            .map(|e| json!({"finding": e.finding, "row": e.row, "bound": num(e.bound)}))
            .collect();
        functions.insert(
            name.clone(),
            json!({
                "formula_checked_against_independent_data": independent_data(&spec),
                "variants": variants, "exceptions": exceptions,
            }),
        );
        config.insert(
            name.clone(),
            json!({
                "solver": spec.solver,
                "tol": spec.tol,
                "numerical": spec.numerical,
            }),
        );
    }
    let rows: usize = totals_route.values().map(|t| t.0).sum();
    let passed: usize = totals_route.values().map(|t| t.1).sum();
    let by_route: Map<String, Value> = totals_route
        .iter()
        .map(|(r, t)| (r.clone(), json!({"rows": t.0, "passed": t.1})))
        .collect();
    let dirty = !git(&[
        "status",
        "--porcelain",
        "--",
        ".",
        ":!validation-report.json",
        ":!wasm/replay-config.json",
    ])
    .is_empty();
    let report = json!({
        "schema": 1,
        "commit": git(&["rev-parse", "HEAD"]),
        "dirty": dirty,
        "date": today(),
        "command": "cargo run --offline --release --example validation_report -- validation-report.json wasm/replay-config.json",
        "totals": {
            "functions": per.len(), "fixture_files": files, "rows": rows, "passed": passed,
            "failed": rows - passed, "by_route": by_route,
        },
        "functions": functions,
    });
    let exceptions: Map<String, Value> = findings::EXCEPTIONS
        .iter()
        .map(|e| (e.row.to_string(), num(e.bound)))
        .collect();
    let config = json!({
        "note": "Generated by examples/validation_report.rs from the specs and tests/common/findings.rs. Do not edit by hand.",
        "functions": config,
        "exceptions": exceptions,
    });
    for (path, value) in [(&args[1], &report), (&args[2], &config)] {
        let mut text = serde_json::to_string_pretty(value).expect("json");
        text.push('\n');
        std::fs::write(path, text).unwrap_or_else(|e| panic!("cannot write {path}: {e}"));
    }
    println!("{rows} rows, {passed} passed, {} functions", per.len());
    if !failures.is_empty() {
        eprintln!("{} rows failed:\n{}", failures.len(), failures.join("\n"));
        exit(1);
    }
}
