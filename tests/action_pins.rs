//! Given workflow files, when `tools/check_action_pins.py` runs, then an unpinned `uses:` line
//! fails it and the repository workflows pass it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const GOOD: &str = "jobs:\n  a:\n    steps:\n      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4\n";

fn check(dir: &Path, expected: bool) {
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

#[test]
fn platform_templates_keep_matrices_and_library_values() {
    // Given the pinned templates, when adapted, then each platform matrix and trigger survives.
    for name in ["release-ci.yml", "wheels.yml", "c-release.yml"] {
        let actual = workflow(name, false);
        let template = workflow(name, true);
        assert_eq!(actual["on"], template["on"], "{name}: triggers");
        for (job, original) in template["jobs"].as_mapping().unwrap() {
            if job.as_str() != Some("publish") {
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

#[test]
fn maven_builds_and_replays_each_c_release_host_before_tag_publication() {
    // Given the Maven workflow, when read, then native builds and jar replays cover every C host.
    let data = workflow("maven.yml", false);
    assert_eq!(data["on"]["push"]["tags"][0].as_str(), Some("v*"));
    assert!(data["on"].get("workflow_dispatch").is_some());
    assert_eq!(data["on"].as_mapping().unwrap().len(), 2);
    assert_eq!(data["permissions"]["contents"].as_str(), Some("read"));
    let c = workflow("c-release.yml", false);
    let hosts = c["jobs"]["build"]["strategy"]["matrix"]["include"]
        .as_sequence()
        .unwrap();
    let native = &data["jobs"]["native"];
    let builds = native["strategy"]["matrix"]["include"]
        .as_sequence()
        .unwrap();
    let replay = &data["jobs"]["replay"];
    let replays = replay["strategy"]["matrix"]["include"]
        .as_sequence()
        .unwrap();
    assert_eq!(hosts.len(), builds.len());
    assert_eq!(hosts.len(), replays.len());
    for host in hosts {
        assert!(
            builds
                .iter()
                .any(|build| { build["os"] == host["os"] && build["target"] == host["target"] })
        );
        assert!(replays.iter().any(|row| row["os"] == host["os"]));
    }
    assert_eq!(data["jobs"]["package"]["needs"].as_str(), Some("native"));
    assert_eq!(replay["needs"].as_str(), Some("package"));
}

#[test]
fn maven_publication_requires_tag_environment_and_all_platform_replays() {
    // Given a manual run or an untested jar, when publication is considered, then deployment is gated.
    let data = workflow("maven.yml", false);
    let publish = &data["jobs"]["publish"];
    assert_eq!(
        publish["if"].as_str(),
        Some("github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert_eq!(publish["environment"].as_str(), Some("maven-central"));
    assert_eq!(publish["needs"][0].as_str(), Some("package"));
    assert_eq!(publish["needs"][1].as_str(), Some("replay"));
    let steps = publish["steps"].as_sequence().unwrap();
    let deploy = steps
        .iter()
        .find(|step| {
            step["run"]
                .as_str()
                .is_some_and(|run| run.contains(" deploy"))
        })
        .unwrap();
    assert_eq!(
        deploy["if"].as_str(),
        Some("steps.central.outputs.exists == 'false'")
    );
    for secret in [
        "MAVEN_CENTRAL_USERNAME",
        "MAVEN_CENTRAL_PASSWORD",
        "MAVEN_GPG_PRIVATE_KEY",
        "MAVEN_GPG_PASSPHRASE",
    ] {
        assert_eq!(
            deploy["env"][secret].as_str(),
            Some(format!("${{{{ secrets.{secret} }}}}").as_str())
        );
    }
    for (name, job) in data["jobs"].as_mapping().unwrap() {
        assert!(job.get("uses").is_none(), "no external workflow: {name:?}");
        for step in job["steps"].as_sequence().unwrap() {
            if let Some(script) = step["run"].as_str() {
                assert!(name.as_str() == Some("publish") || !script.contains(" deploy"));
            }
            if let Some(action) = step["uses"].as_str() {
                assert!(!action.starts_with("ricemath/"));
                assert!(!action.contains("/.github/workflows/"));
            }
        }
    }
}
