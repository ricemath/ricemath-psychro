//! Given the `LibreOffice` extension sources, when the generator and the Python test run, then the
//! sources are current, the files agree, two builds have equal bytes, and (with the C library
//! built) the replay through the bridge agrees with the fixtures.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn python(args: &[&str], library: Option<&PathBuf>) -> Option<(bool, String)> {
    let mut cmd = Command::new("python3");
    cmd.arg("-I").args(args).current_dir(root());
    if let Some(path) = library {
        cmd.env("RICEMATH_PSYCHRO_LIB", path);
    }
    match cmd.output() {
        Ok(out) => Some((
            out.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )),
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            None
        }
    }
}

fn built_library() -> Option<PathBuf> {
    [
        "libricemath_psychro_capi.so",
        "libricemath_psychro_capi.dylib",
        "ricemath_psychro_capi.dll",
    ]
    .iter()
    .map(|name| root().join("target/release").join(name))
    .find(|path| path.is_file())
}

#[test]
fn generated_sources_are_current() {
    if !root().join("libreoffice").is_dir() {
        return;
    }
    if let Some((ok, text)) = python(&["tools/gen_libreoffice.py", "--check"], None) {
        assert!(ok, "{text}");
    }
}

#[test]
fn files_builds_and_replay_pass() {
    if !root().join("libreoffice").is_dir() {
        return;
    }
    // Without the C library the replay tests skip themselves; the file and build tests run.
    let library = built_library();
    if let Some((ok, text)) = python(&["libreoffice/tests/test_bridge.py"], library.as_ref()) {
        assert!(ok, "{text}");
    }
}
