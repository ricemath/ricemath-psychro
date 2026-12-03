//! Given workflow files, when `tools/check_action_pins.py` runs, then an unpinned `uses:` line
//! fails it and the repository workflows pass it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const GOOD: &str = "jobs:\n  a:\n    steps:\n      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4\n";

fn run(dir: &Path) -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_action_pins.py"))
        .arg(dir)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn scratch(name: &str, body: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("psychro-pins-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("w.yml"), body).unwrap();
    dir
}

#[test]
fn repository_workflows_are_pinned() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(run(&root.join(".github/workflows")));
}

#[test]
fn pinned_line_passes() {
    assert!(run(&scratch("good", GOOD)));
}

#[test]
fn major_tag_fails() {
    assert!(!run(&scratch("tag", "      - uses: actions/checkout@v4\n")));
}

#[test]
fn short_hash_fails() {
    assert!(!run(&scratch(
        "short",
        "      - uses: actions/checkout@11d5960 # v4\n"
    )));
}

#[test]
fn missing_comment_fails() {
    let body = "      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262\n";
    assert!(!run(&scratch("nocomment", body)));
}
