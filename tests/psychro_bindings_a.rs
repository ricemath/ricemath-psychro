//! Bindings A: the C header lists the comfort and air process functions; Python (ctypes and
//! pyo3), C#, Java and Perl each bind every one. The list is read from the header at run time.

mod tool_present;
use tool_present::tool_present;

use std::fs;
use std::process::Command;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

fn header_functions() -> Vec<String> {
    let text = read("capi/generated/ricemath_psychro_comfort.h");
    let mut names = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("int32_t rm_psychro_") {
            let name = rest.split('(').next().unwrap();
            names.push(name.to_string());
        }
    }
    names
}

fn missing(file: &str, key: impl Fn(&str) -> String) -> Vec<String> {
    let text = read(file);
    header_functions()
        .into_iter()
        .filter(|n| !text.contains(&key(n)))
        .collect()
}

#[test]
fn header_lists_functions() {
    assert!(header_functions().len() >= 40);
}

#[test]
fn python_binds_every_function() {
    let m = missing("python/pyrmathpsychro/comfort.py", ToString::to_string);
    assert_eq!(m, Vec::<String>::new());
    let keep = read("python/pyo3/src/keep.rs");
    for n in header_functions() {
        assert!(
            keep.contains(&format!("rm_psychro_{n} as")),
            "pyo3 keep: {n}"
        );
    }
}

#[test]
fn csharp_binds_every_function() {
    let m = missing("csharp/src/Comfort.g.cs", |n| format!("rm_psychro_{n}\""));
    assert!(m.is_empty(), "{m:?}");
}

#[test]
fn java_binds_every_function() {
    let m = missing(
        "java/src/main/java/com/ricemath/psychro/Comfort.java",
        |n| format!("\"rm_psychro_{n}\""),
    );
    assert!(m.is_empty(), "{m:?}");
}

#[test]
fn perl_binds_every_function() {
    let m = missing("perl/lib/Math/RiceMath/Psychro/Comfort.pm", |n| {
        n.to_string()
    });
    assert!(m.is_empty(), "{m:?}");
}

#[test]
fn replay_tests_use_reference_rows() {
    for (f, k) in [
        (
            "python/tests/test_comfort.py",
            "tests/fixtures/comfort/comfort.tsv",
        ),
        (
            "csharp/tests/Comfort.cs",
            "tests/fixtures/process/si_process.jsonl",
        ),
        (
            "java/src/test/java/ComfortTest.java",
            "tests/fixtures/comfort/comfort.tsv",
        ),
        ("perl/t/30-comfort.t", "fixtures"),
    ] {
        assert!(read(f).contains(k), "{f}");
    }
}

#[test]
fn generators_are_stable() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gen_comfort_bindings.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
