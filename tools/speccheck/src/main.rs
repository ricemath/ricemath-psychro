//! Command line front end of the spec checker.
//!
//! Usage: `speccheck [--spec-dir DIR] [--fixtures DIR] [--expect-count N]`
//! Run from the repository root. Exit code 0 means every spec and fixture passed.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

/// Write one line to a stream; a closed stream is not an error of the check.
fn say(out: &mut impl std::io::Write, line: core::fmt::Arguments<'_>) {
    writeln!(out, "{line}").ok();
}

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
                say(
                    &mut std::io::stderr(),
                    format_args!("speccheck: unknown argument {other}"),
                );
                return ExitCode::from(2);
            }
        }
    }
    let report = match speccheck::check_dir(&spec_dir, fixtures.as_deref()) {
        Ok(report) => report,
        Err(err) => {
            say(&mut std::io::stderr(), format_args!("speccheck: {err}"));
            return ExitCode::from(2);
        }
    };
    let mut out = std::io::stdout();
    for problem in &report.problems {
        say(&mut out, format_args!("{problem}"));
    }
    let mut failed = !report.problems.is_empty();
    if let Some(n) = expect
        && report.specs != n
    {
        say(
            &mut out,
            format_args!("expected {n} spec files, found {}", report.specs),
        );
        failed = true;
    }
    say(
        &mut out,
        format_args!(
            "speccheck: {} specs, {} fixture files, {} fixture rows, {} problems",
            report.specs,
            report.fixture_files,
            report.fixture_rows,
            report.problems.len()
        ),
    );
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
