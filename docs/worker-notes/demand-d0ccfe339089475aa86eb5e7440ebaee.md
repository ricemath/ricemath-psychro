Task PSYCHRO-REFACTORY-16: keep the round_input cast and its #[expect]; make the reason state the intended binary32 rounding.
Why: owner decision; no other code change. Baseline stays 1. Verify with clippy, check_lints.py, gate.
Edited reason, added tests/refactory_fixture_bits.rs; next: run gate.
fmt fixed; rerunning gate.
check_lints ok; rerunning gate.
