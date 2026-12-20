//! Print the native f64 and f32 results of every fixture input as bits, for `bits.mjs`.
#[path = "../src/table.rs"]
mod table;

use core::error::Error;
use serde_json::Value;
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

type Result<T> = core::result::Result<T, Box<dyn Error>>;

fn number(v: &Value) -> Result<f64> {
    match v {
        Value::String(s) => Ok(s.parse()?),
        other => other.as_f64().ok_or_else(|| "expected input number".into()),
    }
}

fn inputs(entry: &table::Entry, obj: &Value) -> Result<Vec<f64>> {
    entry
        .inputs
        .iter()
        .map(|name| {
            number(
                obj.get(*name)
                    .ok_or_else(|| format!("missing input {name}"))?,
            )
        })
        .collect()
}

fn round_input(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = (bits >> 32) & 0x8000_0000;
    let exp = (bits >> 52) & 0x7ff;
    let frac = bits & 0x000f_ffff_ffff_ffff;

    let res = if exp == 0x7ff {
        if frac == 0 {
            sign | 0x7f80_0000
        } else {
            sign | 0x7fc0_0000 | (frac >> 29)
        }
    } else if exp > 1150 {
        sign | 0x7f80_0000
    } else if exp >= 897 {
        let exp32 = exp - 896;
        let mant = frac >> 29;
        let rem = frac & 0x1fff_ffff;
        let round_up = rem > 0x1000_0000 || (rem == 0x1000_0000 && (mant & 1) == 1);
        sign | (((exp32 << 23) | mant) + u64::from(round_up))
    } else if exp >= 873 {
        let sig = (1u64 << 52) | frac;
        let shift = 926 - exp;
        let mant = sig >> shift;
        let half = 1u64 << (shift - 1);
        let rem = sig & ((1u64 << shift) - 1);
        let round_up = rem > half || (rem == half && (mant & 1) == 1);
        sign | (mant + u64::from(round_up))
    } else {
        sign
    };

    let [b0, b1, b2, b3, ..] = res.to_le_bytes();
    f32::from_bits(u32::from_le_bytes([b0, b1, b2, b3]))
}

fn code_of(kind: &str) -> u8 {
    match kind {
        "out_of_range" => 1,
        "inconsistent_inputs" => 2,
        "no_convergence" => 3,
        _ => 4,
    }
}

fn join(v: &[u64], width: usize) -> String {
    v.iter()
        .map(|x| format!("{x:0width$x}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// One result line: `code outputs kind input`.
fn tail(res: core::result::Result<Vec<u64>, (&'static str, &'static str)>, width: usize) -> String {
    match res {
        Ok(out) => format!("0 {} - -", join(&out, width)),
        Err((kind, input)) => {
            let input = if input.is_empty() { "-" } else { input };
            format!("{} - {kind} {input}", code_of(kind))
        }
    }
}

fn emit(
    out: &mut impl Write,
    count: &mut usize,
    entry: &table::Entry,
    variant: &str,
    inputs: &[f64],
) -> Result<()> {
    let ip = variant == "ip";
    if entry.outputs.is_empty() {
        return Err(format!("no outputs for {}", entry.name).into());
    }
    let (run64, run32) = if ip {
        (entry.ip, entry.ip32)
    } else {
        (entry.si, entry.si32)
    };
    let (Some(run64), Some(run32)) = (run64, run32) else {
        return Err(format!("no {variant} entry for {}", entry.name).into());
    };
    let bits64: Vec<u64> = inputs.iter().map(|x| x.to_bits()).collect();
    let args32: Vec<f32> = inputs.iter().copied().map(round_input).collect();
    let bits32: Vec<u64> = args32.iter().map(|x| u64::from(x.to_bits())).collect();
    let r64 = run64(inputs)
        .map(|(o, n)| o.iter().take(n).map(|x| x.to_bits()).collect())
        .map_err(|e| (e.kind().as_str(), e.input()));
    writeln!(
        out,
        "F64 {} {variant} {} {}",
        entry.name,
        join(&bits64, 16),
        tail(r64, 16)
    )?;
    let r32 = run32(&args32)
        .map(|(o, n)| o.iter().take(n).map(|x| u64::from(x.to_bits())).collect())
        .map_err(|e| (e.kind().as_str(), e.input()));
    writeln!(
        out,
        "F32 {} {variant} {} {}",
        entry.name,
        join(&bits32, 8),
        tail(r32, 8)
    )?;
    *count += 2;
    Ok(())
}

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("manifest directory has no parent")?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0usize;
    for folder in ["oracle", "psychrolib", "table", "coolprop"] {
        let dir = root.join("tests/fixtures").join(folder);
        let mut files = fs::read_dir(&dir)?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<core::result::Result<Vec<_>, _>>()?;
        files.retain(|p| p.extension().is_some_and(|e| e == "jsonl"));
        files.sort();
        for file in files {
            let stem = file
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or("fixture filename is not UTF-8")?;
            let entry = table::TABLE
                .iter()
                .find(|e| e.name == stem)
                .ok_or_else(|| format!("no table entry for {stem}"))?;
            let text = fs::read_to_string(&file)?;
            for line in text.lines().skip(1).filter(|l| !l.trim().is_empty()) {
                let row: Value = serde_json::from_str(line)?;
                let variant = row
                    .get("variant")
                    .and_then(Value::as_str)
                    .ok_or("missing fixture variant")?;
                let args = inputs(entry, row.get("inputs").ok_or("missing inputs")?)?;
                emit(&mut out, &mut count, entry, variant, &args)?;
                if row.get("route").and_then(Value::as_str) == Some("U") {
                    let obj = row
                        .get("ip")
                        .and_then(|v| v.get("inputs"))
                        .ok_or("missing IP inputs")?;
                    emit(&mut out, &mut count, entry, "ip", &inputs(entry, obj)?)?;
                }
            }
        }
    }
    writeln!(out, "END {count}")?;
    out.flush()?;
    Ok(())
}
