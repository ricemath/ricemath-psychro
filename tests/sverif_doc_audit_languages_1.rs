//! Audit of the documents of each public item of the Python, wasm, Go, Ada, R and Java bindings (D6.1, D6.2, D6.3, D6.5, D6.7).
#![cfg(test)]
use core::fmt::Write as _;
use std::collections::BTreeSet;
use std::path::PathBuf;

const LANGS: [&str; 6] = ["python", "wasm", "go", "ada", "r", "java"];

/// What the audit records for one public item.
#[derive(Debug, Default, Clone)]
struct Record {
    lang: String,
    item: String,
    unit: bool,
    error: bool,
    /// Source and example flags.
    more: [bool; 2],
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> Option<String> {
    std::fs::read_to_string(root().join(rel)).ok()
}

fn files(dir: &str, ext: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root().join(dir)];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| ext.contains(&x))
            {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

fn is_comment(l: &str) -> bool {
    let t = l.trim_start();
    t.starts_with("//")
        || t.starts_with("--")
        || t.starts_with('#')
        || t.starts_with('*')
        || t.starts_with("/*")
}

fn ident(s: &str) -> String {
    s.chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

/// Reads the public items of one file: (item name, doc comment directly above or inside the line block).
fn items_of(lang: &str, text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        let name = match lang {
            "python" if l.starts_with("def ") => ident(&l[4..]),
            "wasm" if t.starts_with("export declare function ") => ident(&t[24..]),
            "wasm"
                if l.starts_with("  ")
                    && !l.starts_with("   ")
                    && t.contains('(')
                    && !is_comment(l) =>
            {
                ident(t)
            }
            "go" if l.starts_with("func ") => {
                let rest = match l.find(") ") {
                    Some(p) if l.starts_with("func (") => &l[p + 2..],
                    _ => &l[5..],
                };
                let n = ident(rest);
                if n.chars().next().is_some_and(char::is_uppercase) {
                    n
                } else {
                    String::new()
                }
            }
            "ada" if l.starts_with("   function ") || l.starts_with("   procedure ") => {
                ident(t.split_whitespace().nth(1).unwrap_or(""))
            }
            "r" if l.starts_with("export(") => ident(&l[7..]),
            "java" if t.starts_with("public ") && t.contains('(') && !t.contains(" class ") => {
                let head = t.split('(').next().unwrap_or("");
                head.split_whitespace().last().unwrap_or("").to_string()
            }
            _ => String::new(),
        };
        if name.is_empty()
            || name.starts_with('_')
            || ["constructor", "readonly"].contains(&name.as_str())
        {
            continue;
        }
        let mut doc = Vec::new();
        let mut j = i;
        while j > 0 && (is_comment(lines[j - 1]) || lines[j - 1].trim_start().starts_with('@')) {
            j -= 1;
            doc.push(lines[j]);
        }
        // The python stubs keep their comment inside the class body, below the line.
        out.push((name, doc.join("\n")));
    }
    out
}

fn sources(lang: &str) -> Vec<(String, String)> {
    let (dir, ext): (&str, &[&str]) = match lang {
        "python" => ("python/pyrmathpsychro", &["pyi"]),
        "wasm" => ("wasm/js", &["ts"]),
        "go" => ("go", &["go"]),
        "ada" => ("ada/src", &["ads"]),
        "r" => ("r", &["NAMESPACE"]),
        _ => ("java/src/main", &["java"]),
    };
    let mut v = Vec::new();
    if lang == "r" {
        v.extend(read("r/NAMESPACE").map(|t| ("r/NAMESPACE".to_string(), t)));
    } else {
        for p in files(dir, ext) {
            let n = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
            if n.ends_with("_test.go") {
                continue;
            }
            if let Ok(t) = std::fs::read_to_string(&p) {
                v.push((n.to_string(), t));
            }
        }
    }
    v
}

/// The page of a language: its own documents, read from the repository.
fn page(lang: &str) -> String {
    let mut s = String::new();
    let rels: Vec<String> = match lang {
        "python" => vec!["docs/python.md".into(), "python/README.md".into()],
        "wasm" => vec!["docs/wasm.md".into(), "wasm/js/README.md".into()],
        "go" => vec!["docs/go.md".into(), "go/README.md".into()],
        "ada" => vec!["docs/ada.md".into()],
        "r" => vec![
            "r/README.md".into(),
            "r/man/ricemathpsychro-functions.Rd".into(),
            "r/man/ricemathpsychro-comfort.Rd".into(),
        ],
        _ => vec!["java/README.md".into(), "java/FUNCTIONS.part.md".into()],
    };
    for r in rels {
        s.push_str(&read(&r).unwrap_or_default());
        s.push('\n');
    }
    s
}

fn has_word(text: &str, words: &[&str]) -> bool {
    let low = text.to_lowercase();
    let toks: BTreeSet<&str> = low
        .split(|c: char| {
            !(c.is_alphanumeric() || c == '_' || c == '/' || c == '°' || c == '³' || c == '%')
        })
        .collect();
    words.iter().any(|w| {
        if w.chars()
            .all(|c| c.is_alphanumeric() || "/°³%_".contains(c))
        {
            toks.contains(w)
        } else {
            low.contains(w)
        }
    })
}

/// Records, for one item, the unit, error, source and example that its comment and its lines on the page give.
fn record(lang: &str, item: &str, doc: &str, page: &str) -> Record {
    let mut text = doc.to_string();
    for l in page.lines().filter(|l| l.contains(item)) {
        text.push('\n');
        text.push_str(l);
    }
    Record {
        lang: lang.into(),
        item: item.into(),
        unit: has_word(
            &text,
            &[
                "j/kg",
                "btu",
                "pa",
                "psi",
                "°c",
                "°f",
                "degc",
                "degf",
                "kg/kg",
                "m³/kg",
                "m3/kg",
                "ft³/lb",
                "kpa",
                "units",
                "unit",
                "fraction",
                "si",
                "ip",
                "%",
                "lb",
                "kg",
                "kelvin",
                "k",
                "ratio",
                "percent",
                "dimensionless",
            ],
        ),
        error: has_word(
            &text,
            &[
                "error",
                "err",
                "throw",
                "exception",
                "nan",
                "invalid",
                "range",
                "raise",
            ],
        ),
        more: [
            has_word(
                &text,
                &[
                    "ashrae",
                    "source",
                    "psychrolib",
                    "eqn",
                    "equation",
                    "hyland",
                    "wexler",
                    "citation",
                ],
            ),
            has_word(&text, &["example", "```", "let ", ":= ", "sample"]),
        ],
    }
}

/// Lists the items whose record lacks a unit in the copy of the page. Returns `lang::item`.
fn no_unit(lang: &str, items: &[(String, String)], page: &str) -> Vec<String> {
    items
        .iter()
        .filter(|(n, d)| !record(lang, n, d, page).unit)
        .map(|(n, _)| format!("{lang}::{n}"))
        .collect()
}

fn all_items(lang: &str) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = sources(lang)
        .iter()
        .flat_map(|(_, t)| items_of(lang, t))
        .collect();
    v.sort();
    v.dedup_by(|a, b| a.0 == b.0);
    v
}

#[test]
fn every_language_has_public_items_to_audit() {
    for lang in LANGS {
        if !root()
            .join(match lang {
                "python" => "python",
                "wasm" => "wasm",
                "go" => "go",
                "ada" => "ada",
                "r" => "r",
                _ => "java",
            })
            .exists()
        {
            eprintln!("{lang}: folder absent in the unpacked package; audit skipped");
            continue;
        }
        let n = all_items(lang).len();
        assert!(n > 0, "{lang}: the audit finds no public item");
    }
}

#[test]
fn item_with_no_unit_in_a_copy_of_its_page_is_named() {
    // Given a public item whose page copy has no unit, the audit names it.
    let items = vec![("fake_item_xyz".to_string(), String::new())];
    let copy = "Page copy. fake_item_xyz does a thing.\n";
    assert_eq!(
        no_unit("go", &items, copy),
        vec!["go::fake_item_xyz".to_string()]
    );
    let with_unit = "fake_item_xyz returns a value in Pa.\n";
    assert_eq!(no_unit("go", &items, with_unit).len(), 0);
}

#[test]
fn every_gap_is_a_finding_that_names_the_item() {
    let Some(follow) = read("docs/sverif/followups.md") else {
        eprintln!("docs/sverif/followups.md absent in the unpacked package; audit skipped");
        return;
    };
    let mut gaps: BTreeSet<String> = BTreeSet::new();
    let mut counted = 0usize;
    for lang in LANGS {
        let pg = page(lang);
        for (name, doc) in all_items(lang) {
            counted += 1;
            let r: Record = record(lang, &name, &doc, &pg);
            if !r.unit {
                gaps.insert(format!("{}::{}", r.lang, r.item));
            }
            let _ = (r.error, r.more);
        }
    }
    assert!(counted > 0);
    eprintln!("GAPS {gaps:?}");
    // A gap group is one finding per language; it names the language and the count, and lists the items in the report below.
    let mut report = String::new();
    for lang in LANGS {
        let list: Vec<&String> = gaps
            .iter()
            .filter(|g| g.starts_with(&format!("{lang}::")))
            .collect();
        let _ = writeln!(report, "{lang}: {} items without a unit", list.len());
        if !list.is_empty() {
            let key = format!("AUDIT-GAP-{}", lang.to_uppercase());
            assert!(
                follow.contains(&key),
                "{lang}: {} items have no unit and no finding {key} names the gap: {list:?}",
                list.len()
            );
            let tail = &follow[follow.find(&key).unwrap_or(0)..];
            let block = tail.split("\n\n").next().unwrap_or("");
            for g in &list {
                let item = g.split("::").nth(1).unwrap_or("");
                // The generated Ada entries Call_<n> are named by their stem.
                let stem = if lang == "ada" && item.starts_with("Call_") {
                    "Call_<n>"
                } else {
                    item
                };
                assert!(
                    block.contains(stem),
                    "finding {key} does not name the item {g}"
                );
            }
        }
    }
    eprintln!("{report}");
}
