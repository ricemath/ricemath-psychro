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
    for line in doc.lines().filter(|line| line.starts_with("| ")) {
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
