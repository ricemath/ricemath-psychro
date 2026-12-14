//! Checks of the C release workflow file and of the C API document.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test file: a panic is a failed check"
)]

use std::fs;

fn read(rel: &str) -> String {
    let path = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn workflow() -> String {
    read(".github/workflows/c-release.yml")
}

/// Return the lines of the `release` job (from `  release:` to the end).
fn release_job(text: &str) -> &str {
    let at = text.find("\n  release:\n").expect("release job");
    &text[at..]
}

fn check_triggers(text: &str) {
    assert!(text.contains("tags: ['v*', 'c-v*']"), "tag triggers");
    assert!(
        text.contains("workflow_dispatch:"),
        "workflow_dispatch trigger"
    );
}

fn check_pins(text: &str) {
    let mut count = 0;
    for line in text.lines() {
        if let Some(rest) = line
            .trim_start()
            .strip_prefix("- uses:")
            .or_else(|| line.trim_start().strip_prefix("uses:"))
        {
            let spec = rest.split_whitespace().next().unwrap();
            let sha = spec.split('@').nth(1).unwrap_or("");
            assert!(
                sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
                "unpinned action: {line}"
            );
            count += 1;
        }
    }
    assert!(count >= 3, "too few uses lines");
}

fn check_release_gate(text: &str) {
    let job = release_job(text);
    let if_line = job
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .expect("release job has an if line");
    assert!(
        if_line.contains("github.event_name == 'push'"),
        "release gate"
    );
    assert!(if_line.contains("refs/tags/v") && if_line.contains("refs/tags/c-v"));
    assert!(!if_line.contains("workflow_dispatch"));
}

#[test]
fn workflow_triggers() {
    check_triggers(&workflow());
}

#[test]
fn workflow_actions_are_pinned() {
    check_pins(&workflow());
}

#[test]
fn workflow_has_all_targets_and_checksums() {
    let text = workflow();
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        assert!(text.contains(&format!("target: {t}")), "missing target {t}");
    }
    assert!(text.contains("SHA256SUMS.txt"));
    assert!(text.contains("permissions:\n  contents: read"));
}

#[test]
fn release_job_runs_only_on_tag_push() {
    check_release_gate(&workflow());
}

#[test]
fn check_fails_when_release_can_run_on_dispatch() {
    let bad = workflow().replace("github.event_name == 'push' && ", "");
    assert!(std::panic::catch_unwind(|| check_release_gate(&bad)).is_err());
}

#[test]
fn check_fails_when_a_pin_is_removed() {
    let bad = workflow().replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(std::panic::catch_unwind(|| check_pins(&bad)).is_err());
}

#[test]
fn doc_has_prebuilt_archives_section() {
    let doc = read("docs/c-api.md");
    assert!(doc.contains("## Prebuilt archives"));
    assert!(doc.contains("https://github.com/ricemath/ricemath-psychro/releases"));
    assert!(doc.contains("ricemath-psychro-capi-<version>-<target>"));
    assert!(doc.contains("sha256sum -c SHA256SUMS.txt"));
}
