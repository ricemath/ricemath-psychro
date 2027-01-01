//! Audit of the documents of each public item of Rust (f64 and f32) and of the C headers.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Read a file of the repository; `None` when the unpacked package does not hold it.
fn read(rel: &str) -> Option<String> {
    fs::read_to_string(root().join(rel)).ok()
}

fn files_in(rel: &str, ext: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(root().join(rel)) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() && p.extension().is_some_and(|x| x == ext) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// One public item with the text of its document comment.
struct Item {
    file: String,
    name: String,
    doc: String,
    returns_result: bool,
    inputs: usize,
}

/// Public Rust functions with their `///` comment (column 0 or 4, so methods count).
fn rust_items(rel: &str, text: &str) -> Vec<Item> {
    let lines: Vec<&str> = text.lines().collect();
    let mut items = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        let Some(rest) = t
            .strip_prefix("pub fn ")
            .or_else(|| t.strip_prefix("pub const fn "))
        else {
            continue;
        };
        if l.len() - t.len() > 4 {
            continue;
        }
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let mut doc = Vec::new();
        let mut j = i;
        while j > 0 {
            let p = lines[j - 1].trim_start();
            if let Some(d) = p.strip_prefix("///") {
                doc.push(d.to_string());
            } else if !p.starts_with("#[") {
                break;
            }
            j -= 1;
        }
        doc.reverse();
        let mut sig = String::new();
        for s in &lines[i..lines.len().min(i + 12)] {
            sig.push_str(s);
            if s.contains('{') || s.trim_end().ends_with(';') {
                break;
            }
        }
        let inputs = sig.split(" -> ").next().unwrap_or("").matches(": ").count();
        items.push(Item {
            file: rel.to_string(),
            name,
            doc: doc.join("\n"),
            returns_result: sig.contains("Result<"),
            inputs,
        });
    }
    items
}

/// Text of the section that starts at the heading `# <name>`.
fn section<'a>(doc: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("# {name}");
    let at = doc.find(&key)?;
    let body = &doc[at + key.len()..];
    let end = body
        .find("\n # ")
        .or_else(|| body.find("\n# "))
        .unwrap_or(body.len());
    Some(&body[..end])
}

/// Words that name a unit; a document that holds none names no unit.
const UNIT_WORDS: [&str; 16] = [
    "degC", "degF", " Pa", "psi", " kg", " lb", "J/kg", "Btu", " W", "m3", "kJ", "fraction",
    "km/h", "mph", "no unit", "in 1",
];

/// Accessors of the error type and of the batch plumbing: no physical quantity, so no unit or source.
const ACCESSORS: [&str; 4] = ["as_str", "kind", "input", "batch_kernel"];

/// Gaps of one Rust item: unit of each input and result, errors, source, example.
fn rust_gaps(it: &Item) -> Vec<String> {
    let mut g = Vec::new();
    let who = format!("{}::{}", it.file, it.name);
    if it.doc.trim().is_empty() {
        return vec![format!("{who}: no document")];
    }
    // A form (`_f32`, `_ratio`) links to its plain function and inherits its document; the
    // plain function is audited as its own item.
    if it.doc.contains("](super::") || it.doc.contains("](crate::") || it.doc.contains("[`super::")
    {
        if it.returns_result && section(&it.doc, "Errors").is_none() {
            g.push(format!("{who}: no errors"));
        }
        return g;
    }
    let has_unit_word = UNIT_WORDS.iter().any(|u| it.doc.contains(u));
    if it.inputs > 0 {
        match section(&it.doc, "Arguments") {
            Some(a) => {
                for b in a.lines().filter(|l| l.trim_start().starts_with("* `")) {
                    if !(b.contains(" in ") || b.contains("unit")) {
                        g.push(format!("{who}: no unit in `{}`", b.trim()));
                    }
                }
            }
            None if !has_unit_word => g.push(format!("{who}: no unit of an input")),
            None => {}
        }
    }
    if section(&it.doc, "Returns").is_none()
        && !has_unit_word
        && !ACCESSORS.contains(&it.name.as_str())
    {
        g.push(format!("{who}: no unit of the result"));
    }
    if it.returns_result && section(&it.doc, "Errors").is_none() {
        g.push(format!("{who}: no errors"));
    }
    if section(&it.doc, "Sources").is_none()
        && section(&it.doc, "References").is_none()
        && !ACCESSORS.contains(&it.name.as_str())
    {
        g.push(format!("{who}: no source"));
    }
    if !it.doc.contains("```") {
        g.push(format!("{who}: no example"));
    }
    g
}

const RUST_DIRS: [&str; 3] = ["src", "src/generated", "src/batch"];

fn all_rust_items() -> Option<Vec<Item>> {
    let mut all = Vec::new();
    for d in RUST_DIRS {
        for p in files_in(d, "rs") {
            let rel = p
                .strip_prefix(root())
                .ok()?
                .to_string_lossy()
                .replace('\\', "/");
            all.push(rust_items(&rel, &fs::read_to_string(&p).ok()?));
        }
    }
    Some(all.into_iter().flatten().collect())
}

/// Gaps of one C declaration comment: units, errors, source, example.
fn c_gaps(name: &str, comment: &str, header_has_codes: bool, example_found: bool) -> Vec<String> {
    let mut g = Vec::new();
    let io = comment
        .lines()
        .filter(|l| l.contains(" Input ") || l.contains(" Output "))
        .count();
    let unit = comment
        .lines()
        .filter(|l| l.contains(" Input ") || l.contains(" Output "))
        .filter(|l| !l.contains("unit "))
        .count();
    if io > 0 && unit > 0 {
        g.push(format!("{name}: no unit in {unit} input or output lines"));
    }
    if comment.trim().is_empty() {
        g.push(format!("{name}: no document"));
    }
    if !header_has_codes {
        g.push(format!("{name}: no errors (no return codes in the header)"));
    }
    if !comment.contains("Citation:") && !comment.contains("Source") {
        g.push(format!("{name}: no source"));
    }
    if !example_found {
        g.push(format!("{name}: no example"));
    }
    g
}

const HEADERS: [&str; 6] = [
    "ricemath_psychro.h",
    "ricemath_psychro_comfort.h",
    "ricemath_psychro_comfort_uncertain.h",
    "ricemath_psychro_forms.h",
    "ricemath_psychro_uncertain.h",
    "ricemath_psychro_whole_task.h",
];

/// (name, comment) of each declaration `rm_psychro_*(` with the comment block before it.
fn c_items(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if l.starts_with(' ')
            || l.starts_with('/')
            || l.starts_with('#')
            || !l.contains("rm_psychro_")
            || !l.contains('(')
        {
            continue;
        }
        let head = l.split('(').next().unwrap_or("");
        let name = head
            .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("")
            .to_string();
        let mut c = Vec::new();
        if i > 0 && lines[i - 1].trim_end().ends_with("*/") {
            let mut j = i - 1;
            while j > 0 && !lines[j].trim_start().starts_with("/*") {
                c.push(lines[j]);
                j -= 1;
            }
        }
        c.reverse();
        out.push((name, c.join("\n")));
    }
    out
}

/// Names of the findings: a gap is closed when its item is named in the finding.
fn finding_text_at(base: &Path) -> Option<String> {
    let path = base.join("docs/sverif/followups.md");
    match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

fn example_text() -> String {
    let mut s = String::new();
    for d in ["capi/examples", "tests/c", "docs"] {
        for ext in ["c", "h", "md"] {
            for p in files_in(d, ext) {
                if let Ok(t) = fs::read_to_string(&p) {
                    s.push_str(&t);
                }
            }
        }
    }
    s
}

#[test]
fn absent_findings_are_distinct_from_an_empty_register() {
    // The package retains tests/ but omits the repository's documentation tree.
    let package_root = root().join("tests");
    assert!(!package_root.join("docs/sverif/followups.md").exists());
    assert!(
        finding_text_at(&package_root).is_none(),
        "an absent findings register must skip the repository audit"
    );
}

#[test]
fn present_findings_are_read_without_changes() {
    let path = root().join("docs/sverif/followups.md");
    if !path.exists() {
        eprintln!("docs/sverif/followups.md is absent in the unpacked package: audit skipped");
        return;
    }
    let expected = fs::read_to_string(path).expect("read the repository findings register");
    assert_eq!(finding_text_at(&root()), Some(expected));
}

#[test]
fn item_without_unit_is_named_by_the_audit() {
    let it = Item {
        file: "src/x.rs".into(),
        name: "demo".into(),
        doc: "Demo.\n\n# Arguments\n\n* `t`: Temperature.\n\n# Returns\n\nA value in degC.\n"
            .into(),
        returns_result: false,
        inputs: 1,
    };
    let g = rust_gaps(&it);
    assert!(
        g.iter()
            .any(|m| m.contains("demo") && m.contains("no unit")),
        "{g:?}"
    );
    let ok = Item {
        doc: it.doc.replace("Temperature.", "Temperature, in degC."),
        ..it
    };
    assert!(!rust_gaps(&ok).iter().any(|m| m.contains("no unit")));
}

#[test]
fn c_item_without_unit_is_named_by_the_audit() {
    let c = " * Input t: Temperature.\n * Citation: x";
    let g = c_gaps("rm_psychro_demo", c, true, true);
    assert!(
        g.iter()
            .any(|m| m.contains("rm_psychro_demo") && m.contains("no unit")),
        "{g:?}"
    );
    let ok = c_gaps(
        "rm_psychro_demo",
        " * Input t: T; unit degC.\n * Citation: x",
        true,
        true,
    );
    assert!(ok.is_empty(), "{ok:?}");
}

#[test]
fn every_public_rust_item_has_its_documents_or_a_finding() {
    let Some(items) = all_rust_items() else {
        eprintln!("src/ is absent in the unpacked package: audit skipped");
        return;
    };
    assert!(
        items.len() > 100,
        "audit found {} public functions",
        items.len()
    );
    let Some(f) = finding_text_at(&root()) else {
        eprintln!("docs/sverif/followups.md is absent in the unpacked package: audit skipped");
        return;
    };
    let mut open = Vec::new();
    for it in &items {
        let g = rust_gaps(it);
        if !g.is_empty()
            && !f.contains(&format!("{}::{}", it.file, it.name))
            && !f.contains(&format!("`{}`", it.name))
        {
            open.extend(g);
        }
    }
    assert!(
        open.is_empty(),
        "{} gaps with no finding in docs/sverif/followups.md:\n{}",
        open.len(),
        open.join("\n")
    );
}

#[test]
fn every_c_header_item_has_its_documents_or_a_finding() {
    let mut total = 0;
    let ex = example_text();
    let Some(f) = finding_text_at(&root()) else {
        eprintln!("docs/sverif/followups.md is absent in the unpacked package: audit skipped");
        return;
    };
    let mut open = std::collections::BTreeMap::new();
    for h in HEADERS {
        let Some(text) = read(&format!("capi/generated/{h}")) else {
            eprintln!("{h} is absent in the unpacked package: audit skipped");
            continue;
        };
        let codes = text.contains("Return codes") || text.contains("Kinds:");
        for (name, comment) in c_items(&text) {
            total += 1;
            for m in c_gaps(&name, &comment, codes, ex.contains(&name)) {
                if !f.contains(&name) {
                    let cat = m.split_once(": ").map_or("", |x| x.1);
                    let cat = cat
                        .split(" (")
                        .next()
                        .unwrap_or("")
                        .split(" in ")
                        .next()
                        .unwrap_or("");
                    // A finding names a header and a kind of gap: `C-GAP <header> <kind>`.
                    let key = format!("C-GAP {h} {cat}");
                    if !f.contains(&key) {
                        open.insert(key.clone(), m.clone());
                    }
                }
            }
        }
    }
    assert!(total == 0 || total > 50, "audit found {total} C functions");
    let lines: Vec<String> = open
        .iter()
        .map(|(k, m)| format!("needs a line: {k} (first item: {m})"))
        .collect();
    assert!(
        open.is_empty(),
        "{} kinds of gap with no finding:\n{}",
        open.len(),
        lines.join("\n")
    );
}
