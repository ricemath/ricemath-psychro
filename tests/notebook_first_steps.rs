//! The first-steps notebook is generated from its markdown text, byte for byte.

use std::path::Path;
use std::process::Command;

#[test]
fn notebook_is_generated_from_its_markdown() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .args(["-I", "tools/gen_notebook.py", "--check"])
        .current_dir(root)
        .output()
        .expect("python3 runs the notebook generator");
    assert!(
        out.status.success(),
        "notebook differs from notebooks/first_steps.md: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
