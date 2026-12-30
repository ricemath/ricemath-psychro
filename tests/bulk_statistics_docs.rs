//! The documents of the bulk statistics: the scenarios of
//! `tests/features/bulk_statistics_docs.feature`. The guide example is the file
//! `docs/guide/bulk-data-example.rs`; the test runs it and compares with the guide text.
use std::path::{Path, PathBuf};
use std::process::Command;

mod example {
    include!("../docs/guide/bulk-data-example.rs");
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The text of a joined file, made at run time by `tools/parts.py` (the file may not exist yet).
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn read(path: &str) -> String {
    if path == "CHANGELOG.md" {
        return joined(path);
    }
    std::fs::read_to_string(root().join(path)).unwrap()
}

/// The text after the line `open` up to the next fence line.
fn block<'a>(text: &'a str, open: &str) -> &'a str {
    let start = text.find(open).unwrap() + open.len();
    let end = text[start..].find("```").unwrap();
    &text[start..start + end]
}

fn run_check(facts: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_bulk_facts.py"))
        .arg("--facts")
        .arg(facts)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn guide_example_runs() {
    let guide = read("docs/guide/bulk-data.md");
    assert_eq!(
        block(&guide, "```rust run\n"),
        read("docs/guide/bulk-data-example.rs"),
        "the guide shows the example file"
    );
    let shown = block(&guide, "Output:\n\n```text\n");
    assert_eq!(example::guide_output().unwrap(), shown);
}

#[test]
fn guide_has_all_parts() {
    let guide = read("docs/guide/bulk-data.md");
    for part in [
        "## One column",
        "## Failed rows",
        "## Chunks",
        "## Threads",
        "## Statistics",
    ] {
        assert!(guide.contains(part), "missing part {part}");
    }
    for statement in [
        "describe the results of the formula, not the uncertainty of the inputs",
        "A failed row is counted and left out",
        "A percentile from a histogram is a range between two bin edges",
    ] {
        assert!(guide.contains(statement), "missing statement {statement}");
    }
}

#[test]
fn facts_agree_with_the_code() {
    let (ok, message) = run_check(&root().join("docs/bulk-facts.json"));
    assert!(ok, "{message}");
}

#[test]
fn wrong_count_fails_the_check() {
    let mut facts: serde_json::Value = serde_json::from_str(&read("docs/bulk-facts.json")).unwrap();
    let real = facts["functions"].as_u64().unwrap();
    facts["functions"] = serde_json::json!(real + 1);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let copy = dir.join("bulk-facts-wrong-count.json");
    std::fs::write(&copy, facts.to_string()).unwrap();
    let (ok, message) = run_check(&copy);
    assert!(!ok);
    assert!(
        message.contains(&format!("expected {real}, found {}", real + 1)),
        "{message}"
    );
}

#[test]
fn measured_entries_are_complete() {
    let text = read("docs/bulk-facts.json");
    let facts: serde_json::Value = serde_json::from_str(&text).unwrap();
    let measured = facts["measured"].as_array().unwrap();
    assert_ne!(measured.len(), 0);
    for entry in measured {
        assert!(entry["function"].as_str().is_some_and(|f| !f.is_empty()));
        assert!(entry["rows"].as_u64().unwrap() > 0);
        assert!(entry["loop_ns_per_row"].as_f64().unwrap() > 0.0);
        assert!(entry["bulk_ns_per_row"].as_f64().unwrap() > 0.0);
        for key in ["machine", "host", "hostname", "cpu"] {
            assert!(entry.get(key).is_none(), "machine field {key}");
        }
    }
    assert!(facts.get("machine").is_none());
}

#[test]
fn each_function_shows_its_sources() {
    let pages = read("docs/pages/functions.md");
    assert!(pages.contains("Sources: Welford, B. P. (1962)"));
    assert!(pages.contains("Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983)"));
    let spec: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&read("spec/bulk/values_stats.yaml")).unwrap();
    let citations = spec["citations"].as_sequence().unwrap();
    assert_eq!(citations.len(), 2);
    for c in citations {
        assert!(c["locator"].as_str().is_some() && c["read"].as_str().is_some());
    }
    let batch = read("src/batch.rs");
    assert!(batch.matches("# References").count() >= 1);
}

#[test]
fn user_pages_describe_the_statistics() {
    for page in [
        "README.md",
        "CHANGELOG.md",
        "docs/c-api.md",
        "docs/python.md",
        "python/README.md",
    ] {
        let text = read(page);
        assert!(
            text.contains("_stats") || text.contains("summary=True"),
            "{page} does not describe the statistics"
        );
    }
}

// These checks read language sources and tools that are absent from the crate package.
mod bulk_statistics_optional {
    //! The scenarios of `tests/features/bulk_statistics_optional.feature`. The behavior is proved by
    //! the language tests (R, MATLAB, Fortran); this file checks that each test covers its scenario
    //! and that the documents and the facts name the new items.
    use std::path::Path;
    use std::process::Command;

    fn read(path: &str) -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
    }

    fn all_tests() -> [(&'static str, String); 3] {
        [
            ("r", read("r/tests/testthat/test-bulk.R")),
            ("matlab", read("matlab/tests/test_bulk.m")),
            ("fortran", read("fortran/test/bulk_stats.f90")),
        ]
    }

    #[test]
    fn statistics_agree_with_rust() {
        for (lang, text) in all_tests() {
            for part in ["limit", "histogram", "group", "max_row"] {
                assert!(text.contains(part), "{lang} test does not check {part}");
            }
        }
        // The statistics come from the C library: the gateways call the `_batch_stats` functions.
        assert!(read("r/src/bulk.c").contains("_si_batch_stats"));
        assert!(read("matlab/src/mex_bulk.h").contains("_si_batch_stats"));
        assert!(read("fortran/src/ricemath_psychro_bulk.f90").contains("_si_batch_stats"));
    }

    #[test]
    fn present_bulk_call_is_unchanged() {
        let header = read("capi/generated/ricemath_psychro.h");
        for f in [
            "moist_air_enthalpy",
            "t_dry_bulb_from_enthalpy_and_hum_ratio",
            "moist_air_volume",
            "moist_air_density",
            "dry_air_density",
            "hum_ratio_from_vap_pres",
        ] {
            assert!(header.contains(&format!("rm_psychro_{f}_si_batch(")));
            assert!(read("r/R/bulk.R").contains(f));
        }
        for (lang, text) in all_tests() {
            assert!(
                text.contains("plain") || text.contains("Present"),
                "{lang} has no test of the plain call"
            );
        }
    }

    #[test]
    fn merge_of_two_parts() {
        for (lang, text) in all_tests() {
            assert!(text.contains("merge"), "{lang} test has no merge");
            assert!(
                text.contains("empty"),
                "{lang} test has no empty part in the merge"
            );
        }
    }

    #[test]
    fn status_codes_of_the_c_library() {
        for (lang, text) in all_tests() {
            assert!(text.contains("11"), "{lang} test does not check code 11");
        }
        assert!(read("matlab/src/mex_bulk.h").contains("rm_psychro_error_kind_name"));
        assert!(read("r/R/bulk.R").contains(".rm_stop"));
    }

    #[test]
    fn documents_name_the_new_items() {
        let facts = read("docs/bulk-facts.json");
        for lang in ["\"r\"", "\"matlab\"", "\"fortran\""] {
            assert!(facts.contains(lang), "facts miss {lang}");
        }
        for lang in ["ada", "cobol", "excel", "perl"] {
            assert!(facts.contains(&format!("\"{lang}\"")));
        }
        for (page, names) in [
            (
                "docs/guide/bulk-data.md",
                [
                    "psychro_bulk",
                    "ricemath_psychro_bulk",
                    "psychro_stats_merge",
                ],
            ),
            (
                "docs/pages/functions.md",
                [
                    "psychro_bulk",
                    "ricemath_psychro_bulk",
                    "psychro_stats_merge",
                ],
            ),
            (
                "README.md",
                [
                    "psychro_bulk",
                    "ricemath_psychro_bulk",
                    "psychro_bulk_moist_air_enthalpy_si",
                ],
            ),
            (
                "CHANGELOG.md",
                [
                    "psychro_bulk",
                    "ricemath_psychro_bulk",
                    "psychro_stats_init",
                ],
            ),
        ] {
            let text = read(page);
            for n in names {
                assert!(text.contains(n), "{page} does not name {n}");
            }
        }
        for page in ["r/README.md", "fortran/README.md", "docs/matlab.md"] {
            assert!(read(page).contains("Bulk calls with statistics"), "{page}");
        }
        let out = Command::new("python3")
            .arg("-I")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_bulk_facts.py"))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn all_seven_statistics_bindings_and_missing_lists_agree() {
    let facts: serde_json::Value = serde_json::from_str(&read("docs/bulk-facts.json")).unwrap();
    for language in [
        "r",
        "matlab",
        "go",
        "javascript",
        "java",
        "csharp",
        "fortran",
    ] {
        assert!(
            facts["languages"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == language)
        );
    }
    for page in [
        "docs/guide/bulk-data.md",
        "docs/pages/functions.md",
        "README.md",
        "CHANGELOG.md",
    ] {
        assert!(read(page).contains("JavaScript"), "{page}");
    }
    let names = [
        "moist_air_enthalpy",
        "t_dry_bulb_from_enthalpy_and_hum_ratio",
        "moist_air_volume",
        "moist_air_density",
        "dry_air_density",
        "hum_ratio_from_vap_pres",
    ];
    for page in [
        "docs/ada.md",
        "docs/perl.md",
        "cobol/README.md",
        "docs/excel.md",
    ] {
        let text = read(page);
        assert!(text.contains("Missing bulk statistics"), "{page}");
        for name in names {
            assert!(text.contains(name), "{page}: {name}");
        }
    }
    let wasm_tests = read("wasm/tests/bulk_statistics.mjs");
    for scenario in [
        "Statistics agree with Rust",
        "Present bulk call is unchanged",
        "Merge of two parts",
        "Status codes of the C library",
    ] {
        assert!(wasm_tests.contains(scenario), "{scenario}");
    }
}
