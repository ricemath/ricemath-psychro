//! Checker for the `ricemath-psychro` function specs (spec format v0) and their fixture files.
//!
//! The rules come from `docs/spec-format.md` (which follows section 3 of the ricemath plan,
//! file 24). The checker reads only YAML and JSON lines files; it never runs the code under test
//! and it needs no Python.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value as Json;
use serde_yaml_ng::Value as Yaml;

/// The allowed values of the `class` field.
pub const CLASSES: [&str; 5] = ["exact", "closed", "iterative", "composite", "bundle"];
/// Validation route kinds and whether each shares code with the implementation.
pub const ROUTES: [(&str, bool); 9] = [
    ("O", false),
    ("X", false),
    ("T", false),
    ("M", false),
    ("I", true),
    ("C", true),
    ("L", true),
    ("U", true),
    ("P", true),
];
/// The error kinds a function may return (design point P6, plus `non_finite` for edge case S03).
pub const ERROR_KINDS: [&str; 4] = [
    "out_of_range",
    "inconsistent_inputs",
    "no_convergence",
    "non_finite",
];
/// The text that marks an input whose range the source does not state.
pub const NOT_STATED: &str = "range not stated by the source";
/// Edge case codes S01 to S14 (plan file 24, section 4).
pub const EDGE_CODES: [&str; 14] = [
    "S01", "S02", "S03", "S04", "S05", "S06", "S07", "S08", "S09", "S10", "S11", "S12", "S13",
    "S14",
];
/// Edge case codes that have fixture rows (S12 to S14 are tests of the implementation).
pub const FIXTURE_EDGE_CODES: [&str; 11] = [
    "S01", "S02", "S03", "S04", "S05", "S06", "S07", "S08", "S09", "S10", "S11",
];
/// Fixture sub directory for each route kind that has fixture files.
pub const FIXTURE_DIRS: [(&str, &str); 4] = [
    ("O", "oracle"),
    ("X", "psychrolib"),
    ("T", "table"),
    ("M", "coolprop"),
];

/// One problem found in a spec or fixture file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// File the problem was found in.
    pub file: String,
    /// Path of the field inside the file, such as `citations[0].locator`.
    pub field: String,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}: {}", self.file, self.field, self.message)
    }
}

/// Result of checking a whole spec directory.
#[derive(Debug, Default)]
pub struct Report {
    /// Number of spec files read.
    pub specs: usize,
    /// Number of fixture files read.
    pub fixture_files: usize,
    /// Number of fixture rows read (header lines excluded).
    pub fixture_rows: usize,
    /// Every problem found.
    pub problems: Vec<Problem>,
}

struct Ctx<'a> {
    file: &'a str,
    problems: Vec<Problem>,
}

impl Ctx<'_> {
    fn bad(&mut self, field: impl Into<String>, message: impl Into<String>) {
        self.problems.push(Problem {
            file: self.file.to_string(),
            field: field.into(),
            message: message.into(),
        });
    }

    /// A non-empty string field.
    fn text<'v>(&mut self, node: &'v Yaml, key: &str, path: &str) -> Option<&'v str> {
        match node.get(key) {
            Some(Yaml::String(s)) if !s.trim().is_empty() => Some(s.as_str()),
            Some(_) => {
                self.bad(join(path, key), "must be a non-empty string");
                None
            }
            None => {
                self.bad(join(path, key), "missing");
                None
            }
        }
    }

    fn seq<'v>(&mut self, node: &'v Yaml, key: &str, path: &str) -> &'v [Yaml] {
        match node.get(key) {
            Some(Yaml::Sequence(s)) => s.as_slice(),
            Some(_) => {
                self.bad(join(path, key), "must be a list");
                &[]
            }
            None => {
                self.bad(join(path, key), "missing");
                &[]
            }
        }
    }

    fn map<'v>(&mut self, node: &'v Yaml, key: &str, path: &str) -> Option<&'v Yaml> {
        match node.get(key) {
            Some(v @ Yaml::Mapping(_)) => Some(v),
            Some(_) => {
                self.bad(join(path, key), "must be a mapping");
                None
            }
            None => {
                self.bad(join(path, key), "missing");
                None
            }
        }
    }
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

fn str_of(node: Option<&Yaml>) -> Option<&str> {
    match node {
        Some(Yaml::String(s)) => Some(s.as_str()),
        _ => None,
    }
}

fn is_number(node: Option<&Yaml>) -> bool {
    matches!(node, Some(Yaml::Number(_)))
}

fn is_hex40(s: &str) -> bool {
    s.len() == 40 && s.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b.get(4) == Some(&b'-')
        && b.get(7) == Some(&b'-')
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

fn is_doi(s: &str) -> bool {
    s.strip_prefix("10.")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(reg, suffix)| {
            (4..=9).contains(&reg.len())
                && reg.chars().all(|c| c.is_ascii_digit())
                && !suffix.is_empty()
                && !suffix.contains(char::is_whitespace)
        })
}

/// Facts about one spec that other specs and the fixture check need.
#[derive(Debug, Default, Clone)]
pub struct SpecFacts {
    /// Value of `class`.
    pub class: String,
    /// Names listed in `depends_on`.
    pub depends_on: Vec<String>,
    /// Route kinds named in `validation`.
    pub routes: BTreeSet<String>,
    /// Variants present.
    pub variants: BTreeMap<String, VariantFacts>,
    /// Edge case codes listed in `edge_cases`.
    pub edge_cases: BTreeSet<String>,
    /// Partners named by inverse and composition routes (spec names).
    pub partners: Vec<String>,
}

/// Names of the inputs and outputs of one variant.
#[derive(Debug, Default, Clone)]
pub struct VariantFacts {
    /// Input names in order.
    pub inputs: Vec<String>,
    /// Output names in order.
    pub outputs: Vec<String>,
}

/// Check one spec document. `stem` is the file name without `.yaml`.
#[must_use]
pub fn check_spec(file: &str, stem: &str, doc: &Yaml) -> (Vec<Problem>, SpecFacts) {
    let mut cx = Ctx {
        file,
        problems: Vec::new(),
    };
    let mut facts = SpecFacts::default();
    if !matches!(doc, Yaml::Mapping(_)) {
        cx.bad("(file)", "the file must hold one YAML mapping");
        return (cx.problems, facts);
    }
    if let Some(id) = cx.text(doc, "id", "") {
        let want = format!("thermo.psychro.{stem}");
        if id != want {
            cx.bad("id", format!("must be `{want}` to match the file name"));
        }
    }
    cx.text(doc, "summary", "");
    let class = cx.text(doc, "class", "").unwrap_or("").to_string();
    if !class.is_empty() && !CLASSES.contains(&class.as_str()) {
        cx.bad("class", format!("must be one of {CLASSES:?}"));
    }
    facts.class.clone_from(&class);

    if class == "closed" || class == "exact" {
        cx.text(doc, "formula_tex", "");
    }
    if class == "composite" || class == "bundle" {
        for (i, d) in cx.seq(doc, "depends_on", "").iter().enumerate() {
            match d {
                Yaml::String(s) if !s.is_empty() => facts.depends_on.push(s.clone()),
                _ => cx.bad(format!("depends_on[{i}]"), "must be a function name"),
            }
        }
        if facts.depends_on.is_empty() {
            cx.bad(
                "depends_on",
                "a composite or bundle names the functions it combines",
            );
        }
    }

    check_variants(&mut cx, doc, &mut facts);
    check_citations(&mut cx, doc);
    check_behaviour(&mut cx, doc, &class);
    check_accuracy(&mut cx, doc, &facts);
    check_validation(&mut cx, doc, &class, &mut facts);
    check_edge_cases(&mut cx, doc, &mut facts);
    check_examples(&mut cx, doc, &facts);
    if let Some(up) = cx.map(doc, "upstream", "") {
        cx.text(up, "name", "upstream");
        cx.text(up, "file", "upstream");
        match cx.text(up, "commit", "upstream") {
            Some(c) if !is_hex40(c) => {
                cx.bad("upstream.commit", "must be a 40 character hex commit");
            }
            _ => {}
        }
    }
    let tags = cx.seq(doc, "tags", "");
    if tags.is_empty() {
        cx.bad("tags", "at least one tag");
    }
    (cx.problems, facts)
}

fn check_variants(cx: &mut Ctx<'_>, doc: &Yaml, facts: &mut SpecFacts) {
    let Some(variants) = cx.map(doc, "variants", "") else {
        return;
    };
    let single = doc.get("single_variant");
    for key in ["si", "ip"] {
        let Some(v) = variants.get(key) else {
            if str_of(single).is_none_or(str::is_empty) {
                cx.bad(
                    format!("variants.{key}"),
                    "missing (a spec with one variant needs a `single_variant` reason)",
                );
            }
            continue;
        };
        let base = format!("variants.{key}");
        let mut vf = VariantFacts::default();
        for (i, input) in cx.seq(v, "inputs", &base).iter().enumerate() {
            let p = format!("{base}.inputs[{i}]");
            if let Some(n) = cx.text(input, "name", &p) {
                vf.inputs.push(n.to_string());
            }
            cx.text(input, "unit", &p);
            cx.text(input, "description", &p);
            match input.get("range") {
                Some(Yaml::String(s)) if s == NOT_STATED => match input.get("tested_range") {
                    Some(t) if is_number(t.get("min")) && is_number(t.get("max")) => {}
                    _ => cx.bad(
                        format!("{p}.tested_range"),
                        "an input with no stated range needs a tested_range with min and max",
                    ),
                },
                Some(r @ Yaml::Mapping(_)) => {
                    if !is_number(r.get("min")) && !is_number(r.get("max")) {
                        cx.bad(format!("{p}.range"), "needs a numeric min or max");
                    }
                    cx.text(input, "range_source", &p);
                }
                _ => cx.bad(
                    format!("{p}.range"),
                    format!("must be a {{min, max}} mapping or the text `{NOT_STATED}`"),
                ),
            }
        }
        if vf.inputs.is_empty() {
            cx.bad(format!("{base}.inputs"), "at least one input");
        }
        for (i, out) in cx.seq(v, "outputs", &base).iter().enumerate() {
            let p = format!("{base}.outputs[{i}]");
            if let Some(n) = cx.text(out, "name", &p) {
                vf.outputs.push(n.to_string());
            }
            cx.text(out, "unit", &p);
            cx.text(out, "description", &p);
        }
        if vf.outputs.is_empty() {
            cx.bad(format!("{base}.outputs"), "at least one output");
        }
        for (i, c) in cx.seq(v, "constants", &base).iter().enumerate() {
            let p = format!("{base}.constants[{i}]");
            cx.text(c, "name", &p);
            cx.text(c, "source", &p);
            if c.get("value").is_none() {
                cx.bad(format!("{p}.value"), "missing");
            }
        }
        facts.variants.insert(key.to_string(), vf);
    }
}

fn check_citations(cx: &mut Ctx<'_>, doc: &Yaml) {
    let cites = cx.seq(doc, "citations", "");
    if cites.is_empty() {
        cx.bad("citations", "at least one citation");
    }
    for (i, c) in cites.iter().enumerate() {
        let p = format!("citations[{i}]");
        let source = cx.text(c, "source", &p).unwrap_or("").to_string();
        // The locator rule: every citation has one. The text `missing` is the honest way to say
        // that no locator was read.
        cx.text(c, "locator", &p);
        match c.get("doi") {
            Some(d) if !str_of(Some(d)).is_some_and(is_doi) => {
                cx.bad(
                    format!("{p}.doi"),
                    "is not a DOI such as 10.21105/joss.01137",
                );
            }
            _ => {}
        }
        match str_of(c.get("read")) {
            Some("via") => {
                cx.text(c, "via", &p);
            }
            Some("direct") => {
                match str_of(c.get("read_on")) {
                    Some(d) if is_date(d) => {}
                    _ => cx.bad(
                        format!("{p}.read_on"),
                        "a `direct` citation needs the date it was read (YYYY-MM-DD)",
                    ),
                }
                cx.text(c, "read_by", &p);
                let paid_book = source.contains("ASHRAE") && !source.contains("PsychroLib");
                if paid_book && c.get("checked_by").is_none() {
                    cx.bad(
                        format!("{p}.read"),
                        "an ASHRAE Handbook citation is `via` unless a named person checked it (`checked_by`)",
                    );
                }
            }
            _ => cx.bad(format!("{p}.read"), "must be `direct` or `via`"),
        }
    }
}

fn check_behaviour(cx: &mut Ctx<'_>, doc: &Yaml, class: &str) {
    let Some(b) = cx.map(doc, "behaviour", "") else {
        return;
    };
    for key in ["out_of_range", "lower_bound", "branch_points", "non_finite"] {
        cx.text(b, key, "behaviour");
    }
    if class == "iterative" {
        cx.text(b, "solver", "behaviour");
        if !is_number(b.get("solver_tolerance")) {
            cx.bad(
                "behaviour.solver_tolerance",
                "an iterative spec states a numeric tolerance",
            );
        }
    }
}

fn check_accuracy(cx: &mut Ctx<'_>, doc: &Yaml, facts: &SpecFacts) {
    let Some(a) = cx.map(doc, "accuracy", "") else {
        return;
    };
    if let Some(n) = cx.map(a, "numerical", "accuracy") {
        cx.text(n, "basis", "accuracy.numerical");
        for v in facts.variants.keys() {
            match n.get(v.as_str()) {
                Some(b) if is_number(b.get("rel")) && is_number(b.get("abs")) => {}
                _ => cx.bad(
                    format!("accuracy.numerical.{v}"),
                    "needs numeric rel and abs bounds",
                ),
            }
        }
    }
    if let Some(m) = cx.map(a, "model", "accuracy") {
        cx.text(m, "statement", "accuracy.model");
        if str_of(m.get("statement")) != Some("not stated") && m.get("citation").is_none() {
            cx.bad(
                "accuracy.model.citation",
                "a model accuracy statement needs its citation (or the statement is `not stated`)",
            );
        }
    }
}

fn check_validation(cx: &mut Ctx<'_>, doc: &Yaml, class: &str, facts: &mut SpecFacts) {
    let routes = cx.seq(doc, "validation", "");
    if routes.len() < 2 {
        cx.bad("validation", "at least two routes");
    }
    let mut no_share = false;
    for (i, r) in routes.iter().enumerate() {
        let p = format!("validation[{i}]");
        let Some(kind) = cx.text(r, "kind", &p) else {
            continue;
        };
        let Some(&(_, shares)) = ROUTES.iter().find(|(k, _)| *k == kind) else {
            cx.bad(format!("{p}.kind"), "unknown route kind");
            continue;
        };
        facts.routes.insert(kind.to_string());
        match r.get("shares_code") {
            Some(Yaml::Bool(b)) if *b == shares => {
                if !b {
                    no_share = true;
                }
            }
            Some(Yaml::Bool(_)) => cx.bad(
                format!("{p}.shares_code"),
                format!("route {kind} must have shares_code: {shares}"),
            ),
            _ => cx.bad(format!("{p}.shares_code"), "must be true or false"),
        }
        if r.get("tolerance").is_none() {
            cx.bad(format!("{p}.tolerance"), "missing");
        }
        match kind {
            "O" => {
                cx.text(r, "oracle", &p);
            }
            "X" | "M" | "T" => {
                cx.text(r, "partner", &p);
            }
            "I" | "C" => {
                for (j, part) in cx.seq(r, "partners", &p).iter().enumerate() {
                    match part {
                        Yaml::String(s) => facts.partners.push(s.clone()),
                        _ => cx.bad(format!("{p}.partners[{j}]"), "must be a function name"),
                    }
                }
            }
            _ => {}
        }
    }
    let kinds: BTreeSet<&str> = facts.routes.iter().map(String::as_str).collect();
    if kinds.len() < 2 {
        cx.bad("validation", "at least two routes of different kinds");
    }
    if !no_share {
        cx.bad("validation", "at least one route with shares_code: false");
    }
    if !["O", "X", "T", "M"].iter().any(|k| kinds.contains(k)) {
        cx.bad("validation", "at least one of the routes O, X, T, M");
    }
    let has_solver =
        class == "iterative" || doc.get("behaviour").and_then(|b| b.get("solver")).is_some();
    if has_solver && !kinds.contains("O") {
        cx.bad(
            "validation",
            "a function with a solver needs the high-precision oracle route O (the other implementation stops at 0.001 K)",
        );
    }
}

fn check_edge_cases(cx: &mut Ctx<'_>, doc: &Yaml, facts: &mut SpecFacts) {
    let listed = cx.seq(doc, "edge_cases", "");
    if listed.is_empty() {
        cx.bad("edge_cases", "at least one code");
    }
    for (i, c) in listed.iter().enumerate() {
        match c {
            Yaml::String(s) if EDGE_CODES.contains(&s.as_str()) => {
                if !facts.edge_cases.insert(s.clone()) {
                    cx.bad(format!("edge_cases[{i}]"), format!("{s} listed twice"));
                }
            }
            _ => cx.bad(format!("edge_cases[{i}]"), "must be a code S01 to S14"),
        }
    }
    // Every code is either listed or excluded with a reason, so no code is skipped by accident.
    let excluded: BTreeMap<String, String> = match doc.get("edge_cases_excluded") {
        Some(Yaml::Mapping(m)) => m
            .iter()
            .filter_map(|(k, v)| Some((str_of(Some(k))?.to_string(), str_of(Some(v))?.to_string())))
            .collect(),
        _ => BTreeMap::new(),
    };
    for code in EDGE_CODES {
        let in_list = facts.edge_cases.contains(code);
        let in_excl = excluded.get(code).is_some_and(|r| !r.trim().is_empty());
        if in_list && in_excl {
            cx.bad(
                "edge_cases_excluded",
                format!("{code} is both listed and excluded"),
            );
        } else if !in_list && !in_excl {
            cx.bad(
                "edge_cases_excluded",
                format!("{code} is neither in edge_cases nor excluded with a reason"),
            );
        }
    }
}

fn check_examples(cx: &mut Ctx<'_>, doc: &Yaml, facts: &SpecFacts) {
    let ex = cx.seq(doc, "examples", "");
    if ex.is_empty() {
        cx.bad("examples", "at least one example");
    }
    for (i, e) in ex.iter().enumerate() {
        let p = format!("examples[{i}]");
        let Some(var) = cx.text(e, "variant", &p) else {
            continue;
        };
        let Some(vf) = facts.variants.get(var) else {
            cx.bad(
                format!("{p}.variant"),
                "names a variant the spec does not have",
            );
            continue;
        };
        for (key, names) in [("inputs", &vf.inputs), ("outputs", &vf.outputs)] {
            match e.get(key) {
                Some(Yaml::Mapping(m)) => {
                    let got: BTreeSet<&str> = m.keys().filter_map(|k| str_of(Some(k))).collect();
                    let want: BTreeSet<&str> = names.iter().map(String::as_str).collect();
                    if got != want {
                        cx.bad(format!("{p}.{key}"), format!("keys must be {want:?}"));
                    }
                }
                _ => cx.bad(format!("{p}.{key}"), "missing or not a mapping"),
            }
        }
    }
}

fn read_yaml(path: &Path) -> Result<Yaml, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_yaml_ng::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Check every `*.yaml` file in `spec_dir`, the links between specs, and (when `fixtures` is set)
/// the fixture files each spec's routes need.
///
/// # Errors
///
/// Returns a message when the spec directory or a spec file cannot be read or parsed.
pub fn check_dir(spec_dir: &Path, fixtures: Option<&Path>) -> Result<Report, String> {
    let mut report = Report::default();
    let mut files: Vec<PathBuf> = fs::read_dir(spec_dir)
        .map_err(|e| format!("{}: {e}", spec_dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    files.sort();
    let mut all: BTreeMap<String, SpecFacts> = BTreeMap::new();
    for path in &files {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let name = path.display().to_string();
        match read_yaml(path) {
            Ok(doc) => {
                let (problems, facts) = check_spec(&name, &stem, &doc);
                report.problems.extend(problems);
                all.insert(stem, facts);
            }
            Err(e) => report.problems.push(Problem {
                file: name,
                field: "(file)".into(),
                message: e,
            }),
        }
        report.specs += 1;
    }
    check_links(spec_dir, &all, &mut report);
    if let Some(dir) = fixtures {
        check_fixtures(spec_dir, dir, &all, &mut report);
    }
    Ok(report)
}

fn check_links(spec_dir: &Path, all: &BTreeMap<String, SpecFacts>, report: &mut Report) {
    for (name, f) in all {
        let file = spec_dir.join(format!("{name}.yaml")).display().to_string();
        let mut push = |field: &str, message: String| {
            report.problems.push(Problem {
                file: file.clone(),
                field: field.into(),
                message,
            });
        };
        for d in &f.depends_on {
            match all.get(d) {
                None => push(
                    "depends_on",
                    format!("`{d}` is not a spec in this directory"),
                ),
                Some(dep) => {
                    if (f.class == "composite" || f.class == "bundle")
                        && dep.class == "iterative"
                        && !f.routes.contains("O")
                    {
                        push(
                            "validation",
                            format!("depends on iterative `{d}`, so it needs route O"),
                        );
                    }
                }
            }
        }
        for p in &f.partners {
            if !all.contains_key(p) {
                push("validation", format!("route partner `{p}` is not a spec"));
            }
        }
    }
}

fn check_fixtures(
    spec_dir: &Path,
    dir: &Path,
    all: &BTreeMap<String, SpecFacts>,
    report: &mut Report,
) {
    for (name, f) in all {
        let spec_file = spec_dir.join(format!("{name}.yaml")).display().to_string();
        let mut seen_edges: BTreeSet<String> = BTreeSet::new();
        for (kind, sub) in FIXTURE_DIRS {
            let path = dir.join(sub).join(format!("{name}.jsonl"));
            let wanted = f.routes.contains(kind);
            if !path.exists() {
                if wanted {
                    report.problems.push(Problem {
                        file: spec_file.clone(),
                        field: "validation".into(),
                        message: format!("route {kind} has no fixture file {}", path.display()),
                    });
                }
                continue;
            }
            if !wanted {
                report.problems.push(Problem {
                    file: path.display().to_string(),
                    field: "(file)".into(),
                    message: format!("fixture file for route {kind}, which the spec does not list"),
                });
            }
            check_fixture_file(&path, kind, f, report, &mut seen_edges);
        }
        for code in FIXTURE_EDGE_CODES {
            if f.edge_cases.contains(code) && !seen_edges.contains(code) {
                report.problems.push(Problem {
                    file: spec_file.clone(),
                    field: "edge_cases".into(),
                    message: format!("{code} is listed but no fixture row carries it"),
                });
            }
        }
        for code in &seen_edges {
            if !f.edge_cases.contains(code) {
                report.problems.push(Problem {
                    file: spec_file.clone(),
                    field: "edge_cases".into(),
                    message: format!("fixture rows carry {code} but the spec does not list it"),
                });
            }
        }
    }
}

fn check_row_shape(
    n: usize,
    row: &Json,
    vf: &VariantFacts,
    bad: &mut dyn FnMut(usize, String),
    seen_edges: &mut BTreeSet<String>,
) {
    match row.get("inputs").and_then(Json::as_object) {
        Some(m) => {
            let got: BTreeSet<&str> = m.keys().map(String::as_str).collect();
            let want: BTreeSet<&str> = vf.inputs.iter().map(String::as_str).collect();
            if got != want {
                bad(n, format!("inputs keys must be {want:?}"));
            }
        }
        None => bad(n, "inputs missing".into()),
    }
    match (row.get("expected"), row.get("error")) {
        (Some(Json::Object(m)), None) => {
            let got: BTreeSet<&str> = m.keys().map(String::as_str).collect();
            let want: BTreeSet<&str> = vf.outputs.iter().map(String::as_str).collect();
            if !got.is_subset(&want) || got.is_empty() {
                bad(n, format!("expected keys must be among {want:?}"));
            }
        }
        (None, Some(e)) => {
            let kind = e.get("kind").and_then(Json::as_str).unwrap_or_default();
            if !ERROR_KINDS.contains(&kind) {
                bad(n, format!("error kind `{kind}` is unknown"));
            }
        }
        _ => bad(n, "a row has exactly one of `expected` and `error`".into()),
    }
    if let Some(Json::Array(edges)) = row.get("edge") {
        for e in edges.iter().filter_map(Json::as_str) {
            if !EDGE_CODES.contains(&e) {
                bad(n, format!("edge code `{e}` is unknown"));
            }
            seen_edges.insert(e.to_string());
        }
    }
}

fn check_fixture_file(
    path: &Path,
    source_kind: &str,
    f: &SpecFacts,
    report: &mut Report,
    seen_edges: &mut BTreeSet<String>,
) {
    let file = path.display().to_string();
    let mut bad = |line: usize, message: String| {
        report.problems.push(Problem {
            file: file.clone(),
            field: format!("line {line}"),
            message,
        });
    };
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            bad(0, e.to_string());
            return;
        }
    };
    let mut rows = 0usize;
    let mut ids: BTreeSet<String> = BTreeSet::new();
    let mut variants_seen: BTreeSet<String> = BTreeSet::new();
    for (idx, line) in text.lines().enumerate() {
        let n = idx + 1;
        let row: Json = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                bad(n, format!("not JSON: {e}"));
                continue;
            }
        };
        if n == 1 {
            let Some(h) = row.get("header") else {
                bad(1, "the first line must be {\"header\": {...}}".into());
                continue;
            };
            for key in ["generator", "generator_version", "precision", "date"] {
                if h.get(key).and_then(Json::as_str).is_none_or(str::is_empty) {
                    bad(1, format!("header.{key} missing"));
                }
            }
            continue;
        }
        rows += 1;
        let id = row.get("id").and_then(Json::as_str).unwrap_or_default();
        if id.is_empty() || !ids.insert(id.to_string()) {
            bad(n, "id missing or not unique".into());
        }
        let variant = row
            .get("variant")
            .and_then(Json::as_str)
            .unwrap_or_default();
        let Some(vf) = f.variants.get(variant) else {
            bad(n, format!("variant `{variant}` is not in the spec"));
            continue;
        };
        variants_seen.insert(variant.to_string());
        let route = row.get("route").and_then(Json::as_str).unwrap_or_default();
        if !f.routes.contains(route) {
            bad(n, format!("route `{route}` is not a route of the spec"));
        }
        check_row_shape(n, &row, vf, &mut bad, seen_edges);
        if source_kind == "T" && row.get("tolerance").is_none() {
            bad(n, "a table row carries the tolerance of its source".into());
        }
    }
    report.fixture_files += 1;
    report.fixture_rows += rows;
    if rows == 0 {
        bad(0, "no rows".into());
    }
    if source_kind == "O" {
        for v in f.variants.keys() {
            if !variants_seen.contains(v) {
                bad(0, format!("no oracle row for variant `{v}`"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"
id: thermo.psychro.demo
summary: Demo function.
class: closed
formula_tex: "y = x"
variants:
  si:
    inputs:
      - {name: x, unit: m, range: {min: 0, max: 1}, range_source: test, description: x}
      - {name: p, unit: Pa, range: "range not stated by the source", tested_range: {min: 1, max: 2}, description: p}
    outputs:
      - {name: y, unit: m, description: y}
    constants:
      - {name: k, value: 1.0, source: test}
single_variant: demo only has one variant
citations:
  - {source: PsychroLib, locator: "file f, function g", read: direct, read_by: author, read_on: "2026-11-28"}
  - {source: "ASHRAE Handbook - Fundamentals (2017), ch. 1", locator: "eqn 5", read: via, via: PsychroLib}
behaviour:
  out_of_range: error
  lower_bound: none
  branch_points: none
  non_finite: error
accuracy:
  numerical: {basis: test, si: {rel: 1.0e-12, abs: 0.0}}
  model: {statement: not stated}
validation:
  - {kind: O, oracle: mpmath, tolerance: 1.0e-12, shares_code: false}
  - {kind: L, tolerance: 1.0e-12, shares_code: true}
edge_cases: [S01, S02, S03]
edge_cases_excluded:
  S04: no branch
  S05: no inconsistent inputs
  S06: none
  S07: not iterative
  S08: no inverse
  S09: none
  S10: one variant
  S11: none
  S12: later
  S13: not offered
  S14: test only
examples:
  - {variant: si, inputs: {x: 1, p: 2}, outputs: {y: 3}}
upstream: {name: Foo, file: f.py, commit: 3066345dc8cf91bf59134147cf917f982c1fce13}
tags: [demo]
"#;

    fn run(text: &str) -> Vec<Problem> {
        let doc: Yaml = serde_yaml_ng::from_str(text).expect("test yaml parses");
        check_spec("demo.yaml", "demo", &doc).0
    }

    fn messages(text: &str) -> String {
        run(text)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn good_spec_passes() {
        assert_eq!(messages(GOOD), "");
    }

    #[test]
    fn missing_locator_is_reported() {
        let bad = GOOD.replace("locator: \"eqn 5\", ", "");
        assert!(messages(&bad).contains("citations[1].locator: missing"));
    }

    #[test]
    fn ashrae_direct_needs_a_named_checker() {
        let bad = GOOD.replace(
            "{source: \"ASHRAE Handbook - Fundamentals (2017), ch. 1\", locator: \"eqn 5\", read: via, via: PsychroLib}",
            "{source: \"ASHRAE Handbook - Fundamentals (2017), ch. 1\", locator: \"eqn 5\", read: direct, read_by: agent, read_on: \"2026-11-28\"}",
        );
        assert!(messages(&bad).contains("checked_by"));
    }

    #[test]
    fn via_needs_a_carrier() {
        let bad = GOOD.replace(", via: PsychroLib}", "}");
        assert!(messages(&bad).contains("citations[1].via: missing"));
    }

    #[test]
    fn range_must_be_stated_or_marked() {
        let bad = GOOD.replace("range: {min: 0, max: 1}, range_source: test,", "");
        assert!(messages(&bad).contains("variants.si.inputs[0].range"));
    }

    #[test]
    fn two_routes_of_different_kinds_and_one_independent() {
        let bad = GOOD.replace(
            "kind: O, oracle: mpmath, tolerance: 1.0e-12, shares_code: false",
            "kind: L, tolerance: 1.0e-12, shares_code: true",
        );
        let m = messages(&bad);
        assert!(m.contains("two routes of different kinds"));
        assert!(m.contains("shares_code: false"));
    }

    #[test]
    fn shares_code_must_match_the_kind() {
        let bad = GOOD.replace(
            "oracle: mpmath, tolerance: 1.0e-12, shares_code: false",
            "oracle: mpmath, tolerance: 1.0e-12, shares_code: true",
        );
        assert!(messages(&bad).contains("must have shares_code: false"));
    }

    #[test]
    fn iterative_names_solver_and_tolerance() {
        let bad = GOOD.replace("class: closed", "class: iterative");
        let m = messages(&bad);
        assert!(m.contains("behaviour.solver: missing"));
        assert!(m.contains("solver_tolerance"));
    }

    #[test]
    fn every_edge_code_is_listed_or_excluded() {
        let bad = GOOD.replace("  S11: none\n", "");
        assert!(messages(&bad).contains("S11 is neither"));
    }

    #[test]
    fn id_must_match_the_file_name() {
        let bad = GOOD.replace("thermo.psychro.demo", "thermo.psychro.other");
        assert!(messages(&bad).contains("must be `thermo.psychro.demo`"));
    }

    #[test]
    fn doi_shape_is_checked() {
        let bad = GOOD.replace("read: direct,", "read: direct, doi: \"not-a-doi\",");
        assert!(messages(&bad).contains("is not a DOI"));
    }

    #[test]
    fn single_variant_needs_a_reason() {
        let bad = GOOD.replace("single_variant: demo only has one variant\n", "");
        assert!(messages(&bad).contains("single_variant"));
    }

    #[test]
    fn dates_and_dois() {
        assert!(is_date("2026-11-28"));
        assert!(!is_date("28-11-2026"));
        assert!(is_doi("10.21105/joss.01137"));
        assert!(!is_doi("10.1/x"));
    }
}
