//! The benchmark document records all required measurements without timing tests.
use std::collections::BTreeSet;

#[test]
fn measured_document_and_harness_are_complete() -> Result<(), Box<dyn core::error::Error>> {
    // Given the measured document, when parsed, then all eighteen cases have positive numbers.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = std::fs::read_to_string(root.join("docs/benchmarks.md"))?;
    assert!(doc.starts_with("# Benchmarks of the batch API\n"));
    assert!(doc.contains("cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\""));
    assert!(doc.lines().any(|line| line.starts_with("Machine: ")
        && line.contains("logical CPUs, features:")
        && line.contains("kernel:")));
    assert!(doc.contains("| function | lanes | scalar loop ns/lane | old plain ns/lane | new plain ns/lane | old SIMD ns/lane | new SIMD ns/lane | loop / new SIMD |"));
    let functions = [
        "moist_air_enthalpy",
        "moist_air_volume",
        "hum_ratio_from_vap_pres",
        "t_dry_bulb_from_enthalpy_and_hum_ratio",
        "moist_air_density",
        "dry_air_density",
    ];
    let expected: BTreeSet<_> = functions
        .into_iter()
        .flat_map(|f| [10, 1000, 100_000].map(|n| (f.to_owned(), n)))
        .collect();
    let mut found = BTreeSet::new();
    // The batch table ends where the array-call section starts; that section has its own table.
    let batch_part = doc
        .split("\n## Array calls in Python")
        .next()
        .unwrap_or(&doc);
    for line in batch_part.lines().filter(|line| line.starts_with("| ")) {
        let cols: Vec<_> = line.split('|').map(str::trim).collect();
        let [
            "",
            function,
            lanes,
            scalar,
            old_plain,
            new_plain,
            old_simd,
            new_simd,
            speedup,
            "",
        ] = cols.as_slice()
        else {
            return Err(format!("malformed benchmark table: {line}").into());
        };
        if *function == "function" {
            continue;
        }
        for number in [scalar, old_plain, new_plain, old_simd, new_simd, speedup] {
            let value: f64 = number.parse()?;
            assert!(
                value.is_finite() && value > 0.0,
                "invalid measurement: {line}"
            );
        }
        if speedup.parse::<f64>()? < 1.2 {
            assert!(
                doc.contains(&format!("`{function}` at {lanes} lanes")),
                "unlisted slow kernel: {line}"
            );
        }
        let key = ((*function).to_owned(), lanes.parse::<u32>()?);
        assert!(expected.contains(&key), "unexpected case: {line}");
        assert!(found.insert(key), "duplicate case: {line}");
    }
    assert_eq!(found, expected);
    // Given the harness, when inspected, then all functions and kernel selection are named.
    let harness = std::fs::read_to_string(root.join("benches/batch.rs"))?;
    for name in functions
        .into_iter()
        .chain(["RICEMATH_PSYCHRO_BATCH_KERNEL"])
    {
        assert!(harness.contains(name), "harness missing {name}");
    }
    Ok(())
}

#[test]
fn array_call_section_and_script_run() -> Result<(), Box<dyn core::error::Error>> {
    // Given the array-call section, when read, then it names the script, the versions, the command and the size where the array call is faster.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = std::fs::read_to_string(root.join("docs/benchmarks.md"))?;
    let section = doc
        .split("\n## Array calls in Python\n")
        .nth(1)
        .ok_or("missing section: Array calls in Python")?;
    assert!(section.contains("python3 python/bench/array_calls.py"));
    assert!(section.contains("NumPy 2.3.5"));
    assert!(section.contains("Python 3.14.4"));
    assert!(section.contains("2026-12-29"));
    assert!(section.contains("| function | size | method | median ns/element | min ns/element | max ns/element | ratio to loop |"));
    assert!(section.contains("starts to be faster"));
    // Given the script, when run with small sizes and one repeat, then it prints the form and the bits agree.
    let script = root.join("python/bench/array_calls.py");
    let mut command = std::process::Command::new("python3");
    command
        .arg(&script)
        .args(["--sizes", "1,10", "--repeats", "1"]);
    let lib = root.join("target/release/libricemath_psychro_capi.so");
    if std::env::var_os("RICEMATH_PSYCHRO_LIB").is_none() && lib.is_file() {
        command.env("RICEMATH_PSYCHRO_LIB", &lib);
    }
    let output = command.output()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success(),
        "script failed: {text} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(text.contains("Bits of (a), (b) and (c): same"), "{text}");
    for function in [
        "sat_vap_pres",
        "hum_ratio_from_vap_pres",
        "calc_from_rel_hum",
    ] {
        assert!(
            text.contains(&format!("{function} (si)")),
            "missing {function}: {text}"
        );
    }
    for size in ["      1 ", "     10 "] {
        assert!(
            text.contains(&format!("{size}(a) loop over single call")),
            "missing size {size}: {text}"
        );
        assert!(
            text.contains(&format!("{size}(b) array call")),
            "missing size {size}: {text}"
        );
    }
    assert!(text.contains("ratio"));
    Ok(())
}
