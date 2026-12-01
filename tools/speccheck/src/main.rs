//! Command line front end of the spec checker.
//!
//! Usage: `speccheck [--spec-dir DIR] [--fixtures DIR] [--expect-count N]`
//! Run from the repository root. Exit code 0 means every spec and fixture passed.

#![expect(
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut spec_dir = PathBuf::from("spec/psychro");
    let mut fixtures: Option<PathBuf> = Some(PathBuf::from("tests/fixtures"));
    let mut expect: Option<usize> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--spec-dir" => spec_dir = args.next().map(PathBuf::from).unwrap_or(spec_dir),
            "--fixtures" => fixtures = args.next().map(PathBuf::from),
            "--no-fixtures" => fixtures = None,
            "--expect-count" => expect = args.next().and_then(|n| n.parse().ok()),
            other => {
                eprintln!("speccheck: unknown argument {other}");
                return ExitCode::from(2);
            }
        }
    }
    let report = match speccheck::check_dir(&spec_dir, fixtures.as_deref()) {
        Ok(report) => report,
        Err(err) => {
            eprintln!("speccheck: {err}");
            return ExitCode::from(2);
        }
    };
    for problem in &report.problems {
        println!("{problem}");
    }
    let mut failed = !report.problems.is_empty();
    if let Some(n) = expect
        && report.specs != n
    {
        println!("expected {n} spec files, found {}", report.specs);
        failed = true;
    }
    println!(
        "speccheck: {} specs, {} fixture files, {} fixture rows, {} problems",
        report.specs,
        report.fixture_files,
        report.fixture_rows,
        report.problems.len()
    );
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
