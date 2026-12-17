//! Measure maximum binary64 ULP distance from rounded oracle values per function.
//! Run before and after a math backend change with `cargo run --offline --example ulp_accuracy`.
#[path = "../tests/common/all_used.rs"]
mod all_used;
#[path = "../tests/common/mod.rs"]
mod common;

use std::collections::BTreeMap;
use std::io::Write;

fn ordered(value: f64) -> u64 {
    let bits = value.to_bits();
    if bits >> 63 == 0 {
        bits | (1 << 63)
    } else {
        !bits
    }
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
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
            let variant = row
                .get("variant")
                .and_then(|v| v.as_str())
                .ok_or("variant")?;
            let inputs = row.get("inputs").ok_or("inputs")?;
            let got = common::call(variant, &function, &common::args_of(inputs))
                .ok_or("function")?
                .map_err(|e| format!("{e:?}"))?;
            let expected = row.get("expected").ok_or("expected")?;
            for (output, want) in common::outputs_of(expected) {
                let have = *got.get(&output).ok_or("output")?;
                assert!(have.is_finite() && want.is_finite());
                *maximum = (*maximum).max(ordered(have).abs_diff(ordered(want)));
            }
        }
    }
    let mut stdout = std::io::stdout().lock();
    for (function, maximum) in maxima {
        writeln!(stdout, "{function} {maximum}")?;
    }
    Ok(())
}
