//! Public documentation wording and its gate guard.
use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

#[cfg(unix)]
fn check(root: &Path) -> std::process::Output {
    Command::new("bash")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/lint/check_user_text.sh"
        ))
        .arg(root)
        .output()
        .unwrap()
}

#[cfg(unix)]
#[test]
fn given_public_text_when_checked_then_implementer_phrases_are_rejected() {
    if !tool_present("bash", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/user-text-test")
        .join(std::process::id().to_string());
    for dir in [
        "src",
        "spec/psychro",
        "tools/oracle",
        "site/functions",
        "capi/generated",
        "wasm/js",
        "docs/spec",
        "docs/oracle",
    ] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let first = ["may use", "any method"].join(" ");
    let second = ["the implementation", "must"].join(" ");
    // Given author notes in specs and their generators, when checked, then they are exempt.
    for path in ["spec/psychro/example.yaml", "tools/oracle/specgen.py"] {
        std::fs::write(root.join(path), format!("{first}\n{second}\n")).unwrap();
    }
    assert!(check(&root).status.success());

    // Given each phrase on a public surface, when checked, then the guard names the file.
    for (path, phrase) in [
        ("src/example.rs", first.clone()),
        ("site/functions/example.html", second.clone()),
        ("capi/generated/example.h", first.clone()),
        ("wasm/js/example.d.ts", second.clone()),
        ("docs/spec/example.md", first.clone()),
        ("docs/oracle/example.md", second),
        ("README.md", first.to_uppercase()),
        ("src/example.rs", first.replace(' ', "\t")),
    ] {
        std::fs::write(root.join(path), phrase).unwrap();
        let output = check(&root);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8(output.stdout).unwrap().contains(path));
        std::fs::write(root.join(path), "Results meet the documented accuracy.").unwrap();
    }
    // Given user-facing result descriptions, when checked, then the guard passes.
    assert!(check(&root).status.success());
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn given_repository_docs_when_checked_then_public_text_passes() {
    if !tool_present("bash", "--version") {
        return;
    }
    assert!(
        check(Path::new(env!("CARGO_MANIFEST_DIR")))
            .status
            .success()
    );
}

#[test]
fn given_solver_pages_when_rendered_then_users_get_accuracy_and_termination() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut solvers = 0;
    for entry in std::fs::read_dir(root.join("spec/psychro")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let spec: serde_yaml_ng::Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        if spec["behaviour"]["solver"].is_null() {
            continue;
        }
        solvers += 1;
        let name = path.file_stem().unwrap().to_str().unwrap();
        let page =
            std::fs::read_to_string(root.join(format!("site/functions/{name}.html"))).unwrap();
        assert!(page.contains("within the solver tolerance shown below of the exact solution"));
        assert!(page.contains("The calculation always terminates."));
        assert!(page.contains("<dt>Solver tolerance</dt>"));
        assert!(page.contains("<dt>Solver tolerance unit</dt>"));
        assert!(page.contains("<dt>No convergence</dt>"));
    }
    assert!(solvers > 0);
}
