# PSYCHRO-XLL-3-UDFS-SI-IP32

Add 26 si UDFs and 30 ip32 UDFs to the XLL (udf_list.h, xll.c, harness.c).
Naming override: C exports are `rm_psychro_<name>_si` and `rm_psychro_<name>_ip_f32`; Excel ids follow functions.ts (`SI_`, `IP32_`).
Also resolve the merge conflict in tools/lint/baseline.txt, keeping both sides.
Do not edit the gate, capi, excel, or tests. Prove with the C harness under wine via tools/gate.sh.
Next: read AGENTS.md, PLAN.md, existing XLL patterns, and the conflict.
The 26 si and 30 ip32 UDF rows are already in udf_list.h and match the C signatures and Excel ids.
Resolved baseline.txt: dropped the three example lines (0 markers) and kept excel-xll/tests/harness.c 1.
Added harness samples t_kelvin and t_celsius so those two SI conversions get a real valid input.
Next: build the windows static lib, compile the XLL, run the harness, then tools/gate.sh.
- 2026-12-17T07:57:24Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: README.md, capi/examples/example.c, capi/examples/fixture_table.rs, capi/tests/replay.c, capi/tests/smoke.c, capi/tests/threads.c, docs/matlab.md, docs/worker-notes/demand-a681d4313e3e45889a0fa1fd0fa45fae.md, examples/accuracy.rs, examples/ulp_accuracy.rs, examples/validation_report.rs, go/docs_test.go.
- 2026-12-17T07:58:26Z launcher: no commit for 60 s; 153 s elapsed. Files changed so far: README.md, capi/examples/example.c, capi/examples/fixture_table.rs, capi/tests/replay.c, capi/tests/smoke.c, capi/tests/threads.c, docs/matlab.md, docs/worker-notes/demand-a681d4313e3e45889a0fa1fd0fa45fae.md, examples/accuracy.rs, examples/ulp_accuracy.rs, examples/validation_report.rs, go/docs_test.go.
- 2026-12-17T07:59:27Z launcher: no commit for 60 s; 214 s elapsed. Files changed so far: README.md, capi/examples/example.c, capi/examples/fixture_table.rs, capi/tests/replay.c, capi/tests/smoke.c, capi/tests/threads.c, docs/matlab.md, docs/worker-notes/demand-a681d4313e3e45889a0fa1fd0fa45fae.md, examples/accuracy.rs, examples/ulp_accuracy.rs, examples/validation_report.rs, go/docs_test.go.
- 2026-12-17T08:00:27Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: README.md, capi/examples/example.c, capi/examples/fixture_table.rs, capi/tests/replay.c, capi/tests/smoke.c, capi/tests/threads.c, docs/matlab.md, docs/worker-notes/demand-a681d4313e3e45889a0fa1fd0fa45fae.md, examples/accuracy.rs, examples/ulp_accuracy.rs, examples/validation_report.rs, go/docs_test.go.
- 2026-12-17T08:01:28Z launcher: no commit for 60 s; 335 s elapsed. Files changed so far: README.md, capi/examples/example.c, capi/examples/fixture_table.rs, capi/tests/replay.c, capi/tests/smoke.c, capi/tests/threads.c, docs/matlab.md, docs/worker-notes/demand-a681d4313e3e45889a0fa1fd0fa45fae.md, examples/accuracy.rs, examples/ulp_accuracy.rs, examples/validation_report.rs, go/docs_test.go.
- 2026-12-17T08:03:29Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: README.md, capi/examples/example.c, capi/examples/fixture_table.rs, capi/tests/replay.c, capi/tests/smoke.c, capi/tests/threads.c, docs/matlab.md, docs/worker-notes/demand-a681d4313e3e45889a0fa1fd0fa45fae.md, examples/accuracy.rs, examples/ulp_accuracy.rs, examples/validation_report.rs, excel-xll/tests/harness.c.
