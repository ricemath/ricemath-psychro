//! Verifies that `src/single_precision.rs` and `wasm/examples/fixture_bits.rs` have no
//! `clippy::cast_possible_truncation` exceptions and are absent from `tools/lint/baseline.txt`.

const SINGLE_PRECISION: &str = include_str!("../src/single_precision.rs");
const FIXTURE_BITS: &str = include_str!("../wasm/examples/fixture_bits.rs");

/// The text of a joined file, made at run time by `tools/parts.py` (the file may not exist yet).
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn single_precision_and_fixture_bits_have_no_cast_truncation_expect() {
    assert_eq!(
        SINGLE_PRECISION
            .matches("clippy::cast_possible_truncation")
            .count(),
        0
    );
    assert_eq!(
        FIXTURE_BITS
            .matches("clippy::cast_possible_truncation")
            .count(),
        0
    );
}

#[test]
fn single_precision_and_fixture_bits_leave_baseline() {
    let baseline = joined("tools/lint/baseline.txt");
    let sp: Vec<&str> = baseline
        .lines()
        .filter_map(|line| line.strip_prefix("src/single_precision.rs "))
        .collect();
    assert_eq!(sp, Vec::<&str>::new());

    let fb: Vec<&str> = baseline
        .lines()
        .filter_map(|line| line.strip_prefix("wasm/examples/fixture_bits.rs "))
        .collect();
    assert_eq!(fb, Vec::<&str>::new());
}

#[test]
fn lint_baseline_parts_remove_rows_without_hiding_exceptions() {
    let script = r#"
import runpy
import tempfile
from pathlib import Path
check = runpy.run_path('tools/lint/check_lints.py')['check_markers']
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    parts = root / 'tools/lint/baseline.d'
    parts.mkdir(parents=True)
    (parts / '_frame.txt').write_text('gone.rs 1\nkept.rs 1\n')
    (parts / 'task.txt').write_text('-gone.rs\nkept.rs 0\n')
    faults, count = check(root)
    assert (faults, count) == ([], 0), (faults, count)
    marker = '#[' + 'ex' + 'pect(dead_code, reason = "test")' + ']'
    (root / 'gone.rs').write_text(marker)
    faults, count = check(root)
    assert count == 1 and faults == ['gone.rs: 1 exceptions, baseline 0'], faults
    (parts / 'task.txt').write_text('-gone.rs\nkept.rs 1\n')
    faults, count = check(root)
    assert 'kept.rs: 0 exceptions, baseline 1' in faults, faults
"#;
    let out = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
