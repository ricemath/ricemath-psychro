# PSYCHRO-JS-3 fixture replay equal bits

Review says tools/gate.sh now exits 1. The cited lines look like Rust from fixture_bits leaking into the gate log (join/tail/count).

Plan: read AGENTS.md, PLAN.md, gate.sh, fixture_bits.rs, bits.mjs, and docs/wasm.md. Reproduce the failing step, fix the mismatch, and keep the four allowed files only.

Next: locate the failing step and the bit-compare difference.
Tried: cargo fmt --check failed only on wasm/examples/fixture_bits.rs (long println and if-else). Formatted that file; fmt --check is clean.
Next: clippy the example, build the wasm module, run bits.mjs, then the full gate.
Clippy -D warnings on ricemath-psychro-wasm is clean. fixture_bits prints END 21516. bits.mjs prints wasm bits: 10758 f64, 10758 f32, 10758 loader calls.
Failure try: one f32 output ulp off (35167d64 vs 35167d65) makes bits.mjs exit 1 and name calc_from_rel_hum si F32 inputs c2700000,3d4ccccd,476a6000. Source of wasm/js was not edited. docs/wasm.md now records those counts.
Next: run tools/gate.sh and record the new step's seconds.
Gate result: tools/gate.sh exits 0 and the last line is GATE GREEN. The equal-bits step prints `wasm bits: 10758 f64 calls and 10758 f32 calls equal the native build; 10758 calls through the calculator loader` and has no SKIPPED line. Warm step time (already-built example plus node) is 0.46 s. Failure try stayed a one-ulp f32 output mismatch: bits.mjs exits 1 and names calc_from_rel_hum si F32 inputs c2700000,3d4ccccd,476a6000. Done.
- 2026-12-01T05:57:43Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-8e10ed3dc3294cc8be785ef7f7b659c9.md, wasm/examples/fixture_bits.rs.
- 2026-12-01T06:00:43Z launcher: no commit for 60 s; 360 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-8e10ed3dc3294cc8be785ef7f7b659c9.md, wasm/examples/fixture_bits.rs.
- 2026-12-01T06:01:43Z launcher: no commit for 60 s; 420 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-8e10ed3dc3294cc8be785ef7f7b659c9.md, wasm/examples/fixture_bits.rs.
