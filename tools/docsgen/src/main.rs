//! Generates the static docs pages of ricemath-psychro.
//!
//! ```text
//! cargo run --offline -p docsgen -- build   # write site/
//! cargo run --offline -p docsgen -- check   # fail if site/ is stale or a link is broken
//! cargo run --offline -p docsgen -- check-wording # enforce decision D40
//! ```
//!
//! Every value, formula text and citation on a page comes from `spec/psychro/*.yaml`, from
//! `validation-report.json` (written by `examples/validation_report.rs` from a real test run),
//! from `NOTICE` and from `docs/psy-2-spec-findings.md`. The fixed words of the pages are in this
//! file; the stylesheet and the two scripts are in `assets/`. The wasm module is a build product
//! (`tools/build-site.sh`) and is not part of the checked output.

use core::fmt::Write as _;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::exit;

use serde_json::Value;

/// Files that `tools/build-site.sh` makes (not generated here, not compared).
const BUILD_PRODUCTS: &[&str] = &["assets/psychro-wasm.js"];

/// Group order for the index: the first tag of a function that is in this list decides.
const GROUPS: &[(&str, &str)] = &[
    ("conversion", "Temperature conversions"),
    ("atmosphere", "Standard atmosphere and station pressure"),
    ("bundle", "All properties at once"),
    ("dew-point", "Dew-point temperature"),
    ("wet-bulb", "Wet-bulb temperature"),
    ("relative-humidity", "Relative humidity"),
    ("humidity-ratio", "Humidity ratio"),
    ("specific-humidity", "Specific humidity"),
    ("vapour-pressure", "Vapour pressure"),
    ("enthalpy", "Enthalpy"),
    ("volume", "Volume"),
    ("density", "Density"),
    ("dry-air", "Dry air"),
    ("saturation", "Saturation"),
    ("deficit", "Vapour pressure deficit"),
    ("pressure", "Pressure"),
    ("temperature", "Temperature"),
    ("moist-air", "Moist air"),
];

const ROUTE_LABELS: &[(&str, &str)] = &[
    ("O", "High-precision oracle (mpmath, 50 digits)"),
    ("X", "Another implementation (PsychroLib 2.5.0)"),
    (
        "T",
        "Published table values, as carried by the PsychroLib tests",
    ),
    ("M", "Another model (CoolProp), loose tolerance"),
    ("I", "Inverse function, round trip"),
    ("L", "Limit with a known answer"),
    ("U", "Same state in SI and in IP units"),
];

struct Ctx {
    root: PathBuf,
    specs: BTreeMap<String, Value>,
    report: Value,
    notices: Vec<(String, String)>,
    findings: Vec<Finding>,
}

struct Finding {
    id: String,
    functions: String,
    said: String,
    measured: String,
    proposed: String,
}

// ---- small helpers ------------------------------------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Escapes text and turns `code` spans (backticks) into code elements.
fn inline(s: &str) -> String {
    let mut out = String::new();
    for (i, part) in s.split('`').enumerate() {
        if i % 2 == 1 {
            let _ = write!(out, "<code>{}</code>", esc(part));
        } else {
            out.push_str(&esc(part));
        }
    }
    out
}

fn field<'a>(v: &'a Value, key: &str) -> &'a Value {
    static NULL: Value = Value::Null;
    v.get(key).unwrap_or(&NULL)
}

fn out_line(msg: &str) {
    use std::io::Write as _;
    let _ = writeln!(std::io::stdout().lock(), "{msg}");
}

fn err_line(msg: &str) {
    use std::io::Write as _;
    let _ = writeln!(std::io::stderr().lock(), "{msg}");
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// A scalar of a spec as text (numbers in their shortest form).
fn scalar(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => match n.as_f64() {
            Some(x) if n.is_f64() => float(x),
            _ => n.to_string(),
        },
        Value::Bool(b) => b.to_string(),
        Value::Null => String::new(),
        Value::Array(a) => a.iter().map(scalar).collect::<Vec<_>>().join(", "),
        Value::Object(m) => m
            .iter()
            .map(|(k, x)| format!("{k}: {}", scalar(x)))
            .collect::<Vec<_>>()
            .join("; "),
    }
}

fn float(x: f64) -> String {
    if x != 0.0 && (x.abs() >= 1e6 || x.abs() < 1e-4) {
        format!("{x:e}")
    } else {
        format!("{x}")
    }
}

/// A measured number with three significant digits.
fn sci(x: f64) -> String {
    if x == 0.0 {
        "0".to_string()
    } else {
        format!("{x:.2e}")
    }
}

fn f64_of(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => s.parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

fn route_label(r: &str) -> &'static str {
    ROUTE_LABELS
        .iter()
        .find(|(k, _)| *k == r)
        .map_or("(route)", |(_, v)| v)
}

fn variant_name(v: &str) -> &'static str {
    if v == "si" { "SI" } else { "IP" }
}

fn variants_of(spec: &Value) -> Vec<&'static str> {
    ["si", "ip"]
        .into_iter()
        .filter(|v| field(spec, "variants").get(*v).is_some())
        .collect()
}

fn unit_map(spec: &Value, variant: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let v = field(field(spec, "variants"), variant);
    for kind in ["inputs", "outputs"] {
        for item in field(v, kind).as_array().into_iter().flatten() {
            m.insert(
                text(item, "name").to_string(),
                text(item, "unit").to_string(),
            );
        }
    }
    m
}

fn short_hash(commit: &str) -> &str {
    commit.get(..commit.len().min(12)).unwrap_or(commit)
}

// ---- loading ------------------------------------------------------------------------------------

fn load(root: &Path) -> Result<Ctx, String> {
    let read = |p: &str| std::fs::read_to_string(root.join(p)).map_err(|e| format!("{p}: {e}"));
    let mut specs = BTreeMap::new();
    let mut names: Vec<_> = std::fs::read_dir(root.join("spec/psychro"))
        .map_err(|e| format!("spec/psychro: {e}"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    names.sort();
    for p in names {
        let name = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let t = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let v: Value = serde_yaml_ng::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
        specs.insert(name, v);
    }
    let report: Value = serde_json::from_str(&read("validation-report.json")?)
        .map_err(|e| format!("validation-report.json: {e}"))?;
    Ok(Ctx {
        root: root.to_path_buf(),
        specs,
        report,
        notices: parse_notice(&read("NOTICE")?),
        findings: parse_findings(&read("docs/psy-2-spec-findings.md")?),
    })
}

/// The numbered blocks of `NOTICE` ("1. `PsychroLib`", "2. ASHRAE ...", "3. `CoolProp` ...") as
/// (title, body) with the indentation of the block removed.
fn parse_notice(t: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    for line in t.lines() {
        let numbered = line.as_bytes().first().is_some_and(u8::is_ascii_digit)
            && line.get(1..).is_some_and(|s| s.starts_with(". "));
        if numbered {
            if let Some(title) = line.get(3..) {
                out.push((title.trim().to_string(), Vec::new()));
            }
        } else if let Some(last) = out.last_mut() {
            last.1.push(line);
        }
    }
    out.into_iter()
        .map(|(title, lines)| {
            let body: Vec<String> = lines
                .iter()
                .map(|l| l.strip_prefix("   ").unwrap_or(l).trim_end().to_string())
                .collect();
            (title, body.join("\n").trim().to_string())
        })
        .collect()
}

fn parse_findings(t: &str) -> Vec<Finding> {
    t.lines()
        .filter(|l| l.starts_with("| F"))
        .filter_map(|l| {
            let c: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
            let [id, functions, _, said, measured, proposed] = c.as_slice() else {
                return None;
            };
            Some(Finding {
                id: (*id).to_string(),
                functions: (*functions).to_string(),
                said: (*said).to_string(),
                measured: (*measured).to_string(),
                proposed: (*proposed).to_string(),
            })
        })
        .collect()
}

fn group_of(spec: &Value) -> &'static str {
    let tags: Vec<&str> = field(spec, "tags")
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    GROUPS
        .iter()
        .find(|(t, _)| tags.contains(t))
        .map_or("Other", |(_, title)| title)
}

impl Ctx {
    fn findings_for(&self, name: &str) -> Vec<&Finding> {
        self.findings
            .iter()
            .filter(|f| f.functions == "all" || f.functions.contains(&format!("`{name}`")))
            .collect()
    }
}

// ---- page frame ---------------------------------------------------------------------------------

fn page(title: &str, depth: usize, scripts: &[&str], body: &str) -> String {
    // Decision D40: public pricing promises await the owner's and lawyer's legal check.
    let up = "../".repeat(depth);
    let mut s = String::new();
    let _ = write!(
        s,
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"color-scheme\" content=\"light dark\">\n\
         <title>{} - ricemath psychro</title>\n\
         <link rel=\"stylesheet\" href=\"{up}assets/style.css\">\n</head>\n<body>\n\
         <header>\n<nav aria-label=\"Site\">\n\
         <a href=\"{up}index.html\">All functions</a>\n\
         <a href=\"{up}accuracy.html\">About the accuracy numbers</a>\n</nav>\n</header>\n\
         <main>\n{body}</main>\n\
         <footer>\n<p class=\"muted\">ricemath-psychro, a verified psychrometrics library. \
         These pages are static, have no tracking and load nothing from the network.</p>\n</footer>\n",
        esc(title)
    );
    for sc in scripts {
        let _ = writeln!(s, "<script src=\"{up}{sc}\"></script>");
    }
    s.push_str("</body>\n</html>\n");
    s
}

// ---- the function page --------------------------------------------------------------------------

fn io_table(spec: &Value, variant: &str, kind: &str) -> String {
    let mut s = String::new();
    let _ = write!(
        s,
        "<div class=\"table-wrap\"><table>\n<caption class=\"muted\">{} {}</caption>\n\
         <thead><tr><th scope=\"col\">Name</th><th scope=\"col\">Unit</th><th scope=\"col\">Meaning</th>{}</tr></thead>\n<tbody>\n",
        variant_name(variant),
        kind,
        if kind == "inputs" {
            "<th scope=\"col\">Valid range</th>"
        } else {
            ""
        }
    );
    for item in field(field(field(spec, "variants"), variant), kind)
        .as_array()
        .into_iter()
        .flatten()
    {
        let range = if kind == "inputs" {
            format!("<td>{}</td>", range_text(item))
        } else {
            String::new()
        };
        let _ = writeln!(
            s,
            "<tr><th scope=\"row\"><code>{}</code></th><td>{}</td><td>{}</td>{range}</tr>",
            esc(text(item, "name")),
            esc(text(item, "unit")),
            esc(text(item, "description"))
        );
    }
    s.push_str("</tbody></table></div>\n");
    s
}

/// The range of an input as the spec states it, in words (plain text, escaped).
fn range_text(input: &Value) -> String {
    let unit = text(input, "unit");
    let r = field(input, "range");
    if r.is_object() {
        let mut t = format!(
            "{} to {} {}",
            scalar(field(r, "min")),
            scalar(field(r, "max")),
            esc(unit)
        );
        if let Some(src) = input.get("range_source").and_then(Value::as_str) {
            let _ = write!(t, " <span class=\"muted\">({})</span>", esc(src));
        }
        t
    } else {
        let mut t = esc(&scalar(r));
        if let Some(tr) = input.get("tested_range") {
            let _ = write!(
                t,
                "; tested from {} to {} {}",
                scalar(field(tr, "min")),
                scalar(field(tr, "max")),
                esc(unit)
            );
        }
        if let Some(n) = input.get("note").and_then(Value::as_str) {
            let _ = write!(t, " <span class=\"muted\">{}</span>", esc(n));
        }
        t
    }
}

fn calculator_inputs(s: &mut String, spec: &Value, v: &str) {
    let example = field(spec, "examples")
        .as_array()
        .into_iter()
        .flatten()
        .find(|e| text(e, "variant") == v);
    let _ = writeln!(
        s,
        "<fieldset data-variant=\"{v}\">\n<legend>Inputs ({})</legend>",
        variant_name(v)
    );
    for input in field(field(field(spec, "variants"), v), "inputs")
        .as_array()
        .into_iter()
        .flatten()
    {
        let n = text(input, "name");
        let id = format!("in-{v}-{n}");
        let value = example
            .and_then(|e| field(e, "inputs").get(n))
            .map_or_default(scalar);
        let _ = writeln!(
            s,
            "<div class=\"row\"><label for=\"{id}\">{} ({})</label>\n\
             <input id=\"{id}\" type=\"number\" step=\"any\" inputmode=\"decimal\" data-name=\"{n}\" value=\"{}\" aria-describedby=\"{id}-help\">\n\
             <span class=\"help\" id=\"{id}-help\">Unit: {}. Valid range: {}.</span></div>",
            esc(text(input, "description")),
            esc(text(input, "unit")),
            esc(&value),
            esc(text(input, "unit")),
            range_text(input)
        );
    }
    s.push_str("</fieldset>\n");
}

fn calculator_results(s: &mut String, spec: &Value, v: &str) {
    let _ = write!(
        s,
        "<div class=\"table-wrap\" data-results=\"{v}\"><table>\n<caption class=\"muted\">Result ({})</caption>\n\
         <thead><tr><th scope=\"col\">Output</th><th scope=\"col\">Value</th><th scope=\"col\">Unit</th></tr></thead>\n<tbody>\n",
        variant_name(v)
    );
    for o in field(field(field(spec, "variants"), v), "outputs")
        .as_array()
        .into_iter()
        .flatten()
    {
        let _ = writeln!(
            s,
            "<tr><th scope=\"row\"><code>{n}</code></th><td class=\"n\" data-output=\"{n}\"></td><td>{u}</td></tr>",
            n = esc(text(o, "name")),
            u = esc(text(o, "unit"))
        );
    }
    s.push_str("</tbody></table></div>\n");
}

fn calculator(spec: &Value, name: &str) -> String {
    let variants = variants_of(spec);
    let mut s = String::new();
    let _ = write!(
        s,
        "<section aria-labelledby=\"calc-h\">\n<h2 id=\"calc-h\">Calculator</h2>\n\
         <noscript><p>The calculator needs JavaScript. Everything else on this page does not.</p></noscript>\n\
         <div id=\"calc\" data-function=\"{}\" hidden>\n<form autocomplete=\"off\">\n",
        esc(name)
    );
    if variants.len() == 2 {
        s.push_str(
            "<div class=\"switch\" role=\"radiogroup\" aria-label=\"Unit system\">\n\
             <label><input type=\"radio\" name=\"system\" value=\"si\" checked> SI units</label>\n\
             <label><input type=\"radio\" name=\"system\" value=\"ip\"> IP units</label>\n</div>\n",
        );
    }
    for v in &variants {
        calculator_inputs(&mut s, spec, v);
    }
    s.push_str(
        "<button type=\"submit\">Calculate</button>\n</form>\n\
         <p id=\"calc-status\" role=\"status\" aria-live=\"polite\"></p>\n",
    );
    for v in &variants {
        calculator_results(&mut s, spec, v);
    }
    s.push_str(
        "<p class=\"muted\">The calculator runs the same compiled code that the tests check, in your browser. \
         Nothing is sent anywhere.</p>\n</div>\n</section>\n",
    );
    s
}

fn behaviour(spec: &Value) -> String {
    const LABELS: &[(&str, &str)] = &[
        ("out_of_range", "Input out of range"),
        ("lower_bound", "Lower bound"),
        ("branch_points", "Branch points"),
        ("non_finite", "Not a number or infinite input"),
        ("solver", "Solver"),
        ("solver_tolerance", "Solver tolerance"),
        ("solver_tolerance_unit", "Solver tolerance unit"),
        ("no_convergence", "No convergence"),
    ];
    let mut s = String::from("<h2>Behaviour</h2>\n<dl>\n");
    let b = field(spec, "behaviour");
    for (k, label) in LABELS {
        if let Some(v) = b.get(*k) {
            let value = if *k == "solver" {
                "The calculated temperature is within the solver tolerance shown below of the exact \
                 solution. The calculation always terminates."
                    .to_string()
            } else {
                scalar(v)
                    .replacen("Return ", "Returns ", 1)
                    .replace("Never panic", "Does not panic")
            };
            let _ = writeln!(s, "<dt>{label}</dt><dd>{}</dd>", esc(&value));
        }
    }
    s.push_str("</dl>\n");
    s
}

fn edge_description(code: &str) -> &str {
    include_str!("../../../docs/spec-format.md")
        .lines()
        .find_map(|line| {
            let mut cells = line.trim_matches('|').split('|').map(str::trim);
            (cells.next()? == code).then(|| cells.next()).flatten()
        })
        .unwrap_or("Description missing")
}

fn edge_cases(spec: &Value) -> String {
    let mut s = String::from("<h2>Edge cases</h2>\n");
    let listed: Vec<&str> = field(spec, "edge_cases")
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let _ = writeln!(
        s,
        "<p>Edge-case codes that the tests cover for this function: {}.</p>",
        listed
            .iter()
            .map(|c| format!("<code>{c}</code>: {}", esc(edge_description(c))))
            .collect::<Vec<_>>()
            .join("; ")
    );
    if let Some(ex) = field(spec, "edge_cases_excluded").as_object() {
        s.push_str("<p>Codes that do not apply, with the reason from the spec:</p>\n<dl>\n");
        for (code, why) in ex {
            let _ = writeln!(
                s,
                "<dt><code>{}</code></dt><dd>{} Excluded: {}</dd>",
                esc(code),
                esc(edge_description(code)),
                esc(&scalar(why))
            );
        }
        s.push_str("</dl>\n");
    }
    s
}

fn examples(spec: &Value) -> String {
    let mut s = String::from(
        "<h2>Worked examples</h2>\n<p>States from the spec; each one is also a row of the oracle fixtures.</p>\n",
    );
    for ex in field(spec, "examples").as_array().into_iter().flatten() {
        let v = text(ex, "variant");
        let units = unit_map(spec, v);
        let _ = write!(
            s,
            "<div class=\"table-wrap\"><table>\n<caption class=\"muted\">{} example, fixture row <code>{}</code></caption>\n\
             <thead><tr><th scope=\"col\">Name</th><th scope=\"col\">Value</th><th scope=\"col\">Unit</th><th scope=\"col\">Role</th></tr></thead>\n<tbody>\n",
            variant_name(v),
            esc(text(ex, "fixture_row"))
        );
        for (role, key) in [("input", "inputs"), ("output", "outputs")] {
            for (k, val) in field(ex, key).as_object().into_iter().flatten() {
                let _ = writeln!(
                    s,
                    "<tr><th scope=\"row\"><code>{}</code></th><td class=\"n\">{}</td><td>{}</td><td>{role}</td></tr>",
                    esc(k),
                    esc(&scalar(val)),
                    esc(units.get(k).map_or("", String::as_str))
                );
            }
        }
        s.push_str("</tbody></table></div>\n");
    }
    s
}

fn constants(spec: &Value) -> String {
    let mut s = String::new();
    for v in variants_of(spec) {
        let list = field(field(field(spec, "variants"), v), "constants").as_array();
        let Some(list) = list.filter(|l| !l.is_empty()) else {
            continue;
        };
        let _ = write!(
            s,
            "<details><summary>Constants of the {} variant</summary>\n<div class=\"table-wrap\"><table>\n\
             <thead><tr><th scope=\"col\">Name</th><th scope=\"col\">Value</th><th scope=\"col\">Source, as the spec states it</th></tr></thead>\n<tbody>\n",
            variant_name(v)
        );
        for c in list {
            let _ = writeln!(
                s,
                "<tr><th scope=\"row\"><code>{}</code></th><td>{}</td><td>{}</td></tr>",
                esc(text(c, "name")),
                esc(&scalar(field(c, "value"))),
                esc(text(c, "source"))
            );
        }
        s.push_str("</tbody></table></div></details>\n");
    }
    if !s.is_empty() {
        s.insert_str(0, "<h2>Constants</h2>\n");
    }
    s
}

fn related(ctx: &Ctx, spec: &Value) -> String {
    let mut names = BTreeSet::new();
    for d in field(spec, "depends_on").as_array().into_iter().flatten() {
        names.insert(scalar(d));
    }
    for r in field(spec, "validation").as_array().into_iter().flatten() {
        if matches!(text(r, "kind"), "I" | "C") {
            for p in field(r, "partners").as_array().into_iter().flatten() {
                names.insert(scalar(p));
            }
        }
    }
    let names: Vec<_> = names
        .into_iter()
        .filter(|n| ctx.specs.contains_key(n))
        .collect();
    if names.is_empty() {
        return String::new();
    }
    let links: Vec<String> = names
        .iter()
        .map(|n| format!("<li><a href=\"{n}.html\"><code>{n}</code></a></li>"))
        .collect();
    format!(
        "<h2>Related functions</h2>\n<p>Built from, or checked against (inverse and composition routes):</p>\n<ul>\n{}\n</ul>\n",
        links.join("\n")
    )
}

fn push_citation(s: &mut String, c: &Value) {
    s.push_str("<li>");
    let _ = write!(s, "<strong>{}</strong>", esc(text(c, "source")));
    let loc = text(c, "locator");
    let _ = write!(
        s,
        "; locator: {}",
        if loc.is_empty() || loc == "missing" {
            "missing".to_string()
        } else {
            esc(loc)
        }
    );
    if let Some(doi) = c.get("doi").and_then(Value::as_str) {
        let _ = write!(s, "; DOI {}", esc(doi));
    }
    let read = text(c, "read");
    let _ = write!(s, "<br>read: <code>{}</code>", esc(read));
    if read == "via" {
        let via = text(c, "via");
        let _ = write!(
            s,
            " <span class=\"tag\">as cited by PsychroLib</span> <span class=\"muted\">{}</span>",
            esc(via)
        );
    } else {
        let mut who = String::new();
        for (k, label) in [
            ("read_by", "read by"),
            ("read_on", "on"),
            ("checked_by", "checked by"),
        ] {
            if let Some(v) = c.get(k).and_then(Value::as_str) {
                let _ = write!(who, " {label} {},", esc(v));
            }
        }
        let _ = write!(s, "{}", who.trim_end_matches(','));
    }
    if let Some(n) = c.get("note").and_then(Value::as_str) {
        let _ = write!(s, "<br><span class=\"muted\">{}</span>", esc(n));
    }
    s.push_str("</li>\n");
}

/// The "Sources" box: each citation with its `read` value, then the notices.
fn sources_box(ctx: &Ctx, spec: &Value) -> String {
    let mut s = String::from(
        "<section class=\"box\" id=\"sources\" aria-labelledby=\"sources-h\">\n<h2 id=\"sources-h\">Where this comes from</h2>\n<ul>\n",
    );
    let mut cites: Vec<&Value> = field(spec, "citations")
        .as_array()
        .into_iter()
        .flatten()
        .collect();
    if let Some(c) = field(field(spec, "accuracy"), "model").get("citation") {
        cites.push(c);
    }
    for c in cites {
        push_citation(&mut s, c);
    }
    let up = field(spec, "upstream");
    let _ = write!(
        s,
        "</ul>\n<p class=\"muted\">The function list and the code read for this spec: <code>{}</code> in <code>{}</code> of PsychroLib at commit <code>{}</code>.</p>\n",
        esc(text(up, "name")),
        esc(text(up, "file")),
        esc(text(up, "commit"))
    );
    s.push_str(
        "<p>Formula sources are the named PsychroLib functions and docstrings.</p>\n<h3>Notices</h3>\n",
    );
    for (title, body) in ctx
        .notices
        .iter()
        .filter(|(t, _)| t.starts_with("PsychroLib") || t.starts_with("ASHRAE"))
    {
        let _ = write!(
            s,
            "<details open><summary>{}</summary>\n<pre>{}</pre></details>\n",
            esc(title),
            esc(body)
        );
    }
    if let Some((_, reading)) = text(spec, "notes").split_once("See also:") {
        let _ = writeln!(s, "<p>See also: {}</p>", esc(reading.trim()));
    }
    s.push_str("</section>\n");
    s
}

/// Whether the spec has a table (T) or other-model (M) validation route.
fn independent_data_label(spec: &Value) -> &'static str {
    let has_route = |kind| {
        field(spec, "validation")
            .as_array()
            .into_iter()
            .flatten()
            .any(|route| field(route, "kind") == kind)
    };
    if has_route("T") {
        "yes (table)"
    } else if has_route("M") {
        "yes (other model)"
    } else {
        "no"
    }
}

fn validation_routes(s: &mut String, spec: &Value, f: &Value, variants: &[&str]) {
    s.push_str(
        "<h3>Checks replayed</h3>\n<div class=\"table-wrap\"><table>\n<thead><tr><th scope=\"col\">System</th><th scope=\"col\">Check</th>\
         <th scope=\"col\">Rows replayed</th><th scope=\"col\">Rows passed</th><th scope=\"col\">Tolerance in the spec</th></tr></thead>\n<tbody>\n",
    );
    for v in variants {
        for (route, c) in field(field(field(f, "variants"), v), "routes")
            .as_object()
            .into_iter()
            .flatten()
        {
            let tol = field(spec, "validation")
                .as_array()
                .into_iter()
                .flatten()
                .find(|x| text(x, "kind") == route)
                .map_or(String::new(), |x| scalar(field(x, "tolerance")));
            let ok = field(c, "rows") == field(c, "passed");
            let _ = writeln!(
                s,
                "<tr><td>{}</td><td>{} ({route})</td><td class=\"n\">{}</td><td class=\"n {}\">{}</td><td>{}</td></tr>",
                variant_name(v),
                route_label(route),
                field(c, "rows"),
                if ok { "ok" } else { "bad" },
                field(c, "passed"),
                esc(&tol)
            );
        }
    }
    s.push_str("</tbody></table></div>\n<p class=\"muted\">Rows with an expected error are counted too: the error kind and the input name must match.</p>\n");

    s.push_str("<p>Tolerance units by route: ");
    for route in field(spec, "validation").as_array().into_iter().flatten() {
        let _ = write!(
            s,
            "<strong>{}</strong>: {}. ",
            text(route, "kind"),
            esc(text(route, "tolerance_unit"))
        );
    }
    s.push_str("</p>\n");
}

fn validation_numerical(s: &mut String, spec: &Value, f: &Value, variants: &[&str]) {
    let mut worst: Option<(f64, String, &str)> = None;
    let mut rows_o = 0;
    let mut table = String::new();
    for v in variants {
        let units = unit_map(spec, v);
        for (out, n) in field(field(field(f, "variants"), v), "numerical")
            .as_object()
            .into_iter()
            .flatten()
        {
            let rel = f64_of(field(n, "max_rel"));
            rows_o += field(n, "rows").as_u64().unwrap_or(0);
            if worst.as_ref().is_none_or(|w| rel > w.0) {
                worst = Some((rel, out.clone(), v));
            }
            let within = field(n, "within_bound").as_bool() == Some(true);
            let _ = writeln!(
                table,
                "<tr><td>{}</td><td><code>{}</code></td><td>{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td>{} + {} x |value|</td><td class=\"{}\">{}</td></tr>",
                variant_name(v),
                esc(out),
                esc(units.get(out).map_or("", String::as_str)),
                field(n, "rows"),
                sci(f64_of(field(n, "max_abs"))),
                sci(rel),
                sci(f64_of(field(n, "bound_abs"))),
                sci(f64_of(field(n, "bound_rel"))),
                if within { "ok" } else { "bad" },
                if within { "yes" } else { "no" }
            );
        }
    }
    s.push_str("<h3>Numerical accuracy</h3>\n");
    if let Some((rel, out, v)) = &worst {
        let _ = writeln!(
            s,
            "<p><strong>Largest relative error against the oracle: {}</strong> (output <code>{}</code>, {}).</p>\n\
             <p>This says how closely the code computes the formula it implements: the answer is compared with a 50-digit calculation of the same formulas, on {} oracle rows. \
             It does not say that the formula matches real air.</p>",
            sci(*rel),
            esc(out),
            variant_name(v),
            rows_o
        );
        let _ = write!(
            s,
            "<div class=\"table-wrap\"><table>\n<thead><tr><th scope=\"col\">System</th><th scope=\"col\">Output</th><th scope=\"col\">Unit</th><th scope=\"col\">Rows</th>\
             <th scope=\"col\">Largest absolute error</th><th scope=\"col\">Largest relative error</th><th scope=\"col\">Bound in the spec (abs + rel)</th><th scope=\"col\">Inside the bound</th></tr></thead>\n<tbody>\n{table}</tbody></table></div>\n"
        );
    } else {
        s.push_str(
            "<p>No oracle row with a value was replayed for this function. Not measured.</p>\n",
        );
    }
}

fn validation_model(s: &mut String, spec: &Value, f: &Value, variants: &[&str]) {
    s.push_str("<h3>Model accuracy</h3>\n");
    let mut mt = String::new();
    let mut worst_model: Option<f64> = None;
    for v in variants {
        let units = unit_map(spec, v);
        let model = field(field(field(f, "variants"), v), "model");
        for (key, label) in [
            ("table", "Published table values (PsychroLib tests)"),
            ("coolprop", "CoolProp (another model)"),
        ] {
            for (out, d) in field(model, key).as_object().into_iter().flatten() {
                let rel = f64_of(field(d, "max_rel"));
                worst_model = Some(worst_model.map_or(rel, |w| w.max(rel)));
                let _ = writeln!(
                    mt,
                    "<tr><td>{}</td><td>{label}</td><td><code>{}</code></td><td>{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td></tr>",
                    variant_name(v),
                    esc(out),
                    esc(units.get(out).map_or("", String::as_str)),
                    field(d, "rows"),
                    sci(f64_of(field(d, "max_abs"))),
                    sci(rel)
                );
            }
        }
    }
    if let Some(w) = worst_model {
        let _ = writeln!(
            s,
            "<p><strong>Largest relative deviation of the model from the references: {}.</strong></p>\n\
             <p>This says how closely the equations themselves agree with the reference values we have (table values as the PsychroLib tests carry them, and CoolProp). \
             It is a separate number from the numerical accuracy, and it covers only the states in those references.</p>",
            sci(w)
        );
        let _ = write!(
            s,
            "<div class=\"table-wrap\"><table>\n<thead><tr><th scope=\"col\">System</th><th scope=\"col\">Reference</th><th scope=\"col\">Output</th><th scope=\"col\">Unit</th><th scope=\"col\">Rows</th>\
             <th scope=\"col\">Largest absolute deviation</th><th scope=\"col\">Largest relative deviation</th></tr></thead>\n<tbody>\n{mt}</tbody></table></div>\n"
        );
    } else {
        s.push_str(
            "<p><strong>Not measured.</strong> No table value or CoolProp row exists for this function, so there is no number for how closely the model matches the references.</p>\n",
        );
    }
    let model_spec = field(field(spec, "accuracy"), "model");
    let _ = writeln!(
        s,
        "<p class=\"muted\">Statement in the spec: {}</p>",
        esc(&scalar(field(model_spec, "statement")))
    );
    if let Some(note) = field(model_spec, "note").as_str() {
        let _ = write!(s, "<p>{}</p>", esc(note));
    }
    s.push_str("<p>For temperatures in degC or degF, relative error depends on the scale zero. Use the absolute error in the stated unit when comparing temperature accuracy.</p>\n");
}

fn validation_findings(s: &mut String, ctx: &Ctx, name: &str, f: &Value) {
    let found = ctx.findings_for(name);
    let ex = field(f, "exceptions")
        .as_array()
        .cloned()
        .unwrap_or_default();
    if found.is_empty() {
        return;
    }
    s.push_str("<h3>Findings that apply to this function</h3>\n<ul>\n");
    for fi in found {
        let rows: Vec<String> = ex
            .iter()
            .filter(|e| text(e, "finding") == fi.id)
            .map(|e| {
                format!(
                    "<code>{}</code> checked at the measured bound {}",
                    esc(text(e, "row")),
                    sci(f64_of(field(e, "bound")))
                )
            })
            .collect();
        let _ = writeln!(
            s,
            "<li><strong>{}</strong>: spec says: {}. Measured: {}. Proposed: {}.{}</li>",
            esc(&fi.id),
            inline(&fi.said),
            inline(&fi.measured),
            inline(&fi.proposed),
            if rows.is_empty() {
                String::new()
            } else {
                format!(" Rows: {}.", rows.join("; "))
            }
        );
    }
    s.push_str("</ul>\n");
}

/// The "How we know it is right" box. Every number is from validation-report.json.
fn validation_box(ctx: &Ctx, name: &str, spec: &Value) -> String {
    let r = &ctx.report;
    let f = field(field(r, "functions"), name);
    let totals = field(r, "totals");
    let mut s = String::from(
        "<section class=\"box\" id=\"validation\" aria-labelledby=\"validation-h\">\n<h2 id=\"validation-h\">How we know it is right</h2>\n",
    );
    let independent_data = independent_data_label(spec);
    let _ = writeln!(
        s,
        "<p>Formula checked against independent data: {independent_data}</p>"
    );
    let _ = writeln!(
        s,
        "<p>Measured by a test run on commit <code>{}</code>{} on {}, with <code>{}</code>. \
         The whole run: {} fixture rows, {} passed, {} failed.</p>",
        esc(short_hash(text(r, "commit"))),
        if field(r, "dirty").as_bool() == Some(true) {
            " (with uncommitted changes)"
        } else {
            ""
        },
        esc(text(r, "date")),
        esc(text(r, "command")),
        field(totals, "rows"),
        field(totals, "passed"),
        field(totals, "failed")
    );
    let variants = variants_of(spec);
    validation_routes(&mut s, spec, f, &variants);
    validation_numerical(&mut s, spec, f, &variants);
    validation_model(&mut s, spec, f, &variants);
    validation_findings(&mut s, ctx, name, f);
    s.push_str("</section>\n");
    s
}

fn function_page(ctx: &Ctx, name: &str, spec: &Value) -> String {
    let mut b = String::new();
    let variants = variants_of(spec);
    let _ = write!(
        b,
        "<h1><code>{}</code></h1>\n<p>{}</p>\n",
        esc(name),
        esc(text(spec, "summary"))
    );
    let _ = writeln!(
        b,
        "<p class=\"muted\">Kind: <span class=\"tag\">{}</span> Unit systems: {}.{}</p>",
        esc(text(spec, "class")),
        variants
            .iter()
            .map(|v| variant_name(v))
            .collect::<Vec<_>>()
            .join(" and "),
        if spec.get("single_variant").is_some() {
            format!(" {}.", esc(text(spec, "single_variant")))
        } else {
            String::new()
        }
    );
    b.push_str(&calculator(spec, name));
    if let Some(tex) = spec.get("formula_tex") {
        let _ = write!(
            b,
            "<h2>Formula</h2>\n<p class=\"muted\">TeX source, as the spec holds it.</p>\n<pre><code>{}</code></pre>\n",
            esc(&scalar(tex))
        );
    }
    b.push_str("<h2>Inputs and outputs</h2>\n");
    for v in &variants {
        b.push_str(&io_table(spec, v, "inputs"));
        b.push_str(&io_table(spec, v, "outputs"));
    }
    b.push_str(&behaviour(spec));
    b.push_str(&constants(spec));
    b.push_str(&examples(spec));
    b.push_str(&edge_cases(spec));
    b.push_str(&related(ctx, spec));
    b.push_str(&sources_box(ctx, spec));
    b.push_str(&validation_box(ctx, name, spec));
    page(
        name,
        1,
        &[
            "assets/psychro.js",
            "assets/psychro-wasm.js",
            "assets/calc.js",
        ],
        &b,
    )
}

// ---- index and accuracy pages ---------------------------------------------------------------------

fn index_page(ctx: &Ctx) -> String {
    let r = &ctx.report;
    let totals = field(r, "totals");
    let mut b = String::from("<h1>ricemath-psychro: psychrometric functions</h1>\n");
    let _ = write!(
        b,
        "<p>{} functions for the properties of moist air, in SI and IP units. Each page has a calculator, the formula, \
         the sources, and the measured checks. The last test run replayed {} fixture rows on commit <code>{}</code> on {}; {} passed.</p>\n\
         <p>Read <a href=\"accuracy.html\">about the accuracy numbers</a> first if you wonder what the two accuracies mean.</p>\n",
        ctx.specs.len(),
        field(totals, "rows"),
        esc(short_hash(text(r, "commit"))),
        esc(text(r, "date")),
        field(totals, "passed")
    );
    let mut groups: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
    for (n, s) in &ctx.specs {
        groups.entry(group_of(s)).or_default().push(n);
    }
    let order: Vec<&str> = GROUPS
        .iter()
        .map(|(_, t)| *t)
        .chain(core::iter::once("Other"))
        .collect();
    for title in order {
        let Some(names) = groups.get(title) else {
            continue;
        };
        let _ = write!(b, "<h2>{}</h2>\n<ul class=\"groups\">\n", esc(title));
        for n in names {
            let Some(s) = ctx.specs.get(*n) else {
                continue;
            };
            let _ = writeln!(
                b,
                "<li><a href=\"functions/{n}.html\"><code>{n}</code></a>: {}</li>",
                esc(text(s, "summary"))
            );
        }
        b.push_str("</ul>\n");
    }
    page("Functions", 0, &[], &b)
}

fn accuracy_row(name: &str, spec: &Value, f: &Value) -> String {
    let (mut rows, mut passed) = (0, 0);
    let (mut num, mut model): (Option<f64>, Option<f64>) = (None, None);
    let variants = field(f, "variants");
    for v in variants_of(spec) {
        let fv = field(variants, v);
        for c in field(fv, "routes").as_object().into_iter().flatten() {
            rows += field(c.1, "rows").as_u64().unwrap_or(0);
            passed += field(c.1, "passed").as_u64().unwrap_or(0);
        }
        for n in field(fv, "numerical").as_object().into_iter().flatten() {
            num = Some(num.unwrap_or(0.0).max(f64_of(field(n.1, "max_rel"))));
        }
        let fm = field(fv, "model");
        for key in ["table", "coolprop"] {
            for d in field(fm, key).as_object().into_iter().flatten() {
                model = Some(model.unwrap_or(0.0).max(f64_of(field(d.1, "max_rel"))));
            }
        }
    }
    format!(
        "<tr><th scope=\"row\"><a href=\"functions/{name}.html\"><code>{name}</code></a></th><td class=\"n\">{rows}</td><td class=\"n\">{passed}</td><td class=\"n\">{}</td><td class=\"n\">{}</td></tr>\n",
        num.map_or("not measured".to_string(), sci),
        model.map_or("not measured".to_string(), sci)
    )
}

fn accuracy_page(ctx: &Ctx) -> String {
    let r = &ctx.report;
    let mut b = String::from("<h1>About the accuracy numbers</h1>\n");
    b.push_str(
        "<p>Each function page shows two accuracies, as two separate numbers. They answer two different questions.</p>\n\
         <h2>Numerical accuracy</h2>\n<p>How closely does the code compute the formula it implements? We compare the answer of the code with a calculation of the same formulas in 50 digits \
         (the oracle, route O). The number is the largest error seen on the fixture rows. It shows the code is a faithful copy of the formula. \
         It does not show that the formula is right about the world.</p>\n\
         <h2>Model accuracy</h2>\n<p>How closely does the formula itself agree with reference values? We compare with the table values that the PsychroLib tests carry (route T) \
         and with CoolProp, a different physical model (route M). The number is the largest deviation seen. It covers only the states in those references. \
         Where no reference row exists, the page says \"Not measured\" and shows no number.</p>\n\
         <h2>What the pages do not claim</h2>\n<p>Nothing here is certified, approved or guaranteed. The pages say what was tested and what the result was. \
         Formula sources are the named PsychroLib functions and docstrings; paid and print works are further reading only. \
         The fixture oracle uses the same published coefficients as PsychroLib, so route O proves the code, not the coefficients.</p>\n\
         <h2>The checks</h2>\n<dl>\n",
    );
    for (k, label) in ROUTE_LABELS {
        let _ = writeln!(b, "<dt>{k}: {}</dt>", esc(label));
    }
    b.push_str("</dl>\n<h2>Findings from the implementation row</h2>\n<div class=\"table-wrap\"><table>\n<thead><tr><th scope=\"col\">Id</th><th scope=\"col\">Functions</th><th scope=\"col\">What the spec said</th><th scope=\"col\">Measured</th><th scope=\"col\">Proposed</th></tr></thead>\n<tbody>\n");
    for f in &ctx.findings {
        let _ = writeln!(
            b,
            "<tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            esc(&f.id),
            inline(&f.functions),
            inline(&f.said),
            inline(&f.measured),
            inline(&f.proposed)
        );
    }
    b.push_str("</tbody></table></div>\n<h2>All functions</h2>\n<div class=\"table-wrap\"><table>\n<thead><tr><th scope=\"col\">Function</th><th scope=\"col\">Rows replayed</th><th scope=\"col\">Rows passed</th>\
                <th scope=\"col\">Numerical: largest relative error</th><th scope=\"col\">Model: largest relative deviation</th></tr></thead>\n<tbody>\n");
    let functions = field(r, "functions");
    for (name, spec) in &ctx.specs {
        b.push_str(&accuracy_row(name, spec, field(functions, name)));
    }
    b.push_str("</tbody></table></div>\n");
    page("About the accuracy numbers", 0, &[], &b)
}

// ---- output, check, links -------------------------------------------------------------------------

fn generate(ctx: &Ctx) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    out.insert("index.html".to_string(), index_page(ctx));
    out.insert("accuracy.html".to_string(), accuracy_page(ctx));
    for (name, spec) in &ctx.specs {
        out.insert(
            format!("functions/{name}.html"),
            function_page(ctx, name, spec),
        );
    }
    for (file, rel) in [
        ("style.css", "assets/style.css"),
        ("psychro.js", "assets/psychro.js"),
        ("calc.js", "assets/calc.js"),
    ] {
        let p = ctx.root.join("tools/docsgen/assets").join(file);
        let content = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        out.insert(rel.to_string(), content);
    }
    Ok(out)
}

fn attr_values(html: &str, attr: &str) -> Vec<String> {
    let pat = format!(" {attr}=\"");
    let mut v = Vec::new();
    let mut rest = html;
    while let Some((_, after)) = rest.split_once(&pat) {
        let Some((val, tail)) = after.split_once('"') else {
            break;
        };
        v.push(val.to_string());
        rest = tail;
    }
    v
}

/// Normalises `a/b/../c` to `a/c`.
fn resolve(from: &str, href: &str) -> String {
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for seg in href.split('/') {
        match seg {
            "." | "" => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

/// Broken internal links and fragments in the generated pages.
fn check_links(files: &BTreeMap<String, String>) -> Vec<String> {
    let mut bad = Vec::new();
    let known = |p: &str| files.contains_key(p) || BUILD_PRODUCTS.contains(&p);
    for (path, html) in files.iter().filter(|(p, _)| {
        Path::new(p)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("html"))
    }) {
        for attr in ["href", "src"] {
            for link in attr_values(html, attr) {
                if link.contains("://") || link.starts_with("mailto:") {
                    bad.push(format!(
                        "{path}: external link {link} (pages load nothing external)"
                    ));
                    continue;
                }
                let (target, frag) = link
                    .split_once('#')
                    .map_or((link.as_str(), None), |(a, b)| (a, Some(b)));
                let resolved = if target.is_empty() {
                    path.clone()
                } else {
                    resolve(path, target)
                };
                if !known(&resolved) {
                    bad.push(format!("{path}: broken link {link}"));
                } else if let (Some(f), Some(page)) = (frag, files.get(&resolved))
                    && !f.is_empty()
                    && !page.contains(&format!(" id=\"{f}\""))
                {
                    bad.push(format!("{path}: no anchor in {link}"));
                }
            }
        }
    }
    bad
}

/// Files under `dir` (relative paths), without the build products.
fn existing(dir: &Path) -> BTreeSet<String> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else if let Ok(rel) = p.strip_prefix(base) {
                let rel = rel.to_string_lossy().replace('\\', "/");
                if !BUILD_PRODUCTS.contains(&rel.as_str()) {
                    out.insert(rel);
                }
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(dir, dir, &mut out);
    out
}

// Decision D40: check every site file and template, including text not rendered on a page.
fn check_wording(dir: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            check_wording(&path)?;
        } else {
            let bytes = std::fs::read(&path)?;
            for phrase in [concat!("The math", " is free"), concat!("always", " free")] {
                if bytes
                    .windows(phrase.len())
                    .any(|window| window.eq_ignore_ascii_case(phrase.as_bytes()))
                {
                    return Err(std::io::Error::other(format!(
                        "{}: wording prohibited by decision D40: {phrase}",
                        path.display()
                    )));
                }
            }
        }
    }
    Ok(())
}

fn build_site(site: &Path, files: &BTreeMap<String, String>) -> Result<(), String> {
    for stale in existing(site) {
        if !files.contains_key(&stale) {
            let _ = std::fs::remove_file(site.join(&stale));
        }
    }
    for (p, content) in files {
        let path = site.join(p);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    out_line(&format!("docsgen: wrote {} files to site/", files.len()));
    Ok(())
}

fn check_site(site: &Path, files: &BTreeMap<String, String>) -> i32 {
    let mut problems = Vec::new();
    for (p, content) in files {
        match std::fs::read_to_string(site.join(p)) {
            Ok(on_disk) if on_disk == *content => {}
            Ok(_) => problems.push(format!("stale: site/{p}")),
            Err(_) => problems.push(format!("missing: site/{p}")),
        }
    }
    for extra in existing(site) {
        if !files.contains_key(&extra) {
            problems.push(format!("not generated any more: site/{extra}"));
        }
    }
    problems.extend(check_links(files));
    if problems.is_empty() {
        out_line(&format!(
            "docsgen: site/ is current ({} files), no broken internal link",
            files.len()
        ));
        0
    } else {
        err_line(&format!(
            "docsgen: {} problems:\n{}\nrun: cargo run --offline -p docsgen -- build",
            problems.len(),
            problems.join("\n")
        ));
        1
    }
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = root.canonicalize().unwrap_or(root);
    if mode == "check-wording" {
        for dir in ["site", "tools/docsgen/src", "tools/docsgen/assets"] {
            if let Err(e) = check_wording(&root.join(dir)) {
                err_line(&format!("docsgen: {e}"));
                exit(1);
            }
        }
        out_line("docsgen: site/ and generator templates satisfy decision D40");
        return;
    }
    let ctx = load(&root).unwrap_or_else(|e| {
        err_line(&format!("docsgen: {e}"));
        exit(2)
    });
    let files = generate(&ctx).unwrap_or_else(|e| {
        err_line(&format!("docsgen: {e}"));
        exit(2)
    });
    let site = root.join("site");
    match mode.as_str() {
        "build" => {
            if let Err(e) = build_site(&site, &files) {
                err_line(&format!("docsgen: {e}"));
                exit(2);
            }
        }
        "check" => {
            let code = check_site(&site, &files);
            if code != 0 {
                exit(code);
            }
        }
        _ => {
            err_line("usage: docsgen build|check|check-wording");
            exit(2);
        }
    }
}

#[cfg(test)]
mod independent_line_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn given_spec_routes_when_page_generated_then_independent_data_is_named() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let ctx = load(&root).expect("documentation inputs");
        for (routes, expected) in [
            (vec!["O", "X", "T"], "yes (table)"),
            (vec!["O", "X", "M"], "yes (other model)"),
            (vec!["M", "T", "O", "X"], "yes (table)"),
            (vec!["O", "X"], "no"),
            (vec!["I", "U", "L", "C", "O", "X"], "no"),
            (vec![], "no"),
        ] {
            let mut spec = ctx.specs["dry_air_density"].clone();
            spec["validation"] = routes.iter().map(|kind| json!({"kind": kind})).collect();
            let page = function_page(&ctx, "dry_air_density", &spec);
            assert!(
                page.contains(&format!(
                    "<p>Formula checked against independent data: {expected}</p>"
                )),
                "routes {routes:?} should show {expected}"
            );
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/docsgen/page_findings.rs"]
mod tests;

#[cfg(test)]
mod wording_tests {
    use super::check_wording;
    use std::path::PathBuf;

    #[test]
    fn given_regenerated_site_when_wording_checked_then_d40_passes() -> std::io::Result<()> {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        check_wording(&root.join("site"))?;
        check_wording(&root.join("tools/docsgen/src"))?;
        check_wording(&root.join("tools/docsgen/assets"))
    }

    #[test]
    fn given_prohibited_template_or_page_when_checked_then_gate_check_fails() -> std::io::Result<()>
    {
        let dir = std::env::temp_dir().join(format!("docsgen-d40-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("nested"))?;
        let result = (|| -> std::io::Result<()> {
            // Given either a nested template or a page, test both prohibited promises.
            for file in [["nested", "template.rs"], ["nested", "page.html"]] {
                let path = dir.join(file[0]).join(file[1]);
                for phrase in [
                    concat!("The math", " is free."),
                    concat!("always", " free"),
                    concat!("ALWAYS", " FREE"),
                ] {
                    std::fs::write(&path, format!("<footer>{phrase}</footer>"))?;
                    // When the gate's checker runs, then it fails and names the offending file.
                    let error = check_wording(&dir).expect_err("D40 violation must fail");
                    assert!(error.to_string().contains(&path.display().to_string()));
                    assert!(error.to_string().contains("D40"));
                }
                std::fs::write(&path, "<footer>ricemath-psychro</footer>")?;
            }
            // Given clean templates and pages, when checked, then the gate check passes.
            check_wording(&dir)
        })();
        std::fs::remove_dir_all(&dir)?;
        result
    }
}
