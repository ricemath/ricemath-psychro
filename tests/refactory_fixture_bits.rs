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
