//! Guards the portable math boundary and the exact fixture output bits.
mod common;
#[path = "common/contract.rs"]
mod helper_contract;

use std::{fs, path::Path};

fn forbidden_math(source: &str) -> bool {
    let compact: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    // Include UFCS calls and libm bypasses as well as method calls. sqrt is permitted.
    compact.contains("libm::")
        || "exp exp2 exp_m1 ln ln_1p log log2 log10 powf powi sin cos tan asin acos atan atan2 sinh cosh tanh asinh acosh atanh cbrt hypot mul_add"
            .split_whitespace()
            .any(|name| compact.contains(&format!(".{name}(")) || compact.contains(&format!("f64::{name}(")) || compact.contains(&format!("f32::{name}(")))
}

fn check_sources(directory: &Path) {
    for entry in fs::read_dir(directory).expect("source directory") {
        let path = entry.expect("source file").path();
        if path.is_dir() {
            check_sources(&path);
        } else if path.extension().is_some_and(|ext| ext == "rs")
            && path != Path::new(common::ROOT).join("src/math.rs")
        {
            let source = fs::read_to_string(&path).expect("Rust source");
            assert!(
                !forbidden_math(&source),
                "math bypass in {}",
                path.display()
            );
        }
    }
}

#[test]
fn transcendental_calls_use_private_math_module() {
    for name in ["exp", "ln", "powf", "powi", "log10", "exp_m1"] {
        assert!(forbidden_math(&format!("x .\n {name} (1.0)")));
        assert!(forbidden_math(&format!("f64::{name}(x)")));
    }
    assert!(forbidden_math("libm::exp(x)"));
    assert!(forbidden_math("x.mul_add(y, z)"));
    assert!(!forbidden_math("x.sqrt() + x.abs()"));
    check_sources(&Path::new(common::ROOT).join("src"));
}

// FNV-1a with explicitly framed fields and little-endian IEEE bits; no native-endian
// serialization or randomized Rust Hasher. This is a regression checksum, not cryptography.
struct Digest(u64);
impl Digest {
    fn field(&mut self, bytes: &[u8]) {
        for byte in (bytes.len() as u64).to_le_bytes().iter().chain(bytes) {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

#[test]
fn probe_timing() {
    let t = std::time::Instant::now();
    let mut all = Vec::new();
    for (_k, f, path) in common::fixture_files() { for row in common::read_rows(&path) { all.push((f.clone(), row)); } }
    println!("parse {:?}", t.elapsed());
    let t = std::time::Instant::now();
    for (f, row) in &all { let a = common::args_of(&row["inputs"]); let _ = common::call(row["variant"].as_str().unwrap(), f, &a); }
    println!("f64 {:?}", t.elapsed());
    let t = std::time::Instant::now();
    for (f, row) in &all { let a = common::args_of(&row["inputs"]); let _ = common::replay32::call32(row["variant"].as_str().unwrap(), f, &a); }
    println!("f32 {:?}", t.elapsed());
}

#[test]
fn fixture_output_bits_match_committed_hash() {
    let mut digest = Digest(0xcbf2_9ce4_8422_2325);
    let mut rows = 0;
    for (kind, function, path) in common::fixture_files() {
        for row in common::read_rows(&path) {
            rows += 1;
            let variant = row["variant"].as_str().expect("variant");
            let args = common::args_of(&row["inputs"]);
            for (precision, result) in [
                ("f64", common::call(variant, &function, &args)),
                ("f32", common::replay32::call32(variant, &function, &args)),
            ] {
                for field in [
                    kind.as_str(),
                    function.as_str(),
                    variant,
                    row["id"].as_str().expect("id"),
                    precision,
                ] {
                    digest.field(field.as_bytes());
                }
                match result.expect("fixture function") {
                    Ok(outputs) => {
                        digest.field(b"ok");
                        for (name, value) in outputs {
                            digest.field(name.as_bytes());
                            // f32 outputs are widened exactly by call32, preserving every bit.
                            digest.field(&value.to_bits().to_le_bytes());
                        }
                    }
                    Err(error) => {
                        digest.field(b"error");
                        digest.field(error.kind().as_str().as_bytes());
                        digest.field(error.input().as_bytes());
                    }
                }
            }
        }
    }
    println!(
        "fixture output checksum: {:016x} ({rows} rows, f64 and f32)",
        digest.0
    );
    assert_eq!(
        digest.0, 0x57de_0053_dc66_0d14,
        "fixture output bits changed; investigate before updating the baseline"
    );
}
