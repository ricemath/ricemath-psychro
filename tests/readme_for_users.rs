//! README.md is the crate page on crates.io: it speaks to users of the crate.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> Option<usize> {
    let mut start = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(start);
        }
        start += line.len();
    }
    None
}

#[test]
fn given_the_readme_when_read_then_it_starts_with_the_name_and_the_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-psychro"));
    let description = lines.find(|line| !line.is_empty()).unwrap_or_default();
    assert!(description.starts_with("This Rust crate calculates"));
}

#[test]
fn given_the_readme_when_read_then_the_sections_are_in_order() {
    let install = position("## Install");
    let example = position("## Example");
    let citations = position("## Citations and licence");
    assert!(install.is_some() && install < example && example < citations);
    let command = README.find("cargo add ricemath-psychro");
    assert!(command.is_some() && command < example);
    if let Some(languages) = position("## Other languages") {
        assert!(example < Some(languages));
    }
}

#[test]
fn given_the_readme_when_searched_then_it_has_no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md has {text:?}");
    }
}

#[test]
fn given_each_language_when_read_then_it_has_a_header_a_status_and_a_document() {
    let languages = README
        .split_once("\n## Other languages\n")
        .and_then(|(_, rest)| rest.split_once("\n## "))
        .map_or("", |(section, _)| section);
    let mut sections = languages.split("\n### ").skip(1);
    for (name, document) in [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
    ] {
        let section = sections.next().unwrap_or_default();
        assert_eq!(section.lines().next(), Some(name));
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: complete, published on npm.")
                || section.contains("Status: partial."),
            "{name}: no status"
        );
        assert!(
            section.contains(&format!("]({document})")),
            "{name}: no link"
        );
    }
    assert_eq!(sections.next(), None);
}
