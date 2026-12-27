//! Linux check: the built shared library has the SONAME lib<name>.so, and a program linked
//! with its full path records only the short name as NEEDED.

#![cfg(target_os = "linux")]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const SHORT: &str = "libricemath_psychro_capi.so";

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(d) => PathBuf::from(d),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

/// Unwraps a result for a test, failing with the given context when it is an error.
fn or_fail<T, E: std::fmt::Display>(result: Result<T, E>, context: &str) -> T {
    match result {
        Ok(value) => value,
        Err(err) => panic!("{context}: {err}"),
    }
}

fn build_shared() -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = or_fail(
        Command::new(cargo)
            .args(["build", "--offline", "-p", "ricemath-psychro-capi", "--lib"])
            .status(),
        "cargo build runs",
    );
    assert!(status.success(), "cargo build of the C library failed");
    let path = target_dir().join("debug").join(SHORT);
    assert!(path.exists(), "missing {}", path.display());
    path
}

fn readelf_dynamic(path: &PathBuf) -> String {
    let out = or_fail(
        Command::new("readelf").arg("-d").arg(path).output(),
        "readelf runs",
    );
    assert!(out.status.success(), "readelf -d failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn needed_names(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| {
            let start = l.find('[')? + 1;
            let end = l[start..].find(']')? + start;
            Some(l[start..end].to_string())
        })
        .collect()
}

#[test]
fn soname_is_short_name() {
    let lib = build_shared();
    let dynamic = readelf_dynamic(&lib);
    let expected = format!("Library soname: [{SHORT}]");
    assert!(
        dynamic.contains(&expected),
        "SONAME is not {SHORT}:\n{dynamic}"
    );
}

#[test]
fn program_linked_by_full_path_needs_short_name_only() {
    let lib = build_shared();
    let work = target_dir().join("soname-test");
    or_fail(fs::create_dir_all(&work), "create work folder");
    let src = work.join("empty.c");
    or_fail(
        fs::write(&src, "int main(void) { return 0; }\n"),
        "write source",
    );
    let exe = work.join("empty");
    let status = or_fail(
        Command::new("cc")
            .arg("-std=c99")
            .arg(&src)
            .arg("-Wl,--no-as-needed")
            .arg(&lib)
            .arg("-o")
            .arg(&exe)
            .status(),
        "cc runs",
    );
    assert!(status.success(), "linking with the full path failed");
    let needed = needed_names(&readelf_dynamic(&exe));
    assert!(
        needed.iter().any(|n| n == SHORT),
        "NEEDED has no {SHORT}: {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED holds a path: {needed:?}"
    );
}
