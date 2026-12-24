//! Release workflow and user pages: the release job uses trusted publishing (no stored token),
//! and the pages that name the Go module as published do not say that it is unreleased.
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(root().join(relative)).unwrap()
}

#[test]
fn given_release_workflow_when_read_then_it_has_no_stored_secret() {
    let text = read(".github/workflows/release.yml");
    assert!(!text.contains("secrets."), "release.yml names a secret");
    assert!(!text.contains("CARGO_REGISTRY_TOKEN: ${{ secrets"));
}

#[test]
fn given_release_workflow_when_read_then_publish_runs_only_for_v_tags_from_crates_io_with_oidc() {
    let text = read(".github/workflows/release.yml");
    let publish = text
        .split_once("\n  publish-crate:\n")
        .map(|(_, rest)| rest)
        .expect("publish-crate job");
    assert!(publish.contains("if: startsWith(github.ref, 'refs/tags/v')"));
    assert!(publish.contains("environment: crates-io"));
    assert!(publish.contains("id-token: write"));
    assert!(text.contains("tags: [\"v*\"]"));
}

#[test]
fn given_release_workflow_when_read_then_check_job_does_not_run_the_gate() {
    let text = read(".github/workflows/release.yml");
    let check = text
        .split_once("\n  publish-crate:\n")
        .map(|(head, _)| head)
        .expect("check job");
    assert!(!check.contains("tools/gate.sh"), "check job runs the gate");
}

#[test]
fn given_go_module_is_published_when_user_pages_read_then_none_says_unreleased() {
    let pages = [
        "README.md",
        "docs/go.md",
        "go/README.md",
        "go/INSTALL.md",
        "docs/perl.md",
        "perl/README.md",
    ];
    let banned = [
        "not released yet",
        "does not work yet",
        "no release of this module today",
        "go get ricemath.com/psychro` does not work",
    ];
    for page in pages {
        let Ok(text) = std::fs::read_to_string(root().join(page)) else {
            continue;
        };
        for phrase in banned {
            assert!(!text.contains(phrase), "{page} says {phrase:?}");
        }
    }
    assert!(read("README.md").contains("go get ricemath.com/psychro@v0.1.2"));
    assert!(read("go/README.md").contains("go get ricemath.com/psychro@v0.1.2"));
}
