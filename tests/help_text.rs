//! Help text of the public functions: the generator is current, each Python function and each
//! export of the JavaScript types has text with a unit and an example, and a hand change of a
//! generated part is caught by the check mode of `tools/gen_help.py`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn function_names() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root().join("spec/psychro"))
        .expect("spec dir")
        .filter_map(|e| {
            let p = e.ok()?.path();
            (p.extension()? == "yaml")
                .then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
        })
        .collect();
    names.sort();
    names
}

/// Given the committed files, when the check mode runs, then it passes.
#[test]
fn generator_check_mode_passes() {
    let out = Command::new("python3")
        .args(["-I", "tools/gen_help.py", "--check"])
        .current_dir(root())
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Given each function, when its Python help text is read, then it has a unit, an example and the page address.
#[test]
fn each_python_function_has_units_example_and_page() {
    let table = read("python/pyrmathpsychro/generated/help.py");
    let stub = read("python/pyrmathpsychro/psychrolib.pyi");
    let names = function_names();
    assert_eq!(names.len(), 45);
    for name in &names {
        let page = format!("https://ricemath.com/psychro/fn/{name}.html");
        assert_eq!(table.matches(&page).count(), 1, "{name}: page in the table");
        assert_eq!(stub.matches(&page).count(), 1, "{name}: page in the stub");
    }
    assert_eq!(table.matches("Example:").count(), 45);
    assert_eq!(
        stub.matches(">>> psychrolib.Get").count() + stub.matches(">>> psychrolib.Calc").count(),
        45
    );
    assert_eq!(table.matches("Result:").count(), 45);
    assert_eq!(stub.matches("Inputs:").count(), 45);
    let module = read("python/pyrmathpsychro/psychrolib.py");
    assert!(module.contains("setattr(globals()[name], \"__doc__\", text)"));
}

/// Given the JavaScript types, when each export is read, then a comment block comes first, and each function has units and an example.
#[test]
fn each_javascript_export_has_a_comment_block() {
    let text = read("wasm/js/psychro.d.ts");
    let lines: Vec<&str> = text.lines().collect();
    let mut exports = 0;
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("export ") {
            exports += 1;
            assert!(
                i > 0 && lines[i - 1].trim_end().ends_with("*/"),
                "no comment block: {line}"
            );
        }
    }
    assert!(exports >= 20, "{exports} exports");
    for name in function_names() {
        let member = format!("  | \"{name}\"");
        let at = lines
            .iter()
            .position(|l| l.starts_with(&member))
            .unwrap_or_else(|| panic!("{name}"));
        let start = (0..at)
            .rev()
            .find(|&j| lines[j].starts_with("  /** Generated:"))
            .expect("block");
        let block = lines[start..at].join("\n");
        assert!(block.contains("@example"), "{name}: example");
        assert!(
            block.contains(&format!("https://ricemath.com/psychro/fn/{name}.html")),
            "{name}: page"
        );
        assert!(
            block.contains("(SI ") || block.contains("(IP "),
            "{name}: unit"
        );
    }
}

/// Given an example value in the table, when it is compared with the oracle fixture, then it is equal.
#[test]
fn example_values_come_from_the_fixture() {
    let fixture = read("tests/fixtures/oracle/sat_vap_pres.jsonl");
    let record = fixture.lines().nth(1).expect("record");
    let value = record
        .split("\"expected_f64\": {\"sat_vap_pres\": ")
        .nth(1)
        .expect("value");
    let value = value.split('}').next().unwrap();
    assert!(read("wasm/js/psychro.d.ts").contains(&format!("sat_vap_pres: {value} }}")));
    assert!(read("python/pyrmathpsychro/generated/help.py").contains(value));
}

/// Given the three package files, when the homepage is read, then it is ricemath.com.
#[test]
fn packages_name_the_site() {
    assert!(read("Cargo.toml").contains("homepage = \"https://ricemath.com/psychro/\""));
    let py = read("python/pyproject.toml");
    assert!(py.contains("Homepage = \"https://ricemath.com/psychro/\""));
    assert!(py.contains("Documentation = \"https://ricemath.com/psychro/python.html\""));
    assert!(
        read("wasm/js/package.json")
            .contains("\"homepage\": \"https://ricemath.com/psychro/wasm.html\"")
    );
}

/// Given a hand change of a generated part, when the check mode runs, then it fails.
#[test]
fn check_mode_fails_after_a_hand_change() {
    let original = read("wasm/js/psychro.d.ts");
    let changed = original.replacen(
        "@see https://ricemath.com",
        "@see https://example.invalid",
        1,
    );
    assert_ne!(original, changed);
    let copy = std::env::temp_dir().join(format!("gen_help_{}.d.ts", std::process::id()));
    fs::write(&copy, &changed).unwrap();
    let out = Command::new("python3")
        .args(["-I", "tools/gen_help.py", "--check"])
        .env("GEN_HELP_DTS", &copy)
        .current_dir(root())
        .output()
        .expect("python3");
    let _ = fs::remove_file(&copy);
    assert!(!out.status.success());
}
