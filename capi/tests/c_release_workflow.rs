//! Checks of the C release workflow file and of the C API document.

use std::fs;

type Check = Result<(), String>;

fn read(rel: &str) -> Result<String, String> {
    let path = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), rel);
    fs::read_to_string(&path).map_err(|e| format!("cannot read {path}: {e}"))
}

fn need(ok: bool, msg: &str) -> Check {
    if ok { Ok(()) } else { Err(msg.to_string()) }
}

fn check_triggers(text: &str) -> Check {
    need(text.contains("tags: ['v*', 'c-v*']"), "tag triggers")?;
    need(
        text.contains("workflow_dispatch:"),
        "workflow_dispatch trigger",
    )
}

fn check_pins(text: &str) -> Check {
    let mut count = 0;
    for line in text.lines() {
        let t = line.trim_start();
        let Some(rest) = t
            .strip_prefix("- uses:")
            .or_else(|| t.strip_prefix("uses:"))
        else {
            continue;
        };
        let spec = rest.split_whitespace().next().unwrap_or("");
        let sha = spec.split('@').nth(1).unwrap_or("");
        need(
            sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
            &format!("unpinned action: {line}"),
        )?;
        count += 1;
    }
    need(count >= 3, "too few uses lines")
}

fn check_targets(text: &str) -> Check {
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        need(
            text.contains(&format!("target: {t}")),
            &format!("missing target {t}"),
        )?;
    }
    need(text.contains("SHA256SUMS.txt"), "no SHA256SUMS.txt")?;
    need(
        text.contains("permissions:\n  contents: read"),
        "top-level permissions",
    )
}

fn check_release_gate(text: &str) -> Check {
    let at = text.find("\n  release:\n").ok_or("no release job")?;
    let job = &text[at..];
    let if_line = job
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if line")?;
    need(
        if_line.contains("github.event_name == 'push'"),
        "release gate",
    )?;
    need(
        if_line.contains("refs/tags/v") && if_line.contains("refs/tags/c-v"),
        "release tag gate",
    )?;
    need(!if_line.contains("workflow_dispatch"), "dispatch in gate")
}

#[test]
fn workflow_passes_every_check() -> Check {
    let text = read(".github/workflows/c-release.yml")?;
    check_triggers(&text)?;
    check_pins(&text)?;
    check_targets(&text)?;
    check_release_gate(&text)
}

#[test]
fn check_fails_when_release_can_run_on_dispatch() -> Check {
    let bad =
        read(".github/workflows/c-release.yml")?.replace("github.event_name == 'push' && ", "");
    need(check_release_gate(&bad).is_err(), "gate check did not fail")
}

#[test]
fn check_fails_when_a_pin_is_removed() -> Check {
    let bad = read(".github/workflows/c-release.yml")?.replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    need(check_pins(&bad).is_err(), "pin check did not fail")
}

#[test]
fn doc_has_prebuilt_archives_section() -> Check {
    let doc = read("docs/c-api.md")?;
    need(doc.contains("## Prebuilt archives"), "section")?;
    need(
        doc.contains("https://github.com/ricemath/ricemath-psychro/releases"),
        "url",
    )?;
    need(
        doc.contains("ricemath-psychro-capi-<version>-<target>"),
        "naming",
    )?;
    need(doc.contains("sha256sum -c SHA256SUMS.txt"), "verify")
}
