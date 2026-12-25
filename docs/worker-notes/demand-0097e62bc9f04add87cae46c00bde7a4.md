Plan: read AGENTS.md, src/si.rs; write src/process.rs, oracle gen, tests, docs.
- read si/ip/uncertain/oracle; design: process.rs generic over Units fn-pointer table, si at top level, process::ip module; _u via central differences; oracle gen_process.py next.
- 2026-12-25T01:20:15Z launcher: no commit for 61 s; 157 s elapsed. Files changed so far: docs/worker-notes/demand-0097e62bc9f04add87cae46c00bde7a4.md.
- process.rs compiles, committed; generator gen_process.py written; next: tests/process.rs, docs, gate
- docs written; next: gate checks (fn docs, pages, clippy), full tests
- 2026-12-25T01:25:42Z launcher: no commit for 63 s; 484 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/air-processes-rs.md, docs/pages/functions.md, docs/worker-notes/demand-0097e62bc9f04add87cae46c00bde7a4.md, src/lib.rs, src/process.rs, tests/fixtures/process/si_process.jsonl, tests/process.rs, tools/oracle/gen_process.py.
- 2026-12-25T01:27:19Z launcher: no commit for 63 s; 580 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/air-processes-rs.md, docs/pages/functions.md, docs/worker-notes/demand-0097e62bc9f04add87cae46c00bde7a4.md, src/lib.rs, src/process.rs, tests/fixtures/process/si_process.jsonl, tests/process.rs, tools/oracle/gen_process.py.
- clippy fixes done; running gate
- 2026-12-25T01:31:46Z launcher: no commit for 69 s; 848 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/air-processes-rs.md, docs/pages/functions.md, docs/worker-notes/demand-0097e62bc9f04add87cae46c00bde7a4.md, src/lib.rs, src/process.rs, tests/fixtures/process/si_process.jsonl, tests/process.rs, tools/oracle/gen_process.py.
- shared /tmp/gate.log was clobbered by other workers; running cargo test to own log instead
