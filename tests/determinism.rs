//! Guards the portable math boundary and the exact fixture output bits.
mod common;
#[path = "common/contract.rs"]
mod helper_contract;

use core::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, path::Path, thread};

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
// Fields are first framed into a per-file byte stream (`Frames`), so the files can be
// replayed on several threads; the streams are then hashed in the fixed file order, which
// gives the same digest as hashing each field directly.
struct Digest(u64);
impl Digest {
    fn bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

#[derive(Default)]
struct Frames(Vec<u8>);
impl Frames {
    fn field(&mut self, bytes: &[u8]) {
        self.0
            .extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        self.0.extend_from_slice(bytes);
    }
}

#[test]
fn framed_stream_digest_equals_per_field_digest() {
    let fields: [&[u8]; 4] = [b"", b"ok", &1.5f64.to_bits().to_le_bytes(), b"error"];
    let mut direct = Digest(0xcbf2_9ce4_8422_2325);
    for field in fields {
        direct.bytes(&(field.len() as u64).to_le_bytes());
        direct.bytes(field);
    }
    let (mut first, mut second) = (Frames::default(), Frames::default());
    for field in &fields[..2] {
        first.field(field);
    }
    for field in &fields[2..] {
        second.field(field);
    }
    let mut split = Digest(0xcbf2_9ce4_8422_2325);
    split.bytes(&first.0);
    split.bytes(&second.0);
    assert_eq!(direct.0, split.0);
}

/// Replays one fixture file at f64 and f32 and frames every result; returns the row count.
fn frame_file(kind: &str, function: &str, path: &Path, digest: &mut Frames) -> usize {
    let mut rows = 0;
    for row in common::read_rows(path) {
        rows += 1;
        {
            let variant = row["variant"].as_str().expect("variant");
            let args = common::args_of(&row["inputs"]);
            for (precision, result) in [
                ("f64", common::call(variant, function, &args)),
                ("f32", common::replay32::call32(variant, function, &args)),
            ] {
                for field in [
                    kind,
                    function,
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
    rows
}

// The replay is spread over threads because the whole fixture set takes over 20 s in one
// thread of a debug build under qemu-user; each thread takes the next file from a shared
// counter, and the framed streams are hashed in the order of `fixture_files`.
#[test]
fn fixture_output_bits_match_committed_hash() {
    let files = common::fixture_files();
    let next = AtomicUsize::new(0);
    let workers = thread::available_parallelism()
        .map_or(1, core::num::NonZero::get)
        .min(files.len().max(1));
    let mut per_file: Vec<Option<(usize, Frames)>> = (0..files.len()).map(|_| None).collect();
    thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some((kind, function, path)) = files.get(index) else {
                            break done;
                        };
                        let mut frames = Frames::default();
                        let rows = frame_file(kind, function, path, &mut frames);
                        done.push((index, rows, frames));
                    }
                })
            })
            .collect();
        for handle in handles {
            for (index, rows, frames) in handle.join().expect("replay thread") {
                per_file[index] = Some((rows, frames));
            }
        }
    });
    let mut digest = Digest(0xcbf2_9ce4_8422_2325);
    let mut rows = 0;
    for entry in per_file {
        let (file_rows, frames) = entry.expect("every fixture file is replayed");
        rows += file_rows;
        digest.bytes(&frames.0);
    }
    println!(
        "fixture output checksum: {:016x} ({rows} rows, f64 and f32)",
        digest.0
    );
    assert_eq!(
        // Correctly rounded endpoint pressures and inclusive caller-type inverse limits;
        // fixtures_replay and vap_pres_endpoints validate the changed results independently.
        digest.0,
        0x028f_9ec6_2bbd_ebc3,
        "fixture output bits changed; investigate before updating the baseline"
    );
}
