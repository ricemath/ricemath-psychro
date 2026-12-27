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

fn build_shared() -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args(["build", "--offline", "-p", "ricemath-psychro-capi", "--lib"])
        .status()
        .expect("cargo build runs");
    assert!(status.success(), "cargo build of the C library failed");
    let path = target_dir().join("debug").join(SHORT);
    assert!(path.exists(), "missing {}", path.display());
    path
}

fn readelf_dynamic(path: &PathBuf) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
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
    fs::create_dir_all(&work).expect("create work folder");
    let src = work.join("empty.c");
    fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    let exe = work.join("empty");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("cc runs");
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
