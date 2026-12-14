p = 'tests/readme_for_users.rs'
s = open(p).read()
a = s.index('#[test]\nfn given_the_readme_when_read_then_the_sections_are_in_order')
b = s.index('#[test]\nfn given_the_readme_when_searched')
new = '''#[test]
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

'''
s = s[:a] + new + s[b:]
c = s.index('#[test]\nfn given_each_language')
s = s[:c] + '''#[test]
fn given_the_readme_when_read_then_it_has_release_notes_and_the_footer() {
    assert!(README.contains("### 0.1.1 - 2026-12-08"));
    assert!(README.contains("### 0.1.0 - 2026-12-08"));
    assert!(!README.contains("not yet published"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}
'''
open(p, 'w').write(s)
