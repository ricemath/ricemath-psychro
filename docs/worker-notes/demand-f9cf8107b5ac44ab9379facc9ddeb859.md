Merge of origin/dev-001: resolved .github/workflows/ci.yml and release.yml.
Kept base's rustup-based "Install gate prerequisites" step (and the prerequisite regression test in ci.yml), which replaces the dtolnay/rust-toolchain step.
Kept the commit-hash pin on actions/checkout (base hash 11bd7190... # v4.2.2) in the conflict hunks; the other pinned actions in release.yml are unchanged.
No conflict markers remain. Done.
