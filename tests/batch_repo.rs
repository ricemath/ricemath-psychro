//! The documented value/status example checked against the repository pages; the package leaves the pages out.
#![cfg(test)]
use ricemath_psychro::batch::{self, Units};

#[test]
fn documented_value_status_example() {
    // Given the documented SI example, when evaluated, then the printed values match every page.
    let (mut out, mut status) = ([0.0; 2], [-1; 2]);
    batch::moist_air_enthalpy_values(
        Units::Si,
        &[20.0, f64::NAN],
        &[0.01, 0.01],
        &mut out,
        &mut status,
    )
    .unwrap();
    let printed = format!(
        "{:.2} {}\n{} {}",
        out[0],
        status[0],
        out[1].is_nan(),
        status[1]
    );
    assert_eq!(printed, "45502.00 0\ntrue 260");
    for page in [
        "README.md",
        "docs/c-api.md",
        "docs/python.md",
        "docs/python-notes.md",
        "python/README.md",
    ] {
        let text = std::fs::read_to_string(page).unwrap();
        assert!(text.contains(&format!("```text\n{printed}\n```")), "{page}");
    }
}
