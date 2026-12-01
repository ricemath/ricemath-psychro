//! Emit Rust f32 results for the wasm ABI acceptance test; consumes existing oracle inputs.
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::print_stdout,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
#[path = "../src/table.rs"]
mod table;

use serde_json::{Value, json};
use std::{fs, path::Path};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for entry in table::TABLE {
        let file = root.join(format!("tests/fixtures/oracle/{}.jsonl", entry.name));
        let text = fs::read_to_string(file).expect("oracle inputs");
        for (unit, run) in [("si", entry.si32), ("ip", entry.ip32)] {
            let Some(run) = run else { continue };
            let sample = text
                .lines()
                .skip(1)
                .find_map(|line| {
                    let row: Value = serde_json::from_str(line).expect("row");
                    if row["variant"] != unit {
                        return None;
                    }
                    let args: Vec<f32> = entry
                        .inputs
                        .iter()
                        .map(|n| row["inputs"][n].as_str().unwrap().parse().unwrap())
                        .collect();
                    run(&args).ok().map(|(out, n)|
                    json!({"name": entry.name, "unit": unit, "args": args, "out": &out[..n]}))
                })
                .expect("successful sample for every supported variant");
            println!("{sample}");
        }
    }
}
