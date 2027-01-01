//! Replays the rows of a fixture file against the f32 API (`si32`, `ip32`).
//!
//! The f32 tolerance comes from the spec (`f32_tolerance` of each validation route): for each
//! reference value it is the greater of the f64 tolerance of the route and `f32_ulps` binary32
//! units in the last place of the value, in the unit of the route tolerance.
//!
//! The f32 functions see every input rounded to binary32. Where each input of a row is a binary32
//! value already (`exact` rows), the row's own expectation applies: its expected values (routes
//! O, X, M, L, T), its round trip (I), SI against IP (U), or its expected error. Where an input
//! is not, the f32 function computes another state than the fixture row names; the reference is
//! then the f64 API at the rounded inputs (the same error, or values within the same f32
//! tolerance), and the row counts as `rebased`.

use std::collections::BTreeMap;

use ricemath_psychro::{Error, MoistAir32, ip32, si32};
use serde_json::Value;

use super::{
    Args, Called, Dim, Outputs, Spec, abort_test, args_of, call, dim_of, field, is_solver_output,
    measure, outputs_of, parse_f64, scale_of, si_to_ip,
};

// ---- calling an f32 function by name -------------------------------------------------------------

/// Rounds to the nearest binary32 value: the narrowing is the purpose of this module.
/// No cast: 800 digits write every finite binary64 value exactly, and `str::parse` rounds that
/// decimal to the nearest binary32 value, ties to even. A NaN stays a NaN.
pub(crate) fn round32(v: f64) -> f32 {
    format!("{v:.800e}").parse().unwrap_or(f32::NAN)
}

/// True when `e` is above `t` or the two are not comparable (NaN).
fn exceeds(e: f64, t: f64) -> bool {
    !matches!(
        e.partial_cmp(&t),
        Some(core::cmp::Ordering::Less | core::cmp::Ordering::Equal)
    )
}

fn arg(a: &Args, name: &str) -> f32 {
    let v = *a
        .get(name)
        .unwrap_or_else(|| abort_test(&format!("fixture row has no input `{name}`")));
    round32(v)
}

fn one(name: &str, r: Result<f32, Error>) -> Called {
    r.map(|v| Outputs::from([(name.to_string(), f64::from(v))]))
}

fn bundle(r: Result<MoistAir32, Error>) -> Called {
    r.map(|s| {
        Outputs::from([
            ("hum_ratio".to_string(), f64::from(s.hum_ratio)),
            ("t_wet_bulb".to_string(), f64::from(s.t_wet_bulb)),
            ("t_dew_point".to_string(), f64::from(s.t_dew_point)),
            ("rel_hum".to_string(), f64::from(s.rel_hum)),
            ("vap_pres".to_string(), f64::from(s.vap_pres)),
            (
                "moist_air_enthalpy".to_string(),
                f64::from(s.moist_air_enthalpy),
            ),
            (
                "moist_air_volume".to_string(),
                f64::from(s.moist_air_volume),
            ),
            (
                "degree_of_saturation".to_string(),
                f64::from(s.degree_of_saturation),
            ),
        ])
    })
}

/// Calls the f32 function `name` of the variant `"si"` or `"ip"`; each input is rounded to f32
/// and each output is widened back to f64. Returns `None` when the variant has no such function.
pub(crate) fn call32(variant: &str, name: &str, args: &Args) -> Option<Called> {
    let a = args;
    Some(match variant {
        "si" => match name {
            "t_kelvin_from_t_celsius" => one(
                "t_kelvin",
                si32::t_kelvin_from_t_celsius(arg(a, "t_celsius")),
            ),
            "t_celsius_from_t_kelvin" => one(
                "t_celsius",
                si32::t_celsius_from_t_kelvin(arg(a, "t_kelvin")),
            ),
            _ => dispatch!(si32, name, a),
        },
        "ip" => match name {
            "t_rankine_from_t_fahrenheit" => one(
                "t_rankine",
                ip32::t_rankine_from_t_fahrenheit(arg(a, "t_fahrenheit")),
            ),
            "t_fahrenheit_from_t_rankine" => one(
                "t_fahrenheit",
                ip32::t_fahrenheit_from_t_rankine(arg(a, "t_rankine")),
            ),
            _ => dispatch!(ip32, name, a),
        },
        _ => return None,
    })
}

// ---- the f32 tolerance -------------------------------------------------------------------------

/// The spacing of binary32 numbers above |v| rounded to binary32 (infinite beyond the f32 range).
pub(crate) fn ulp32(v: f64) -> f64 {
    let x = round32(v).abs();
    if !x.is_finite() {
        return f64::INFINITY;
    }
    f64::from(f32::from_bits(x.to_bits() + 1)) - f64::from(x)
}

/// `f32_ulps` of the route, from the spec.
pub(crate) fn ulps_of(spec: &Spec, route: &str) -> f64 {
    *spec.f32_ulps.get(route).unwrap_or_else(|| {
        abort_test(&format!(
            "spec {} has no f32 tolerance for route {route}",
            spec.name
        ))
    })
}

/// `ulps` binary32 ULPs of `want`, in the unit that [`measure`] uses for the quantity.
pub(crate) fn ulp_term(spec: &Spec, variant: &str, quantity: &str, want: f64, ulps: f64) -> f64 {
    let d = ulps * ulp32(want);
    if is_solver_output(spec, quantity) {
        return if variant == "ip" { d * 5.0 / 9.0 } else { d };
    }
    let den = want.abs() + scale_of(quantity);
    if den > 0.0 { d / den } else { d }
}

/// The f32 tolerance of one reference value: the greater of `f64_tol` and `ulps` f32 ULPs.
pub(crate) fn tol32(
    spec: &Spec,
    variant: &str,
    quantity: &str,
    want: f64,
    f64_tol: f64,
    ulps: f64,
) -> f64 {
    f64_tol.max(ulp_term(spec, variant, quantity, want, ulps))
}

fn f64_tolerance(spec: &Spec, route: &str) -> Result<f64, String> {
    spec.tol
        .get(route)
        .or_else(|| spec.tol.get("O"))
        .copied()
        .ok_or_else(|| format!("spec {} has no tolerance for route {route}", spec.name))
}

// ---- the checks --------------------------------------------------------------------------------

/// Checks every expected value against the f32 result with the f32 tolerance (`f64_tol`
/// raised to `ulps` f32 ULPs of each expected value). `spec` decides how an output is measured.
pub(crate) fn check_values32(
    spec: &Spec,
    variant: &str,
    expected: &Outputs,
    got: &Outputs,
    f64_tol: f64,
    ulps: f64,
) -> Result<(), String> {
    for (name, want) in expected {
        let have = *got.get(name).ok_or_else(|| format!("no output `{name}`"))?;
        let e = measure(spec, variant, name, have, *want);
        let t = tol32(spec, variant, name, *want, f64_tol, ulps);
        if exceeds(e, t) {
            return Err(format!(
                "f32 `{name}` is {have:e}, expected {want:e}, error {e:e} above the f32 tolerance {t:e}"
            ));
        }
    }
    Ok(())
}

fn ok32(got: &Called) -> Result<&Outputs, String> {
    got.as_ref()
        .map_err(|e| format!("unexpected f32 error {e:?}"))
}

/// Route T: the tolerance on the row (relative or absolute), raised to the ULP term.
fn check_table32(spec: &Spec, row: &Value, got: &Outputs) -> Result<(), String> {
    let ulps = ulps_of(spec, "T");
    for (name, want) in &outputs_of(field(row, "expected")) {
        let have = *got.get(name).ok_or_else(|| format!("no output `{name}`"))?;
        let d = (have - want).abs();
        let u = ulps * ulp32(*want);
        let tol = field(row, "tolerance");
        let ok = if let Some(rel) = field(tol, "rel").as_f64() {
            d <= rel.max(u / want.abs()) * want.abs()
        } else if let Some(abs) = field(tol, "abs").as_f64() {
            d <= abs.max(u)
        } else {
            return Err("table row without a tolerance".to_string());
        };
        if !ok {
            return Err(format!(
                "f32 `{name}` is {have:e}, table value {want:e}, tolerance {tol} or {ulps} f32 ULPs"
            ));
        }
    }
    Ok(())
}

/// Route I through the f32 functions. The intermediate result is rounded to f32 before the
/// inverse runs, and the inverse can amplify that rounding far beyond two ULPs (a wet bulb from a
/// dew point near -70 degC and back moves by up to 2e-2 K), so the closure of the round trip is
/// a property of the f64 replay. Here both f32 calls of the round trip are checked against the
/// f64 API at the same inputs, with the f32 tolerance of route I.
fn check_round_trip32(
    spec: &Spec,
    variant: &str,
    row: &Value,
    inputs: &Args,
) -> Result<(), String> {
    let rt = field(row, "round_trip");
    let via = field(rt, "via").as_str().ok_or("round_trip without via")?;
    let (tol, ulps) = (f64_tolerance(spec, "I")?, ulps_of(spec, "I"));
    let first = call32(variant, &spec.name, inputs).ok_or("no such f32 function")?;
    check_against_f64(spec, variant, inputs, &first, tol, ulps)?;
    let first = ok32(&first)?;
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
        args.insert(k.clone(), f64::from(round32(value)));
    }
    let via_spec = super::load_spec(via);
    let second = call32(variant, via, &args).ok_or("no such f32 inverse function")?;
    check_against_f64(&via_spec, variant, &args, &second, tol, ulps)
        .map_err(|e| format!("inverse `{via}`: {e}"))
}

/// Route U through the f32 functions: the SI result in IP units agrees with the IP result.
fn check_units32(spec: &Spec, row: &Value, inputs: &Args) -> Result<(), String> {
    let ip_inputs = args_of(field(field(row, "ip"), "inputs"));
    let si = call32("si", &spec.name, inputs).ok_or("no si32 function")?;
    let ip = call32("ip", &spec.name, &ip_inputs).ok_or("no ip32 function")?;
    let (si, ip) = (ok32(&si)?, ok32(&ip)?);
    let tol = f64_tolerance(spec, "U")?;
    let ulps = ulps_of(spec, "U");
    for (name, ip_value) in ip {
        let converted = si_to_ip(name, *si.get(name).ok_or("missing si output")?);
        let d = (converted - ip_value).abs();
        let u = ulps * ulp32(*ip_value);
        let (e, t) = if dim_of(name) == Dim::Temperature {
            (d * 5.0 / 9.0, tol.max(u * 5.0 / 9.0))
        } else if converted != 0.0 {
            (d / converted.abs(), tol.max(u / converted.abs()))
        } else {
            (d, tol.max(u))
        };
        if exceeds(e, t) {
            return Err(format!(
                "f32 `{name}`: SI gives {converted:e} in IP units, IP gives {ip_value:e}, difference {e:e} above {t:e}"
            ));
        }
    }
    Ok(())
}

/// The f32 result `got` of `spec`'s function against the f64 API at the same (binary32) inputs:
/// the same error, or values within `f64_tol` raised to `ulps` f32 ULPs of each f64 value.
fn check_against_f64(
    spec: &Spec,
    variant: &str,
    args: &Args,
    got: &Called,
    f64_tol: f64,
    ulps: f64,
) -> Result<(), String> {
    let mut reference_args = args.clone();
    // Inverse endpoint inclusion is defined in the caller type before widening.
    if spec.name == "t_dew_point_from_vap_pres" {
        for line in include_str!("../sverif/generated/vap_pres_ends.tsv").lines() {
            let c: Vec<_> = line.split('\t').collect();
            let [unit, "f64", _, pressure] = c.as_slice() else {
                continue;
            };
            if *unit == variant {
                let end: f64 = pressure.parse().map_err(|_| "endpoint number")?;
                let vap_pres = reference_args.get("vap_pres").ok_or("missing vap_pres")?;
                if vap_pres.to_bits() == f64::from(round32(end)).to_bits() {
                    reference_args.insert("vap_pres".into(), end);
                }
            }
        }
    }
    let reference = call(variant, &spec.name, &reference_args).ok_or("no f64 function")?;
    match (&reference, got) {
        (Err(want), Err(have)) if want == have => Ok(()),
        (Ok(want), Ok(have)) => check_values32(spec, variant, want, have, f64_tol, ulps),
        (want, have) => Err(format!(
            "at the f32 inputs the f64 API gives {want:?}, the f32 API {have:?}"
        )),
    }
}

fn narrow(args: &Args) -> Args {
    args.iter()
        .map(|(k, v)| (k.clone(), f64::from(round32(*v))))
        .collect()
}

/// Each input is a binary32 value (NaN counts as one).
pub(crate) fn is_f32(args: &Args) -> bool {
    args.values()
        .all(|v| v.is_nan() || f64::from(round32(*v)).to_bits() == v.to_bits())
}

#[derive(Default)]
pub(crate) struct Report32 {
    pub rows: usize,
    /// Rows whose inputs are binary32 values: checked against the row's own expectation.
    pub exact: usize,
    /// Rows checked against the f64 API at the f32-rounded inputs.
    pub rebased: usize,
    /// Rows with an expected error that were checked against that error.
    pub errors_checked: usize,
    /// Rows replayed, by route.
    pub routes: BTreeMap<String, usize>,
    pub failures: Vec<String>,
}

/// Replays one fixture file through the f32 API.
pub(crate) fn replay32(spec: &Spec, rows: &[Value]) -> Report32 {
    let mut report = Report32::default();
    for row in rows {
        report.rows += 1;
        let id = field(row, "id").as_str().unwrap_or("?").to_string();
        let route = field(row, "route").as_str().unwrap_or("?");
        let variant = field(row, "variant").as_str().unwrap_or("?");
        *report.routes.entry(route.to_string()).or_default() += 1;
        let inputs = args_of(field(row, "inputs"));
        let Some(got) = call32(variant, &spec.name, &inputs) else {
            report
                .failures
                .push(format!("{id}: no f32 function for variant {variant}"));
            continue;
        };
        let mut exact = is_f32(&inputs);
        if route == "U" {
            exact &= is_f32(&args_of(field(field(row, "ip"), "inputs")));
        }
        let result = if !exact {
            report.rebased += 1;
            // The f32 function computes another state than the row names: the reference is the
            // f64 API at the rounded inputs.
            f64_tolerance(spec, route).and_then(|tol| {
                check_against_f64(
                    spec,
                    variant,
                    &narrow(&inputs),
                    &got,
                    tol,
                    ulps_of(spec, route),
                )
            })
        } else if row.get("error").is_some() {
            report.exact += 1;
            report.errors_checked += 1;
            super::replay::check_error(row, &got)
        } else {
            report.exact += 1;
            match route {
                "O" | "L" | "X" | "M" => ok32(&got).and_then(|g| {
                    let tol = match super::findings::bound_for(&id) {
                        Some(f) => f.bound,
                        None => f64_tolerance(spec, route)?,
                    };
                    let expected = outputs_of(field(row, "expected"));
                    check_values32(spec, variant, &expected, g, tol, ulps_of(spec, route))
                }),
                "T" => ok32(&got).and_then(|g| check_table32(spec, row, g)),
                "I" => check_round_trip32(spec, variant, row, &inputs),
                "U" => check_units32(spec, row, &inputs),
                other => Err(format!("unknown route {other}")),
            }
        };
        if let Err(msg) = result {
            report.failures.push(format!("{id} [{route}] f32: {msg}"));
        }
    }
    report
}
