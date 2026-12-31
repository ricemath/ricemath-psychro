//! Linux check: the built shared library has the SONAME lib<name>.so, and a program linked
//! with its full path records only the short name as NEEDED.

#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), String>;

const SHORT: &str = "libricemath_psychro_capi.so";

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(d) => PathBuf::from(d),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

fn shared_library_candidates() -> Vec<PathBuf> {
    let target = target_dir();
    let triple_dir = target.join(std::env::var_os("SONAME_TEST_TARGET").unwrap_or_default());
    let mut candidates = Vec::new();
    for base in [&target, &triple_dir] {
        candidates.push(base.join("debug").join(SHORT));
        candidates.push(base.join("release").join(SHORT));
    }
    candidates.push(target.join(SHORT));
    candidates.push(PathBuf::from("release").join(SHORT));
    candidates
}

fn find_shared_library() -> Option<PathBuf> {
    shared_library_candidates()
        .into_iter()
        .find(|path| path.is_file())
}

fn may_skip_missing_library() -> bool {
    cfg!(target_env = "musl") || std::env::var_os("SONAME_TEST_EMULATED").is_some()
}

fn build_shared() -> Result<PathBuf, String> {
    if let Some(path) = find_shared_library() {
        return Ok(path);
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args(["build", "--offline", "-p", "ricemath-psychro-capi", "--lib"])
        .status()
        .map_err(|e| format!("cargo build runs: {e}"))?;
    if !status.success() {
        return Err("cargo build of the C library failed".to_string());
    }
    find_shared_library().ok_or_else(|| {
        format!(
            "missing shared library; searched: {}",
            shared_library_candidates()
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}

fn library_or_skip() -> Result<Option<PathBuf>, String> {
    match build_shared() {
        Ok(path) => Ok(Some(path)),
        Err(error) if may_skip_missing_library() && error.starts_with("missing shared library") => {
            use std::io::Write as _;
            let _ = writeln!(
                std::io::stdout().lock(),
                "shared C library is unavailable for this target; skipping SONAME checks"
            );
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn readelf_dynamic(path: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf runs: {e}"))?;
    if !out.status.success() {
        return Err("readelf -d failed".to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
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
fn soname_is_short_name() -> TestResult {
    let Some(lib) = library_or_skip()? else {
        return Ok(());
    };
    let dynamic = readelf_dynamic(&lib)?;
    let expected = format!("Library soname: [{SHORT}]");
    if !dynamic.contains(&expected) {
        return Err(format!("SONAME is not {SHORT}:\n{dynamic}"));
    }
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_short_name_only() -> TestResult {
    let Some(lib) = library_or_skip()? else {
        return Ok(());
    };
    let work = target_dir().join("soname-test");
    fs::create_dir_all(&work).map_err(|e| format!("create work folder: {e}"))?;
    let src = work.join("empty.c");
    fs::write(&src, "int main(void) { return 0; }\n").map_err(|e| format!("write source: {e}"))?;
    let exe = work.join("empty");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .map_err(|e| format!("cc runs: {e}"))?;
    if !status.success() {
        return Err("linking with the full path failed".to_string());
    }
    let needed = needed_names(&readelf_dynamic(&exe)?);
    if !needed.iter().any(|n| n == SHORT) {
        return Err(format!("NEEDED has no {SHORT}: {needed:?}"));
    }
    if needed.iter().any(|n| n.contains('/')) {
        return Err(format!("NEEDED holds a path: {needed:?}"));
    }
    Ok(())
}
