//! The documents of the bulk statistics: the scenarios of
//! `tests/features/bulk_statistics_docs.feature`. The guide example is the file
//! `docs/guide/bulk-data-example.rs`; the test runs it and compares with the guide text.
use std::path::{Path, PathBuf};
use std::process::Command;

mod example {
    include!("../docs/guide/bulk-data-example.rs");
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap()
}

/// The text between a line that starts with `open` and the next line "```".
fn block<'a>(text: &'a str, open: &str) -> &'a str {
    let start = text.find(open).unwrap() + open.len();
    let end = text[start..].find("```").unwrap();
    &text[start..start + end]
}

fn run_check(facts: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_bulk_facts.py"))
        .arg("--facts")
        .arg(facts)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn guide_example_runs() {
    let guide = read("docs/guide/bulk-data.md");
    assert_eq!(
        block(&guide, "```rust\n"),
        read("docs/guide/bulk-data-example.rs"),
        "the guide shows the example file"
    );
    let shown = block(&guide, "Output:\n\n```text\n");
    assert_eq!(example::guide_output().unwrap(), shown);
}

#[test]
fn guide_has_all_parts() {
    let guide = read("docs/guide/bulk-data.md");
    for part in [
        "## One column",
        "## Failed rows",
        "## Chunks",
        "## Threads",
        "## Statistics",
    ] {
        assert!(guide.contains(part), "missing part {part}");
    }
    for statement in [
        "describe the results of the formula, not the uncertainty of the inputs",
        "A failed row is counted and left out",
        "A percentile from a histogram is a range between two bin edges",
    ] {
        assert!(guide.contains(statement), "missing statement {statement}");
    }
}

#[test]
fn facts_agree_with_the_code() {
    let (ok, message) = run_check(&root().join("docs/bulk-facts.json"));
    assert!(ok, "{message}");
}

#[test]
fn wrong_count_fails_the_check() {
    let mut facts: serde_json::Value = serde_json::from_str(&read("docs/bulk-facts.json")).unwrap();
    let real = facts["functions"].as_u64().unwrap();
    facts["functions"] = serde_json::json!(real + 1);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let copy = dir.join("bulk-facts-wrong-count.json");
    std::fs::write(&copy, facts.to_string()).unwrap();
    let (ok, message) = run_check(&copy);
    assert!(!ok);
    assert!(
        message.contains(&format!("expected {real}, found {}", real + 1)),
        "{message}"
    );
}

#[test]
fn measured_entries_are_complete() {
    let text = read("docs/bulk-facts.json");
    let facts: serde_json::Value = serde_json::from_str(&text).unwrap();
    let measured = facts["measured"].as_array().unwrap();
    assert!(!measured.is_empty());
    for entry in measured {
        assert!(entry["function"].as_str().is_some_and(|f| !f.is_empty()));
        assert!(entry["rows"].as_u64().unwrap() > 0);
        assert!(entry["loop_ns_per_row"].as_f64().unwrap() > 0.0);
        assert!(entry["bulk_ns_per_row"].as_f64().unwrap() > 0.0);
        for key in ["machine", "host", "hostname", "cpu"] {
            assert!(entry.get(key).is_none(), "machine field {key}");
        }
    }
    assert!(facts.get("machine").is_none());
}

#[test]
fn each_function_shows_its_sources() {
    let pages = read("docs/pages/functions.md");
    assert!(pages.contains("Sources: Welford, B. P. (1962)"));
    assert!(pages.contains("Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983)"));
    let spec: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&read("spec/bulk/values_stats.yaml")).unwrap();
    let citations = spec["citations"].as_sequence().unwrap();
    assert_eq!(citations.len(), 2);
    for c in citations {
        assert!(c["locator"].as_str().is_some() && c["read"].as_str().is_some());
    }
    let batch = read("src/batch.rs");
    assert!(batch.matches("# References").count() >= 1);
}

#[test]
fn user_pages_describe_the_statistics() {
    for page in [
        "README.md",
        "CHANGELOG.md",
        "docs/c-api.md",
        "docs/python.md",
        "python/README.md",
    ] {
        let text = read(page);
        assert!(
            text.contains("_stats") || text.contains("summary=True"),
            "{page} does not describe the statistics"
        );
    }
}
