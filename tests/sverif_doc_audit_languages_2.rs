//! Audit of the documents of each public item of C#, Fortran, COBOL, Perl, MATLAB, Excel and XLL.
#![cfg(test)]
use std::collections::{BTreeMap, BTreeSet};

/// One public item and the text of its page.
struct Item {
    name: String,
    page: String,
}

fn read(path: &str) -> Option<String> {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).ok()
}

fn has_any(page: &str, words: &[&str]) -> bool {
    let low = page.to_lowercase();
    words.iter().any(|w| low.contains(w))
}

fn has_unit(page: &str) -> bool {
    has_any(
        page,
        &[
            "degc",
            "degf",
            " pa",
            "psi",
            "kg",
            "lb/",
            "btu",
            "j/kg",
            "fraction",
            "percent",
            "%",
            "kpa",
            "ratio",
            "unitless",
            "dimensionless",
            "in k",
            "/s",
            "/h",
            "km",
            "mph",
        ],
    )
}

fn has_error(page: &str) -> bool {
    has_any(
        page,
        &[
            "error",
            "exception",
            "status",
            "throw",
            "nan",
            "out_of_range",
            "reject",
        ],
    )
}

fn has_source(page: &str) -> bool {
    has_any(
        page,
        &[
            "source",
            "ashrae",
            "psychrolib",
            "handbook",
            "cited",
            "citation",
            "see also",
            "steadman",
            "rothfusz",
            "siple",
            "masterton",
            "formula from",
        ],
    )
}

fn has_example(page: &str) -> bool {
    has_any(page, &["example", "call \"", ">>>", "printf"])
}

fn has_claim(page: &str) -> bool {
    has_any(
        page,
        &[
            "accura",
            "within ",
            "ulp",
            "tolerance",
            "relative error",
            "±",
        ],
    )
}

/// The dimensions for which a page has a gap. A page with an accuracy claim needs a source for it.
fn gaps(page: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !has_unit(page) {
        out.push("unit");
    }
    if !has_error(page) {
        out.push("error");
    }
    if !has_source(page) {
        out.push("source");
    }
    if !has_example(page) {
        out.push("example");
    }
    if has_claim(page) && !has_source(page) {
        out.push("accuracy");
    }
    out
}

/// Split text into sections that start at a line with the marker; the name is taken by `name_of`.
fn sections(text: &str, marker: &str, stop: &[&str], name_of: fn(&str) -> String) -> Vec<Item> {
    let mut items: Vec<Item> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        if line.starts_with(marker) {
            items.push(Item {
                name: name_of(line),
                page: String::new(),
            });
            open = true;
        } else if stop.iter().any(|s| line.starts_with(s)) {
            open = false;
        } else if open {
            if let Some(last) = items.last_mut() {
                last.page.push_str(line);
                last.page.push('\n');
            }
        }
    }
    items
}

fn word_after(line: &str) -> String {
    line.split_whitespace()
        .nth(1)
        .unwrap_or("")
        .trim_matches('`')
        .to_string()
}

fn csharp_items() -> Vec<Item> {
    let mut items = Vec::new();
    for file in ["csharp/src/Psychro.g.cs", "csharp/src/Comfort.g.cs"] {
        let Some(text) = read(file) else { continue };
        let mut doc = String::new();
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with("///") {
                doc.push_str(t);
                doc.push('\n');
            } else if let Some(rest) = t.strip_prefix("public static ") {
                let before = rest.split('(').next().unwrap_or("");
                let name = before.split_whitespace().last().unwrap_or("").to_string();
                let sig = rest.split(')').next().unwrap_or("");
                let prec = if sig.contains("float") { "f32" } else { "f64" };
                items.push(Item {
                    name: format!("{name}.{prec}"),
                    page: core::mem::take(&mut doc),
                });
            } else {
                doc.clear();
            }
        }
    }
    items
}

fn perl_items() -> Vec<Item> {
    let mut items = Vec::new();
    for file in [
        "perl/lib/Math/RiceMath/Psychro.pm",
        "perl/lib/Math/RiceMath/Psychro/Comfort.pm",
    ] {
        if let Some(text) = read(file) {
            items.extend(sections(&text, "=head2 ", &["=head1", "=cut"], word_after));
        }
    }
    items
}

fn cobol_items() -> Vec<Item> {
    read("cobol/README.md")
        .map(|t| sections(&t, "### ", &["## "], word_after))
        .unwrap_or_default()
}

fn fortran_items() -> Vec<Item> {
    let pages = read("fortran/README.md")
        .map(|t| sections(&t, "### ", &["## "], word_after))
        .unwrap_or_default();
    let mut names = BTreeSet::new();
    for file in [
        "fortran/src/ricemath_psychro.f90",
        "fortran/src/ricemath_psychro_bulk.f90",
        "fortran/src/ricemath_psychro_comfort.f90",
        "fortran/src/ricemath_psychro_comfort_uncertain.f90",
    ] {
        if let Some(text) = read(file) {
            for line in text.lines() {
                if let Some(n) = line.trim().strip_prefix("public :: ") {
                    names.insert(n.trim().to_string());
                }
            }
        }
    }
    names
        .into_iter()
        .map(|name| {
            let page = pages
                .iter()
                .find(|p| p.name == name)
                .map(|p| p.page.clone())
                .unwrap_or_default();
            Item { name, page }
        })
        .collect()
}

fn matlab_items() -> Vec<Item> {
    let mut items = Vec::new();
    let Ok(dir) = std::fs::read_dir(format!(
        "{}/matlab/generated/+ricemath",
        env!("CARGO_MANIFEST_DIR")
    )) else {
        return items;
    };
    for sub in dir.flatten() {
        let Ok(files) = std::fs::read_dir(sub.path()) else {
            continue;
        };
        for f in files.flatten() {
            let path = f.path();
            if path.extension().and_then(|e| e.to_str()) != Some("m") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let mut page = String::new();
            for l in text
                .lines()
                .skip(1)
                .take_while(|l| l.trim_start().starts_with('%'))
            {
                page.push_str(l);
                page.push('\n');
            }
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            items.push(Item { name, page });
        }
    }
    items.sort_by(|a, b| a.name.cmp(&b.name));
    items
}

fn excel_items() -> Vec<Item> {
    let mut items = Vec::new();
    for file in [
        "excel/src/functions.ts",
        "excel/src/comfort.ts",
        "excel/src/comfort_uncertain.ts",
    ] {
        let Some(text) = read(file) else { continue };
        let mut doc = String::new();
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with("/**") || t.starts_with('*') || t.starts_with("*/") {
                doc.push_str(t);
                doc.push('\n');
            } else if let Some(rest) = t.strip_prefix("export function ") {
                let name = rest.split('(').next().unwrap_or("").to_string();
                items.push(Item {
                    name,
                    page: core::mem::take(&mut doc),
                });
            } else {
                doc.clear();
            }
        }
    }
    items
}

fn xll_items() -> Vec<Item> {
    let Some(text) = read("excel-xll/src/udf_list.h") else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|l| {
            let rest = l.trim().strip_prefix("X(")?;
            Some(Item {
                name: rest.split(',').next()?.trim().to_string(),
                page: l.to_string(),
            })
        })
        .collect()
}

/// Per language: all item names, and per dimension the names with a gap.
type Audit = BTreeMap<&'static str, (Vec<String>, BTreeMap<&'static str, BTreeSet<String>>)>;

fn audit() -> Audit {
    let langs: [(&str, Vec<Item>); 7] = [
        ("csharp", csharp_items()),
        ("fortran", fortran_items()),
        ("cobol", cobol_items()),
        ("perl", perl_items()),
        ("matlab", matlab_items()),
        ("excel", excel_items()),
        ("xll", xll_items()),
    ];
    let mut out = Audit::new();
    for (lang, items) in langs {
        let mut by_dim: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
        for it in &items {
            for g in gaps(&it.page) {
                by_dim.entry(g).or_default().insert(it.name.clone());
            }
        }
        out.insert(lang, (items.into_iter().map(|i| i.name).collect(), by_dim));
    }
    out
}

/// The line of a finding: `AUDIT-GAP <lang> <dim>: names` or `AUDIT-GAP <lang> <dim>: all except names`.
fn finding_line(lang: &str, dim: &str, all: &[String], gap: &BTreeSet<String>) -> String {
    if gap.len() * 2 > all.len() {
        let ok: Vec<&str> = all
            .iter()
            .filter(|n| !gap.contains(*n))
            .map(String::as_str)
            .collect();
        format!("AUDIT-GAP {lang} {dim}: all except {}", ok.join(" "))
            .trim_end()
            .to_string()
    } else {
        format!(
            "AUDIT-GAP {lang} {dim}: {}",
            gap.iter().cloned().collect::<Vec<_>>().join(" ")
        )
    }
}

#[test]
fn an_item_with_no_unit_in_its_page_is_named() {
    let pages = [
        (
            "with_unit",
            "Density of dry air, in kg/m3. Error: status. Source: ASHRAE. Example: call",
        ),
        (
            "no_unit",
            "Density of dry air. Error: status. Source: ASHRAE. Example: call",
        ),
    ];
    let named: Vec<&str> = pages
        .iter()
        .filter(|(_, p)| gaps(p).contains(&"unit"))
        .map(|(n, _)| *n)
        .collect();
    assert_eq!(named, vec!["no_unit"]);
    let empty = gaps("");
    for d in ["unit", "error", "source", "example"] {
        assert!(empty.contains(&d), "empty page has no {d}");
    }
    let all = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    let gap: BTreeSet<String> = ["a".to_string(), "b".to_string()].into();
    assert_eq!(
        finding_line("x", "unit", &all, &gap),
        "AUDIT-GAP x unit: all except c"
    );
    let gap: BTreeSet<String> = ["c".to_string()].into();
    assert_eq!(finding_line("x", "unit", &all, &gap), "AUDIT-GAP x unit: c");
}

#[test]
fn every_public_item_has_units_errors_sources_and_an_example_or_a_finding() {
    let Some(followups) = read("docs/sverif/followups.md") else {
        eprintln!("docs/sverif/followups.md is absent in the unpacked package; audit skipped");
        return;
    };
    if read("csharp/src/Psychro.g.cs").is_none() {
        eprintln!("the binding folders are absent in the unpacked package; audit skipped");
        return;
    }
    let found = audit();
    let print = std::env::var("SVERIF_AUDIT_PRINT").is_ok();
    let mut missing = Vec::new();
    for (lang, (all, by_dim)) in &found {
        assert!(
            !all.is_empty(),
            "no public item found for {lang}: the audit reads nothing"
        );
        for (dim, gap) in by_dim {
            let want = finding_line(lang, dim, all, gap);
            if print {
                println!("{want}");
            }
            if !followups.lines().any(|l| l == want) {
                missing.push(format!(
                    "{lang} {dim}: {} items lack it and no finding names exactly them",
                    gap.len()
                ));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "gaps with no finding:\n{}",
        missing.join("\n")
    );
}
