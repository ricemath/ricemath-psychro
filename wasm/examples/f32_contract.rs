//! Emit Rust f32 results for the wasm ABI acceptance test; consumes existing oracle inputs.
#[allow(dead_code)]
#[path = "../src/table.rs"]
mod table;

use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for entry in table::TABLE {
        let text = fs::read_to_string(
            root.join("tests/fixtures/oracle")
                .join(format!("{}.jsonl", entry.name)),
        )
        .expect("oracle inputs");
        let mut seen = BTreeSet::new();
        for line in text.lines().skip(1) {
            let row: Value = serde_json::from_str(line).expect("row");
            let unit = row["variant"].as_str().expect("variant");
            if seen.contains(unit) {
                continue;
            }
            let args: Vec<f32> = entry
                .inputs
                .iter()
                .map(|n| row["inputs"][n].as_str().unwrap().parse().unwrap())
                .collect();
            let run = match unit {
                "si" => entry.si32,
                "ip" => entry.ip32,
                _ => panic!("unknown unit"),
            }
            .expect("supported unit");
            if let Ok((out, n)) = run(&args) {
                println!(
                    "{}",
                    json!({"name": entry.name, "unit": unit, "args": args, "out": &out[..n]})
                );
                seen.insert(unit.to_owned());
            }
        }
        assert_eq!(
            seen.len(),
            usize::from(entry.si32.is_some()) + usize::from(entry.ip32.is_some())
        );
    }
}
