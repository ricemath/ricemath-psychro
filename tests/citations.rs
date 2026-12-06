//! Public-source citation policy (owner decision 2026-12-04).

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn paid_source(text: &str) -> bool {
    let lower = text.to_lowercase();
    [
        "ashrae",
        "hess",
        "stull",
        "boundary layer climates",
        "oke (1987)",
    ]
    .iter()
    .any(|name| lower.contains(name))
}

#[test]
fn paid_works_in_docs_and_rust_are_further_reading() {
    // Given public text, when paid works are mentioned, then each is a See also line.
    let mut paths = vec![
        root().join("docs"),
        root().join("src"),
        root().join("README.md"),
    ];
    while let Some(path) = paths.pop() {
        if path.is_dir() {
            paths.extend(
                fs::read_dir(path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path()),
            );
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for line in text.lines().filter(|line| paid_source(line)) {
            assert!(line.contains("See also:"), "{}: {line}", path.display());
        }
    }
}

#[test]
fn spec_formulas_and_constants_cite_public_functions() {
    // Given every spec, when its sources are read, then formulas cite the upstream function.
    for entry in fs::read_dir(root().join("spec/psychro")).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        let spec: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();
        let function = spec["upstream"]["name"].as_str().unwrap();
        let citations = spec["citations"].as_sequence().unwrap();
        assert!(citations.iter().any(|citation| {
            citation["source"]
                .as_str()
                .unwrap()
                .starts_with("PsychroLib")
                && citation["locator"].as_str().unwrap().contains(function)
        }));
        assert!(
            citations
                .iter()
                .all(|citation| { !paid_source(citation["source"].as_str().unwrap()) })
        );
        for variant in spec["variants"].as_mapping().unwrap().values() {
            for constant in variant["constants"].as_sequence().unwrap() {
                let source = constant["source"].as_str().unwrap();
                assert!(
                    source.starts_with("PsychroLib Get") || source.starts_with("PsychroLib Calc"),
                    "{}: {source}",
                    path.display()
                );
                assert!(!paid_source(source));
            }
        }
    }
}

#[test]
fn release_checklist_records_public_citation_policy() {
    // Given the release checklist, when read, then the owner citation policy is present.
    let text = fs::read_to_string(root().join("docs/release-checklist-0.1.md")).unwrap();
    assert!(text.contains("Citations: every statement cites a public source (PsychroLib, JOSS 2019, Hyland and Wexler 1983); paid and print works are see-also only (owner decision 2026-12-04)."));
}
