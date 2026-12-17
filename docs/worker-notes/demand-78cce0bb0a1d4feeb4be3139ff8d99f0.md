Plan: resolve baseline.txt merge conflict, then add 56 ip32/si32 XLL UDF rows to udf_list.h/xll.c/harness.c, run gate. Why: task XLL-4.
Resolved baseline.txt. Launcher merge had not applied XLL-2's excel-xll changes: ported replay.c + replay call into harness.c (ours already has its rows/helpers). Next: gate.
- 2026-12-17T09:54:12Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-78cce0bb0a1d4feeb4be3139ff8d99f0.md, excel-xll/tests/harness.c, excel-xll/tests/replay.c, tools/lint/baseline.txt.
- 2026-12-17T09:55:12Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-78cce0bb0a1d4feeb4be3139ff8d99f0.md, excel-xll/tests/harness.c, excel-xll/tests/replay.c, tools/lint/baseline.txt.
