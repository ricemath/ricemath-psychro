//! Release workflows: each program a job calls is installed in that job, and each `$LIB_` name is defined.
use std::collections::BTreeSet;
use std::path::Path;

fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut out = Vec::new();
    // The packaged crate has no .github folder: nothing to check there.
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, std::fs::read_to_string(&path).unwrap()));
        }
    }
    out.sort();
    out
}

/// Split a workflow into (job name, job text) at the two-space job keys.
fn jobs(text: &str) -> Vec<(String, String)> {
    let body = text.split_once("\njobs:\n").map_or("", |(_, b)| b);
    let mut out: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        let is_key =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names_used(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(pos) = text[i..].find("LIB_") {
        let start = i + pos;
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let mut end = start;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end].is_ascii_digit()
                || bytes[end] == b'_')
        {
            end += 1;
        }
        if before_ok {
            found.insert(text[start..end].to_string());
        }
        i = end;
    }
    found
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    lib_names_used(text)
        .into_iter()
        .filter(|n| {
            !text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{n}:")))
        })
        .collect()
}

fn first_index(job: &str, needle: &str) -> Option<usize> {
    job.find(needle)
}

fn missing_installs(job: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let mut need_before = |call: &str, install: &[&str], what: &str| {
        if let Some(c) = first_index(job, call) {
            let ok = install
                .iter()
                .all(|i| first_index(job, i).is_some_and(|p| p < c));
            if !ok {
                bad.push(what.to_string());
            }
        }
    };
    need_before(
        "cpanm --",
        &["apt-get install -y cpanminus", "PERL5LIB="],
        "cpanm",
    );
    // A pytest call needs an install of pytest earlier in the job.
    need_before("-m pytest", &["pytest\n", "install"], "pytest");
    for tool in ["javac ", "java --", "mvn "] {
        need_before(tool, &["actions/setup-java@"], "setup-java");
    }
    bad
}

#[test]
fn given_each_workflow_when_read_then_every_lib_name_used_is_defined() {
    for (name, text) in workflows() {
        let bad = undefined_lib_names(&text);
        assert!(bad.is_empty(), "{name} uses undefined {bad:?}");
    }
}

#[test]
fn given_a_workflow_with_an_undefined_lib_name_when_checked_then_it_fails_and_names_it() {
    let text = "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

#[test]
fn given_each_job_when_read_then_its_programs_are_installed_before_the_first_call() {
    for (name, text) in workflows() {
        for (job, body) in jobs(&text) {
            let bad = missing_installs(&body);
            assert!(
                bad.is_empty(),
                "{name} job {job} lacks an earlier install: {bad:?}"
            );
        }
    }
}

#[test]
fn given_a_job_that_calls_cpanm_without_install_when_checked_then_it_is_reported() {
    assert_eq!(
        missing_installs("run: cpanm --notest X\n"),
        vec!["cpanm".to_string()]
    );
    assert_eq!(
        missing_installs("run: mvn -B deploy\n"),
        vec!["setup-java".to_string()]
    );
}

#[test]
fn given_the_maven_workflow_when_read_then_it_uses_only_the_setup_java_home() {
    let Ok(text) = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/maven.yml"),
    ) else {
        return;
    };
    assert!(!text.contains("JAVA_HOME_"));
    assert!(text.contains("distribution: temurin"));
}

#[test]
fn given_the_c_release_workflow_when_read_then_target_is_made_before_cpu_level() {
    let Ok(text) = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/c-release.yml"),
    ) else {
        return;
    };
    let mk = text.find("mkdir -p target\n").expect("mkdir");
    assert!(mk < text.find("-o target/cpu-level").unwrap());
}
