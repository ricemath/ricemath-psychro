//! Measure maximum binary64 ULP distance from rounded oracle values per function.
//! Run before and after a math backend change with `cargo run --offline --example ulp_accuracy`.
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::print_stdout,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[path = "../tests/common/mod.rs"]
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;

use std::collections::BTreeMap;

fn ordered(value: f64) -> u64 {
    let bits = value.to_bits();
    if bits >> 63 == 0 {
        bits | (1 << 63)
    } else {
        !bits
    }
}

fn main() {
    let mut maxima = BTreeMap::<String, u64>::new();
    for (kind, function, path) in common::fixture_files() {
        if kind != "oracle" {
            continue;
        }
        let maximum = maxima.entry(function.clone()).or_default();
        for row in common::read_rows(&path) {
            if row.get("error").is_some() {
                continue;
            }
            let variant = row["variant"].as_str().expect("variant");
            let got = common::call(variant, &function, &common::args_of(&row["inputs"]))
                .expect("function")
                .expect("successful oracle row");
            for (output, want) in common::outputs_of(&row["expected"]) {
                let have = got[&output];
                assert!(have.is_finite() && want.is_finite());
                *maximum = (*maximum).max(ordered(have).abs_diff(ordered(want)));
            }
        }
    }
    for (function, maximum) in maxima {
        println!("{function} {maximum}");
    }
}
