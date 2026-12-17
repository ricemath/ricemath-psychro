//! The one documented cast exception of `wasm/examples/fixture_bits.rs` and its baseline count.

const SOURCE: &str = include_str!("../wasm/examples/fixture_bits.rs");
const BASELINE: &str = include_str!("../tools/lint/baseline.txt");

#[test]
fn fixture_bits_keeps_its_documented_round_input_cast_expect() {
    assert_eq!(
        SOURCE.matches("clippy::cast_possible_truncation").count(),
        1
    );
    let documented = concat!(
        "#[",
        "expect(\n",
        "    clippy::cast_possible_truncation,\n",
        "    reason = \"The intended round-to-nearest binary32 rounding, the same as the wasm caller\"\n",
        ")]\n",
        "fn round_input(value: f64) -> f32 {\n",
        "    value as f32\n",
        "}\n",
    );
    assert!(SOURCE.replace("\r\n", "\n").contains(documented));
}

#[test]
fn fixture_bits_baseline_count_stays_1() {
    let counts: Vec<&str> = BASELINE
        .lines()
        .filter_map(|line| line.strip_prefix("wasm/examples/fixture_bits.rs "))
        .collect();
    assert_eq!(counts, ["1"]);
}
