//! The user pages and `docs/pages/functions.md` name each comfort and air process function.
//!
//! The function list is read from the C header at run time; it is not stored in a file.

mod tool_present;
use tool_present::tool_present;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    if rel == "CHANGELOG.md" {
        return joined(rel);
    }
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The text of a joined file, made at run time by `tools/parts.py` (the file may not exist yet).
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

type NameFmt = fn(&str) -> String;

/// Short names (without `rm_psychro_`) of the functions that the header declares.
fn header_functions() -> Vec<String> {
    let text = read("capi/generated/ricemath_psychro_comfort.h");
    let mut found = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("int32_t rm_psychro_") {
            if let Some(end) = rest.find('(') {
                found.push(rest[..end].to_string());
            }
        }
    }
    found
}

fn base_name(short: &str) -> &str {
    for suffix in ["_f32", "_si", "_ip"] {
        if let Some(b) = short.strip_suffix(suffix) {
            return b;
        }
    }
    short
}

fn pascal(short: &str) -> String {
    short
        .split('_')
        .map(|p| {
            if p == "f32" {
                "F32".to_string()
            } else {
                let mut c = p.chars();
                c.next()
                    .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            }
        })
        .collect()
}

fn camel(short: &str) -> String {
    let p = pascal(short);
    p[..1].to_lowercase() + &p[1..]
}

#[test]
fn header_lists_44_functions() {
    assert_eq!(header_functions().len(), 44);
}

#[test]
fn functions_md_names_every_function() {
    let page = read("docs/pages/functions.md");
    for f in header_functions() {
        let b = base_name(&f);
        assert!(
            page.contains(&format!("### {b}\n")),
            "functions.md has no section for {b}"
        );
    }
}

#[test]
fn user_pages_name_every_function() {
    let pages: [(&str, NameFmt); 8] = [
        ("python/README.md", |s| {
            format!("pyrmathpsychro.comfort.{s}")
        }),
        ("csharp/README.md", |s| format!("Comfort.{}", pascal(s))),
        ("java/README.md", |s| format!("Comfort.{}", camel(s))),
        ("perl/README.md", |s| format!("Comfort::{s}")),
        ("r/README.md", |s| format!("`{s}`")),
        ("fortran/README.md", |s| format!("psychro_{s}")),
        ("cobol/README.md", |s| format!("`{s}`")),
        ("docs/matlab.md", |s| format!("ricemath.psychro.{s}(")),
    ];
    for (rel, fmt) in pages {
        let page = read(rel);
        for f in header_functions() {
            let name = fmt(&f);
            assert!(page.contains(&name), "{rel} does not name {name}");
        }
    }
}

#[test]
fn page_generator_is_stable() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gen_comfort_pages.py", "--check"])
        .current_dir(root())
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn changelog_has_an_entry() {
    let text = read("CHANGELOG.md");
    assert!(text.contains("user pages") && text.contains("comfort and air process"));
}

#[test]
fn fixed_rules_hold() {
    let start = Instant::now();
    let _ = header_functions();
    assert!(start.elapsed().as_secs() < 60);
    // No state file: the function list is read from the header, not from a stored list.
    assert!(!root().join("tools/comfort_functions.txt").exists());
}
