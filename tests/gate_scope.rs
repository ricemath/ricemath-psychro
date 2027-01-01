//! Given the gate of the repository, when `python3 -I tools/gate_scope.py --self-test` runs, then
//! it exits with 0 and prints `gate_scope self-test: ok`.
//! The self-test covers language prerequisites, Rust-only tests, language gate parts and lint
//! files, neutral pages, repository checks, and conservative fallback for unknown/core paths.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.exists() {
        eprintln!(
            "skipped: tools/gate_scope.py is not in this package (crate package has no tools/)"
        );
        return;
    }
    let python = Command::new("python3").arg("--version").output();
    if !matches!(python, Ok(ref out) if out.status.success()) {
        eprintln!("skipped: python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("python3 starts");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.contains("gate_scope self-test: ok"),
        "unexpected output: {stdout}"
    );
}

/// Given no review base, when the selector runs, then it requests the unchanged whole gate.
#[test]
fn merge_gate_without_review_base_stays_whole() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    let run = script.exists().then(|| {
        Command::new("python3")
            .arg("-I")
            .arg(&script)
            .arg("target/unused-scoped-gate.sh")
            .env_remove("SKYBUILD_REVIEW_BASE")
            .current_dir(root)
            .output()
    });
    if let Some(Ok(out)) = run {
        assert_eq!(out.status.code(), Some(3));
        assert_eq!(out.stdout, []);
        assert_eq!(out.stderr, []);
        assert!(!root.join("target/unused-scoped-gate.sh").exists());
    }
}
