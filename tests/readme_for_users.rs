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
    let languages = lines.find(|line| !line.is_empty()).unwrap_or_default();
    assert!(languages.starts_with("**Languages:**"));
    let description = lines.find(|line| !line.is_empty()).unwrap_or_default();
    assert!(description.starts_with("Air always holds some water."));
}

#[test]
fn given_the_readme_when_read_then_the_sections_are_in_order() {
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = position(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    let languages = README.find("**Languages:**").expect("Languages line");
    assert!(Some(languages) < position("## Install"));
    let command = README.find("cargo add ricemath-psychro");
    assert!(command.is_some() && command < position("## Quick start"));
    assert!(position("## Other languages").is_none());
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
fn given_the_readme_when_read_then_it_has_release_notes_and_the_footer() {
    assert!(README.contains("### 0.1.2 - 2026-12-14"));
    assert!(README.contains("### 0.1.1 - 2026-12-08"));
    assert!(README.contains("### 0.1.0 - 2026-12-08"));
    assert!(!README.contains("not yet published"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}
