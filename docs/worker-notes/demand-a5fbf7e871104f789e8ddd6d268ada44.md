Plan: add python/bench/array_calls.py timing loop vs list vs numpy calls; docs section; Rust test in tests/benchmarks_doc.rs; python test in python/tests. Started 16:45.
16:46 wrote plan; building capi lib in background to test script
- 2026-12-29T16:48:06Z launcher: no commit for 73 s; 137 s elapsed. Files changed so far: docs/worker-notes/demand-a5fbf7e871104f789e8ddd6d268ada44.md, python/bench/array_calls.py.
- 2026-12-29T16:49:14Z launcher: no commit for 66 s; 204 s elapsed. Files changed so far: docs/worker-notes/demand-a5fbf7e871104f789e8ddd6d268ada44.md, python/bench/array_calls.py.
16:49 script works (small sizes ok, bits same). full run to /tmp/array-full.txt; then docs + rust test
16:49 Rust test added to tests/benchmarks_doc.rs; next: docs section after /tmp/array-full.txt finishes
- 2026-12-29T16:50:47Z launcher: no commit for 60 s; 298 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-a5fbf7e871104f789e8ddd6d268ada44.md, python/bench/array_calls.py, tests/benchmarks_doc.rs.
- 2026-12-29T16:51:48Z launcher: no commit for 60 s; 359 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-a5fbf7e871104f789e8ddd6d268ada44.md, python/bench/array_calls.py, tests/benchmarks_doc.rs.
16:52 docs section appended; next run cargo test benchmarks_doc
- 2026-12-29T16:54:21Z launcher: no commit for 60 s; 511 s elapsed. Files changed so far: CHANGELOG.md, docs/benchmarks.md, docs/worker-notes/demand-a5fbf7e871104f789e8ddd6d268ada44.md, python/bench/array_calls.py, tests/benchmarks_doc.rs.
- 2026-12-29T16:55:22Z launcher: no commit for 60 s; 572 s elapsed. Files changed so far: CHANGELOG.md, docs/benchmarks.md, docs/worker-notes/demand-a5fbf7e871104f789e8ddd6d268ada44.md, python/bench/array_calls.py, tests/benchmarks_doc.rs.
- 2026-12-29T16:56:23Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: CHANGELOG.md, docs/benchmarks.md, docs/worker-notes/demand-a5fbf7e871104f789e8ddd6d268ada44.md, python/bench/array_calls.py, tests/benchmarks_doc.rs.
- 2026-12-29T16:57:26Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: CHANGELOG.md, docs/benchmarks.md, docs/worker-notes/demand-a5fbf7e871104f789e8ddd6d268ada44.md, python/bench/array_calls.py, tests/benchmarks_doc.rs.
- 2026-12-29T16:58:29Z launcher: no commit for 60 s; 759 s elapsed. Files changed so far: CHANGELOG.md, docs/benchmarks.md, docs/worker-notes/demand-a5fbf7e871104f789e8ddd6d268ada44.md, python/bench/array_calls.py, tests/benchmarks_doc.rs.
16:59 lint fixed, tests re-run; committing
