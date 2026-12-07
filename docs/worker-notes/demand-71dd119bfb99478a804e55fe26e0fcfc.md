# Worker notes: PSYCHRO-MUTANTS-5-X86-64

Plan: read src/simd/x86_64.rs, see which of the 38 missed mutants are in real code and which are
in the `#[cfg(test)]` helpers (tests::columns, tests::compare). Kill real-code mutants with tests in
tests/mutants_5_x86_64.rs; write the rest in docs/mutants/5-x86-64.md with a one-sentence reason.
Then run cargo mutants (if present) and tools/gate.sh.

- Found: same 38 mutants as row 3 (docs/mutants/3-x86-64.md); all in #[cfg(test)] of a file gated by feature simd. Running the row command to confirm.
- Started both mutant runs in background (row command, then with --features simd). Drafting docs/mutants/5-x86-64.md.
- Drafted doc; waiting for mutant runs (row command first).
- 2026-12-07T12:51:34Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T12:52:36Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T12:53:37Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T12:54:42Z launcher: no commit for 61 s; 368 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- Filled table (38 rows). Gate and row mutant run in background.
- 2026-12-07T12:56:13Z launcher: no commit for 60 s; 459 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T12:57:16Z launcher: no commit for 62 s; 522 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T12:58:17Z launcher: no commit for 60 s; 584 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T12:59:18Z launcher: no commit for 60 s; 645 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:00:23Z launcher: no commit for 62 s; 710 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:01:24Z launcher: no commit for 60 s; 771 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:02:26Z launcher: no commit for 60 s; 832 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:03:29Z launcher: no commit for 61 s; 895 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:04:30Z launcher: no commit for 60 s; 956 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- ~25 min: row mutant run in progress (all MISSED so far, slow because gate runs too).
- 2026-12-07T13:06:32Z launcher: no commit for 61 s; 1079 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:07:33Z launcher: no commit for 60 s; 1140 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:08:34Z launcher: no commit for 60 s; 1201 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:09:37Z launcher: no commit for 62 s; 1264 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:10:39Z launcher: no commit for 60 s; 1325 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:11:40Z launcher: no commit for 61 s; 1387 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:12:44Z launcher: no commit for 62 s; 1451 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:13:46Z launcher: no commit for 60 s; 1512 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- Last line: row mutant run at 32/38 MISSED, none caught (expected: file not compiled without feature simd). gate.sh still running at stop; no src/ change, doc only.
- 2026-12-07T13:15:47Z launcher: no commit for 60 s; 1633 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:16:48Z launcher: no commit for 60 s; 1694 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:17:49Z launcher: no commit for 60 s; 1755 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:18:52Z launcher: no commit for 61 s; 1818 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:19:54Z launcher: no commit for 60 s; 1880 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:20:55Z launcher: no commit for 60 s; 1941 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:22:00Z launcher: no commit for 63 s; 2006 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:23:01Z launcher: no commit for 60 s; 2067 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:24:01Z launcher: no commit for 60 s; 2127 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
- 2026-12-07T13:25:02Z launcher: no commit for 60 s; 2188 s elapsed. Files changed so far: docs/mutants/5-x86-64.md, docs/worker-notes/demand-71dd119bfb99478a804e55fe26e0fcfc.md.
