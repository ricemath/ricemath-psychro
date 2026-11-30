//! The hand-typed and generated sources that carry the argument order of each function agree
//! with the specs (finding J9 of `docs/psy-8-review.md`): the Rust functions, the Python
//! binding (`generated.rs`, `_core.pyi`, the PsychroLib-name shim) and the wasm table.
//!
//! This is a static check by text. It lives here and not in the crate tests because the crate
//! file holds neither `python/` nor `wasm/`.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    let p = root().join(rel);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()))
}

/// The text between the `(` that follows `head` and its closing `)`.
fn args_after<'a>(text: &'a str, head: &str) -> Option<&'a str> {
    let at = text.find(head)? + head.len();
    let rest = &text[at..];
    let mut depth = 1;
    for (i, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&rest[..i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Names of the parameters written as `name: type` (the `py: Python<'_>` one is dropped).
fn typed_names(args: &str, ty: &str) -> Vec<String> {
    args.split(',')
        .filter_map(|p| {
            let (n, t) = p.split_once(':')?;
            (t.trim() == ty).then(|| n.trim().to_string())
        })
        .collect()
}

fn plain_names(args: &str) -> Vec<String> {
    args.split(',')
        .map(|a| a.trim().to_string())
        .filter(|a| !a.is_empty())
        .collect()
}

fn strings_in(block: &str) -> Vec<String> {
    block
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

#[test]
fn rust_python_and_wasm_sources_follow_the_specs() {
    let generated = read("python/src/generated.rs");
    let pyi = read("python/py/ricemath/thermo/_core.pyi");
    let shim = read("python/py/ricemath/thermo/psychro/psychrolib.py");
    let table = read("wasm/src/table.rs");
    let rust = [("si", read("src/si.rs")), ("ip", read("src/ip.rs"))];
    let mut problems: Vec<String> = Vec::new();
    let (mut variants_checked, mut specs) = (0, 0);

    let mut files: Vec<PathBuf> = fs::read_dir(root().join("spec/psychro"))
        .expect("spec dir")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    files.sort();
    let table_entries: Vec<&str> = table.split("Entry {").skip(1).collect();

    for path in files {
        let text = fs::read_to_string(&path).expect("spec");
        let spec: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).expect("yaml");
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        specs += 1;
        let single = spec.get("single_variant").is_some();
        let bundle = spec["class"].as_str() == Some("bundle");

        let names = |v: &serde_yaml_ng::Value, key: &str| -> Vec<String> {
            v[key]
                .as_sequence()
                .expect("list")
                .iter()
                .map(|i| i["name"].as_str().expect("name").to_string())
                .collect()
        };
        let mut present = Vec::new();
        for u in ["si", "ip"] {
            let Some(v) = spec["variants"].get(u) else {
                continue;
            };
            present.push(u);
            variants_checked += 1;
            let inputs = names(v, "inputs");
            let outputs = names(v, "outputs");
            let src = &rust.iter().find(|(k, _)| *k == u).unwrap().1;

            // 1. the Rust function
            match args_after(src, &format!("pub fn {name}(")) {
                None => problems.push(format!("{name} {u}: no Rust function")),
                Some(a) if typed_names(a, "f64") != inputs => problems.push(format!(
                    "{name} {u}: Rust parameters {:?}, spec {inputs:?}",
                    typed_names(a, "f64")
                )),
                _ => {}
            }
            // 2. generated.rs: the parameters, the call, the registration
            let head = format!("fn {u}_{name}(py: Python<'_>, ");
            match args_after(&generated, &head) {
                None => problems.push(format!("{name} {u}: no generated.rs function")),
                Some(a) => {
                    if typed_names(a, "f64") != inputs {
                        problems.push(format!("{name} {u}: generated.rs parameters {a}"));
                    }
                }
            }
            let at = generated.find(&format!("fn {u}_{name}(")).unwrap_or(0);
            match args_after(&generated[at..], &format!("{u}::{name}(")) {
                Some(a) if plain_names(a) == inputs => {}
                other => problems.push(format!("{name} {u}: generated.rs call {other:?}")),
            }
            if !generated.contains(&format!("wrap_pyfunction!({u}_{name}, m)")) {
                problems.push(format!("{name} {u}: not registered in generated.rs"));
            }
            // 3. the stub file
            match args_after(&pyi, &format!("def {u}_{name}(")) {
                Some(a) if typed_names(a, "float") == inputs => {}
                other => problems.push(format!("{name} {u}: _core.pyi {other:?}")),
            }
            // 4. the shim of PsychroLib names
            if !single {
                let call = format!("_{u}.{name}(");
                match args_after(&shim, &call) {
                    Some(a) if plain_names(a) == inputs => {}
                    other => problems.push(format!("{name} {u}: shim call {other:?}")),
                }
            }
            // 5. the wasm table
            let entry = table_entries
                .iter()
                .find(|e| e.contains(&format!("name: \"{name}\",")));
            match entry {
                None => problems.push(format!("{name}: no wasm table entry")),
                Some(e) => {
                    let ins = e
                        .split("inputs: &[")
                        .nth(1)
                        .and_then(|r| r.split(']').next())
                        .map(strings_in)
                        .unwrap_or_default();
                    if ins != inputs {
                        problems.push(format!("{name} {u}: wasm inputs {ins:?}"));
                    }
                    if !bundle {
                        let outs = e
                            .split("outputs: &[")
                            .nth(1)
                            .and_then(|r| r.split(']').next())
                            .map(strings_in)
                            .unwrap_or_default();
                        if outs != outputs {
                            problems.push(format!("{name} {u}: wasm outputs {outs:?}"));
                        }
                    }
                    let want: Vec<String> = (0..inputs.len()).map(|k| format!("a[{k}]")).collect();
                    match args_after(e, &format!("{u}::{name}(")) {
                        Some(a) if plain_names(a) == want => {}
                        other => problems.push(format!("{name} {u}: wasm call {other:?}")),
                    }
                    // Check the f32 delegate independently of the native/wasm table replay.
                    match args_after(e, &format!("{u}32::{name}(")) {
                        Some(a) if plain_names(a) == want => {}
                        other => problems.push(format!("{name} {u}: wasm f32 call {other:?}")),
                    }
                }
            }
        }
        // a variant that the spec lacks must not be in the wasm table or the binding
        for u in ["si", "ip"] {
            if present.contains(&u) {
                continue;
            }
            if generated.contains(&format!("fn {u}_{name}(")) {
                problems.push(format!("{name} {u}: in generated.rs, not in the spec"));
            }
            if let Some(e) = table_entries
                .iter()
                .find(|e| e.contains(&format!("name: \"{name}\",")))
                && e.contains(&format!("{u}: Some"))
            {
                problems.push(format!("{name} {u}: in the wasm table, not in the spec"));
            }
        }
    }
    assert_eq!(specs, 45);
    assert!(variants_checked > 80, "{variants_checked} variants checked");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// ---- J7: a gate step must not pass without having looked ---------------------------------------

/// The pyo3 check of `tools/gate.sh` piped `cargo tree` into `grep -q`. With `pipefail`, a `cargo
/// tree` that failed (or died of SIGPIPE when grep stopped at the first match) made the pipe
/// fail, so the `if` was false: the check passed although pyo3 might be in the tree or the tree
/// was never read. The gate reads the tree into a variable and checks that it has the crate.
#[test]
fn j7_the_gate_does_not_pipe_cargo_into_grep_q() {
    let gate = std::fs::read_to_string(root().join("tools/gate.sh")).expect("gate.sh");
    for (n, line) in gate.lines().enumerate() {
        let l = line.trim_start();
        if l.starts_with('#') {
            continue;
        }
        assert!(
            !(l.contains("cargo") && l.contains("| grep -q")),
            "tools/gate.sh line {}: cargo piped into grep -q: {line}",
            n + 1
        );
    }
    assert!(
        gate.contains("tree=$(cargo tree"),
        "the tree is read into a variable"
    );
}

// ---- J8: a count in the text must be the count that the generator wrote ------------------------

/// The README states the number of fixture rows. It is the `totals.rows` of `measurements.json`,
/// which the generator writes.
#[test]
fn the_readme_states_the_number_of_fixture_rows_that_the_generator_wrote() {
    let m: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&read("tests/fixtures/measurements.json")).expect("json");
    let rows = m["totals"]["rows"].as_u64().expect("rows");
    let shown = format!("{},{:03}", rows / 1000, rows % 1000);
    assert!(
        read("README.md").contains(&format!("- {shown} fixture rows")),
        "README.md does not say '{shown} fixture rows'"
    );
}

#[test]
fn the_gate_builds_no_example_for_the_microcontroller_target() {
    for line in read("tools/gate.sh").lines() {
        if line.contains("--target thumbv7em-none-eabihf") {
            for flag in ["--example", "--tests", "--all-targets"] {
                assert!(
                    !line.contains(flag),
                    "embedded build includes {flag}: {line}"
                );
            }
        }
    }
    assert!(
        !read("tools/no-std-check/Cargo.toml").contains("[dev-dependencies]"),
        "the embedded check crate must have no test dependencies"
    );
}
