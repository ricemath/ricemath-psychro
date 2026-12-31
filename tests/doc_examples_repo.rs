//! Link and code-block checks of the README and the guides; they read repository files that the package leaves out.
#![cfg(test)]

#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README and guides, when local links are resolved, then all targets exist.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md"), root.join("docs/pages/examples.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let source = std::fs::read_to_string(&page)?;
        for suffix in source.split("](").skip(1) {
            let (target, _) = suffix.split_once(')').ok_or("unclosed Markdown link")?;
            let base = "https://github.com/ricemath/ricemath-psychro/blob/main/";
            if target.starts_with("https://justanyone.com")
                || target.starts_with("https://ricemath.com/psychro/")
                || target.starts_with("https://github.com/ricemath/ricemath-psychro/issues")
            {
                continue;
            }
            // Pages for crates.io use absolute links; map each one to its file in this checkout.
            let local = target.strip_prefix(base);
            assert!(
                local.is_some() || !target.contains("://"),
                "external link in {}: {target}",
                page.display()
            );
            let file = local
                .unwrap_or(target)
                .split(['#', '?'])
                .next()
                .ok_or("missing target")?;
            if local.is_some() {
                assert!(
                    root.join(file).exists(),
                    "broken link in {}: {target}",
                    page.display()
                );
                continue;
            }
            let resolved = page
                .parent()
                .ok_or("missing parent")?
                .join(file)
                .canonicalize()?;
            assert!(
                resolved.starts_with(root) && resolved.exists(),
                "broken link in {}: {target}",
                page.display()
            );
        }
    }
    Ok(())
}

#[test]
fn readme_task_groups_have_indexed_guides() -> Result<(), Box<dyn core::error::Error>> {
    // Given README task groups, when the index is read, then each group has an indexed page.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let tasks = readme
        .split("For tasks, see ")
        .nth(1)
        .and_then(|section| section.split("\n### Index").next())
        .ok_or("missing task groups")?;
    let mut groups = 0;
    for line in tasks.lines().filter(|line| line.starts_with("- [")) {
        let target = line
            .split("](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/")
            .nth(1)
            .and_then(|suffix| suffix.split(')').next())
            .ok_or("task has no guide")?;
        assert!(
            root.join("docs/guide").join(target).is_file(),
            "missing guide: {target}"
        );
        assert!(
            index.contains(&format!("]({target})")),
            "guide absent from index: {target}"
        );
        groups += 1;
    }
    assert!(groups > 0, "no README task groups checked");
    assert!(index.contains("## Which function do I need?"));
    Ok(())
}

#[test]
fn guide_rust_blocks_match_executable_tests() -> Result<(), Box<dyn core::error::Error>> {
    // Given guide Rust blocks, when compared with this module, then each body has a runnable test.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let tests = include_str!("doc_examples.rs");
    let compact = |source: &str| {
        source
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "md") {
            continue;
        }
        let source = std::fs::read_to_string(&path)?;
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or("invalid guide name")?
            .replace('-', "_");
        for (number, suffix) in source.split("```rust\n").skip(1).enumerate() {
            let body = suffix.split_once("```").ok_or("unclosed Rust block")?.0;
            let function = format!("fn {name}_block_{}()", number + 1);
            let test = tests.split_once(&function).ok_or("missing example test")?.1;
            let test_body = test
                .split_once('{')
                .ok_or("missing test body")?
                .1
                .split_once("\n}")
                .ok_or("unclosed test body")?
                .0;
            assert_eq!(
                compact(body),
                compact(test_body),
                "example differs: {function}"
            );
        }
    }
    Ok(())
}
