//! Emit Rust f32 results for the wasm ABI acceptance test; consumes existing oracle inputs.
#[path = "../src/table.rs"]
mod table;

use core::error::Error;
use serde_json::{Value, json};
use std::{fs, io::Write, path::Path};

// This target runs only the f32 entry points: read the other fields of the shared table.
const _: fn(&table::Entry) = |e| {
    let _ = (e.outputs, e.si, e.ip);
};

/// The f32 inputs of `entry` in an oracle row, in the order of the Rust signature.
fn inputs(entry: &table::Entry, row: &Value) -> Result<Vec<f32>, Box<dyn Error>> {
    let values = row.get("inputs");
    let read = |name: &&str| {
        let text = values.and_then(|v| v.get(*name)).and_then(Value::as_str);
        Ok(text.ok_or("input text")?.parse()?)
    };
    entry.inputs.iter().map(read).collect()
}

/// The first successful row of `unit` in the oracle file text.
fn sample(
    text: &str,
    entry: &table::Entry,
    unit: &str,
    run: table::Run32,
) -> Result<Value, Box<dyn Error>> {
    for line in text.lines().skip(1) {
        let row: Value = serde_json::from_str(line)?;
        if row.get("variant").and_then(Value::as_str) != Some(unit) {
            continue;
        }
        let args = inputs(entry, &row)?;
        if let Ok((out, n)) = run(&args) {
            let out = out.get(..n).ok_or("output count")?;
            return Ok(json!({"name": entry.name, "unit": unit, "args": args, "out": out}));
        }
    }
    Err("no successful sample for a supported variant".into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("repository root")?;
    let mut stdout = std::io::stdout().lock();
    for entry in table::TABLE {
        let file = root.join(format!("tests/fixtures/oracle/{}.jsonl", entry.name));
        let text = fs::read_to_string(file)?;
        for (unit, run) in [("si", entry.si32), ("ip", entry.ip32)] {
            let Some(run) = run else { continue };
            writeln!(stdout, "{}", sample(&text, entry, unit, run)?)?;
        }
    }
    Ok(())
}
