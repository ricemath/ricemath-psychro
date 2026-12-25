//! Given workflow files, when `tools/check_action_pins.py` runs, then an unpinned `uses:` line
//! fails it and the repository workflows pass it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

const GOOD: &str = "jobs:\n  a:\n    steps:\n      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4\n";

fn check(dir: &Path, expected: bool) {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let result = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_action_pins.py"))
        .arg(dir)
        .status();
    let status = match result {
        Ok(status) => status,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert_eq!(status.success(), expected);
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
    check(&root.join(".github/workflows"), true);
}

#[test]
fn pinned_line_passes() {
    check(&scratch("good", GOOD), true);
}

#[test]
fn major_tag_fails() {
    check(
        &scratch("tag", "      - uses: actions/checkout@v4\n"),
        false,
    );
}

#[test]
fn short_hash_fails() {
    check(
        &scratch("short", "      - uses: actions/checkout@11d5960 # v4\n"),
        false,
    );
}

#[test]
fn missing_comment_fails() {
    let body = "      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262\n";
    check(&scratch("nocomment", body), false);
}

fn workflow(name: &str, template: bool) -> serde_yaml_ng::Value {
    let folder = if template {
        "docs/sources/ci-template"
    } else {
        ".github/workflows"
    };
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(folder)
        .join(name);
    serde_yaml_ng::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// The library adds the ARM64 Windows target and level builds to the template matrix.
fn keep_template_entries(
    actual: &serde_yaml_ng::Value,
    original: &serde_yaml_ng::Value,
    name: &str,
) {
    let ours = actual["strategy"]["matrix"]["include"]
        .as_sequence()
        .unwrap();
    for entry in original["strategy"]["matrix"]["include"]
        .as_sequence()
        .unwrap()
    {
        let found = ours.iter().any(|e| {
            e["level"].as_str() == Some("baseline")
                && entry.as_mapping().unwrap().iter().all(|(k, v)| e[k] == *v)
        });
        assert!(found, "{name}: template entry {entry:?} missing");
    }
}

#[test]
fn platform_templates_keep_matrices_and_library_values() {
    // Given the pinned templates, when adapted, then each platform matrix and trigger survives.
    for name in ["release-ci.yml", "wheels.yml", "c-release.yml"] {
        let actual = workflow(name, false);
        let template = workflow(name, true);
        assert_eq!(actual["on"], template["on"], "{name}: triggers");
        for (job, original) in template["jobs"].as_mapping().unwrap() {
            if name == "c-release.yml" && job.as_str() == Some("build") {
                keep_template_entries(&actual["jobs"][job], original, name);
            } else if job.as_str() != Some("publish") {
                assert_eq!(
                    actual["jobs"][job]["strategy"], original["strategy"],
                    "{name}: {job:?}"
                );
            }
        }
        for (key, value) in [
            ("LIB_CRATE", "ricemath-psychro"),
            ("LIB_CAPI_PACKAGE", "ricemath-psychro-capi"),
            ("LIB_CAPI_FILE", "ricemath_psychro_capi"),
            ("LIB_WASM_PACKAGE", "ricemath-psychro-wasm"),
            ("LIB_PYTHON_PACKAGE", "pyrmathpsychro"),
        ] {
            if !template["env"][key].is_null() || key == "LIB_CAPI_FILE" && name == "wheels.yml" {
                assert_eq!(actual["env"][key].as_str(), Some(value), "{name}: {key}");
            }
        }
        for (key, value) in template["env"].as_mapping().unwrap() {
            if !key.as_str().unwrap().starts_with("LIB_") {
                assert_eq!(&actual["env"][key], value, "{name}: {key:?}");
            }
        }
        let text = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(".github/workflows")
                .join(name),
        )
        .unwrap();
        assert!(!text.contains("capi/include"));
        assert!(!text.contains("ricemath-roots"));
        assert!(!text.contains("pyrmathroots"));
    }
    let publish = workflow("wheels.yml", false)["jobs"]["publish"].clone();
    assert_eq!(publish["name"].as_str(), Some("publish to PyPI"));
    assert_eq!(publish["environment"]["name"].as_str(), Some("pypi"));
    assert_eq!(
        publish["environment"]["url"].as_str(),
        Some("https://pypi.org/p/pyrmathpsychro")
    );
    assert_eq!(publish["permissions"]["id-token"].as_str(), Some("write"));
}

#[test]
fn wheel_replays_use_own_files_and_stage_both_layers() {
    // Given each build route, when a wheel is built and installed, then both layers replay own fixtures.
    let data = workflow("wheels.yml", false);
    let steps = data["jobs"]["wheels"]["steps"].as_sequence().unwrap();
    for name in [
        "Build and test the wheel in the image",
        "Test the wheel with the fixture replay",
    ] {
        let step = steps
            .iter()
            .find(|step| step["name"].as_str() == Some(name))
            .unwrap();
        let script = step["run"].as_str().unwrap();
        for file in [
            "python/tests/test_replay.py",
            "python/tests/test_batch.py",
            "python/pyo3/tests/test_call.py",
            "python/pyo3/tests/test_replay.py",
            "python/pyo3/tests/test_state.py",
            "python/pyo3/tests/test_batch.py",
            "python/pyo3/tests/test_wheel.py",
        ] {
            assert!(script.contains(file), "{name}: {file}");
            assert!(Path::new(env!("CARGO_MANIFEST_DIR")).join(file).is_file());
        }
        assert!(script.contains("RICEMATH_PSYCHRO_FIXTURE_BITS="));
        assert!(script.contains("RICEMATH_PSYCHRO_WHEEL="));
        assert!(script.contains("--example \"$LIB_REPLAY_EXAMPLE\""));
        assert!(!script.contains("catalog"));
    }
    for name in ["Build and test the wheel in the image", "Build the wheel"] {
        let step = steps
            .iter()
            .find(|step| step["name"].as_str() == Some(name))
            .unwrap();
        let script = step["run"].as_str().unwrap();
        assert!(
            script
                .find("cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                .unwrap()
                < script.find("maturin build").unwrap()
        );
        assert!(script.contains("python/$LIB_PYTHON_PACKAGE/_lib"));
    }
}

#[test]
fn workflows_have_local_jobs_and_portable_flags() {
    // Given every workflow, when its text is checked, then jobs are owned here and runners are current.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for file in fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if !matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("yml" | "yaml")
        ) {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(forbidden), "{}: {forbidden}", path.display());
        }
        for line in text.lines() {
            if line
                .trim_start()
                .trim_start_matches("- ")
                .starts_with("uses:")
            {
                assert!(
                    !line.contains("/.github/workflows/"),
                    "{}: {line}",
                    path.display()
                );
            }
        }
    }
}
