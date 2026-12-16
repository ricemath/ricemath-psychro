# Notes
Head already has the Perl files; findings were tidy, critic, test 3 and gate exit.
Plan: tidy/critic checked clean now; run tools/gate.sh in the background, fix what fails.
- 2026-12-15T23:50:09Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-15T23:51:11Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-15T23:52:11Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-15T23:53:13Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-15T23:54:14Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-15T23:55:14Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-15T23:56:15Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-15T23:57:15Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-15T23:58:15Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-15T23:59:16Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
- 2026-12-16T00:00:16Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, tests/doc_examples.rs.
Cause of test 3: C calc_from_* omits the echoed input; Replay.pm now fills it from the argument. 21516 lines, 0 differences. Next: full gate.
- 2026-12-16T00:02:18Z launcher: no commit for 60 s; 818 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, perl/t/lib/Replay.pm, tests/doc_examples.rs.
- 2026-12-16T00:03:19Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, perl/t/lib/Replay.pm, tests/doc_examples.rs.
- 2026-12-16T00:04:20Z launcher: no commit for 60 s; 940 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, perl/t/lib/Replay.pm, tests/doc_examples.rs.
- 2026-12-16T00:05:20Z launcher: no commit for 60 s; 1001 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, perl/t/lib/Replay.pm, tests/doc_examples.rs.
- 2026-12-16T00:06:21Z launcher: no commit for 60 s; 1061 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, perl/t/lib/Replay.pm, tests/doc_examples.rs.
- 2026-12-16T00:07:21Z launcher: no commit for 60 s; 1121 s elapsed. Files changed so far: docs/worker-notes/demand-e31d40a8d2c347b4b6b2a9e1b4736acf.md, perl/t/lib/Replay.pm, tests/doc_examples.rs.
Last line: tools/gate.sh exit 0, GATE GREEN (397 s). Done.
