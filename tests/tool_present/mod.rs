//! Shared check for tests that start another program.

/// True when `program` starts. In the gate a missing program is an error, not a skip.
pub(crate) fn tool_present(program: &str, version_argument: &str) -> bool {
    let starts = std::process::Command::new(program)
        .arg(version_argument)
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {program}"
    );
    if !starts {
        // Write to the process stderr directly: libtest captures eprintln! for passing tests,
        // and the SKIP line must show in a plain `cargo test` run.
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), "SKIP: {program} is not installed");
    }
    starts
}
