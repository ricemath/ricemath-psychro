//! Release text for users: the solver notes of the specs and the CHANGELOG row count.
use std::path::Path;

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

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The old note for implementers, built from parts so this file does not hold it.
fn implementer_phrase() -> String {
    ["may use", "any method"].join(" ")
}

#[test]
fn given_solver_specs_when_read_then_the_note_tells_users_what_the_function_does() {
    let mut solvers = 0;
    for entry in std::fs::read_dir(root().join("spec/psychro")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let spec: serde_yaml_ng::Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let Some(note) = spec["behaviour"]["solver"].as_str() else {
            continue;
        };
        solvers += 1;
        let name = path.display();
        assert!(
            !note.to_lowercase().contains(&implementer_phrase()),
            "{name}"
        );
        // Method, tolerance, how it ends, and the branch near 0 degC.
        for needed in [
            "bisection",
            "solver_tolerance",
            "always returns",
            "no_convergence",
            "Near 0 degC",
            "over ice below the triple point",
            "over water at and above it",
        ] {
            assert!(
                note.contains(needed),
                "{name}: solver note lacks {needed:?}"
            );
        }
    }
    assert_eq!(solvers, 10);
}

#[test]
fn given_spec_generator_when_read_then_it_writes_the_user_text() {
    let text = std::fs::read_to_string(root().join("tools/oracle/specgen.py")).unwrap();
    assert!(!text.contains(&implementer_phrase()));
    assert!(text.contains("The dew point is found by bisection"));
    assert!(text.contains("The wet bulb is found by bisection"));
}

#[test]
fn given_changelog_when_read_then_the_row_count_matches_the_readme() {
    let changelog = joined("CHANGELOG.md");
    let readme = std::fs::read_to_string(root().join("README.md")).unwrap();
    assert!(readme.contains("10,404 fixture rows"));
    assert!(changelog.contains("10,404 fixture"));
    assert!(!changelog.contains("10,300"));
}
