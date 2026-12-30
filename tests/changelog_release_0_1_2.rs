//! CHANGELOG.md: the released section of version 0.1.2 and one Unreleased heading.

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

fn changelog() -> String {
    joined("CHANGELOG.md")
}

#[test]
fn given_changelog_when_read_then_python_0_1_2_heading_has_its_entries() {
    let text = changelog();
    let heading = "## Python package 0.1.2 - 2026-12-14";
    assert_eq!(text.matches(heading).count(), 1);
    let start = text.find(heading).unwrap();
    let section = &text[start..];
    let end = section[heading.len()..]
        .find("\n## ")
        .map_or(section.len(), |i| i + heading.len());
    let body = &section[..end];
    assert!(body.contains("- New pages. Each function has a section in plain words"));
    assert!(body.contains("- No change to the functions or their results."));
}

#[test]
fn given_changelog_when_read_then_other_0_1_2_dates_are_in_the_section() {
    let text = changelog();
    let start = text.find("## Python package 0.1.2 - 2026-12-14").unwrap();
    let after = &text[start..];
    let end = after[3..].find("\n## ").map_or(after.len(), |i| i + 3);
    let section = &after[..end];
    assert!(section.contains("- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17"));
    assert!(section.contains("- Go 0.1.2: 2026-12-17"));
    assert!(section.contains("- C library archives 0.1.2: 2026-12-24"));
}

#[test]
fn given_changelog_when_read_then_released_section_is_before_python_0_1_1() {
    let text = changelog();
    let released = text.find("## Python package 0.1.2 - 2026-12-14").unwrap();
    let unreleased = text.find("## Unreleased").unwrap();
    let py_011 = text.find("## Python package 0.1.1 - 2026-12-13").unwrap();
    assert!(unreleased < released);
    assert!(released < py_011);
}

#[test]
fn given_changelog_when_read_then_there_is_one_unreleased_heading() {
    let text = changelog();
    let count = text.lines().filter(|l| l.trim() == "## Unreleased").count();
    assert_eq!(count, 1);
}
