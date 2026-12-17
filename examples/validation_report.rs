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

#[path = "../tests/common/all_used.rs"]
mod all_used;
#[path = "../tests/common/mod.rs"]
mod common;

use core::error::Error;
use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, exit};

use common::replay::{Count, Dev, Report, Stat, replay};
use common::{findings, load_spec, read_rows};
use serde_json::{Map, Value, json};

/// Civil date (UTC) of today, from the system clock.
fn today() -> Result<String, Box<dyn Error>> {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let z = i64::try_from(secs / 86_400)? + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    Ok(format!("{y:04}-{m:02}-{d:02}"))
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
        spec.raw
            .get("validation")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .any(|route| route.get("kind").is_some_and(|k| k == kind))
    };
    if has_route("T") {
        "yes (table)"
    } else if has_route("M") {
        "yes (other model)"
    } else {
        "no"
    }
}

/// Rows and passed rows of each route, over all functions.
type Totals = BTreeMap<String, (usize, usize)>;

/// Replays every fixture file: results per function, failure texts and the number of files.
fn replay_all() -> (BTreeMap<String, PerFunction>, Vec<String>, usize) {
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

    (per, failures, files)
}

/// The routes of one unit system; adds their rows to `totals`.
fn routes_of(p: &PerFunction, prefix: &str, totals: &mut Totals) -> Map<String, Value> {
    let mut routes = Map::new();
    for (k, c) in &p.by_route {
        if let Some(route) = k.strip_prefix(prefix) {
            routes.insert(
                route.to_string(),
                json!({"rows": c.rows, "passed": c.rows - c.failed}),
            );
            let t = totals.entry(route.to_string()).or_default();
            t.0 += c.rows;
            t.1 += c.rows - c.failed;
        }
    }
    routes
}

/// The numerical accuracy of one unit system against route O.
fn numerical_of(p: &PerFunction, spec: &common::Spec, variant: &str) -> Map<String, Value> {
    let prefix = format!("{variant}/");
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
    numerical
}

/// The deviation from one independent route.
fn deviation_of(p: &PerFunction, variant: &str, route: &str) -> Value {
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
}

/// The report entry of one function.
fn function_entry(name: &str, p: &PerFunction, spec: &common::Spec, totals: &mut Totals) -> Value {
    let mut variants = Map::new();
    for variant in ["si", "ip"] {
        let routes = routes_of(p, &format!("{variant}/"), totals);
        if routes.is_empty() {
            continue;
        }
        variants.insert(
            variant.to_string(),
            json!({
                "routes": routes,
                "numerical": numerical_of(p, spec, variant),
                "model": {
                    "table": deviation_of(p, variant, "T"),
                    "coolprop": deviation_of(p, variant, "M"),
                },
                "cross_implementation": deviation_of(p, variant, "X"),
            }),
        );
    }
    let exceptions: Vec<Value> = findings::EXCEPTIONS
        .iter()
        .filter(|e| e.row.split('/').next() == Some(name))
        .map(|e| json!({"finding": e.finding, "row": e.row, "bound": num(e.bound)}))
        .collect();
    json!({
        "formula_checked_against_independent_data": independent_data(spec),
        "variants": variants, "exceptions": exceptions,
    })
}

/// The totals of the report.
fn totals_entry(functions: usize, files: usize, totals: &Totals) -> Value {
    let rows: usize = totals.values().map(|t| t.0).sum();
    let passed: usize = totals.values().map(|t| t.1).sum();
    let by_route: Map<String, Value> = totals
        .iter()
        .map(|(r, t)| (r.clone(), json!({"rows": t.0, "passed": t.1})))
        .collect();
    json!({
        "functions": functions, "fixture_files": files, "rows": rows, "passed": passed,
        "failed": rows - passed, "by_route": by_route,
    })
}

/// True when the work tree differs from the commit, apart from the two written files.
fn dirty() -> bool {
    !git(&[
        "status",
        "--porcelain",
        "--",
        ".",
        ":!validation-report.json",
        ":!wasm/replay-config.json",
    ])
    .is_empty()
}

fn write_json(path: &str, value: &Value) -> Result<(), Box<dyn Error>> {
    let mut text = serde_json::to_string_pretty(value)?;
    text.push('\n');
    std::fs::write(path, text).map_err(|e| format!("cannot write {path}: {e}"))?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, report_path, config_path] = &args[..] else {
        writeln!(
            std::io::stderr(),
            "usage: validation_report <validation-report.json> <replay-config.json>"
        )?;
        exit(2);
    };
    let (per, failures, files) = replay_all();

    let mut functions = Map::new();
    let mut config = Map::new();
    let mut totals_route = Totals::new();
    for (name, p) in &per {
        let spec = load_spec(name);
        let entry = function_entry(name, p, &spec, &mut totals_route);
        functions.insert(name.clone(), entry);
        config.insert(
            name.clone(),
            json!({
                "solver": spec.solver,
                "tol": spec.tol,
                "numerical": spec.numerical,
            }),
        );
    }
    let totals = totals_entry(per.len(), files, &totals_route);
    let rows: usize = totals_route.values().map(|t| t.0).sum();
    let passed: usize = totals_route.values().map(|t| t.1).sum();
    let report = json!({
        "schema": 1,
        "commit": git(&["rev-parse", "HEAD"]),
        "dirty": dirty(),
        "date": today()?,
        "command": "cargo run --offline --release --example validation_report -- validation-report.json wasm/replay-config.json",
        "totals": totals,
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
    write_json(report_path, &report)?;
    write_json(config_path, &config)?;
    let mut stdout = std::io::stdout();
    writeln!(
        stdout,
        "{rows} rows, {passed} passed, {} functions",
        per.len()
    )?;
    if !failures.is_empty() {
        let list = failures.join("\n");
        writeln!(std::io::stderr(), "{} rows failed:\n{list}", failures.len())?;
        exit(1);
    }
    Ok(())
}
