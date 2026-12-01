# PSYCHRO-JS-3 fixture replay equal bits

Review says tools/gate.sh now exits 1. The cited lines look like Rust from fixture_bits leaking into the gate log (join/tail/count).

Plan: read AGENTS.md, PLAN.md, gate.sh, fixture_bits.rs, bits.mjs, and docs/wasm.md. Reproduce the failing step, fix the mismatch, and keep the four allowed files only.

Next: locate the failing step and the bit-compare difference.
Tried: cargo fmt --check failed only on wasm/examples/fixture_bits.rs (long println and if-else). Formatted that file; fmt --check is clean.
Next: clippy the example, build the wasm module, run bits.mjs, then the full gate.