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
