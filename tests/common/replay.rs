//! Replays the rows of a fixture file against the implementation, one rule for each route.
//!
//! Routes: O (oracle), X (`PsychroLib`), T (published tables), M (`CoolProp`), I (inverse round trip),
//! L (limit), U (SI against IP). Route C (composition) and the edge cases are direct tests in
//! `tests/routes.rs` and `tests/edge_cases.rs`.

use core::cmp::Ordering;
use std::collections::BTreeMap;

use serde_json::Value;

use super::{
    Args, Called, Dim, Outputs, Spec, args_of, call, dim_of, field, measure, outputs_of, parse_f64,
    si_to_ip,
};

/// The largest error seen for one output of one variant on the oracle rows.
#[derive(Clone, Debug, Default)]
pub(crate) struct Stat {
    pub rows: usize,
    pub max_rel: f64,
    pub max_rel_id: String,
    pub max_abs: f64,
    pub max_abs_id: String,
    /// The largest error in units in the last place of the expected value (rows whose expected
    /// value is 0 are left out: a unit in the last place of 0 is not defined).
    pub max_ulp: f64,
    /// Rows where the error is above `abs + rel * |expected|` of the spec's numerical bound.
    pub over_bound: Vec<(String, f64)>,
}

/// Rows of one variant and route: how many were replayed and how many failed.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Count {
    pub rows: usize,
    pub failed: usize,
}

/// The largest plain deviation of the result from the expected value of one output, over the
/// rows of a route that carries values (relative, and absolute where the value is 0).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Dev {
    pub rows: usize,
    pub max_abs: f64,
    pub max_rel: f64,
}

#[derive(Default)]
pub(crate) struct Report {
    /// Rows replayed and failed, keyed `variant/route`.
    pub by_route: BTreeMap<String, Count>,
    /// Deviation from the expected value, keyed `variant/route/output`, for the routes X, M, T, L.
    pub dev: BTreeMap<String, Dev>,
    pub rows: usize,
    /// Rows replayed, by route.
    pub routes: BTreeMap<String, usize>,
    pub failures: Vec<String>,
    /// Numerical accuracy on the oracle rows, keyed by `variant/output`.
    pub stats: BTreeMap<String, Stat>,
}

pub(crate) fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Compares a result with the error of a fixture row.
pub(crate) fn check_error(row: &Value, got: &Called) -> Result<(), String> {
    let err = field(row, "error");
    let kind = field(err, "kind").as_str().unwrap_or("?");
    let input = field(err, "input").as_str().unwrap_or("?");
    match got {
        Ok(v) => Err(format!(
            "expected error {kind} on `{input}`, got values {v:?}"
        )),
        Err(e) if e.kind().as_str() == kind && e.input() == input => Ok(()),
        Err(e) => Err(format!(
            "expected error {kind} on `{input}`, got {} on `{}`",
            e.kind(),
            e.input()
        )),
    }
}

fn called_ok(got: &Called) -> Result<&Outputs, String> {
    got.as_ref().map_err(|e| format!("unexpected error {e:?}"))
}

/// Checks every expected value of `expected` against `got` with the tolerance `tol`.
fn check_values(
    spec: &Spec,
    variant: &str,
    expected: &Outputs,
    got: &Outputs,
    tol: f64,
    worst: &mut f64,
) -> Result<(), String> {
    for (name, want) in expected {
        let have = *got.get(name).ok_or_else(|| format!("no output `{name}`"))?;
        let e = measure(spec, variant, name, have, *want);
        *worst = worst.max(e);
        if !matches!(e.partial_cmp(&tol), Some(Ordering::Less | Ordering::Equal)) {
            return Err(format!(
                "`{name}` is {have:e}, expected {want:e}, error {e:e} above {tol:e}"
            ));
        }
    }
    Ok(())
}

fn tolerance_of(spec: &Spec, route: &str) -> Result<f64, String> {
    spec.tol
        .get(route)
        .copied()
        .ok_or_else(|| format!("spec {} has no tolerance for route {route}", spec.name))
}

/// Route T: the tolerance is written on the row, as the `PsychroLib` test wrote it.
fn check_table(row: &Value, got: &Outputs) -> Result<(), String> {
    let expected = outputs_of(field(row, "expected"));
    for (name, want) in &expected {
        let have = *got.get(name).ok_or_else(|| format!("no output `{name}`"))?;
        let d = (have - want).abs();
        let tol = field(row, "tolerance");
        let ok = if let Some(rel) = field(tol, "rel").as_f64() {
            d <= rel * want.abs()
        } else if let Some(abs) = field(tol, "abs").as_f64() {
            d <= abs
        } else {
            return Err("table row without a tolerance".to_string());
        };
        if !ok {
            return Err(format!(
                "`{name}` is {have:e}, table value {want:e}, tolerance {tol}"
            ));
        }
    }
    Ok(())
}

/// Route I: the function, then its inverse, returns the start value (or the reciprocal).
fn check_round_trip(spec: &Spec, variant: &str, row: &Value, inputs: &Args) -> Result<f64, String> {
    let name = &spec.name;
    let rt = field(row, "round_trip");
    let via = field(rt, "via").as_str().ok_or("round_trip without via")?;
    let first = call(variant, name, inputs).ok_or("no such function")?;
    let first = called_ok(&first)?;
    let mut args = Args::new();
    for (k, v) in field(rt, "args")
        .as_object()
        .ok_or("round_trip without args")?
    {
        let value = match v.as_str().and_then(|s| s.strip_prefix('@')) {
            Some(out) => *first
                .get(out)
                .ok_or_else(|| format!("no output `{out}` to pass on"))?,
            None => parse_f64(v),
        };
        args.insert(k.clone(), value);
    }
    let second = call(variant, via, &args).ok_or("no such inverse function")?;
    let second = called_ok(&second)?;
    let tol = tolerance_of(spec, "I")?;
    if field(rt, "relation") == "reciprocal" {
        let a = first.values().next().ok_or("no output")?;
        let b = second.values().next().ok_or("no output")?;
        let e = (a * b - 1.0).abs();
        return if e <= tol {
            Ok(e)
        } else {
            Err(format!(
                "product {a:e} * {b:e} differs from 1 by {e:e}, tolerance {tol:e}"
            ))
        };
    }
    let output = field(rt, "output")
        .as_str()
        .ok_or("round_trip without output")?;
    let got = *second
        .get(output)
        .ok_or_else(|| format!("no output `{output}`"))?;
    let (_quantity, want) = field(rt, "recovers")
        .as_object()
        .and_then(|m| m.iter().next())
        .map(|(k, v)| (k.clone(), parse_f64(v)))
        .ok_or("round_trip without recovers")?;
    // The recovered temperature is a solver output (in K) when this function or its inverse
    // has a solver; the spec of the function that has the solver decides how it is measured.
    let via_spec = super::load_spec(via);
    let measured_by = if spec.solver { spec } else { &via_spec };
    let e = measure(measured_by, variant, output, got, want);
    if e <= tol {
        Ok(e)
    } else {
        Err(format!(
            "round trip through `{via}` gives {got:e}, start value {want:e}, error {e:e} above {tol:e}"
        ))
    }
}

/// Route U: the SI result converted to IP agrees with the IP result of the converted inputs.
fn check_units(spec: &Spec, row: &Value, inputs: &Args) -> Result<f64, String> {
    let ip_inputs = args_of(field(field(row, "ip"), "inputs"));
    let si = call("si", &spec.name, inputs).ok_or("no si function")?;
    let ip = call("ip", &spec.name, &ip_inputs).ok_or("no ip function")?;
    let (si, ip) = (called_ok(&si)?, called_ok(&ip)?);
    let tol = tolerance_of(spec, "U")?;
    let mut worst = 0.0_f64;
    for (name, ip_value) in ip {
        let converted = si_to_ip(name, *si.get(name).ok_or("missing si output")?);
        let d = (converted - ip_value).abs();
        let e = if dim_of(name) == Dim::Temperature {
            d * 5.0 / 9.0
        } else if converted != 0.0 {
            d / converted.abs()
        } else {
            d
        };
        worst = worst.max(e);
        if !matches!(e.partial_cmp(&tol), Some(Ordering::Less | Ordering::Equal)) {
            return Err(format!(
                "`{name}`: SI gives {converted:e} in IP units, IP gives {ip_value:e}, difference {e:e} above {tol:e}"
            ));
        }
    }
    Ok(worst)
}

/// Replays one fixture file. `kind` is the fixture directory (oracle, psychrolib, table, coolprop).
pub(crate) fn replay(spec: &Spec, rows: &[Value]) -> Report {
    let mut report = Report::default();
    for row in rows {
        report.rows += 1;
        *report
            .routes
            .entry(field(row, "route").as_str().unwrap_or("?").to_string())
            .or_default() += 1;
        let id = field(row, "id").as_str().unwrap_or("?").to_string();
        let route = field(row, "route").as_str().unwrap_or("?");
        let variant = field(row, "variant").as_str().unwrap_or("?");
        let inputs = args_of(field(row, "inputs"));
        let Some(got) = call(variant, &spec.name, &inputs) else {
            report
                .failures
                .push(format!("{id}: no function for variant {variant}"));
            continue;
        };
        let result: Result<(), String> = if row.get("error").is_some() {
            check_error(row, &got)
        } else {
            match route {
                "O" | "L" | "X" | "M" => (|| {
                    let got = called_ok(&got)?;
                    let expected = outputs_of(field(row, "expected"));
                    // A row with a recorded finding uses the measured bound (see findings.rs).
                    let tol = match super::findings::bound_for(&id) {
                        Some(f) => {
                            // Finding J4 (docs/psy-8-review.md): ids count the rows of a file, so an
                            // exception can end up on another row when rows are added before it. An
                            // exception that its row does not need fails the row.
                            let mut spec_worst = 0.0;
                            if check_values(
                                spec,
                                variant,
                                &expected,
                                got,
                                tolerance_of(spec, route)?,
                                &mut spec_worst,
                            )
                            .is_ok()
                            {
                                return Err(format!(
                                    "the measured bound of finding {} is not needed: the row meets the tolerance of the spec",
                                    f.finding
                                ));
                            }
                            f.bound
                        }
                        None => tolerance_of(spec, route)?,
                    };
                    let mut worst = 0.0;
                    check_values(spec, variant, &expected, got, tol, &mut worst)?;
                    if route == "O" {
                        record(&mut report, spec, variant, &id, &expected, got);
                    } else {
                        record_dev(&mut report, variant, route, &expected, got);
                    }
                    Ok(())
                })(),
                "T" => called_ok(&got).and_then(|g| {
                    record_dev(
                        &mut report,
                        variant,
                        "T",
                        &outputs_of(field(row, "expected")),
                        g,
                    );
                    check_table(row, g)
                }),
                "I" => check_round_trip(spec, variant, row, &inputs).map(|_| ()),
                "U" => check_units(spec, row, &inputs).map(|_| ()),
                other => Err(format!("unknown route {other}")),
            }
        };
        let count = report
            .by_route
            .entry(format!("{variant}/{route}"))
            .or_default();
        count.rows += 1;
        if let Err(msg) = result {
            count.failed += 1;
            report.failures.push(format!("{id} [{route}] {msg}"));
        }
    }
    report
}

/// One unit in the last place at `x`: the gap between |x| and the next larger f64 number.
fn ulp_spacing(x: f64) -> f64 {
    let a = x.abs();
    f64::from_bits(a.to_bits() + 1) - a
}
/// Adds the error of an oracle row to the numerical-accuracy statistics.
fn record(
    report: &mut Report,
    spec: &Spec,
    variant: &str,
    id: &str,
    expected: &Outputs,
    got: &Outputs,
) {
    let bound = spec.numerical.get(variant).copied();
    for (name, want) in expected {
        let Some(&have) = got.get(name) else {
            continue;
        };
        let abs = (have - want).abs();
        let rel = if *want == 0.0 { abs } else { abs / want.abs() };
        let stat = report.stats.entry(format!("{variant}/{name}")).or_default();
        stat.rows += 1;
        if rel >= stat.max_rel {
            stat.max_rel = rel;
            stat.max_rel_id = id.to_string();
        }
        if abs >= stat.max_abs {
            stat.max_abs = abs;
            stat.max_abs_id = id.to_string();
        }
        if *want != 0.0 && want.is_finite() {
            stat.max_ulp = stat.max_ulp.max(abs / ulp_spacing(*want));
        }
        if let Some((b_rel, b_abs)) = bound {
            if !matches!(
                abs.partial_cmp(&(b_abs + b_rel * want.abs())),
                Some(Ordering::Less | Ordering::Equal)
            ) {
                stat.over_bound.push((id.to_string(), abs));
            }
        }
    }
}

/// Adds the deviation of a result from the expected values of a row (routes X, M, T, L).
fn record_dev(report: &mut Report, variant: &str, route: &str, expected: &Outputs, got: &Outputs) {
    for (name, want) in expected {
        let Some(have) = got.get(name) else { continue };
        let abs = (have - want).abs();
        let rel = if *want == 0.0 { abs } else { abs / want.abs() };
        let dev = report
            .dev
            .entry(format!("{variant}/{route}/{name}"))
            .or_default();
        dev.rows += 1;
        dev.max_abs = dev.max_abs.max(abs);
        dev.max_rel = dev.max_rel.max(rel);
    }
}
