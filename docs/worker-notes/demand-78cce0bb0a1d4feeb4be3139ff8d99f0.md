Plan: resolve baseline.txt merge conflict, then add 56 ip32/si32 XLL UDF rows to udf_list.h/xll.c/harness.c, run gate. Why: task XLL-4.
Resolved baseline.txt. Launcher merge had not applied XLL-2's excel-xll changes: ported replay.c + replay call into harness.c (ours already has its rows/helpers). Next: gate.
