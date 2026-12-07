# Worker notes: PSYCHRO-CROSS-3-BUILD (round 2)

Plan: reproduce tests/determinism.rs on riscv64gc under qemu-riscv64 and get its output and runtime.
The report shows "Running tests/determinism.rs" with no result line, so the binary was likely killed or crashed.
Fix the cause in tests/determinism.rs (allowed scope) and keep tools/gate.sh green.
- 2026-12-07T20:28:12Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-df251c7b5dcc4e139aa2130efe4cf30b.md.
- Reproduced under qemu-riscv64: determinism passes but takes 23 s; checksum test alone 21.5 s (parse 7.6 s, f64 4.4 s, f32 5.0 s, single thread). Cause: runtime, likely killed by the cross run's time limit. Next: parallel per-file framing with same digest order.
- 2026-12-07T20:31:14Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-df251c7b5dcc4e139aa2130efe4cf30b.md, tests/determinism.rs.
